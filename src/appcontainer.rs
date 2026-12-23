//! Windows AppContainer execution and private target snapshots.
//!
//! This is a restrictive execution path, not a claim that AppContainer is a
//! complete VM. No capabilities are granted; children are restricted; stdout,
//! stderr, and stdin are the only inherited handles; and the process tree is
//! placed in a bounded Job Object before its first instruction runs.

use std::path::{Path, PathBuf};

const MAX_SNAPSHOT_FILES: usize = 20_000;
const MAX_SNAPSHOT_BYTES: u64 = 256 * 1024 * 1024;
const MAX_JOB_MEMORY_BYTES: usize = 512 * 1024 * 1024;
const MAX_JOB_PROCESSES: u32 = 16;

/// This remains false until isolation boundary probes pass on supported Windows builds.
const SECURITY_BOUNDARY_VALIDATED: bool = false;

#[derive(Debug)]
pub struct ExecutionResult {
    pub exit_code: Option<i32>,
    pub timed_out: bool,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}

#[derive(Debug)]
pub struct Session {
    #[cfg(windows)]
    inner: windows::Session,
    #[cfg(not(windows))]
    _private: (),
}

impl Session {
    pub fn create(target: &Path) -> Result<Self, String> {
        if !SECURITY_BOUNDARY_VALIDATED {
            return Err("AppContainer güvenlik sınırı gerçek negatif testlerle doğrulanmadı; hedef komut çalıştırması kapalı".to_string());
        }
        #[cfg(windows)]
        {
            Ok(Self {
                inner: windows::Session::create(target)?,
            })
        }
        #[cfg(not(windows))]
        {
            let _ = target;
            Err("AppContainer execution is only supported on Windows".to_string())
        }
    }

    pub fn workspace(&self) -> &Path {
        #[cfg(windows)]
        {
            &self.inner.workspace
        }
        #[cfg(not(windows))]
        {
            Path::new("")
        }
    }

    pub fn execute(
        &self,
        command: &str,
        args: &[String],
        timeout_ms: u64,
    ) -> Result<ExecutionResult, String> {
        #[cfg(windows)]
        {
            self.inner.execute(command, args, timeout_ms)
        }
        #[cfg(not(windows))]
        {
            let _ = (command, args, timeout_ms);
            Err("AppContainer execution is only supported on Windows".to_string())
        }
    }

    pub fn cleanup(self) -> Result<(), String> {
        #[cfg(windows)]
        {
            self.inner.cleanup()
        }
        #[cfg(not(windows))]
        {
            Ok(())
        }
    }
}

#[cfg(windows)]
mod windows {
    use super::*;
    use crate::security;
    use crate::time_util::unique_id;
    use std::collections::BTreeMap;
    use std::ffi::c_void;
    use std::fs::{self, File, OpenOptions};
    use std::io::Read;
    use std::os::windows::ffi::OsStringExt;
    use std::os::windows::fs::OpenOptionsExt;
    use std::os::windows::io::FromRawHandle;
    use std::ptr::{null, null_mut};
    use std::thread;
    use std::time::Instant;
    use windows_sys::Win32::Foundation::{
        CloseHandle, GetLastError, HANDLE, HANDLE_FLAG_INHERIT, INVALID_HANDLE_VALUE,
        WAIT_OBJECT_0, WAIT_TIMEOUT,
    };
    use windows_sys::Win32::Security::Authorization::ConvertSidToStringSidW;
    use windows_sys::Win32::Security::Isolation::{
        CreateAppContainerProfile, DeleteAppContainerProfile,
        DeriveAppContainerSidFromAppContainerName, GetAppContainerFolderPath,
    };
    use windows_sys::Win32::Security::{FreeSid, SECURITY_ATTRIBUTES, SECURITY_CAPABILITIES};
    use windows_sys::Win32::Storage::FileSystem::{
        CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
    };
    use windows_sys::Win32::System::Com::CoTaskMemFree;
    use windows_sys::Win32::System::JobObjects::{
        CreateJobObjectW, JOB_OBJECT_LIMIT_ACTIVE_PROCESS, JOB_OBJECT_LIMIT_JOB_MEMORY,
        JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
        JobObjectExtendedLimitInformation, SetInformationJobObject, TerminateJobObject,
    };
    use windows_sys::Win32::System::Pipes::CreatePipe;
    use windows_sys::Win32::System::Threading::{
        CREATE_NO_WINDOW, CREATE_SUSPENDED, CreateProcessW, DeleteProcThreadAttributeList,
        EXTENDED_STARTUPINFO_PRESENT, GetExitCodeProcess, InitializeProcThreadAttributeList,
        PROC_THREAD_ATTRIBUTE_CHILD_PROCESS_POLICY, PROC_THREAD_ATTRIBUTE_HANDLE_LIST,
        PROC_THREAD_ATTRIBUTE_JOB_LIST, PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES,
        PROCESS_INFORMATION, ResumeThread, STARTF_USESTDHANDLES, STARTUPINFOEXW,
        UpdateProcThreadAttribute, WaitForSingleObject,
    };
    use windows_sys::Win32::System::WindowsProgramming::PROCESS_CREATION_CHILD_PROCESS_RESTRICTED;

    const ERROR_INSUFFICIENT_BUFFER: u32 = 122;
    const WAIT_INFINITE: u32 = u32::MAX;
    const CREATE_UNICODE_ENVIRONMENT: u32 = 0x0000_0400;
    const ERROR_ALREADY_EXISTS_HR: i32 = 0x8007_00B7u32 as i32;

    #[derive(Debug)]
    pub struct Session {
        profile_name: Vec<u16>,
        pub workspace: PathBuf,
        lease_path: PathBuf,
        lease: Option<File>,
        cleaned: bool,
    }

    impl Session {
        pub fn create(target: &Path) -> Result<Self, String> {
            cleanup_stale_profiles()?;
            let state_dir = lease_directory()?;
            let profile_name_text = unique_id("EminQA-AppContainer");
            let profile_name = wide(&profile_name_text);
            let display = wide("EminQA isolated test");
            let description = wide("Disposable, no-capability AppContainer for an EminQA test run");
            let mut sid = null_mut();
            let hr = unsafe {
                CreateAppContainerProfile(
                    profile_name.as_ptr(),
                    display.as_ptr(),
                    description.as_ptr(),
                    null(),
                    0,
                    &mut sid,
                )
            };
            if hr < 0 {
                return Err(format!(
                    "AppContainer profile creation failed (HRESULT 0x{hr:08X})"
                ));
            }
            if hr == ERROR_ALREADY_EXISTS_HR {
                if !sid.is_null() {
                    unsafe { FreeSid(sid) };
                }
                return Err(
                    "New AppContainer name unexpectedly already exists; refusing profile reuse"
                        .to_string(),
                );
            }
            if sid.is_null() {
                unsafe { DeleteAppContainerProfile(profile_name.as_ptr()) };
                return Err("AppContainer API returned a null package SID".to_string());
            }

            let mut sid_text = null_mut();
            if unsafe { ConvertSidToStringSidW(sid, &mut sid_text) } == 0 || sid_text.is_null() {
                unsafe {
                    FreeSid(sid);
                    DeleteAppContainerProfile(profile_name.as_ptr());
                }
                return Err(last_error("convert AppContainer SID to string"));
            }
            let mut folder = null_mut();
            let folder_hr = unsafe { GetAppContainerFolderPath(sid_text, &mut folder) };
            unsafe {
                windows_sys::Win32::Foundation::LocalFree(sid_text.cast());
            }
            unsafe { FreeSid(sid) };
            if folder_hr < 0 || folder.is_null() {
                unsafe { DeleteAppContainerProfile(profile_name.as_ptr()) };
                return Err(format!(
                    "AppContainer private folder lookup failed (HRESULT 0x{folder_hr:08X})"
                ));
            }
            let folder_len = unsafe { nul_len(folder) };
            let root = PathBuf::from(std::ffi::OsString::from_wide(unsafe {
                std::slice::from_raw_parts(folder, folder_len)
            }));
            unsafe { CoTaskMemFree(folder.cast()) };
            if !root.is_absolute() || security::is_reparse_point(&root) {
                unsafe { DeleteAppContainerProfile(profile_name.as_ptr()) };
                return Err(
                    "AppContainer private folder is not a safe ordinary absolute path".to_string(),
                );
            }

            let lease_path = state_dir.join(format!("{profile_name_text}.lease"));
            let mut lease = OpenOptions::new()
                .write(true)
                .create_new(true)
                .share_mode(0)
                .open(&lease_path)
                .map_err(|error| {
                    unsafe { DeleteAppContainerProfile(profile_name.as_ptr()) };
                    format!("Could not create exclusive AppContainer recovery lease: {error}")
                })?;
            use std::io::Write;
            if let Err(error) = writeln!(lease, "{profile_name_text}") {
                drop(lease);
                let _ = fs::remove_file(&lease_path);
                unsafe { DeleteAppContainerProfile(profile_name.as_ptr()) };
                return Err(format!(
                    "Could not write AppContainer recovery lease: {error}"
                ));
            }

            let workspace = root.join("work");
            if let Err(error) = copy_snapshot(target, &workspace) {
                drop(lease);
                let cleanup = unsafe { DeleteAppContainerProfile(profile_name.as_ptr()) };
                if cleanup >= 0 {
                    let _ = fs::remove_file(&lease_path);
                }
                return Err(format!(
                    "Could not create safe private target copy: {error}"
                ));
            }

            Ok(Self {
                profile_name,
                workspace,
                lease_path,
                lease: Some(lease),
                cleaned: false,
            })
        }

        pub fn execute(
            &self,
            command: &str,
            args: &[String],
            timeout_ms: u64,
        ) -> Result<ExecutionResult, String> {
            let executable = resolve_executable(command)?;
            let mut argv = Vec::with_capacity(args.len() + 1);
            argv.push(executable.to_string_lossy().to_string());
            argv.extend_from_slice(args);
            let command_line = wide(
                &argv
                    .iter()
                    .map(|arg| quote_arg(arg))
                    .collect::<Vec<_>>()
                    .join(" "),
            );
            let executable_wide = wide(executable.to_string_lossy().as_ref());
            let cwd = wide(self.workspace.to_string_lossy().as_ref());
            let environment = minimal_environment(&self.workspace, &executable)?;
            execute_process(
                &self.profile_name,
                executable_wide.as_ptr(),
                command_line,
                cwd.as_ptr(),
                environment,
                timeout_ms,
            )
        }

        pub fn cleanup(mut self) -> Result<(), String> {
            self.lease.take();
            let hr = unsafe { DeleteAppContainerProfile(self.profile_name.as_ptr()) };
            if hr < 0 {
                return Err(format!(
                    "AppContainer profile cleanup failed (HRESULT 0x{hr:08X}); recovery lease retained"
                ));
            }
            fs::remove_file(&self.lease_path).map_err(|error| {
                format!("AppContainer profile deleted but lease cleanup failed: {error}")
            })?;
            self.cleaned = true;
            Ok(())
        }
    }

    impl Drop for Session {
        fn drop(&mut self) {
            if self.cleaned {
                return;
            }
            self.lease.take();
            let hr = unsafe { DeleteAppContainerProfile(self.profile_name.as_ptr()) };
            if hr >= 0 {
                let _ = fs::remove_file(&self.lease_path);
            }
        }
    }

    fn lease_directory() -> Result<PathBuf, String> {
        let local = std::env::var_os("LOCALAPPDATA").ok_or_else(|| {
            "LOCALAPPDATA is unavailable; AppContainer recovery is disabled".to_string()
        })?;
        let base = PathBuf::from(local);
        if !base.is_absolute() || security::is_reparse_point(&base) {
            return Err("LOCALAPPDATA is not a safe ordinary directory".to_string());
        }
        let root = security::safe_join(&base, "EminQA")?;
        fs::create_dir_all(&root)
            .map_err(|error| format!("Could not create EminQA state directory: {error}"))?;
        if security::is_reparse_point(&root) {
            return Err("EminQA state directory is a reparse point".to_string());
        }
        let leases = security::safe_join(&root, "appcontainer-leases")?;
        fs::create_dir_all(&leases)
            .map_err(|error| format!("Could not create AppContainer lease directory: {error}"))?;
        if security::is_reparse_point(&leases) {
            return Err("AppContainer lease directory is a reparse point".to_string());
        }
        Ok(leases)
    }

    fn cleanup_stale_profiles() -> Result<(), String> {
        let directory = lease_directory()?;
        for entry in fs::read_dir(&directory)
            .map_err(|error| format!("Could not enumerate AppContainer leases: {error}"))?
        {
            let entry = entry
                .map_err(|error| format!("Could not read AppContainer lease entry: {error}"))?;
            let path = entry.path();
            if security::is_reparse_point(&path) {
                return Err(
                    "Reparse point found in AppContainer lease directory; cleanup stopped"
                        .to_string(),
                );
            }
            if !entry
                .file_type()
                .map_err(|error| error.to_string())?
                .is_file()
                || path.extension().and_then(|value| value.to_str()) != Some("lease")
            {
                continue;
            }
            let mut lease = match OpenOptions::new()
                .read(true)
                .write(true)
                .share_mode(0)
                .open(&path)
            {
                Ok(file) => file,
                Err(_) => continue, // an active session owns the exclusive lease
            };
            let mut text = String::new();
            lease
                .read_to_string(&mut text)
                .map_err(|error| format!("Could not read stale AppContainer lease: {error}"))?;
            let name = text.trim();
            if !valid_profile_name(name) {
                drop(lease);
                return Err(
                    "Invalid stale AppContainer profile lease; refusing cleanup".to_string()
                );
            }
            let name_wide = wide(name);
            let hr = unsafe { DeleteAppContainerProfile(name_wide.as_ptr()) };
            drop(lease);
            if hr >= 0 {
                fs::remove_file(&path).map_err(|error| {
                    format!("Could not remove recovered AppContainer lease: {error}")
                })?;
            }
        }
        Ok(())
    }

    fn valid_profile_name(name: &str) -> bool {
        name.starts_with("EminQA-AppContainer-")
            && name.len() <= 64
            && name
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"-_. ".contains(&byte))
    }

    fn copy_snapshot(source: &Path, destination: &Path) -> Result<(), String> {
        let source = fs::canonicalize(source)
            .map_err(|error| format!("Target path cannot be canonicalized: {error}"))?;
        if security::is_reparse_point(&source) || !source.is_dir() {
            return Err(
                "Target root must be an ordinary directory, not a reparse point".to_string(),
            );
        }
        let mut counters = SnapshotCounters::default();
        copy_directory(&source, destination, &mut counters)?;
        Ok(())
    }

    #[derive(Default)]
    struct SnapshotCounters {
        files: usize,
        bytes: u64,
    }

    fn copy_directory(
        source: &Path,
        destination: &Path,
        counters: &mut SnapshotCounters,
    ) -> Result<(), String> {
        if security::is_reparse_point(source) {
            return Err(format!(
                "Reparse point in target snapshot: {}",
                source.display()
            ));
        }
        fs::create_dir_all(destination)
            .map_err(|error| format!("Could not create private snapshot directory: {error}"))?;
        for entry in fs::read_dir(source)
            .map_err(|error| format!("Could not enumerate target directory: {error}"))?
        {
            let entry = entry.map_err(|error| format!("Could not read target entry: {error}"))?;
            let path = entry.path();
            let name = entry.file_name();
            let name_text = name.to_string_lossy();
            if security::is_reparse_point(&path) {
                return Err(format!(
                    "Reparse point in target snapshot: {}",
                    path.display()
                ));
            }
            let metadata = fs::symlink_metadata(&path)
                .map_err(|error| format!("Could not inspect target entry: {error}"))?;
            if metadata.is_dir() {
                if security::is_ignored_dir(&name_text)
                    || security::is_sensitive_filename(&name_text)
                {
                    continue;
                }
                copy_directory(&path, &destination.join(&name), counters)?;
            } else if metadata.is_file() {
                if security::is_sensitive_filename(&name_text) {
                    continue;
                }
                counters.files = counters.files.saturating_add(1);
                counters.bytes = counters.bytes.saturating_add(metadata.len());
                if counters.files > MAX_SNAPSHOT_FILES || counters.bytes > MAX_SNAPSHOT_BYTES {
                    return Err(format!(
                        "Target snapshot exceeded limits ({} files, {} bytes)",
                        MAX_SNAPSHOT_FILES, MAX_SNAPSHOT_BYTES
                    ));
                }
                fs::copy(&path, destination.join(&name)).map_err(|error| {
                    format!("Could not copy target file to private AppContainer storage: {error}")
                })?;
            } else {
                return Err(format!(
                    "Unsupported filesystem object in target snapshot: {}",
                    path.display()
                ));
            }
        }
        Ok(())
    }

    fn resolve_executable(command: &str) -> Result<PathBuf, String> {
        if command.is_empty() || command.contains('\0') {
            return Err("Empty or invalid executable name".to_string());
        }
        let input = PathBuf::from(command);
        let mut candidates = Vec::new();
        if input.components().count() > 1 || input.is_absolute() {
            candidates.push(input.clone());
        } else {
            let path = std::env::var_os("PATH").unwrap_or_default();
            for directory in std::env::split_paths(&path) {
                candidates.push(directory.join(&input));
            }
        }
        for candidate in candidates {
            let mut tries = vec![candidate.clone()];
            if candidate.extension().is_none() {
                tries.push(candidate.with_extension("exe"));
            }
            for path in tries {
                if path.is_file() {
                    return fs::canonicalize(&path)
                        .map_err(|error| format!("Could not canonicalize executable: {error}"));
                }
            }
        }
        Err(format!(
            "Executable is not a resolvable native Windows binary: {command}"
        ))
    }

    fn minimal_environment(workspace: &Path, executable: &Path) -> Result<Vec<u16>, String> {
        let windows = std::env::var_os("SystemRoot")
            .ok_or_else(|| "SystemRoot is unavailable; refusing AppContainer launch".to_string())?;
        let windows = PathBuf::from(windows);
        let system32 = windows.join("System32");
        let executable_dir = executable
            .parent()
            .ok_or_else(|| "Executable parent missing".to_string())?;
        let temp = workspace.join("Temp");
        let app_data = workspace.join("AppData");
        let roaming = app_data.join("Roaming");
        fs::create_dir_all(&temp)
            .map_err(|error| format!("Could not create sandbox temp directory: {error}"))?;
        fs::create_dir_all(&roaming)
            .map_err(|error| format!("Could not create sandbox appdata directory: {error}"))?;
        let mut values = BTreeMap::new();
        let insert = |values: &mut BTreeMap<String, String>, name: &str, value: String| {
            values.insert(name.to_ascii_uppercase(), value);
        };
        insert(
            &mut values,
            "SYSTEMROOT",
            windows.to_string_lossy().into_owned(),
        );
        insert(
            &mut values,
            "WINDIR",
            windows.to_string_lossy().into_owned(),
        );
        insert(
            &mut values,
            "COMSPEC",
            system32.join("cmd.exe").to_string_lossy().into_owned(),
        );
        insert(
            &mut values,
            "PATH",
            std::env::join_paths([system32, windows.clone(), executable_dir.to_path_buf()])
                .map_err(|error| format!("Could not build sandbox PATH: {error}"))?
                .to_string_lossy()
                .into_owned(),
        );
        insert(&mut values, "PATHEXT", ".COM;.EXE;.BAT;.CMD".to_string());
        insert(&mut values, "TEMP", temp.to_string_lossy().into_owned());
        insert(&mut values, "TMP", temp.to_string_lossy().into_owned());
        insert(
            &mut values,
            "LOCALAPPDATA",
            app_data.to_string_lossy().into_owned(),
        );
        insert(
            &mut values,
            "APPDATA",
            roaming.to_string_lossy().into_owned(),
        );
        insert(
            &mut values,
            "USERPROFILE",
            workspace.to_string_lossy().into_owned(),
        );
        insert(
            &mut values,
            "HOME",
            workspace.to_string_lossy().into_owned(),
        );
        insert(&mut values, "OS", "Windows_NT".to_string());
        insert(
            &mut values,
            "PROCESSOR_ARCHITECTURE",
            std::env::consts::ARCH.to_ascii_uppercase(),
        );
        let mut block = Vec::new();
        for (name, value) in values {
            block.extend(wide(&format!("{name}={value}")));
        }
        block.push(0);
        Ok(block)
    }

    fn execute_process(
        profile_name: &[u16],
        executable: *const u16,
        mut command_line: Vec<u16>,
        current_directory: *const u16,
        mut environment: Vec<u16>,
        timeout_ms: u64,
    ) -> Result<ExecutionResult, String> {
        let mut sid = null_mut();
        let hr =
            unsafe { DeriveAppContainerSidFromAppContainerName(profile_name.as_ptr(), &mut sid) };
        if hr < 0 || sid.is_null() {
            if !sid.is_null() {
                unsafe { FreeSid(sid) };
            }
            return Err(format!(
                "Could not derive AppContainer SID for child process (HRESULT 0x{hr:08X})"
            ));
        }

        let mut stdout_read = null_mut();
        let mut stdout_write = null_mut();
        let mut stderr_read = null_mut();
        let mut stderr_write = null_mut();
        let pipe_attributes = SECURITY_ATTRIBUTES {
            nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: null_mut(),
            bInheritHandle: 1,
        };
        if unsafe { CreatePipe(&mut stdout_read, &mut stdout_write, &pipe_attributes, 0) } == 0
            || unsafe { CreatePipe(&mut stderr_read, &mut stderr_write, &pipe_attributes, 0) } == 0
        {
            close_if_valid(stdout_read);
            close_if_valid(stdout_write);
            close_if_valid(stderr_read);
            close_if_valid(stderr_write);
            unsafe { FreeSid(sid) };
            return Err(last_error("create AppContainer output pipes"));
        }
        if unsafe {
            windows_sys::Win32::Foundation::SetHandleInformation(
                stdout_read,
                HANDLE_FLAG_INHERIT,
                0,
            )
        } == 0
            || unsafe {
                windows_sys::Win32::Foundation::SetHandleInformation(
                    stderr_read,
                    HANDLE_FLAG_INHERIT,
                    0,
                )
            } == 0
        {
            close_if_valid(stdout_read);
            close_if_valid(stdout_write);
            close_if_valid(stderr_read);
            close_if_valid(stderr_write);
            unsafe { FreeSid(sid) };
            return Err(last_error("restrict AppContainer pipe inheritance"));
        }
        let nul = wide("NUL");
        let stdin = unsafe {
            CreateFileW(
                nul.as_ptr(),
                windows_sys::Win32::Foundation::GENERIC_READ,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                &pipe_attributes,
                OPEN_EXISTING,
                FILE_ATTRIBUTE_NORMAL,
                null_mut(),
            )
        };
        if stdin == INVALID_HANDLE_VALUE {
            close_if_valid(stdout_read);
            close_if_valid(stdout_write);
            close_if_valid(stderr_read);
            close_if_valid(stderr_write);
            unsafe { FreeSid(sid) };
            return Err(last_error("open null stdin for AppContainer"));
        }

        let job = unsafe { CreateJobObjectW(null(), null()) };
        if job.is_null() {
            close_if_valid(stdout_read);
            close_if_valid(stdout_write);
            close_if_valid(stderr_read);
            close_if_valid(stderr_write);
            close_if_valid(stdin);
            unsafe { FreeSid(sid) };
            return Err(last_error("create bounded AppContainer Job Object"));
        }
        let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
            | JOB_OBJECT_LIMIT_ACTIVE_PROCESS
            | JOB_OBJECT_LIMIT_JOB_MEMORY;
        limits.BasicLimitInformation.ActiveProcessLimit = MAX_JOB_PROCESSES;
        limits.JobMemoryLimit = MAX_JOB_MEMORY_BYTES;
        if unsafe {
            SetInformationJobObject(
                job,
                JobObjectExtendedLimitInformation,
                (&limits as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast(),
                std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            )
        } == 0
        {
            close_if_valid(job);
            close_if_valid(stdout_read);
            close_if_valid(stdout_write);
            close_if_valid(stderr_read);
            close_if_valid(stderr_write);
            close_if_valid(stdin);
            unsafe { FreeSid(sid) };
            return Err(last_error("apply AppContainer Job Object limits"));
        }

        let security_capabilities = SECURITY_CAPABILITIES {
            AppContainerSid: sid,
            Capabilities: null_mut(),
            CapabilityCount: 0,
            Reserved: 0,
        };
        let handles = [stdin, stdout_write, stderr_write];
        let jobs = [job];
        let child_policy = PROCESS_CREATION_CHILD_PROCESS_RESTRICTED;
        let mut attr_bytes = 0usize;
        unsafe { InitializeProcThreadAttributeList(null_mut(), 4, 0, &mut attr_bytes) };
        if attr_bytes == 0 || unsafe { GetLastError() } != ERROR_INSUFFICIENT_BUFFER {
            close_if_valid(job);
            close_if_valid(stdout_read);
            close_if_valid(stdout_write);
            close_if_valid(stderr_read);
            close_if_valid(stderr_write);
            close_if_valid(stdin);
            unsafe { FreeSid(sid) };
            return Err(last_error("size AppContainer process attribute list"));
        }
        let words = attr_bytes.div_ceil(std::mem::size_of::<usize>());
        let mut attr_storage = vec![0usize; words];
        let attributes = attr_storage.as_mut_ptr().cast();
        if unsafe { InitializeProcThreadAttributeList(attributes, 4, 0, &mut attr_bytes) } == 0 {
            close_if_valid(job);
            close_if_valid(stdout_read);
            close_if_valid(stdout_write);
            close_if_valid(stderr_read);
            close_if_valid(stderr_write);
            close_if_valid(stdin);
            unsafe { FreeSid(sid) };
            return Err(last_error("initialize AppContainer process attribute list"));
        }
        let update = unsafe {
            UpdateProcThreadAttribute(
                attributes,
                0,
                PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES as usize,
                (&security_capabilities as *const SECURITY_CAPABILITIES).cast::<c_void>(),
                std::mem::size_of::<SECURITY_CAPABILITIES>(),
                null_mut(),
                null(),
            )
        } != 0
            && unsafe {
                UpdateProcThreadAttribute(
                    attributes,
                    0,
                    PROC_THREAD_ATTRIBUTE_HANDLE_LIST as usize,
                    handles.as_ptr().cast::<c_void>(),
                    std::mem::size_of_val(&handles),
                    null_mut(),
                    null(),
                )
            } != 0
            && unsafe {
                UpdateProcThreadAttribute(
                    attributes,
                    0,
                    PROC_THREAD_ATTRIBUTE_JOB_LIST as usize,
                    jobs.as_ptr().cast::<c_void>(),
                    std::mem::size_of_val(&jobs),
                    null_mut(),
                    null(),
                )
            } != 0
            && unsafe {
                UpdateProcThreadAttribute(
                    attributes,
                    0,
                    PROC_THREAD_ATTRIBUTE_CHILD_PROCESS_POLICY as usize,
                    (&child_policy as *const u32).cast::<c_void>(),
                    std::mem::size_of::<u32>(),
                    null_mut(),
                    null(),
                )
            } != 0;
        if !update {
            unsafe { DeleteProcThreadAttributeList(attributes) };
            close_if_valid(job);
            close_if_valid(stdout_read);
            close_if_valid(stdout_write);
            close_if_valid(stderr_read);
            close_if_valid(stderr_write);
            close_if_valid(stdin);
            unsafe { FreeSid(sid) };
            return Err(last_error("apply AppContainer process security attributes"));
        }

        let mut startup = STARTUPINFOEXW::default();
        startup.StartupInfo.cb = std::mem::size_of::<STARTUPINFOEXW>() as u32;
        startup.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
        startup.StartupInfo.hStdInput = stdin;
        startup.StartupInfo.hStdOutput = stdout_write;
        startup.StartupInfo.hStdError = stderr_write;
        startup.lpAttributeList = attributes;
        let mut process_info = PROCESS_INFORMATION::default();
        let start = Instant::now();
        let created = unsafe {
            CreateProcessW(
                executable,
                command_line.as_mut_ptr(),
                null(),
                null(),
                1,
                EXTENDED_STARTUPINFO_PRESENT
                    | CREATE_SUSPENDED
                    | CREATE_NO_WINDOW
                    | CREATE_UNICODE_ENVIRONMENT,
                environment.as_mut_ptr().cast(),
                current_directory,
                (&startup as *const STARTUPINFOEXW).cast(),
                &mut process_info,
            )
        };
        unsafe { DeleteProcThreadAttributeList(attributes) };
        close_if_valid(stdout_write);
        close_if_valid(stderr_write);
        close_if_valid(stdin);
        unsafe { FreeSid(sid) };
        if created == 0 {
            close_if_valid(job);
            close_if_valid(stdout_read);
            close_if_valid(stderr_read);
            return Err(last_error("create suspended AppContainer child process"));
        }
        if unsafe { ResumeThread(process_info.hThread) } == u32::MAX {
            unsafe { TerminateJobObject(job, 0xE001) };
            close_if_valid(process_info.hThread);
            close_if_valid(process_info.hProcess);
            close_if_valid(job);
            close_if_valid(stdout_read);
            close_if_valid(stderr_read);
            return Err(last_error("resume AppContainer child process"));
        }
        close_if_valid(process_info.hThread);

        let stdout_reader = unsafe { File::from_raw_handle(stdout_read) };
        let stderr_reader = unsafe { File::from_raw_handle(stderr_read) };
        let stdout_thread = thread::spawn(move || read_capped(stdout_reader));
        let stderr_thread = thread::spawn(move || read_capped(stderr_reader));
        let bounded_timeout = timeout_ms.clamp(100, u32::MAX as u64 - 1) as u32;
        let wait = unsafe { WaitForSingleObject(process_info.hProcess, bounded_timeout) };
        let timed_out = wait == WAIT_TIMEOUT;
        if timed_out {
            unsafe { TerminateJobObject(job, 0xE002) };
            unsafe { WaitForSingleObject(process_info.hProcess, WAIT_INFINITE) };
        } else if wait != WAIT_OBJECT_0 {
            unsafe { TerminateJobObject(job, 0xE003) };
            unsafe { WaitForSingleObject(process_info.hProcess, WAIT_INFINITE) };
        }
        let mut exit_code = 0u32;
        let exit_code = if unsafe { GetExitCodeProcess(process_info.hProcess, &mut exit_code) } != 0
        {
            Some(exit_code as i32)
        } else {
            None
        };
        close_if_valid(process_info.hProcess);
        close_if_valid(job); // KILL_ON_JOB_CLOSE terminates any remaining descendants.
        let (stdout, stdout_truncated) = stdout_thread
            .join()
            .map_err(|_| "AppContainer stdout reader panicked".to_string())?;
        let (stderr, stderr_truncated) = stderr_thread
            .join()
            .map_err(|_| "AppContainer stderr reader panicked".to_string())?;
        let mut stdout = stdout;
        let mut stderr = stderr;
        if stdout_truncated {
            stdout.extend_from_slice(b"\n[stdout truncated at 1 MiB]");
        }
        if stderr_truncated {
            stderr.extend_from_slice(b"\n[stderr truncated at 1 MiB]");
        }
        let _elapsed = start.elapsed();
        Ok(ExecutionResult {
            exit_code,
            timed_out,
            stdout,
            stderr,
        })
    }

    fn read_capped(mut file: File) -> (Vec<u8>, bool) {
        const MAX_BYTES: usize = 1024 * 1024;
        let mut output = Vec::new();
        let mut truncated = false;
        let mut buffer = [0u8; 8192];
        loop {
            match file.read(&mut buffer) {
                Ok(0) | Err(_) => break,
                Ok(count) => {
                    let remaining = MAX_BYTES.saturating_sub(output.len());
                    output.extend_from_slice(&buffer[..count.min(remaining)]);
                    truncated |= count > remaining;
                }
            }
        }
        (output, truncated)
    }

    fn quote_arg(argument: &str) -> String {
        let mut result = String::from("\"");
        let mut slashes = 0usize;
        for character in argument.chars() {
            match character {
                '\\' => slashes += 1,
                '"' => {
                    result.push_str(&"\\".repeat(slashes.saturating_mul(2).saturating_add(1)));
                    result.push('"');
                    slashes = 0;
                }
                _ => {
                    result.push_str(&"\\".repeat(slashes));
                    slashes = 0;
                    result.push(character);
                }
            }
        }
        result.push_str(&"\\".repeat(slashes.saturating_mul(2)));
        result.push('"');
        result
    }

    fn wide(value: &str) -> Vec<u16> {
        value.encode_utf16().chain(std::iter::once(0)).collect()
    }

    unsafe fn nul_len(pointer: *const u16) -> usize {
        let mut length = 0usize;
        while unsafe { *pointer.add(length) } != 0 {
            length += 1;
        }
        length
    }

    fn close_if_valid(handle: HANDLE) {
        if !handle.is_null() && handle != INVALID_HANDLE_VALUE {
            unsafe { CloseHandle(handle) };
        }
    }

    fn last_error(operation: &str) -> String {
        format!("{operation} failed (Win32 error {})", unsafe {
            GetLastError()
        })
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn windows_argument_quoting_preserves_backslashes_and_quotes() {
            assert_eq!(quote_arg("plain"), "\"plain\"");
            assert_eq!(quote_arg("has space"), "\"has space\"");
            assert_eq!(quote_arg("a\\\"b"), "\"a\\\\\\\"b\"");
            assert_eq!(quote_arg("tail\\"), "\"tail\\\\\"");
        }

        #[test]
        fn profile_names_are_restricted_to_owned_prefix_and_safe_characters() {
            assert!(valid_profile_name("EminQA-AppContainer-run-abc_123"));
            assert!(!valid_profile_name("Other-AppContainer-run"));
            assert!(!valid_profile_name("EminQA-AppContainer-../other"));
        }
    }
}

//! Minimal native Win32 shell for local EminQA workflows.
//! No web runtime, GPU, service, or background process is required.

#[cfg(not(windows))]
pub fn run() -> Result<std::process::ExitCode, String> {
    Err("EminQA grafik arayüzü Windows üzerinde kullanılabilir".to_string())
}

#[cfg(windows)]
mod windows {
    use crate::model::TestStatus;
    use crate::{discover, runner};
    use std::path::PathBuf;
    use std::sync::OnceLock;
    use std::sync::atomic::{AtomicIsize, Ordering};
    use windows_sys::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
    use windows_sys::Win32::Graphics::Gdi::{COLOR_WINDOW, HBRUSH, UpdateWindow};
    use windows_sys::Win32::System::Com::CoTaskMemFree;
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::Controls::Dialogs::{
        GetOpenFileNameW, OFN_FILEMUSTEXIST, OFN_HIDEREADONLY, OFN_PATHMUSTEXIST, OPENFILENAMEW,
    };
    use windows_sys::Win32::UI::Shell::{
        BIF_NEWDIALOGSTYLE, BIF_RETURNONLYFSDIRS, BROWSEINFOW, SHBrowseForFolderW,
        SHGetPathFromIDListW,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        BM_GETCHECK, CS_HREDRAW, CS_VREDRAW, CW_USEDEFAULT, CreateWindowExW, DefWindowProcW,
        DispatchMessageW, ES_AUTOHSCROLL, ES_AUTOVSCROLL, ES_MULTILINE, ES_READONLY, GetMessageW,
        GetWindowTextLengthW, GetWindowTextW, IDC_ARROW, LoadCursorW, MSG, PostQuitMessage,
        RegisterClassW, SW_SHOW, SetWindowTextW, ShowWindow, TranslateMessage, WM_COMMAND,
        WM_DESTROY, WNDCLASSW, WS_BORDER, WS_CHILD, WS_OVERLAPPEDWINDOW, WS_TABSTOP, WS_VISIBLE,
        WS_VSCROLL,
    };

    const ID_SUITE: usize = 101;
    const ID_TARGET: usize = 102;
    const ID_EVIDENCE: usize = 103;
    const ID_TRUST: usize = 104;
    const ID_DISCOVER: usize = 105;
    const ID_RUN: usize = 106;
    const ID_OUTPUT: usize = 107;
    const ID_PICK_SUITE: usize = 108;
    const ID_PICK_TARGET: usize = 109;
    const ID_PICK_EVIDENCE: usize = 110;

    static SUITE: AtomicIsize = AtomicIsize::new(0);
    static TARGET: AtomicIsize = AtomicIsize::new(0);
    static EVIDENCE: AtomicIsize = AtomicIsize::new(0);
    static TRUST: AtomicIsize = AtomicIsize::new(0);
    static OUTPUT: AtomicIsize = AtomicIsize::new(0);
    static CLASS_NAME: OnceLock<Vec<u16>> = OnceLock::new();

    pub fn run() -> Result<std::process::ExitCode, String> {
        let instance = unsafe { GetModuleHandleW(std::ptr::null()) };
        if instance.is_null() {
            return Err("Windows uygulama örneği alınamadı".to_string());
        }
        let class_name = CLASS_NAME.get_or_init(|| wide("EminQA.Native.MainWindow"));
        let class = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(window_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: instance,
            hIcon: std::ptr::null_mut(),
            hCursor: unsafe { LoadCursorW(std::ptr::null_mut(), IDC_ARROW) },
            hbrBackground: (COLOR_WINDOW + 1) as HBRUSH,
            lpszMenuName: std::ptr::null(),
            lpszClassName: class_name.as_ptr(),
        };
        if unsafe { RegisterClassW(&class) } == 0 {
            return Err("EminQA penceresi kaydedilemedi".to_string());
        }
        let title = wide("EminQA | Yerel kalite kontrolü");
        let window = unsafe {
            CreateWindowExW(
                0,
                class_name.as_ptr(),
                title.as_ptr(),
                WS_OVERLAPPEDWINDOW | WS_VISIBLE,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                860,
                650,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                instance,
                std::ptr::null(),
            )
        };
        if window.is_null() {
            return Err("EminQA penceresi oluşturulamadı".to_string());
        }
        create_controls(window, instance);
        unsafe {
            ShowWindow(window, SW_SHOW);
            UpdateWindow(window);
        }
        let mut message = unsafe { std::mem::zeroed::<MSG>() };
        loop {
            let result = unsafe { GetMessageW(&mut message, std::ptr::null_mut(), 0, 0) };
            if result == -1 {
                return Err("Windows mesaj döngüsü başarısız".to_string());
            }
            if result == 0 {
                break;
            }
            unsafe {
                TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }
        Ok(std::process::ExitCode::SUCCESS)
    }

    fn create_controls(parent: HWND, instance: HINSTANCE) {
        let root = std::env::current_dir().unwrap_or_default();
        let suite_default = if root.join("suites/good-calc.json").is_file() {
            "suites\\good-calc.json"
        } else {
            ""
        };
        let target_default = if root.join("fixtures/good-calc").is_dir() {
            "fixtures\\good-calc"
        } else {
            ""
        };
        label(
            parent,
            instance,
            24,
            18,
            800,
            30,
            "EminQA — Bağımsız masaüstü kalite kontrolü",
        );
        label(
            parent,
            instance,
            24,
            58,
            790,
            38,
            "Test paketi, hedef klasör ve kanıt klasörünü girin. Keşif salt okunurdur.",
        );
        label(parent, instance, 24, 112, 150, 24, "Test paketi (JSON)");
        let suite = edit(parent, instance, 185, 108, 535, 28, ID_SUITE, suite_default);
        SUITE.store(suite as isize, Ordering::Relaxed);
        button(
            parent,
            instance,
            735,
            108,
            70,
            28,
            ID_PICK_SUITE,
            "Gözat…",
            false,
        );
        label(parent, instance, 24, 158, 150, 24, "Hedef proje klasörü");
        let target = edit(
            parent,
            instance,
            185,
            154,
            535,
            28,
            ID_TARGET,
            target_default,
        );
        TARGET.store(target as isize, Ordering::Relaxed);
        button(
            parent,
            instance,
            735,
            154,
            70,
            28,
            ID_PICK_TARGET,
            "Gözat…",
            false,
        );
        label(parent, instance, 24, 204, 150, 24, "Kanıt klasörü");
        let evidence = edit(parent, instance, 185, 200, 535, 28, ID_EVIDENCE, "evidence");
        EVIDENCE.store(evidence as isize, Ordering::Relaxed);
        button(
            parent,
            instance,
            735,
            200,
            70,
            28,
            ID_PICK_EVIDENCE,
            "Gözat…",
            false,
        );
        let trust = button(
            parent,
            instance,
            24,
            250,
            760,
            30,
            ID_TRUST,
            "Bu yerel projeye güveniyorum; sandbox olmadan çalıştırmaya izin ver",
            true,
        );
        TRUST.store(trust as isize, Ordering::Relaxed);
        button(
            parent,
            instance,
            24,
            296,
            220,
            38,
            ID_DISCOVER,
            "Proje yapısını incele",
            false,
        );
        button(
            parent,
            instance,
            260,
            296,
            220,
            38,
            ID_RUN,
            "Test paketini çalıştır",
            false,
        );
        label(parent, instance, 24, 350, 780, 24, "Sonuç ve açıklamalar");
        let output = unsafe {
            CreateWindowExW(
                0,
                wide("EDIT").as_ptr(),
                wide("Hazır. Güvenilmeyen kod varsayılan olarak çalıştırılmaz.").as_ptr(),
                WS_CHILD
                    | WS_VISIBLE
                    | WS_BORDER
                    | WS_VSCROLL
                    | ES_MULTILINE as u32
                    | ES_AUTOVSCROLL as u32
                    | ES_READONLY as u32,
                24,
                378,
                790,
                205,
                parent,
                ID_OUTPUT as _,
                instance,
                std::ptr::null(),
            )
        };
        OUTPUT.store(output as isize, Ordering::Relaxed);
    }

    unsafe extern "system" fn window_proc(
        window: HWND,
        message: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        match message {
            WM_COMMAND if (wparam & 0xffff) == ID_PICK_SUITE && ((wparam >> 16) & 0xffff) == 0 => {
                if let Some(path) = choose_suite(window) {
                    set_control_text(SUITE.load(Ordering::Relaxed) as HWND, &path);
                }
                0
            }
            WM_COMMAND
                if ((wparam & 0xffff) == ID_PICK_TARGET
                    || (wparam & 0xffff) == ID_PICK_EVIDENCE)
                    && ((wparam >> 16) & 0xffff) == 0 =>
            {
                let target_selected = (wparam & 0xffff) == ID_PICK_TARGET;
                let title = if target_selected {
                    "Hedef proje klasörünü seçin"
                } else {
                    "Kanıt klasörünü seçin"
                };
                if let Some(path) = choose_directory(window, title) {
                    let handle = if target_selected {
                        TARGET.load(Ordering::Relaxed) as HWND
                    } else {
                        EVIDENCE.load(Ordering::Relaxed) as HWND
                    };
                    set_control_text(handle, &path);
                }
                0
            }
            WM_COMMAND if (wparam & 0xffff) == ID_DISCOVER && ((wparam >> 16) & 0xffff) == 0 => {
                let target = PathBuf::from(read_text(TARGET.load(Ordering::Relaxed) as HWND));
                let output = match discover::discover_project(&target) {
                    Ok(value) => format!(
                        "{}\r\nKategori: {:?}\r\nDestek: {:?}\r\nDosya: {}\r\n{}",
                        value.label_tr,
                        value.category,
                        value.support_status,
                        value.scanned_files,
                        value.honest_summary_tr
                    ),
                    Err(error) => format!("İnceleme başarısız: {error}"),
                };
                set_output(&output);
                0
            }
            WM_COMMAND if (wparam & 0xffff) == ID_RUN && ((wparam >> 16) & 0xffff) == 0 => {
                let suite = PathBuf::from(read_text(SUITE.load(Ordering::Relaxed) as HWND));
                let target = PathBuf::from(read_text(TARGET.load(Ordering::Relaxed) as HWND));
                let evidence = PathBuf::from(read_text(EVIDENCE.load(Ordering::Relaxed) as HWND));
                let trusted = unsafe {
                    windows_sys::Win32::UI::WindowsAndMessaging::SendMessageW(
                        TRUST.load(Ordering::Relaxed) as HWND,
                        BM_GETCHECK,
                        0,
                        0,
                    ) == 1
                };
                let output = match runner::run_suite(&suite, &target, &evidence, !trusted, false) {
                    Ok(outcome) => {
                        let mut text = format!(
                            "Yayın kararı: {:?}\r\nRun ID: {}\r\nKanıt: {}\r\n",
                            outcome.report.release_decision.decision,
                            outcome.report.run_id,
                            outcome.run_dir.display()
                        );
                        for case in &outcome.report.cases {
                            text.push_str(&format!(
                                "\r\n[{:?}] {} — {}",
                                case.status, case.id, case.title
                            ));
                            if case.status != TestStatus::Pass {
                                text.push_str(&format!("\r\n  {}", case.actual_outcome));
                            }
                        }
                        text
                    }
                    Err(error) => format!("Test başlatılamadı: {error}"),
                };
                set_output(&output);
                0
            }
            WM_DESTROY => {
                unsafe {
                    PostQuitMessage(0);
                }
                0
            }
            _ => unsafe { DefWindowProcW(window, message, wparam, lparam) },
        }
    }

    fn label(
        parent: HWND,
        instance: HINSTANCE,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        text: &str,
    ) {
        unsafe {
            CreateWindowExW(
                0,
                wide("STATIC").as_ptr(),
                wide(text).as_ptr(),
                WS_CHILD | WS_VISIBLE,
                x,
                y,
                width,
                height,
                parent,
                std::ptr::null_mut(),
                instance,
                std::ptr::null(),
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn edit(
        parent: HWND,
        instance: HINSTANCE,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        id: usize,
        initial: &str,
    ) -> HWND {
        unsafe {
            CreateWindowExW(
                0,
                wide("EDIT").as_ptr(),
                wide(initial).as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_BORDER | WS_TABSTOP | ES_AUTOHSCROLL as u32,
                x,
                y,
                width,
                height,
                parent,
                id as _,
                instance,
                std::ptr::null(),
            )
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn button(
        parent: HWND,
        instance: HINSTANCE,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        id: usize,
        text: &str,
        checkbox: bool,
    ) -> HWND {
        let class = wide("BUTTON");
        let caption = wide(text);
        let style = WS_CHILD
            | WS_VISIBLE
            | WS_TABSTOP
            | if checkbox {
                windows_sys::Win32::UI::WindowsAndMessaging::BS_AUTOCHECKBOX as u32
            } else {
                windows_sys::Win32::UI::WindowsAndMessaging::BS_PUSHBUTTON as u32
            };
        unsafe {
            CreateWindowExW(
                0,
                class.as_ptr(),
                caption.as_ptr(),
                style,
                x,
                y,
                width,
                height,
                parent,
                id as _,
                instance,
                std::ptr::null(),
            )
        }
    }

    fn read_text(window: HWND) -> String {
        let length = unsafe { GetWindowTextLengthW(window) }.clamp(0, 32768) as usize;
        let mut buffer = vec![0u16; length + 1];
        let count = unsafe { GetWindowTextW(window, buffer.as_mut_ptr(), buffer.len() as i32) }
            .max(0) as usize;
        String::from_utf16_lossy(&buffer[..count])
    }

    fn set_output(text: &str) {
        let handle = OUTPUT.load(Ordering::Relaxed) as HWND;
        set_control_text(handle, text);
    }

    fn set_control_text(handle: HWND, text: &str) {
        if !handle.is_null() {
            unsafe {
                SetWindowTextW(handle, wide(text).as_ptr());
            }
        }
    }

    fn choose_suite(owner: HWND) -> Option<String> {
        let filter: Vec<u16> = "Test paketleri (*.json)\0*.json\0Tüm dosyalar (*.*)\0*.*\0\0"
            .encode_utf16()
            .collect();
        let title = wide("EminQA test paketini seçin");
        let mut path = vec![0u16; 32768];
        let mut dialog = unsafe { std::mem::zeroed::<OPENFILENAMEW>() };
        dialog.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
        dialog.hwndOwner = owner;
        dialog.lpstrFilter = filter.as_ptr();
        dialog.lpstrFile = path.as_mut_ptr();
        dialog.nMaxFile = path.len() as u32;
        dialog.lpstrTitle = title.as_ptr();
        dialog.Flags = OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_HIDEREADONLY;
        if unsafe { GetOpenFileNameW(&mut dialog) } == 0 {
            return None;
        }
        let length = path
            .iter()
            .position(|value| *value == 0)
            .unwrap_or(path.len());
        Some(String::from_utf16_lossy(&path[..length]))
    }

    fn choose_directory(owner: HWND, title_text: &str) -> Option<String> {
        let title = wide(title_text);
        let mut display = vec![0u16; 32768];
        let info = BROWSEINFOW {
            hwndOwner: owner,
            pidlRoot: std::ptr::null_mut(),
            pszDisplayName: display.as_mut_ptr(),
            lpszTitle: title.as_ptr(),
            ulFlags: BIF_RETURNONLYFSDIRS | BIF_NEWDIALOGSTYLE,
            lpfn: None,
            lParam: 0,
            iImage: 0,
        };
        let item = unsafe { SHBrowseForFolderW(&info) };
        if item.is_null() {
            return None;
        }
        let mut path = vec![0u16; 32768];
        let success = unsafe { SHGetPathFromIDListW(item, path.as_mut_ptr()) } != 0;
        unsafe { CoTaskMemFree(item.cast()) };
        if !success {
            return None;
        }
        let length = path
            .iter()
            .position(|value| *value == 0)
            .unwrap_or(path.len());
        Some(String::from_utf16_lossy(&path[..length]))
    }

    fn wide(value: &str) -> Vec<u16> {
        value.encode_utf16().chain(std::iter::once(0)).collect()
    }
}

#[cfg(windows)]
pub fn run() -> Result<std::process::ExitCode, String> {
    windows::run()
}

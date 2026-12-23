use std::fs;
use std::path::{Component, Path, PathBuf};

#[cfg(windows)]
use std::os::windows::fs::MetadataExt;

const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;

/// Returns `true` if the path metadata indicates a symlink, NTFS junction, or
/// other Windows reparse point.
pub fn is_reparse_point(path: &Path) -> bool {
    let Ok(meta) = fs::symlink_metadata(path) else {
        return false;
    };
    if meta.file_type().is_symlink() {
        return true;
    }
    #[cfg(windows)]
    {
        if (meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) != 0 {
            return true;
        }
    }
    false
}

/// Files skipped during project scanning and fingerprinting to avoid leaking
/// credentials or personal secrets into evidence bundles.
pub fn is_sensitive_filename(file_name: &str) -> bool {
    let lower = file_name.to_ascii_lowercase();
    lower == ".env"
        || lower.starts_with(".env.")
        || lower == "id_rsa"
        || lower == "id_ed25519"
        || lower == "id_ecdsa"
        || lower.starts_with("credentials")
        || lower.starts_with("secrets")
        || lower.ends_with(".pem")
        || lower.ends_with(".key")
        || lower.ends_with(".pfx")
        || lower.ends_with(".p12")
        || lower.ends_with(".kdbx")
}

/// Directories skipped during discovery and source fingerprinting.
pub fn is_ignored_dir(dir_name: &str) -> bool {
    matches!(
        dir_name,
        ".git"
            | "target"
            | "node_modules"
            | ".uv-cache"
            | "__pycache__"
            | "Library"
            | "Temp"
            | "obj"
            | "bin"
            | "dist"
            | "evidence"
    )
}

/// Validates that a relative path declared inside a test suite or manifest
/// cannot escape the base directory via `..`, root prefixes, drive letters,
/// symlinks, or Windows NTFS junctions/reparse points.
pub fn safe_join(base: &Path, relative: &str) -> Result<PathBuf, String> {
    let rel = Path::new(relative);
    if relative.is_empty() || rel.is_absolute() {
        return Err(format!("geçersiz veya mutlak yol reddedildi: {relative}"));
    }
    let mut current = base.to_path_buf();
    for component in rel.components() {
        match component {
            Component::Normal(part) => {
                current.push(part);
                if current.exists() && is_reparse_point(&current) {
                    return Err(format!(
                        "symlink/junction (reparse point) reddedildi: {relative}"
                    ));
                }
            }
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(format!("izin verilmeyen yol kaçışı: {relative}"));
            }
        }
    }
    // If both base and target exist on disk, verify canonical prefix containment.
    if let (Ok(canon_base), Ok(canon_target)) = (fs::canonicalize(base), fs::canonicalize(&current))
        && !canon_target.starts_with(&canon_base)
    {
        return Err(format!(
            "kanonik yol sınırı dışına çıkış reddedildi: {relative}"
        ));
    }
    Ok(current)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_sensitive_files() {
        assert!(is_sensitive_filename(".env"));
        assert!(is_sensitive_filename(".env.local"));
        assert!(is_sensitive_filename("server.key"));
        assert!(is_sensitive_filename("cert.PEM"));
        assert!(is_sensitive_filename("credentials.json"));
        assert!(!is_sensitive_filename("README.md"));
        assert!(!is_sensitive_filename("Cargo.toml"));
    }

    #[test]
    fn blocks_path_traversal() {
        let base = Path::new("c:/workspace/project");
        assert!(safe_join(base, "../secret.txt").is_err());
        assert!(safe_join(base, "sub/../../etc/passwd").is_err());
        assert!(safe_join(base, "c:/windows/system32").is_err());
        assert!(safe_join(base, "output/result.json").is_ok());
    }
}

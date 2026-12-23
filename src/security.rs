use std::path::{Component, Path, PathBuf};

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
/// cannot escape the base directory (e.g. via `..`, root prefixes, or drive letters).
pub fn safe_join(base: &Path, relative: &str) -> Result<PathBuf, String> {
    let rel = Path::new(relative);
    if rel.is_absolute() {
        return Err(format!("mutlak yol reddedildi: {relative}"));
    }
    for component in rel.components() {
        match component {
            Component::Normal(_) | Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(format!("izin verilmeyen yol kaçışı: {relative}"));
            }
        }
    }
    Ok(base.join(rel))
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

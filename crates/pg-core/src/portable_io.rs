//! Safe, jail-confined, symlink/hardlink-rejecting atomic `0600` file writes.

use crate::{is_hardlinked_regular_file, CoreError, WorkspaceJail};
use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Returns `true` if any POSIX or backslash path segment equals `.git` (case-insensitive).
pub fn is_inside_git_dir(rel_posix: &str) -> bool {
    rel_posix
        .split(['/', '\\'])
        .any(|seg| seg.eq_ignore_ascii_case(".git"))
}

fn has_windows_drive_prefix(s: &str) -> bool {
    let bytes = s.as_bytes();
    bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':'
}

fn normalize_safe_rel_segments(rel_path: &str) -> Result<Vec<String>, CoreError> {
    if rel_path.is_empty()
        || rel_path.contains('\0')
        || rel_path.starts_with('/')
        || rel_path.starts_with('\\')
        || has_windows_drive_prefix(rel_path)
    {
        return Err(CoreError::PathEscape(rel_path.to_string()));
    }

    let normalized = rel_path.replace('\\', "/");
    let mut segments = Vec::new();
    for seg in normalized.split('/') {
        if seg.is_empty() || seg == "." {
            continue;
        }
        if seg == ".." || seg.eq_ignore_ascii_case(".git") {
            return Err(CoreError::PathEscape(rel_path.to_string()));
        }
        segments.push(seg.to_string());
    }
    if segments.is_empty() {
        return Err(CoreError::PathEscape(rel_path.to_string()));
    }
    Ok(segments)
}

fn check_existing_parents_nofollow(
    root: &Path,
    parent_segments: &[String],
    rel_path: &str,
) -> Result<(), CoreError> {
    let mut probe = root.to_path_buf();
    for seg in parent_segments {
        probe.push(seg);
        match fs::symlink_metadata(&probe) {
            Ok(meta) if meta.file_type().is_symlink() || !meta.is_dir() => {
                return Err(CoreError::PathEscape(rel_path.to_string()));
            }
            Ok(_) => {}
            Err(e) if e.kind() == ErrorKind::NotFound => break,
            Err(e) => return Err(CoreError::Io(e)),
        }
    }
    Ok(())
}

fn check_target_safe(target: &Path, rel_path: &str) -> Result<(), CoreError> {
    match fs::symlink_metadata(target) {
        Ok(meta)
            if meta.file_type().is_symlink()
                || is_hardlinked_regular_file(&meta)
                || meta.is_dir() =>
        {
            Err(CoreError::PathEscape(rel_path.to_string()))
        }
        Ok(_) => Ok(()),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
        Err(e) => Err(CoreError::Io(e)),
    }
}

fn open_unique_temp_0600(parent_dir: &Path) -> Result<(PathBuf, fs::File), CoreError> {
    let pid = std::process::id();
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);

    for _ in 0..32 {
        let seq = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let candidate = parent_dir.join(format!(".pgtmp.{pid}.{nanos}.{seq}"));
        let mut opts = OpenOptions::new();
        opts.create_new(true).write(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600).custom_flags(unix_o_nofollow_flag());
        }
        match opts.open(&candidate) {
            Ok(file) => return Ok((candidate, file)),
            Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(CoreError::Io(e)),
        }
    }

    Err(CoreError::Io(std::io::Error::new(
        ErrorKind::AlreadyExists,
        "failed to allocate unique temporary file",
    )))
}

/// Returns the platform `O_NOFOLLOW` flag for `OpenOptionsExt::custom_flags`.
#[cfg(unix)]
pub const fn unix_o_nofollow_flag() -> i32 {
    #[cfg(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    ))]
    {
        0x0100
    }
    #[cfg(any(target_os = "linux", target_os = "android"))]
    {
        0x20000
    }
    #[cfg(not(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly",
        target_os = "linux",
        target_os = "android"
    )))]
    {
        0
    }
}

/// Atomically writes `bytes` to `rel_path` inside `jail` with mode `0600` (on Unix).
///
/// Rejects empty paths, NUL bytes, leading `/` or `\`, Windows drive prefixes, `..` traversal,
/// any `.git` segment (case-insensitive), symlinked parent components, symlinked targets,
/// hardlinked regular-file targets, and directory targets.
pub fn write_file_0600_atomic_nofollow(
    jail: &WorkspaceJail,
    rel_path: &str,
    bytes: &[u8],
) -> Result<PathBuf, CoreError> {
    let segments = normalize_safe_rel_segments(rel_path)?;
    let (file_name, parent_segments) = segments
        .split_last()
        .ok_or_else(|| CoreError::PathEscape(rel_path.to_string()))?;

    let root = jail.root();
    check_existing_parents_nofollow(root, parent_segments, rel_path)?;

    let mut parent_dir = root.to_path_buf();
    for seg in parent_segments {
        parent_dir.push(seg);
    }
    fs::create_dir_all(&parent_dir)?;
    check_existing_parents_nofollow(root, parent_segments, rel_path)?;

    let target = parent_dir.join(file_name);
    check_target_safe(&target, rel_path)?;

    let (tmp_path, mut file) = open_unique_temp_0600(&parent_dir)?;
    let write_res: Result<(), CoreError> = (|| {
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&tmp_path, fs::Permissions::from_mode(0o600))?;
        }
        check_existing_parents_nofollow(root, parent_segments, rel_path)?;
        check_target_safe(&target, rel_path)?;
        fs::rename(&tmp_path, &target)?;
        Ok(())
    })();

    if let Err(err) = write_res {
        let _ = fs::remove_file(&tmp_path);
        return Err(err);
    }

    Ok(target)
}

#[cfg(test)]
mod tests {
    use super::{is_inside_git_dir, write_file_0600_atomic_nofollow};
    use crate::{CoreError, WorkspaceJail};
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn detects_git_dir_segments_case_insensitively() {
        assert!(is_inside_git_dir(".git"));
        assert!(is_inside_git_dir(".git/config"));
        assert!(is_inside_git_dir(".GIT/hooks/pre-commit"));
        assert!(is_inside_git_dir("sub/.Git/HEAD"));
        assert!(is_inside_git_dir(r"nested\.git\index"));
        assert!(!is_inside_git_dir(".gitignore"));
        assert!(!is_inside_git_dir("src/git.rs"));
    }

    #[test]
    fn rejects_invalid_traversal_and_git_paths() {
        let tmp = TempDir::new().expect("tempdir");
        let root = tmp.path().join("ws");
        fs::create_dir_all(&root).unwrap();
        let jail = WorkspaceJail::new(&root).expect("jail");

        let bad_paths = [
            "",
            ".",
            "././",
            "bad\0name.txt",
            "/etc/passwd",
            r"\windows\system32\config",
            r"C:\secret.txt",
            "c:/secret.txt",
            "../outside.txt",
            "a/../../outside.txt",
            ".git/config",
            ".GIT/hooks/pre-commit",
            "sub/.Git/HEAD",
            r"sub\.git\HEAD",
        ];
        for bad in bad_paths {
            let err = write_file_0600_atomic_nofollow(&jail, bad, b"x").unwrap_err();
            assert!(
                matches!(err, CoreError::PathEscape(_)),
                "expected PathEscape for {bad:?}, got {err:?}"
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn writes_regular_file_atomically_with_mode_0600() {
        use std::os::unix::fs::PermissionsExt;

        let tmp = TempDir::new().expect("tempdir");
        let root = tmp.path().join("ws");
        fs::create_dir_all(&root).unwrap();
        let jail = WorkspaceJail::new(&root).expect("jail");

        let written = write_file_0600_atomic_nofollow(&jail, r"sub\nested\.\secret.json", b"hello")
            .expect("write ok");
        assert_eq!(fs::read(&written).unwrap(), b"hello");
        let mode = fs::symlink_metadata(&written).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600, "expected 0600 mode, got {mode:#o}");

        // Overwrite works and keeps 0600 without leaving temp files behind.
        write_file_0600_atomic_nofollow(&jail, "sub/nested/secret.json", b"updated")
            .expect("overwrite ok");
        assert_eq!(fs::read(&written).unwrap(), b"updated");
        let mode2 = fs::symlink_metadata(&written).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode2, 0o600);
        let leftovers: Vec<_> = fs::read_dir(root.join("sub/nested"))
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().starts_with(".pgtmp."))
            .collect();
        assert!(leftovers.is_empty(), "leftover temp files: {leftovers:?}");
    }

    #[cfg(unix)]
    #[test]
    fn rejects_symlinked_parent_symlinked_target_and_hardlinked_target() {
        use std::os::unix::fs::symlink;

        let tmp = TempDir::new().expect("tempdir");
        let root = tmp.path().join("ws");
        let outside = tmp.path().join("outside");
        fs::create_dir_all(&root).unwrap();
        fs::create_dir_all(&outside).unwrap();
        let jail = WorkspaceJail::new(&root).expect("jail");

        // Symlinked parent directory inside jail pointing outside.
        symlink(&outside, root.join("linkdir")).unwrap();
        assert!(matches!(
            write_file_0600_atomic_nofollow(&jail, "linkdir/file.txt", b"x"),
            Err(CoreError::PathEscape(_))
        ));

        // Symlinked target file.
        let outside_file = outside.join("target.txt");
        fs::write(&outside_file, b"orig").unwrap();
        symlink(&outside_file, root.join("symfile.txt")).unwrap();
        assert!(matches!(
            write_file_0600_atomic_nofollow(&jail, "symfile.txt", b"x"),
            Err(CoreError::PathEscape(_))
        ));
        assert_eq!(fs::read(&outside_file).unwrap(), b"orig");

        // Hardlinked regular-file target.
        let orig = root.join("orig.txt");
        fs::write(&orig, b"orig").unwrap();
        fs::hard_link(&orig, root.join("hard.txt")).unwrap();
        assert!(matches!(
            write_file_0600_atomic_nofollow(&jail, "hard.txt", b"x"),
            Err(CoreError::PathEscape(_))
        ));
        assert_eq!(fs::read(&orig).unwrap(), b"orig");
    }
}

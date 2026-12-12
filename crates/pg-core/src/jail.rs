use crate::CoreError;
use std::path::{Component, Path, PathBuf};

/// Enforces canonical filesystem containment inside a project root, rejecting `..` traversal
/// and symlink escapes.
#[derive(Debug, Clone)]
pub struct WorkspaceJail {
    root: PathBuf,
}

impl WorkspaceJail {
    /// Creates a new sandbox rooted at the canonicalized workspace directory.
    pub fn new(root: &Path) -> Result<Self, CoreError> {
        if !root.is_dir() {
            return Err(CoreError::InvalidRoot(root.display().to_string()));
        }
        Ok(Self {
            root: root.canonicalize()?,
        })
    }

    /// Returns the canonical sandbox root.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Resolves an untrusted relative or absolute candidate strictly within `self.root`.
    /// Existing files/symlinks are canonicalized and checked against `self.root`. Non-existent
    /// targets verify parent traversal and reject lexical `..` escape components.
    pub fn resolve(&self, candidate: &Path) -> Result<PathBuf, CoreError> {
        for comp in candidate.components() {
            if matches!(comp, Component::ParentDir) {
                return Err(CoreError::PathEscape(candidate.display().to_string()));
            }
        }

        let joined = if candidate.is_absolute() {
            candidate.to_path_buf()
        } else {
            self.root.join(candidate)
        };

        if joined.exists() || joined.is_symlink() {
            let canon = joined.canonicalize().map_err(|_| {
                CoreError::PathEscape(format!("unresolvable path: {}", candidate.display()))
            })?;
            if !canon.starts_with(&self.root) {
                return Err(CoreError::PathEscape(candidate.display().to_string()));
            }
            return Ok(canon);
        }

        // Verify the deepest existing ancestor stays within the canonical root.
        let mut ancestor = joined.as_path();
        while !ancestor.exists() {
            ancestor = match ancestor.parent() {
                Some(p) => p,
                None => return Err(CoreError::PathEscape(candidate.display().to_string())),
            };
        }
        let canon_ancestor = ancestor.canonicalize()?;
        if !canon_ancestor.starts_with(&self.root) {
            return Err(CoreError::PathEscape(candidate.display().to_string()));
        }
        Ok(joined)
    }
}

/// Converts a canonicalized child path inside `root` into a normalized POSIX relative path.
pub fn to_posix_rel(root: &Path, path: &Path) -> Result<String, CoreError> {
    let rel = path
        .strip_prefix(root)
        .map_err(|_| CoreError::PathEscape(path.display().to_string()))?;
    let mut parts: Vec<String> = Vec::new();
    for comp in rel.components() {
        if let Component::Normal(seg) = comp {
            parts.push(seg.to_string_lossy().to_string());
        }
    }
    Ok(parts.join("/"))
}

use crate::CoreError;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

/// Default size ceiling (128 KiB) above which passive `.json` catalogs are skipped from
/// `lsp_surface` and code indexing to avoid multi-hundred-MiB catalog bloat.
pub const DEFAULT_CATALOG_MAX_BYTES: u64 = 128 * 1024;

/// Default maximum source file size (2 MiB) parsed in indexing passes.
pub const DEFAULT_MAX_FILE_BYTES: u64 = 2 * 1024 * 1024;

/// Config-driven pattern extracting host-specific annotations cleanly without core coupling.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AnnotationRule {
    pub namespace: String,
    pub regex: String,
}

/// Optional `.project-graph.yaml` / `.project-graph.json` repository configuration.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProjectGraphConfig {
    #[serde(default = "default_catalog_max_bytes")]
    pub catalog_max_bytes: u64,
    #[serde(default = "default_max_file_bytes")]
    pub max_file_bytes: u64,
    #[serde(default)]
    pub include_local_variables: bool,
    #[serde(default)]
    pub extra_exclude_dirs: Vec<String>,
    #[serde(default)]
    pub annotations: Vec<AnnotationRule>,
}

fn default_catalog_max_bytes() -> u64 {
    DEFAULT_CATALOG_MAX_BYTES
}

fn default_max_file_bytes() -> u64 {
    DEFAULT_MAX_FILE_BYTES
}

impl Default for ProjectGraphConfig {
    fn default() -> Self {
        Self {
            catalog_max_bytes: DEFAULT_CATALOG_MAX_BYTES,
            max_file_bytes: DEFAULT_MAX_FILE_BYTES,
            include_local_variables: false,
            extra_exclude_dirs: Vec::new(),
            annotations: Vec::new(),
        }
    }
}

impl ProjectGraphConfig {
    /// Loads `.project-graph.yaml` (or `.yml` / `.json`) strictly inside `root` if present; otherwise defaults.
    pub fn load_from_root(root: &Path) -> Result<Self, CoreError> {
        let Ok(jail) = crate::WorkspaceJail::new(root) else {
            return Ok(Self::default());
        };
        for (name, is_yaml) in [
            (".project-graph.yaml", true),
            (".project-graph.yml", true),
            (".project-graph.json", false),
        ] {
            let raw_cand = jail.root().join(name);
            let meta = match fs::symlink_metadata(&raw_cand) {
                Ok(m) => m,
                Err(_) => continue,
            };
            if meta.file_type().is_symlink()
                || !meta.is_file()
                || crate::is_hardlinked_regular_file(&meta)
            {
                return Err(CoreError::PathEscape(format!(
                    "refusing symlinked or hardlinked config file: {name}"
                )));
            }
            if meta.len() > DEFAULT_CATALOG_MAX_BYTES {
                return Err(CoreError::Config(format!(
                    "{name}: exceeds {} B max config size",
                    DEFAULT_CATALOG_MAX_BYTES
                )));
            }
            let safe_p = jail.resolve(Path::new(name))?;
            let raw = fs::read_to_string(&safe_p)?;
            return if is_yaml {
                serde_saphyr::from_str(&raw).map_err(|e| CoreError::Config(format!("{name}: {e}")))
            } else {
                serde_json::from_str(&raw).map_err(|e| CoreError::Config(format!("{name}: {e}")))
            };
        }
        Ok(Self::default())
    }
}

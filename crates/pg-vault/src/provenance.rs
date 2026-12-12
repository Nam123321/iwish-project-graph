use pg_core::redact_secrets_and_paths;
use serde::{Deserialize, Serialize};

/// Maximum inline character budget enforced on all IDPI-wrapped text responses.
pub const MAX_INLINE_TEXT_CHARS: usize = 5_000;

/// IDPI provenance wrapper tagging every Vault search and read response as untrusted external data.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProvenanceEnvelope<T> {
    pub untrusted_data: bool,
    pub provenance: String,
    pub harness_id: String,
    pub session_id: String,
    pub worktree_id: String,
    pub updated_at: String,
    pub data: T,
}

impl<T> ProvenanceEnvelope<T> {
    /// Wraps `data` with explicit untrusted provenance metadata.
    pub fn wrap(
        provenance: impl Into<String>,
        harness_id: impl Into<String>,
        session_id: impl Into<String>,
        worktree_id: impl Into<String>,
        updated_at: impl Into<String>,
        data: T,
    ) -> Self {
        Self {
            untrusted_data: true,
            provenance: provenance.into(),
            harness_id: harness_id.into(),
            session_id: session_id.into(),
            worktree_id: worktree_id.into(),
            updated_at: updated_at.into(),
            data,
        }
    }
}

/// Scrubs secrets and local home paths and caps inline text to `max_chars` characters.
pub fn scrub_and_cap_text(input: &str, max_chars: usize) -> String {
    let scrubbed = redact_secrets_and_paths(input);
    truncate_chars(&scrubbed, max_chars)
}

/// Truncates `text` cleanly on a UTF-8 char boundary so the result has `<= max_chars` chars.
pub fn truncate_chars(text: &str, max_chars: usize) -> String {
    let count = text.chars().count();
    if count <= max_chars {
        return text.to_string();
    }
    if max_chars <= 3 {
        return text.chars().take(max_chars).collect();
    }
    let mut out: String = text.chars().take(max_chars - 3).collect();
    out.push_str("...");
    out
}

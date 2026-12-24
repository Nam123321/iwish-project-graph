//! Actionable, bounded MCP `initialize.instructions` guiding agents on read-equivalent
//! source slices, reverse `file:line` lookup, staleness guards, and checkpoint persistence.

/// Hard character ceiling enforced on MCP `initialize.instructions`.
pub const MAX_INSTRUCTIONS_CHARS: usize = 1_500;

const INSTRUCTIONS_INDEXED: &str = "\
Project Graph STDIO MCP server (polyglot code graph, multi-worktree deltas, federated vault).
1. Start with `pg_context` using `include_source: true` to fetch graph hits (`start_line`..`end_line`) and verified, redacted line-numbered `source_slices` in one call.
2. Use `pg_locate` for sub-5ms reverse `file:line` -> enclosing symbol resolution instead of scanning full files.
3. Treat returned `source_slices` with `freshness: \"fresh\"` and `ranges_trustworthy: true` as already read for direct editing — do not re-read those files.
4. Read directly from disk ONLY files flagged `freshness: \"drifted\"`, `missing`, or `ranges_trustworthy: false`.
5. Use `pg_callers`, `pg_trace`, `pg_impact`, and `pg_search` for targeted graph traversal before editing.
6. Persist distilled decisions/checkpoints via `pg_checkpoint`; coordinate multi-worktree edits via `pattern: \"lease\"|\"handoff\"`, `pg_context(include_coordination: true, since_seq: N)`, or read-only `events/poll` (`SEP-3415`).";

const INSTRUCTIONS_UNINDEXED: &str = "\
Index not detected yet: run `project-graph census` / `pg_index` (or `project-graph index --base`) before relying on graph lookups.
Project Graph STDIO MCP server (polyglot code graph, multi-worktree deltas, federated vault).
1. Start with `pg_context` using `include_source: true` to fetch graph hits (`start_line`..`end_line`) and verified, redacted line-numbered `source_slices` in one call.
2. Use `pg_locate` for sub-5ms reverse `file:line` -> enclosing symbol resolution instead of scanning full files.
3. Treat returned `source_slices` with `freshness: \"fresh\"` and `ranges_trustworthy: true` as already read for direct editing — do not re-read those files.
4. Read directly from disk ONLY files flagged `freshness: \"drifted\"`, `missing`, or `ranges_trustworthy: false`.
5. Use `pg_callers`, `pg_trace`, `pg_impact`, and `pg_search` for targeted graph traversal before editing.
6. Persist distilled decisions/checkpoints via `pg_checkpoint`; coordinate multi-worktree edits via `pattern: \"lease\"|\"handoff\"`, `pg_context(include_coordination: true, since_seq: N)`, or read-only `events/poll` (`SEP-3415`).";

/// Returns concise, bounded MCP `initialize.instructions` tailored to whether
/// the repository already has a sealed graph index.
pub fn build_server_instructions(indexed: bool) -> &'static str {
    if indexed {
        INSTRUCTIONS_INDEXED
    } else {
        INSTRUCTIONS_UNINDEXED
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn instructions_stay_within_char_ceiling() {
        let indexed = build_server_instructions(true);
        let unindexed = build_server_instructions(false);
        assert!(
            indexed.chars().count() <= MAX_INSTRUCTIONS_CHARS,
            "indexed instructions exceed {MAX_INSTRUCTIONS_CHARS} chars: {}",
            indexed.chars().count()
        );
        assert!(
            unindexed.chars().count() <= MAX_INSTRUCTIONS_CHARS,
            "unindexed instructions exceed {MAX_INSTRUCTIONS_CHARS} chars: {}",
            unindexed.chars().count()
        );
    }

    #[test]
    fn instructions_include_required_actionable_keywords() {
        let indexed = build_server_instructions(true);
        for kw in [
            "pg_context",
            "include_source: true",
            "start_line",
            "end_line",
            "source_slices",
            "pg_locate",
            "file:line",
            "freshness: \"fresh\"",
            "ranges_trustworthy: true",
            "freshness: \"drifted\"",
            "missing",
            "ranges_trustworthy: false",
            "pg_checkpoint",
        ] {
            assert!(
                indexed.contains(kw),
                "indexed instructions missing keyword: {kw}"
            );
        }

        let unindexed = build_server_instructions(false);
        for kw in [
            "project-graph census",
            "pg_index",
            "project-graph index --base",
            "pg_context",
            "pg_locate",
            "pg_checkpoint",
        ] {
            assert!(
                unindexed.contains(kw),
                "unindexed instructions missing keyword: {kw}"
            );
        }
    }

    #[test]
    fn instructions_contain_zero_forbidden_names_or_paths() {
        let forbidden = [
            concat!("co", "wok"),
            concat!("iwish", "-2.0"),
            concat!("spanner", "cg"),
            concat!("obsi", "dian"),
            concat!("graph", "ify"),
            concat!("code", "graph"),
            concat!("/Us", "ers/"),
        ];
        for text in [
            build_server_instructions(true),
            build_server_instructions(false),
        ] {
            let lower = text.to_ascii_lowercase();
            for term in forbidden {
                assert!(
                    !lower.contains(term),
                    "instructions leaked forbidden term: {term}"
                );
            }
        }
    }
}

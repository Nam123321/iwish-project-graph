//! Adaptive, hash-verified, secret-redacted source slice reader for `pg-core`.
//!
//! Reads line spans directly from disk only when the file stays strictly inside
//! [`WorkspaceJail`] (no traversal, symlinks, or hardlinked regular files) and
//! its current SHA-256 matches the indexed snapshot hash.

use crate::{
    is_hardlinked_regular_file, redact_secrets_and_paths, sha256_hex, CoreError, WorkspaceJail,
};
use serde::{Deserialize, Serialize};
use std::fmt::Write as _;
use std::io::ErrorKind;
use std::path::{Component, Path};

const DEFAULT_FALLBACK_LINES: i64 = 60;

/// Freshness state of an indexed source file compared against the working tree on disk.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SourceFreshness {
    /// On-disk SHA-256 matches the expected indexed hash.
    Fresh,
    /// On-disk file exists, but its hash is unknown or differs from the indexed hash.
    Drifted,
    /// Indexed file no longer exists on disk.
    Missing,
}

/// A single bounded source code slice attached to a graph query response.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SourceSlice {
    pub file_path: String,
    pub start_line: i64,
    pub end_line: i64,
    pub freshness: SourceFreshness,
    pub ranges_trustworthy: bool,
    pub numbered_lines: String,
    pub symbols: Vec<String>,
    pub redacted: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notice: Option<String>,
}

/// Repository-scale adaptive character and file budgets for source slice extraction.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct AdaptiveSourceBudget {
    pub max_output_chars: usize,
    pub default_max_files: usize,
    pub max_chars_per_file: usize,
    pub gap_threshold: i64,
}

impl AdaptiveSourceBudget {
    /// Selects a monotonically non-decreasing budget tier based on indexed file count.
    pub fn for_indexed_files(indexed_files: usize) -> Self {
        if indexed_files < 150 {
            Self {
                max_output_chars: 13_000,
                default_max_files: 4,
                max_chars_per_file: 3_800,
                gap_threshold: 7,
            }
        } else if indexed_files < 500 {
            Self {
                max_output_chars: 18_000,
                default_max_files: 5,
                max_chars_per_file: 3_800,
                gap_threshold: 8,
            }
        } else if indexed_files < 5_000 {
            Self {
                max_output_chars: 24_000,
                default_max_files: 8,
                max_chars_per_file: 6_500,
                gap_threshold: 12,
            }
        } else {
            Self {
                max_output_chars: 24_000,
                default_max_files: 8,
                max_chars_per_file: 7_000,
                gap_threshold: 15,
            }
        }
    }
}

/// Normalizes (`start >= 1`, `end >= start`), sorts, and merges overlapping or nearby
/// inclusive 1-based line ranges separated by at most `gap_threshold` lines.
pub fn merge_line_ranges(ranges: &[(i64, i64)], gap_threshold: i64) -> Vec<(i64, i64)> {
    if ranges.is_empty() {
        return Vec::new();
    }
    let gap = gap_threshold.max(0);
    let mut normalized: Vec<(i64, i64)> = ranges
        .iter()
        .map(|&(s, e)| {
            let start = s.max(1);
            let end = e.max(start);
            (start, end)
        })
        .collect();
    normalized.sort_unstable();

    let mut merged: Vec<(i64, i64)> = Vec::with_capacity(normalized.len());
    for (start, end) in normalized {
        if let Some(last) = merged.last_mut() {
            let join_limit = last.1.saturating_add(gap).saturating_add(1);
            if start <= join_limit {
                last.1 = last.1.max(end);
                continue;
            }
        }
        merged.push((start, end));
    }
    merged
}

/// Formats verbatim source lines with 1-based line numbers as `"{line_no}\t{text}"` joined by `"\n"`.
pub fn number_source_lines(lines: &[&str], first_line: usize) -> String {
    if lines.is_empty() {
        return String::new();
    }
    let approx_cap: usize = lines.iter().map(|l| l.len() + 8).sum();
    let mut out = String::with_capacity(approx_cap);
    for (idx, text) in lines.iter().enumerate() {
        if idx > 0 {
            out.push('\n');
        }
        let line_no = first_line.saturating_add(idx);
        let _ = write!(&mut out, "{line_no}\t{text}");
    }
    out
}

fn has_windows_drive_prefix(path: &str) -> bool {
    let bytes = path.as_bytes();
    bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':'
}

fn normalize_and_validate_rel_path(rel_path: &str) -> Result<(String, Vec<String>), CoreError> {
    if rel_path.is_empty() || rel_path.contains('\0') {
        return Err(CoreError::PathEscape(rel_path.to_string()));
    }
    if Path::new(rel_path).is_absolute() || has_windows_drive_prefix(rel_path) {
        return Err(CoreError::PathEscape(rel_path.to_string()));
    }

    let normalized = rel_path.replace('\\', "/");
    if normalized.starts_with('/') || has_windows_drive_prefix(&normalized) {
        return Err(CoreError::PathEscape(rel_path.to_string()));
    }

    let mut segments: Vec<String> = Vec::new();
    for seg in normalized.split('/') {
        match seg {
            "" | "." => continue,
            ".." => return Err(CoreError::PathEscape(rel_path.to_string())),
            other => segments.push(other.to_string()),
        }
    }

    if segments.is_empty() {
        return Err(CoreError::PathEscape(rel_path.to_string()));
    }

    let rel_posix = segments.join("/");
    for comp in Path::new(&rel_posix).components() {
        if !matches!(comp, Component::Normal(_)) {
            return Err(CoreError::PathEscape(rel_path.to_string()));
        }
    }
    Ok((rel_posix, segments))
}

fn reject_any_symlink_component(
    root: &Path,
    segments: &[String],
    rel_posix: &str,
) -> Result<(), CoreError> {
    let mut probe = root.to_path_buf();
    for seg in segments {
        probe.push(seg);
        match std::fs::symlink_metadata(&probe) {
            Ok(meta) => {
                if meta.file_type().is_symlink() {
                    return Err(CoreError::PathEscape(format!(
                        "symlink rejected in source slice path: {rel_posix}"
                    )));
                }
            }
            Err(err) if err.kind() == ErrorKind::NotFound => break,
            Err(err) => return Err(CoreError::Io(err)),
        }
    }
    Ok(())
}

fn missing_slice(rel_posix: String, symbols: &[String]) -> SourceSlice {
    SourceSlice {
        file_path: rel_posix,
        start_line: 0,
        end_line: 0,
        freshness: SourceFreshness::Missing,
        ranges_trustworthy: false,
        numbered_lines: String::new(),
        symbols: symbols.to_vec(),
        redacted: true,
        notice: Some(
            "Indexed file is missing on disk; verify directly before editing.".to_string(),
        ),
    }
}

fn drifted_slice(rel_posix: String, symbols: &[String]) -> SourceSlice {
    let notice = format!(
        "File '{rel_posix}' changed on disk since last index; indexed line ranges suppressed — read this file directly before editing."
    );
    SourceSlice {
        file_path: rel_posix,
        start_line: 0,
        end_line: 0,
        freshness: SourceFreshness::Drifted,
        ranges_trustworthy: false,
        numbered_lines: String::new(),
        symbols: symbols.to_vec(),
        redacted: true,
        notice: Some(notice),
    }
}

/// Reads hash-verified, redacted, line-numbered source slices for `rel_path` inside `jail`.
///
/// Rejects empty paths, absolute paths, `..` traversal, any symlink component (including
/// internal symlinks), non-regular files, and hardlinked regular files.
pub fn read_verified_source_slices(
    jail: &WorkspaceJail,
    rel_path: &str,
    expected_sha256: Option<&str>,
    spans: &[(i64, i64)],
    symbols: &[String],
    gap_threshold: i64,
    max_chars_per_file: usize,
) -> Result<Vec<SourceSlice>, CoreError> {
    let (rel_posix, segments) = normalize_and_validate_rel_path(rel_path)?;
    reject_any_symlink_component(jail.root(), &segments, &rel_posix)?;

    let resolved = jail.resolve(Path::new(&rel_posix))?;
    let mut opts = std::fs::OpenOptions::new();
    opts.read(true);
    #[cfg(any(target_os = "macos", target_os = "ios", target_os = "freebsd", target_os = "openbsd", target_os = "netbsd"))]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(0x0100);
    }
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(0x20000);
    }
    let mut file = match opts.open(&resolved) {
        Ok(f) => f,
        Err(err) if err.kind() == ErrorKind::NotFound => {
            return Ok(vec![missing_slice(rel_posix, symbols)]);
        }
        Err(err) if err.raw_os_error() == Some(62) || err.raw_os_error() == Some(40) => {
            return Err(CoreError::PathEscape(format!(
                "symlink target rejected for source slice: {rel_posix}"
            )));
        }
        Err(err) => return Err(CoreError::Io(err)),
    };
    let meta = file.metadata()?;
    if meta.file_type().is_symlink() || is_hardlinked_regular_file(&meta) || !meta.is_file() {
        return Err(CoreError::PathEscape(format!(
            "unsafe file target rejected for source slice: {rel_posix}"
        )));
    }

    let mut bytes = Vec::new();
    std::io::Read::read_to_end(&mut file, &mut bytes)?;
    let actual_sha = sha256_hex(&bytes);
    if expected_sha256 != Some(actual_sha.as_str()) {
        return Ok(vec![drifted_slice(rel_posix, symbols)]);
    }

    let decoded = String::from_utf8_lossy(&bytes);
    let lines: Vec<&str> = decoded.lines().collect();
    if lines.is_empty() {
        return Ok(vec![SourceSlice {
            file_path: rel_posix,
            start_line: 0,
            end_line: 0,
            freshness: SourceFreshness::Fresh,
            ranges_trustworthy: true,
            numbered_lines: String::new(),
            symbols: symbols.to_vec(),
            redacted: false,
            notice: None,
        }]);
    }

    let total_lines = lines.len() as i64;
    let raw_spans = if spans.is_empty() {
        vec![(1, total_lines.min(DEFAULT_FALLBACK_LINES))]
    } else {
        merge_line_ranges(spans, gap_threshold)
    };
    let clamped_spans: Vec<(i64, i64)> = raw_spans
        .into_iter()
        .map(|(s, e)| {
            let start = s.clamp(1, total_lines);
            let end = e.clamp(start, total_lines);
            (start, end)
        })
        .collect();
    let final_spans = merge_line_ranges(&clamped_spans, 0);

    let mut remaining = max_chars_per_file;
    let mut slices = Vec::with_capacity(final_spans.len());

    for (start, end) in final_spans {
        if remaining == 0 {
            break;
        }
        let start_idx = (start - 1) as usize;
        let end_idx = end as usize;
        let formatted = number_source_lines(&lines[start_idx..end_idx], start as usize);
        let redacted_text = redact_secrets_and_paths(&formatted);
        let was_redacted = redacted_text != formatted;
        let char_count = redacted_text.chars().count();

        let (final_text, effective_end, notice) = if char_count > remaining {
            let truncated: String = redacted_text.chars().take(remaining).collect();
            let kept_lines = truncated.lines().count() as i64;
            let trunc_end = if kept_lines > 0 {
                start.saturating_add(kept_lines - 1).min(end)
            } else {
                start
            };
            remaining = 0;
            (
                truncated,
                trunc_end,
                Some(format!(
                    "Source slice truncated at max_chars_per_file={max_chars_per_file} chars."
                )),
            )
        } else {
            remaining -= char_count;
            (redacted_text, end, None)
        };

        slices.push(SourceSlice {
            file_path: rel_posix.clone(),
            start_line: start,
            end_line: effective_end,
            freshness: SourceFreshness::Fresh,
            ranges_trustworthy: true,
            numbered_lines: final_text,
            symbols: symbols.to_vec(),
            redacted: was_redacted,
            notice,
        });
    }

    Ok(slices)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    fn write_file_and_sha(root: &Path, rel: &str, content: &str) -> String {
        let full = root.join(rel);
        if let Some(parent) = full.parent() {
            fs::create_dir_all(parent).expect("create parent dirs");
        }
        fs::write(&full, content).expect("write fixture file");
        sha256_hex(content.as_bytes())
    }

    #[test]
    fn adaptive_source_budget_tiers_are_monotonic() {
        let t0 = AdaptiveSourceBudget::for_indexed_files(0);
        let t1 = AdaptiveSourceBudget::for_indexed_files(149);
        let t2 = AdaptiveSourceBudget::for_indexed_files(150);
        let t3 = AdaptiveSourceBudget::for_indexed_files(499);
        let t4 = AdaptiveSourceBudget::for_indexed_files(500);
        let t5 = AdaptiveSourceBudget::for_indexed_files(4_999);
        let t6 = AdaptiveSourceBudget::for_indexed_files(5_000);

        assert_eq!(t0, t1);
        assert_eq!(t0.max_output_chars, 13_000);
        assert_eq!(t0.default_max_files, 4);
        assert_eq!(t0.max_chars_per_file, 3_800);
        assert_eq!(t0.gap_threshold, 7);

        assert_eq!(t2, t3);
        assert_eq!(t2.max_output_chars, 18_000);
        assert_eq!(t2.default_max_files, 5);
        assert_eq!(t2.max_chars_per_file, 3_800);
        assert_eq!(t2.gap_threshold, 8);

        assert_eq!(t4, t5);
        assert_eq!(t4.max_output_chars, 24_000);
        assert_eq!(t4.default_max_files, 8);
        assert_eq!(t4.max_chars_per_file, 6_500);
        assert_eq!(t4.gap_threshold, 12);

        assert_eq!(t6.max_output_chars, 24_000);
        assert_eq!(t6.default_max_files, 8);
        assert_eq!(t6.max_chars_per_file, 7_000);
        assert_eq!(t6.gap_threshold, 15);

        let ordered = [t0, t2, t4, t6];
        for win in ordered.windows(2) {
            assert!(win[0].max_output_chars <= win[1].max_output_chars);
            assert!(win[0].default_max_files <= win[1].default_max_files);
            assert!(win[0].max_chars_per_file <= win[1].max_chars_per_file);
            assert!(win[0].gap_threshold <= win[1].gap_threshold);
        }
    }

    #[test]
    fn merge_line_ranges_normalizes_and_respects_gap() {
        assert_eq!(merge_line_ranges(&[], 5), Vec::<(i64, i64)>::new());

        // Normalizes start < 1 and end < start, merges overlapping and adjacent ranges.
        assert_eq!(
            merge_line_ranges(&[(0, -2), (10, 8), (2, 5), (6, 9)], 0),
            vec![(1, 10)]
        );

        // Gap of 1 line (line 6) stays split at gap_threshold = 0, merges at gap_threshold = 1.
        assert_eq!(
            merge_line_ranges(&[(1, 5), (7, 10)], 0),
            vec![(1, 5), (7, 10)]
        );
        assert_eq!(merge_line_ranges(&[(1, 5), (7, 10)], 1), vec![(1, 10)]);

        // Negative gap_threshold clamps to 0.
        assert_eq!(
            merge_line_ranges(&[(1, 3), (5, 6)], -10),
            vec![(1, 3), (5, 6)]
        );

        // Overflow-safe with i64::MAX.
        assert_eq!(
            merge_line_ranges(&[(1, i64::MAX), (5, 10)], i64::MAX),
            vec![(1, i64::MAX)]
        );
    }

    #[test]
    fn number_source_lines_formats_verbatim_with_tabs() {
        assert_eq!(number_source_lines(&[], 1), "");
        assert_eq!(
            number_source_lines(&["fn main() {", "    println!(\"hi\");", "}"], 10),
            "10\tfn main() {\n11\t    println!(\"hi\");\n12\t}"
        );
    }

    #[test]
    fn read_verified_source_slices_fresh_default_and_merged_spans() {
        let dir = tempdir().expect("tempdir");
        let content: String = (1..=80)
            .map(|n| format!("line_{n}\n"))
            .collect();
        let sha = write_file_and_sha(dir.path(), "src/sample.rs", &content);
        let jail = WorkspaceJail::new(dir.path()).expect("jail");
        let syms = vec!["sample_fn".to_string()];

        // Empty spans default to lines 1..=60.
        let default_slices =
            read_verified_source_slices(&jail, "src/sample.rs", Some(&sha), &[], &syms, 5, 10_000)
                .expect("read default slice");
        assert_eq!(default_slices.len(), 1);
        let s = &default_slices[0];
        assert_eq!(s.file_path, "src/sample.rs");
        assert_eq!(s.freshness, SourceFreshness::Fresh);
        assert!(s.ranges_trustworthy);
        assert_eq!(s.start_line, 1);
        assert_eq!(s.end_line, 60);
        assert!(!s.redacted);
        assert!(s.notice.is_none());
        assert!(s.numbered_lines.starts_with("1\tline_1\n"));
        assert!(s.numbered_lines.ends_with("60\tline_60"));
        assert_eq!(s.symbols, syms);

        // Two spans with gap 2 merge when gap_threshold >= 2, stay split at gap_threshold = 1.
        let split = read_verified_source_slices(
            &jail,
            "src/sample.rs",
            Some(&sha),
            &[(2, 4), (7, 9)],
            &syms,
            1,
            10_000,
        )
        .expect("read split slices");
        assert_eq!(split.len(), 2);
        assert_eq!((split[0].start_line, split[0].end_line), (2, 4));
        assert_eq!((split[1].start_line, split[1].end_line), (7, 9));

        let merged = read_verified_source_slices(
            &jail,
            "src/sample.rs",
            Some(&sha),
            &[(2, 4), (7, 9)],
            &syms,
            2,
            10_000,
        )
        .expect("read merged slices");
        assert_eq!(merged.len(), 1);
        assert_eq!((merged[0].start_line, merged[0].end_line), (2, 9));

        // Backslash separator normalizes cleanly.
        let bs = read_verified_source_slices(
            &jail,
            "src\\sample.rs",
            Some(&sha),
            &[(1, 2)],
            &[],
            2,
            10_000,
        )
        .expect("read backslash normalized");
        assert_eq!(bs[0].file_path, "src/sample.rs");
        assert_eq!(bs[0].numbered_lines, "1\tline_1\n2\tline_2");
    }

    #[test]
    fn read_verified_source_slices_drifted_and_missing() {
        let dir = tempdir().expect("tempdir");
        let _sha = write_file_and_sha(dir.path(), "src/mod.rs", "pub fn a() {}\n");
        let jail = WorkspaceJail::new(dir.path()).expect("jail");
        let syms = vec!["a".to_string()];

        // Missing expected_sha256 -> Drifted.
        let drifted_none =
            read_verified_source_slices(&jail, "src/mod.rs", None, &[(1, 1)], &syms, 5, 1_000)
                .expect("drifted none");
        assert_eq!(drifted_none.len(), 1);
        assert_eq!(drifted_none[0].freshness, SourceFreshness::Drifted);
        assert!(!drifted_none[0].ranges_trustworthy);
        assert!(drifted_none[0].numbered_lines.is_empty());
        assert!(drifted_none[0].redacted);
        assert!(drifted_none[0]
            .notice
            .as_deref()
            .unwrap_or("")
            .contains("src/mod.rs"));

        // Mismatched hash -> Drifted.
        let drifted_bad = read_verified_source_slices(
            &jail,
            "src/mod.rs",
            Some("deadbeef"),
            &[(1, 1)],
            &syms,
            5,
            1_000,
        )
        .expect("drifted bad");
        assert_eq!(drifted_bad[0].freshness, SourceFreshness::Drifted);
        assert!(!drifted_bad[0].ranges_trustworthy);
        assert!(drifted_bad[0].numbered_lines.is_empty());

        // Missing file -> Missing.
        let missing = read_verified_source_slices(
            &jail,
            "src/deleted.rs",
            Some("abc"),
            &[(1, 5)],
            &syms,
            5,
            1_000,
        )
        .expect("missing");
        assert_eq!(missing.len(), 1);
        assert_eq!(missing[0].freshness, SourceFreshness::Missing);
        assert!(!missing[0].ranges_trustworthy);
        assert!(missing[0].numbered_lines.is_empty());
        assert!(missing[0].redacted);
        assert!(missing[0]
            .notice
            .as_deref()
            .unwrap_or("")
            .contains("missing on disk"));
    }

    #[test]
    fn read_verified_source_slices_redacts_secrets_and_home_paths() {
        let dir = tempdir().expect("tempdir");
        let mac_home = format!("/{}/alice/workspace/app", "Users");
        let linux_home = format!("/{}/bob/project", "home");
        let fake_token = format!("{}_{}", "ghp", "1234567890abcdefghij1234");
        let content = format!(
            "let token = \"{fake_token}\";\nlet p1 = \"{mac_home}\";\nlet p2 = \"{linux_home}\";\n"
        );
        let sha = write_file_and_sha(dir.path(), "src/cfg.rs", &content);
        let jail = WorkspaceJail::new(dir.path()).expect("jail");

        let slices =
            read_verified_source_slices(&jail, "src/cfg.rs", Some(&sha), &[(1, 3)], &[], 5, 4_000)
                .expect("read cfg");
        assert_eq!(slices.len(), 1);
        assert!(slices[0].redacted);
        let text = &slices[0].numbered_lines;
        assert!(!text.contains(&fake_token));
        assert!(!text.contains("alice"));
        assert!(!text.contains("bob"));
        assert!(text.contains("[REDACTED_KEY]"));
        assert!(text.contains("[REDACTED_USER]"));
    }

    #[test]
    fn read_verified_source_slices_rejects_traversal_absolute_and_empty() {
        let dir = tempdir().expect("tempdir");
        let jail = WorkspaceJail::new(dir.path()).expect("jail");

        for bad in [
            "",
            ".",
            "..",
            "../secret.rs",
            "src/../../etc/passwd",
            "src\\..\\secret.rs",
            "/etc/passwd",
            "C:\\Windows\\win.ini",
            "src/a\0b.rs",
        ] {
            let err = read_verified_source_slices(&jail, bad, None, &[(1, 1)], &[], 5, 1_000)
                .expect_err("must reject unsafe path");
            assert!(
                matches!(err, CoreError::PathEscape(_)),
                "expected PathEscape for {bad:?}, got {err:?}"
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn read_verified_source_slices_rejects_symlinks_and_hardlinks() {
        use std::os::unix::fs::symlink;

        let dir = tempdir().expect("tempdir");
        let outside = tempdir().expect("outside");
        let real_sha = write_file_and_sha(dir.path(), "src/real.rs", "fn real() {}\n");
        write_file_and_sha(outside.path(), "ext.rs", "fn ext() {}\n");
        let jail = WorkspaceJail::new(dir.path()).expect("jail");

        // Internal leaf symlink must be rejected.
        let leaf_link = dir.path().join("src/leaf_link.rs");
        symlink(dir.path().join("src/real.rs"), &leaf_link).expect("create leaf symlink");
        let err = read_verified_source_slices(
            &jail,
            "src/leaf_link.rs",
            Some(&real_sha),
            &[(1, 1)],
            &[],
            5,
            1_000,
        )
        .expect_err("must reject internal leaf symlink");
        assert!(matches!(err, CoreError::PathEscape(_)));

        // Internal directory symlink must be rejected.
        let dir_link = dir.path().join("alias_src");
        symlink(dir.path().join("src"), &dir_link).expect("create dir symlink");
        let err = read_verified_source_slices(
            &jail,
            "alias_src/real.rs",
            Some(&real_sha),
            &[(1, 1)],
            &[],
            5,
            1_000,
        )
        .expect_err("must reject internal dir symlink");
        assert!(matches!(err, CoreError::PathEscape(_)));

        // External symlink must be rejected.
        let ext_link = dir.path().join("src/ext_link.rs");
        symlink(outside.path().join("ext.rs"), &ext_link).expect("create ext symlink");
        let err = read_verified_source_slices(&jail, "src/ext_link.rs", None, &[(1, 1)], &[], 5, 1_000)
            .expect_err("must reject external symlink");
        assert!(matches!(err, CoreError::PathEscape(_)));

        // Hardlinked regular file must be rejected.
        let hl_src = dir.path().join("src/hl_src.rs");
        let hl_copy = dir.path().join("src/hl_copy.rs");
        let hl_sha = write_file_and_sha(dir.path(), "src/hl_src.rs", "fn shared() {}\n");
        fs::hard_link(&hl_src, &hl_copy).expect("create hardlink");
        let err = read_verified_source_slices(
            &jail,
            "src/hl_copy.rs",
            Some(&hl_sha),
            &[(1, 1)],
            &[],
            5,
            1_000,
        )
        .expect_err("must reject hardlinked file");
        assert!(matches!(err, CoreError::PathEscape(_)));
    }

    #[test]
    fn read_verified_source_slices_truncates_utf8_safely_and_updates_end_line() {
        let dir = tempdir().expect("tempdir");
        let content = "héllo 🌍\nline two 中文\nline three\nline four\n";
        let sha = write_file_and_sha(dir.path(), "src/utf8.rs", content);
        let jail = WorkspaceJail::new(dir.path()).expect("jail");

        // Slice starts at line 1 and truncates partway through line 2.
        let budget = "1\théllo 🌍\n2\tline two ".chars().count();
        let slices =
            read_verified_source_slices(&jail, "src/utf8.rs", Some(&sha), &[(1, 4)], &[], 0, budget)
                .expect("read truncated");
        assert_eq!(slices.len(), 1);
        assert_eq!(slices[0].start_line, 1);
        assert_eq!(slices[0].end_line, 2);
        assert_eq!(slices[0].numbered_lines.chars().count(), budget);
        assert_eq!(slices[0].numbered_lines, "1\théllo 🌍\n2\tline two ");
        assert!(slices[0]
            .notice
            .as_deref()
            .unwrap_or("")
            .contains("truncated"));

        // Truncation right after a newline keeps end_line on the preceding line.
        let exact_line1_nl = "1\théllo 🌍\n".chars().count();
        let slices_nl = read_verified_source_slices(
            &jail,
            "src/utf8.rs",
            Some(&sha),
            &[(1, 4)],
            &[],
            0,
            exact_line1_nl,
        )
        .expect("read truncated at newline");
        assert_eq!(slices_nl[0].end_line, 1);

        // Multiple spans stop once the per-file budget is exhausted.
        let exact_first = "1\théllo 🌍".chars().count();
        let multi_exact = read_verified_source_slices(
            &jail,
            "src/utf8.rs",
            Some(&sha),
            &[(1, 1), (4, 4)],
            &[],
            0,
            exact_first,
        )
        .expect("read multi exact budget");
        assert_eq!(multi_exact.len(), 1);
        assert_eq!(multi_exact[0].start_line, 1);
        assert_eq!(multi_exact[0].end_line, 1);

        // One leftover char allows a truncated second span while honoring the total cap.
        let multi_partial = read_verified_source_slices(
            &jail,
            "src/utf8.rs",
            Some(&sha),
            &[(1, 1), (4, 4)],
            &[],
            0,
            exact_first + 1,
        )
        .expect("read multi partial budget");
        assert_eq!(multi_partial.len(), 2);
        assert_eq!(multi_partial[1].start_line, 4);
        assert_eq!(multi_partial[1].end_line, 4);
        assert_eq!(multi_partial[1].numbered_lines, "4");
        assert!(multi_partial[1].notice.is_some());

        // Multi-byte UTF-8 boundary right inside emoji / CJK never panics.
        for limit in 0..=content.chars().count() + 10 {
            let _ = read_verified_source_slices(
                &jail,
                "src/utf8.rs",
                Some(&sha),
                &[(1, 4)],
                &[],
                0,
                limit,
            )
            .expect("utf8 boundary safe");
        }
    }

    #[test]
    fn read_verified_source_slices_handles_empty_file() {
        let dir = tempdir().expect("tempdir");
        let sha = write_file_and_sha(dir.path(), "src/empty.rs", "");
        let jail = WorkspaceJail::new(dir.path()).expect("jail");

        let slices =
            read_verified_source_slices(&jail, "src/empty.rs", Some(&sha), &[], &[], 5, 1_000)
                .expect("read empty");
        assert_eq!(slices.len(), 1);
        assert_eq!(slices[0].freshness, SourceFreshness::Fresh);
        assert!(slices[0].ranges_trustworthy);
        assert_eq!(slices[0].start_line, 0);
        assert_eq!(slices[0].end_line, 0);
        assert!(slices[0].numbered_lines.is_empty());
        assert!(!slices[0].redacted);
    }

    #[test]
    fn source_freshness_serializes_snake_case() {
        let s = SourceSlice {
            file_path: "a.rs".to_string(),
            start_line: 1,
            end_line: 1,
            freshness: SourceFreshness::Fresh,
            ranges_trustworthy: true,
            numbered_lines: "1\tx".to_string(),
            symbols: vec![],
            redacted: false,
            notice: None,
        };
        let v = serde_json::to_value(&s).expect("serialize");
        assert_eq!(v["freshness"], "fresh");
        assert!(v.get("notice").is_none());
        assert_eq!(
            serde_json::to_string(&SourceFreshness::Drifted).expect("ser"),
            "\"drifted\""
        );
        assert_eq!(
            serde_json::to_string(&SourceFreshness::Missing).expect("ser"),
            "\"missing\""
        );
    }
}

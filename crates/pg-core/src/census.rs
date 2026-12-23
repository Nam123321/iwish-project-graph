use crate::config::ProjectGraphConfig;
use crate::CoreError;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

const FIXTURE_DIR_NAMES: &[&str] = &[
    "testdata",
    "__fixtures__",
    "__snapshots__",
    "__mocks__",
    "fixtures",
    "testfixtures",
];

const TEST_DIR_NAMES: &[&str] = &["tests", "__tests__"];

/// Role classification for a workspace file discovered during corpus census.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Ord, PartialOrd)]
#[serde(rename_all = "snake_case")]
pub enum CorpusFileRole {
    Code,
    Test,
    Fixture,
    Generated,
}

impl CorpusFileRole {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Code => "code",
            Self::Test => "test",
            Self::Fixture => "fixture",
            Self::Generated => "generated",
        }
    }
}

/// Read-only summary of corpus composition, language mix, and recommended `.pgignore` globs.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CorpusCensusReport {
    pub total_files: usize,
    pub counts_by_role: BTreeMap<String, usize>,
    pub counts_by_lang: BTreeMap<String, usize>,
    pub fixture_patterns: Vec<String>,
    pub recommended_pgignore: Vec<String>,
    pub bloat_warning: bool,
}

fn dir_segments(rel_posix: &str) -> Vec<&str> {
    let trimmed = rel_posix.trim_start_matches("./").trim_start_matches('/');
    if trimmed.is_empty() {
        return Vec::new();
    }
    if let Some(dir_only) = trimmed.strip_suffix('/') {
        return dir_only.split('/').filter(|s| !s.is_empty()).collect();
    }
    let parts: Vec<&str> = trimmed.split('/').filter(|s| !s.is_empty()).collect();
    if parts.len() <= 1 {
        Vec::new()
    } else {
        parts[..parts.len() - 1].to_vec()
    }
}

fn basename(rel_posix: &str) -> &str {
    let trimmed = rel_posix.trim_end_matches('/');
    trimmed.rsplit('/').next().unwrap_or(trimmed)
}

fn matched_fixture_dir(rel_posix: &str) -> Option<&str> {
    dir_segments(rel_posix).into_iter().find(|seg| {
        let lower = seg.to_ascii_lowercase();
        FIXTURE_DIR_NAMES.contains(&lower.as_str())
    })
}

fn matched_generated_glob(rel_posix: &str) -> Option<&'static str> {
    if rel_posix.ends_with('/') {
        return None;
    }
    let base = basename(rel_posix);
    if base.is_empty() {
        return None;
    }
    if base.ends_with("OuterClass.java") {
        return Some("*OuterClass.java");
    }
    if base.ends_with("Grpc.java") {
        return Some("*Grpc.java");
    }

    let lower = base.to_ascii_lowercase();
    if lower.ends_with("_grpc.pb.go") {
        return Some("*_grpc.pb.go");
    }
    if lower.ends_with(".pb.go") {
        return Some("*.pb.go");
    }
    if lower.ends_with("_mock.go") {
        return Some("*_mock.go");
    }
    if lower.ends_with("_mocks.go") {
        return Some("*_mocks.go");
    }
    if lower.starts_with("mock_") && lower.ends_with(".go") {
        return Some("mock_*.go");
    }
    if lower.ends_with(".generated.ts")
        || lower.ends_with(".generated.tsx")
        || lower.ends_with(".generated.js")
        || lower.ends_with(".generated.jsx")
        || lower.ends_with(".generated.rs")
    {
        return Some("*.generated.*");
    }
    if lower.ends_with(".gen.ts")
        || lower.ends_with(".gen.tsx")
        || lower.ends_with(".gen.js")
        || lower.ends_with(".gen.jsx")
    {
        return Some("*.gen.*");
    }
    for (suffix, glob) in [
        (".pb.ts", "*.pb.ts"),
        (".pb.js", "*.pb.js"),
        (".pb.cc", "*.pb.cc"),
        (".pb.h", "*.pb.h"),
        (".pb.swift", "*.pb.swift"),
        (".pb.dart", "*.pb.dart"),
        (".min.js", "*.min.js"),
        (".min.mjs", "*.min.mjs"),
        ("_pb2.py", "*_pb2.py"),
        (".g.cs", "*.g.cs"),
        (".g.dart", "*.g.dart"),
        (".freezed.dart", "*.freezed.dart"),
    ] {
        if lower.ends_with(suffix) {
            return Some(glob);
        }
    }
    None
}

/// Returns `true` when any directory segment (case-insensitive) is a known fixture directory.
pub fn is_fixture_path(rel_posix: &str) -> bool {
    matched_fixture_dir(rel_posix).is_some()
}

/// Returns `true` when the file basename matches a known generated-code naming pattern.
pub fn is_generated_file(rel_posix: &str) -> bool {
    matched_generated_glob(rel_posix).is_some()
}

/// Returns `true` when the path resides in a test directory or uses a standard test filename convention.
pub fn is_test_path(rel_posix: &str) -> bool {
    if dir_segments(rel_posix).into_iter().any(|seg| {
        let lower = seg.to_ascii_lowercase();
        TEST_DIR_NAMES.contains(&lower.as_str())
    }) {
        return true;
    }
    if rel_posix.ends_with('/') {
        return false;
    }
    let lower = basename(rel_posix).to_ascii_lowercase();
    if lower.is_empty() {
        return false;
    }
    let has_test_infix =
        lower.contains(".test.") && !lower.starts_with(".test.") && !lower.ends_with(".test.");
    let has_spec_infix =
        lower.contains(".spec.") && !lower.starts_with(".spec.") && !lower.ends_with(".spec.");
    has_test_infix
        || has_spec_infix
        || lower.ends_with("_test.go")
        || lower.ends_with("_test.rs")
        || lower.ends_with("_test.py")
        || (lower.starts_with("test_") && lower.ends_with(".py"))
}

/// Classifies a relative POSIX path with strict precedence: `Fixture > Generated > Test > Code`.
pub fn classify_corpus_file(rel_posix: &str) -> CorpusFileRole {
    if is_fixture_path(rel_posix) {
        CorpusFileRole::Fixture
    } else if is_generated_file(rel_posix) {
        CorpusFileRole::Generated
    } else if is_test_path(rel_posix) {
        CorpusFileRole::Test
    } else {
        CorpusFileRole::Code
    }
}

/// Runs a strictly read-only census over `root` using `walk_workspace`.
pub fn run_corpus_census(
    root: &Path,
    config: &ProjectGraphConfig,
) -> Result<CorpusCensusReport, CoreError> {
    let walk = crate::walk_workspace(root, config)?;

    let mut counts_by_role = BTreeMap::new();
    for role in [
        CorpusFileRole::Code,
        CorpusFileRole::Test,
        CorpusFileRole::Fixture,
        CorpusFileRole::Generated,
    ] {
        counts_by_role.insert(role.as_str().to_string(), 0usize);
    }

    let mut counts_by_lang = BTreeMap::new();
    let mut fixture_map: BTreeMap<String, String> = BTreeMap::new();
    let mut recommended: BTreeSet<String> = BTreeSet::new();

    for file in &walk.files {
        let role = classify_corpus_file(&file.rel_path);
        *counts_by_role
            .entry(role.as_str().to_string())
            .or_insert(0) += 1;

        let lang = if file.ext.is_empty() {
            "unknown".to_string()
        } else {
            file.ext.to_ascii_lowercase()
        };
        *counts_by_lang.entry(lang).or_insert(0) += 1;

        if let Some(dir_seg) = matched_fixture_dir(&file.rel_path) {
            let glob = fixture_map
                .entry(dir_seg.to_ascii_lowercase())
                .or_insert_with(|| format!("**/{dir_seg}/"));
            recommended.insert(glob.clone());
        }
        if let Some(glob) = matched_generated_glob(&file.rel_path) {
            recommended.insert(glob.to_string());
        }
    }

    let total_files = walk.files.len();
    let fixture_count = counts_by_role.get("fixture").copied().unwrap_or(0);
    let generated_count = counts_by_role.get("generated").copied().unwrap_or(0);
    let fixture_and_gen = fixture_count.saturating_add(generated_count);
    let bloat_warning = (fixture_and_gen > 0
        && fixture_and_gen.saturating_mul(100) >= total_files.saturating_mul(20))
        || fixture_and_gen >= 50
        || total_files >= 5_000;

    let fixture_patterns: Vec<String> = fixture_map.into_values().collect();
    let recommended_pgignore: Vec<String> = recommended.into_iter().collect();

    Ok(CorpusCensusReport {
        total_files,
        counts_by_role,
        counts_by_lang,
        fixture_patterns,
        recommended_pgignore,
        bloat_warning,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    fn write_rel(root: &Path, rel: &str, body: &str) {
        let path = root.join(rel);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("create parent dirs");
        }
        fs::write(path, body).expect("write test file");
    }

    #[test]
    fn role_as_str_matches_snake_case_serde() {
        assert_eq!(CorpusFileRole::Code.as_str(), "code");
        assert_eq!(CorpusFileRole::Test.as_str(), "test");
        assert_eq!(CorpusFileRole::Fixture.as_str(), "fixture");
        assert_eq!(CorpusFileRole::Generated.as_str(), "generated");
        let encoded = serde_json::to_string(&CorpusFileRole::Generated).expect("serialize role");
        assert_eq!(encoded, "\"generated\"");
    }

    #[test]
    fn fixture_detection_checks_directory_segments_only() {
        for path in [
            "testdata/input.json",
            "pkg/testData/case.yaml",
            "src/__fixtures__/user.json",
            "web/__snapshots__/page.snap",
            "app/__mocks__/client.ts",
            "fixtures/sample.json",
            "e2e/testfixtures/seed.sql",
            "fixtures/",
            "__FIXTURES__/",
        ] {
            assert!(is_fixture_path(path), "expected fixture: {path}");
        }
        for path in ["src/fixtures.rs", "pkg/testdata.go", "lib/fixtures_helper.ts"] {
            assert!(!is_fixture_path(path), "unexpected fixture: {path}");
        }
    }

    #[test]
    fn generated_detection_covers_all_required_patterns() {
        for path in [
            "api/v1/service.pb.go",
            "api/v1/service_grpc.pb.go",
            "internal/repo_mock.go",
            "internal/repo_mocks.go",
            "internal/mock_store.go",
            "web/schema.generated.ts",
            "web/schema.generated.tsx",
            "web/schema.generated.js",
            "web/schema.generated.jsx",
            "crates/api/src/types.generated.rs",
            "web/types.gen.ts",
            "web/types.gen.tsx",
            "web/types.gen.js",
            "web/types.gen.jsx",
            "proto/a.pb.ts",
            "proto/a.pb.js",
            "proto/a.pb.cc",
            "proto/a.pb.h",
            "proto/a.pb.swift",
            "proto/a.pb.dart",
            "static/app.min.js",
            "static/app.min.mjs",
            "py/service_pb2.py",
            "dotnet/Model.g.cs",
            "flutter/model.g.dart",
            "flutter/model.freezed.dart",
            "java/FooOuterClass.java",
            "java/FooGrpc.java",
        ] {
            assert!(is_generated_file(path), "expected generated: {path}");
        }
        for path in [
            "src/main.rs",
            "internal/store.go",
            "web/app.ts",
            "java/MyService.java",
            "internal/mock_store.rs",
            "src/grpc.java",
            "src/outerclass.java",
        ] {
            assert!(!is_generated_file(path), "unexpected generated: {path}");
        }
    }

    #[test]
    fn test_detection_covers_filenames_and_directories() {
        for path in [
            "src/button.test.tsx",
            "src/auth.spec.ts",
            "pkg/service_test.go",
            "crates/core/src/math_test.rs",
            "py/test_parser.py",
            "py/parser_test.py",
            "tests/integration.rs",
            "web/__tests__/home.tsx",
            "tests/",
        ] {
            assert!(is_test_path(path), "expected test: {path}");
        }
        for path in [
            "src/main.rs",
            "src/attestation.rs",
            "src/inspect.ts",
            "src/test_runner.rs",
            "src/.test.json",
        ] {
            assert!(!is_test_path(path), "unexpected test: {path}");
        }
    }

    #[test]
    fn classification_enforces_strict_precedence() {
        assert_eq!(
            classify_corpus_file("testdata/api.pb.go"),
            CorpusFileRole::Fixture
        );
        assert_eq!(
            classify_corpus_file("tests/api.pb.go"),
            CorpusFileRole::Generated
        );
        assert_eq!(
            classify_corpus_file("tests/sample.spec.ts"),
            CorpusFileRole::Test
        );
        assert_eq!(
            classify_corpus_file("src/fixtures.rs"),
            CorpusFileRole::Code
        );
    }

    #[test]
    fn census_is_read_only_and_reports_counts_and_recommendations() {
        let dir = tempdir().expect("create tempdir");
        let root = dir.path();

        write_rel(root, "src/lib.rs", "pub fn a() {}");
        write_rel(root, "src/util.rs", "pub fn b() {}");
        write_rel(root, "src/fixtures.rs", "pub fn c() {}");
        write_rel(root, "tests/integration_test.rs", "#[test] fn t() {}");
        write_rel(root, "pkg/testData/sample.json", "{}");
        write_rel(root, "api/v1/user.pb.go", "package v1");
        write_rel(root, "web/bundle.min.js", "(()=>{})()");
        write_rel(root, "web/schema.generated.ts", "export type X = string;");
        write_rel(root, "Makefile", "all:");

        let before: BTreeSet<String> = walkdir::WalkDir::new(root)
            .into_iter()
            .flatten()
            .map(|e| {
                e.path()
                    .strip_prefix(root)
                    .expect("strip prefix")
                    .to_string_lossy()
                    .to_string()
            })
            .collect();

        let report =
            run_corpus_census(root, &ProjectGraphConfig::default()).expect("run corpus census");

        let after: BTreeSet<String> = walkdir::WalkDir::new(root)
            .into_iter()
            .flatten()
            .map(|e| {
                e.path()
                    .strip_prefix(root)
                    .expect("strip prefix")
                    .to_string_lossy()
                    .to_string()
            })
            .collect();

        assert_eq!(before, after, "census must not write or delete any files");
        assert_eq!(report.total_files, 9);
        assert_eq!(report.counts_by_role.len(), 4);
        assert_eq!(report.counts_by_role.get("code"), Some(&4));
        assert_eq!(report.counts_by_role.get("test"), Some(&1));
        assert_eq!(report.counts_by_role.get("fixture"), Some(&1));
        assert_eq!(report.counts_by_role.get("generated"), Some(&3));
        assert_eq!(report.counts_by_lang.get("rs"), Some(&4));
        assert_eq!(report.counts_by_lang.get("json"), Some(&1));
        assert_eq!(report.counts_by_lang.get("go"), Some(&1));
        assert_eq!(report.counts_by_lang.get("js"), Some(&1));
        assert_eq!(report.counts_by_lang.get("ts"), Some(&1));
        assert_eq!(report.counts_by_lang.get("unknown"), Some(&1));
        assert_eq!(report.fixture_patterns, vec!["**/testData/".to_string()]);
        for expected in [
            "**/testData/",
            "*.generated.*",
            "*.min.js",
            "*.pb.go",
        ] {
            assert!(
                report.recommended_pgignore.iter().any(|p| p == expected),
                "missing recommended glob {expected} in {:?}",
                report.recommended_pgignore
            );
        }
        assert!(report.bloat_warning);
    }

    #[test]
    fn census_zero_bloat_and_all_four_role_keys_present() {
        let dir = tempdir().expect("create tempdir");
        let root = dir.path();

        for i in 0..5 {
            write_rel(root, &format!("src/mod_{i}.rs"), "pub fn f() {}");
        }
        let report =
            run_corpus_census(root, &ProjectGraphConfig::default()).expect("run corpus census");
        assert_eq!(report.total_files, 5);
        assert_eq!(report.counts_by_role.get("code"), Some(&5));
        assert_eq!(report.counts_by_role.get("test"), Some(&0));
        assert_eq!(report.counts_by_role.get("fixture"), Some(&0));
        assert_eq!(report.counts_by_role.get("generated"), Some(&0));
        assert!(!report.bloat_warning);
        assert!(report.fixture_patterns.is_empty());
        assert!(report.recommended_pgignore.is_empty());
    }

    #[test]
    fn census_bloat_warning_triggers_at_twenty_percent_boundary() {
        let dir = tempdir().expect("create tempdir");
        let root = dir.path();

        for i in 0..4 {
            write_rel(root, &format!("src/mod_{i}.rs"), "pub fn f() {}");
        }
        write_rel(root, "api/schema.pb.go", "package api");

        let report =
            run_corpus_census(root, &ProjectGraphConfig::default()).expect("run corpus census");
        assert_eq!(report.total_files, 5);
        assert!(report.bloat_warning);
    }
}

use pg_core::{AnnotationRule, ProjectGraphConfig};
use pg_extract::{
    index_files, index_workspace, plan_surface_repair, ExtractorRegistry, SurfaceDiff,
};
use pg_store::{decode_surface, GraphReader, GraphWriter};
use std::fs;
use std::path::Path;
use tempfile::TempDir;

fn write_file(root: &Path, rel: &str, content: &str) {
    let p = root.join(rel);
    if let Some(parent) = p.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(p, content).unwrap();
}

#[test]
fn test_polyglot_two_pass_resolution_tiered_vars_768_and_fault_coverage() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().join("repo");
    fs::create_dir_all(&root).unwrap();

    // 1. TypeScript: exported functions, multi-symbol import (#768), HTTP fetch, EnvVar, local temp
    write_file(
        &root,
        "src/utils.ts",
        r#"
export const MAX_RETRIES = 3;

export function formatOrder(id: string): string {
    const tmpBuffer = id.trim();
    return tmpBuffer.toUpperCase();
}

export function validateTotal(amount: number): boolean {
    const localCheck = amount > 0;
    return localCheck;
}
"#,
    );

    write_file(
        &root,
        "src/client.ts",
        r#"
import { formatOrder, validateTotal } from "./utils";

// @jira PROJ-402
export async function submitOrder(orderId: string, amount: number): Promise<void> {
    const apiBase = process.env.ORDER_API_BASE;
    const localLabel = formatOrder(orderId);
    if (validateTotal(amount)) {
        await fetch("/api/orders");
    }
    console.log(apiBase, localLabel);
}
"#,
    );

    // 2. Empty-def TS file (0 defs -> must still write explicit lsp_surface v:2 row!)
    write_file(&root, "src/empty.ts", "// intentionally empty marker file\n");

    // 3. Syntax-error TS file (must track index_coverage fault without panicking)
    write_file(
        &root,
        "src/broken.ts",
        "export function brokenFn( { return ;;; }\n",
    );

    // 4. Python: FastAPI route, EnvVar, SQL query, tiered variables, multi-symbol import, test file
    write_file(
        &root,
        "backend/pricing.py",
        r#"
TAX_RATE = 0.08

def calc_tax(amount):
    temp_tax = amount * TAX_RATE
    return temp_tax

def calc_shipping(weight):
    temp_ship = weight * 2
    return temp_ship
"#,
    );

    write_file(
        &root,
        "backend/routes.py",
        r#"
import os
from .pricing import calc_tax, calc_shipping

SERVICE_NAME = "orders-api"

# @rfc RFC-007
@app.get("/api/orders")
def list_orders(user_id):
    secret_mode = os.environ.get("ORDER_MODE")
    local_sql = "SELECT id, total FROM orders WHERE user_id = ?"
    tax = calc_tax(100)
    ship = calc_shipping(5)
    return {"tax": tax, "ship": ship, "mode": secret_mode, "sql": local_sql}
"#,
    );

    write_file(
        &root,
        "backend/test_routes.py",
        r#"
from .routes import list_orders

def test_list_orders():
    res = list_orders(1)
    assert res is not None
"#,
    );

    // 5. Rust: struct + impl method + #[test] + broken Rust file
    write_file(
        &root,
        "crates/engine/src/lib.rs",
        r#"
pub const ENGINE_VERSION: &str = "1.0";

pub struct Ledger {
    pub balance: i64,
}

impl Ledger {
    pub fn record_entry(&mut self, delta: i64) {
        let local_next = self.balance + delta;
        self.balance = local_next;
    }
}

pub fn audit_ledger() {
    let local_sql = "INSERT INTO audit_logs (msg) VALUES ('ok')";
    let mut l = Ledger { balance: 0 };
    l.record_entry(10);
    let _ = local_sql;
}

#[test]
fn test_audit_ledger() {
    audit_ledger();
}
"#,
    );

    write_file(
        &root,
        "crates/engine/src/broken_rust.rs",
        "pub fn broken_fn( {{{ \n",
    );

    // 6. SQL & Prisma schema
    write_file(
        &root,
        "db/schema.sql",
        r#"
CREATE TABLE audit_logs (
    id INTEGER PRIMARY KEY,
    msg TEXT NOT NULL
);

SELECT id FROM orders;
"#,
    );

    write_file(
        &root,
        "db/schema.prisma",
        r#"
model Order {
  id    Int     @id
  total Float

  @@map("orders")
}
"#,
    );

    // 7. Markdown + Universal MADR/Nygard ADRs
    write_file(
        &root,
        "docs/adr/0001-legacy-json.md",
        r#"# ADR-0001: Legacy JSON Storage

## Status
Superseded

## Context
Used flat JSON files.

## Decision
Store state in JSON.
"#,
    );

    write_file(
        &root,
        "docs/adr/0002-sqlite-wal.md",
        r#"# ADR-0002: SQLite WAL Snapshot Store

## Status
Accepted
Supersedes: ADR-0001

## Context
Need concurrent read queries and `audit_ledger` persistence.

## Decision
Use SQLite WAL sealed to DELETE mode in [engine](../../crates/engine/src/lib.rs).
"#,
    );

    write_file(
        &root,
        "docs/architecture.md",
        r#"# Architecture Overview

## Order Submission Flow
Clients call `submitOrder` which hits `list_orders` and writes to `audit_logs`.
"#,
    );

    let config = ProjectGraphConfig {
        annotations: vec![
            AnnotationRule {
                namespace: "jira".to_string(),
                regex: r"@jira\s+([A-Z]+-\d+)".to_string(),
            },
            AnnotationRule {
                namespace: "rfc".to_string(),
                regex: r"@rfc\s+(RFC-\d+)".to_string(),
            },
        ],
        ..Default::default()
    };

    let db_path = tmp.path().join("graph.db");
    let report = {
        let mut writer = GraphWriter::open(&db_path).expect("open writer");
        let rep = index_workspace(&root, &config, &mut writer).expect("index_workspace");
        writer.seal_to_delete_mode().expect("seal");
        rep
    };

    assert!(report.indexed_files >= 12);
    assert!(
        report.parse_partial + report.parse_unusable >= 2,
        "expected syntax error faults recorded, got partial={} unusable={}",
        report.parse_partial,
        report.parse_unusable
    );

    let reader = GraphReader::open_immutable_readonly(&db_path).expect("open reader");
    let conn = reader.connection();

    // Verify all stored file_path & qualified_name values are strictly repo-relative POSIX
    let mut path_stmt = conn
        .prepare("SELECT qualified_name, file_path FROM nodes")
        .unwrap();
    let qn_paths: Vec<(String, String)> = path_stmt
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .map(|r| r.unwrap())
        .collect();
    for (qn, fp) in &qn_paths {
        assert!(!fp.starts_with('/'), "absolute file_path leaked: {fp}");
        assert!(!fp.contains('\\'), "non-POSIX file_path: {fp}");
        assert!(
            !qn.starts_with('/'),
            "absolute qualified_name leaked: {qn}"
        );
    }

    // Verify tiered Variable filtering: exported/module constants retained, block-locals dropped!
    let var_names: Vec<String> = conn
        .prepare("SELECT name FROM nodes WHERE label = 'Variable'")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .map(|r| r.unwrap())
        .collect();
    for retained in ["MAX_RETRIES", "TAX_RATE", "SERVICE_NAME", "ENGINE_VERSION"] {
        assert!(
            var_names.iter().any(|n| n == retained),
            "expected tiered variable {retained} retained, got {var_names:?}"
        );
    }
    for dropped_local in ["tmpBuffer", "localCheck", "localLabel", "temp_tax", "local_next"] {
        assert!(
            !var_names.iter().any(|n| n == dropped_local),
            "ephemeral block-local variable {dropped_local} should be dropped!"
        );
    }

    // Verify #768 multi-symbol IMPORTS dedup (TS and Python)
    let ts_imports = reader
        .get_neighbors("src.client", Some("IMPORTS"), true)
        .unwrap();
    let mut ts_local_names: Vec<&str> = ts_imports.iter().map(|h| h.local_name.as_str()).collect();
    ts_local_names.sort();
    assert_eq!(ts_local_names, vec!["formatOrder", "validateTotal"]);

    let py_imports = reader
        .get_neighbors("backend.routes", Some("IMPORTS"), true)
        .unwrap();
    let mut py_local_names: Vec<&str> = py_imports.iter().map(|h| h.local_name.as_str()).collect();
    py_local_names.sort();
    assert_eq!(py_local_names, vec!["calc_shipping", "calc_tax"]);

    // Verify cross-file CALLS (TS client -> utils, Python routes -> pricing)
    let ts_calls = reader
        .get_neighbors("src.client.submitOrder", Some("CALLS"), true)
        .unwrap();
    assert!(
        ts_calls
            .iter()
            .any(|h| h.target_qn == "src.utils.formatOrder"),
        "expected TS cross-file CALLS to formatOrder, got {ts_calls:?}"
    );
    assert!(
        ts_calls
            .iter()
            .any(|h| h.target_qn == "src.utils.validateTotal"),
        "expected TS cross-file CALLS to validateTotal, got {ts_calls:?}"
    );

    // Verify HTTP_CALLS (submitOrder -> route:GET:/api/orders -> backend.routes.list_orders)
    let http_calls = reader
        .get_neighbors("src.client.submitOrder", Some("HTTP_CALLS"), true)
        .unwrap();
    assert_eq!(http_calls.len(), 1);
    assert_eq!(http_calls[0].target_qn, "route:GET:/api/orders");
    assert_eq!(http_calls[0].url_path.as_deref(), Some("/api/orders"));

    let route_handlers = reader
        .get_neighbors("route:GET:/api/orders", Some("CALLS"), true)
        .unwrap();
    assert!(route_handlers
        .iter()
        .any(|h| h.target_qn == "backend.routes.list_orders"));

    // Verify READS_TABLE & WRITES edges to Table nodes
    let py_reads = reader
        .get_neighbors("backend.routes.list_orders", Some("READS_TABLE"), true)
        .unwrap();
    assert!(
        py_reads.iter().any(|h| h.target_qn == "table:orders"),
        "expected READS_TABLE to table:orders, got {py_reads:?}"
    );

    let rs_writes = reader
        .get_neighbors("crates.engine.src.lib.audit_ledger", Some("WRITES"), true)
        .unwrap();
    assert!(
        rs_writes.iter().any(|h| h.target_qn == "table:audit_logs"),
        "expected WRITES to table:audit_logs, got {rs_writes:?}"
    );

    // Verify TESTS edges (Python & Rust)
    let py_tests = reader
        .get_neighbors("backend.test_routes.test_list_orders", Some("TESTS"), true)
        .unwrap();
    assert!(
        py_tests
            .iter()
            .any(|h| h.target_qn == "backend.routes.list_orders"),
        "expected Python TESTS edge, got {py_tests:?}"
    );

    let rs_tests = reader
        .get_neighbors("crates.engine.src.lib.test_audit_ledger", Some("TESTS"), true)
        .unwrap();
    assert!(
        rs_tests
            .iter()
            .any(|h| h.target_qn == "crates.engine.src.lib.audit_ledger"),
        "expected Rust TESTS edge, got {rs_tests:?}"
    );

    // Verify EnvVar nodes exist
    let env_hits = reader.search_nodes("ORDER_API_BASE", 5).unwrap();
    assert!(env_hits.iter().any(|n| n.label == "EnvVar"));

    // Verify Markdown Section + MENTIONS + ADR + SUPERSEDES
    let mentions = reader
        .get_neighbors(
            "docs/architecture.md#order-submission-flow",
            Some("MENTIONS"),
            true,
        )
        .unwrap();
    assert!(
        mentions.iter().any(|h| h.target_qn == "src.client.submitOrder"),
        "expected Markdown MENTIONS to submitOrder, got {mentions:?}"
    );

    let supersedes = reader
        .get_neighbors("adr:docs/adr/0002-sqlite-wal.md", Some("SUPERSEDES"), true)
        .unwrap();
    assert_eq!(supersedes.len(), 1);
    assert_eq!(supersedes[0].target_qn, "adr:docs/adr/0001-legacy-json.md");

    // Verify edge provenance stored in props_json
    let prov_count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM edges WHERE props_json LIKE '%provenance%'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert!(prov_count > 0);

    // Verify config-driven annotations persisted with bound target_qn
    let anns: Vec<(String, String, Option<String>)> = conn
        .prepare("SELECT namespace, key, target_qn FROM annotations ORDER BY namespace, key")
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .unwrap()
        .map(|r| r.unwrap())
        .collect();
    assert!(anns.iter().any(|(ns, key, tgt)| {
        ns == "jira"
            && key == "PROJ-402"
            && tgt.as_deref() == Some("src.client.submitOrder")
    }));
    assert!(anns.iter().any(|(ns, key, tgt)| {
        ns == "rfc"
            && key == "RFC-007"
            && tgt.as_deref() == Some("backend.routes.list_orders")
    }));

    // Verify index_coverage contains fault records for broken files
    let faults: Vec<(String, String)> = conn
        .prepare("SELECT rel_path, kind FROM index_coverage ORDER BY rel_path")
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .map(|r| r.unwrap())
        .collect();
    assert!(
        faults
            .iter()
            .any(|(p, k)| p == "crates/engine/src/broken_rust.rs"
                && (k == "parse_partial" || k == "parse_unusable")),
        "expected fault for broken_rust.rs, got {faults:?}"
    );
    assert!(
        faults
            .iter()
            .any(|(p, k)| p == "src/broken.ts" && (k == "parse_partial" || k == "parse_unusable")),
        "expected fault for broken.ts, got {faults:?}"
    );

    // Verify explicit empty lsp_surface row exists for 0-def file (`src/empty.ts`)
    let empty_sha = reader.get_lsp_surface_sha("src/empty.ts").unwrap();
    assert!(
        empty_sha.is_some(),
        "0-def file src/empty.ts MUST have an explicit lsp_surface row"
    );
    let empty_surface = reader
        .read_lsp_surface("src/empty.ts")
        .unwrap()
        .expect("decoded empty surface");
    assert!(empty_surface.lsp.is_empty());
    assert!(empty_surface.reg.is_empty());

    // Missing file has None surface_sha
    assert!(reader
        .get_lsp_surface_sha("src/never_indexed.ts")
        .unwrap()
        .is_none());
}

#[test]
fn test_incremental_plan_surface_repair_and_include_locals_flag() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().join("repo");
    fs::create_dir_all(&root).unwrap();

    write_file(
        &root,
        "src/math.ts",
        r#"
export function add(a: number, b: number): number {
    const tempSum = a + b;
    return tempSum;
}
"#,
    );

    let db_path = tmp.path().join("inc.db");
    let config = ProjectGraphConfig::default();
    {
        let mut writer = GraphWriter::open(&db_path).unwrap();
        index_files(&root, &["src/math.ts".to_string()], &config, &mut writer).unwrap();
        writer.seal_to_delete_mode().unwrap();
    }

    // 1. Body-only edit -> UnchangedBodyOnly (requires_closure_repair == false)
    write_file(
        &root,
        "src/math.ts",
        r#"
export function add(a: number, b: number): number {
    const tempSum = a + b + 0;
    return tempSum;
}
"#,
    );
    {
        let reader = GraphReader::open_immutable_readonly(&db_path).unwrap();
        let plans = plan_surface_repair(
            &root,
            &["src/math.ts".to_string(), "src/new_mod.ts".to_string()],
            &config,
            &reader,
        )
        .unwrap();
        assert_eq!(plans.len(), 2);
        assert_eq!(plans[0].rel_path, "src/math.ts");
        assert_eq!(plans[0].diff, SurfaceDiff::UnchangedBodyOnly);
        assert!(!plans[0].requires_closure_repair());

        assert_eq!(plans[1].rel_path, "src/new_mod.ts");
        assert_eq!(plans[1].diff, SurfaceDiff::MissingRow);
        assert!(plans[1].requires_closure_repair());
    }

    // 2. Signature / export change -> SurfaceChanged (requires_closure_repair == true)
    write_file(
        &root,
        "src/math.ts",
        r#"
export function add(a: number, b: number): number {
    return a + b;
}
export function mul(a: number, b: number): number {
    return a * b;
}
"#,
    );
    {
        let reader = GraphReader::open_immutable_readonly(&db_path).unwrap();
        let plans =
            plan_surface_repair(&root, &["src/math.ts".to_string()], &config, &reader).unwrap();
        assert_eq!(plans[0].diff, SurfaceDiff::SurfaceChanged);
        assert!(plans[0].requires_closure_repair());
        let decoded = decode_surface(
            plans[0].encoded_surface.codec_version,
            &plans[0].encoded_surface.defs_zstd,
        )
        .unwrap();
        assert!(decoded.lsp.iter().any(|d| d.name == "mul"));
    }

    // 3. Opt-in `include_local_variables: true` retains block-local variables
    let locals_cfg = ProjectGraphConfig {
        include_local_variables: true,
        ..Default::default()
    };
    let db_locals = tmp.path().join("locals.db");
    write_file(
        &root,
        "src/math.ts",
        r#"
export function add(a: number, b: number): number {
    const tempSum = a + b;
    return tempSum;
}
"#,
    );
    {
        let mut writer = GraphWriter::open(&db_locals).unwrap();
        index_files(
            &root,
            &["src/math.ts".to_string()],
            &locals_cfg,
            &mut writer,
        )
        .unwrap();
        writer.seal_to_delete_mode().unwrap();
    }
    let reader_locals = GraphReader::open_immutable_readonly(&db_locals).unwrap();
    let hits = reader_locals.search_nodes("tempSum", 5).unwrap();
    assert!(
        hits.iter().any(|h| h.label == "Variable" && h.name == "tempSum"),
        "expected tempSum retained when include_local_variables=true"
    );
}

#[test]
fn test_polyglot_registry_languages_smoke() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().join("poly");
    fs::create_dir_all(&root).unwrap();

    write_file(
        &root,
        "services/worker.go",
        "package main\nimport \"os\"\nfunc RunJob() { _ = os.Getenv(\"JOB_KEY\") }\n",
    );
    write_file(
        &root,
        "jvm/OrderService.java",
        "import java.util.List;\npublic class OrderService { public void handle() {} }\n",
    );
    write_file(
        &root,
        "native/engine.cpp",
        "#include <vector>\nstruct Engine { int id; };\nint init_engine() { return 0; }\n",
    );
    write_file(&root, "deploy/app.yaml", "service: orders\nport: 8080\n");
    write_file(&root, "Cargo.toml", "[package]\nname = \"demo\"\n");
    write_file(&root, "package.json", "{\"name\": \"demo\", \"version\": \"1.0.0\"}\n");
    write_file(
        &root,
        "scripts/run.sh",
        "export APP_ENV=prod\nstart_worker() {\n  echo ok\n}\n",
    );

    let reg = ExtractorRegistry::new();
    let langs = reg.supported_languages();
    for expected in [
        "typescript",
        "rust",
        "python",
        "sql",
        "prisma",
        "markdown",
        "go",
        "java",
        "cpp",
        "yaml",
        "toml",
        "json",
        "shell",
    ] {
        assert!(langs.contains(&expected), "missing language {expected}");
    }

    let db_path = tmp.path().join("poly.db");
    let mut writer = GraphWriter::open(&db_path).unwrap();
    let rep = index_workspace(&root, &ProjectGraphConfig::default(), &mut writer).unwrap();
    writer.seal_to_delete_mode().unwrap();

    assert_eq!(rep.indexed_files, 7);
    let reader = GraphReader::open_immutable_readonly(&db_path).unwrap();
    assert!(!reader.search_nodes("RunJob", 5).unwrap().is_empty());
    assert!(!reader.search_nodes("OrderService", 5).unwrap().is_empty());
    assert!(!reader.search_nodes("init_engine", 5).unwrap().is_empty());
    assert!(!reader.search_nodes("start_worker", 5).unwrap().is_empty());
}

#[test]
fn test_delta_index_with_base_reader_inserts_fk_stubs_and_skips_symlinks() {
    use pg_extract::index_files_with_reader;

    let tmp = TempDir::new().unwrap();
    let root = tmp.path().join("delta_ws");
    let outside = tmp.path().join("outside.ts");
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(&outside, "export function secret() {}\n").unwrap();

    write_file(
        &root,
        "src/base_helper.ts",
        "export function helperCompute(x: number): number { return x + 1; }\n",
    );
    write_file(
        &root,
        "src/caller.ts",
        "import { helperCompute } from './base_helper';\nexport function runCaller() { return helperCompute(41); }\n",
    );

    let cfg = ProjectGraphConfig::default();
    let base_db = tmp.path().join("base.db");
    {
        let mut bw = GraphWriter::open(&base_db).unwrap();
        index_workspace(&root, &cfg, &mut bw).unwrap();
        bw.seal_to_delete_mode().unwrap();
    }

    // Modify only src/caller.ts and add an in-tree symlink to outside
    write_file(
        &root,
        "src/caller.ts",
        "import { helperCompute } from './base_helper';\nexport function runCaller() { return helperCompute(99); }\n",
    );
    #[cfg(unix)]
    std::os::unix::fs::symlink(&outside, root.join("src/link.ts")).unwrap();

    let base_reader = GraphReader::open_immutable_readonly(&base_db).unwrap();
    let delta_db = tmp.path().join("delta.db");
    let mut delta_paths = vec!["src/caller.ts".to_string()];
    #[cfg(unix)]
    delta_paths.push("src/link.ts".to_string());

    let delta_rep = {
        let mut dw = GraphWriter::open(&delta_db).unwrap();
        let rep = index_files_with_reader(&root, &delta_paths, &cfg, &mut dw, Some(&base_reader))
            .expect("delta indexing referencing base symbols must succeed without QueryReturnedNoRows");
        dw.seal_to_delete_mode().unwrap();
        rep
    };
    assert!(delta_rep.edges_upserted >= 2, "expected IMPORTS + CALLS edges in delta");

    let dr = GraphReader::open_immutable_readonly(&delta_db).unwrap();
    let calls = dr
        .get_neighbors("src.caller.runCaller", Some("CALLS"), true)
        .unwrap();
    assert!(
        calls
            .iter()
            .any(|c| c.target_qn == "src.base_helper.helperCompute"),
        "expected cross-DB CALLS edge to base symbol, got {calls:?}"
    );
    let stub_fp: String = dr
        .connection()
        .query_row(
            "SELECT file_path FROM nodes WHERE qualified_name = 'src.base_helper.helperCompute'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(stub_fp, "", "FK stub row in delta DB must have empty file_path");

    #[cfg(unix)]
    {
        let symlink_cov: String = dr
            .connection()
            .query_row(
                "SELECT kind FROM index_coverage WHERE rel_path = 'src/link.ts'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(symlink_cov, "skipped_symlink");
    }
}

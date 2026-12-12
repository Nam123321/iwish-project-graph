//! Clean-room Markdown Vault exporter (`export --format markdown-vault --output <dir>`).
//!
//! Emits a self-contained Markdown knowledge vault combining:
//! - `00-Index.md` overview & God Nodes entrypoint
//! - `communities/_COMMUNITY_<slug>.md` Leiden subsystem notes + cohesion + bridges
//! - `symbols/<safe_symbol>.md` code abstractions with `[[wikilinks]]` + provenance
//! - `vault/<kind>/<safe_id>.md` & `vault/bridges/<safe_id>.md` with bi-temporal metadata
//! - `graph-config.json` pre-configured with community colors and 2D force defaults

use crate::html_export::classify_corpus_kind;
use crate::CliError;
use pg_core::{to_posix_rel, RepoIdentity, StoragePaths};
use pg_store::classify_edge_props;
use pg_vault::{
    evaluate_freshness, list_pattern_entries, read_artifact_bridge, scrub_and_cap_text,
    VaultPatternKind,
};
use pg_worktree::{
    analyze_graph_with_churn, compute_git_file_churn, is_harness_meta_path,
    is_trivial_god_symbol, LeidenConfig, OverlayEdge, OverlayNode, OverlayReader,
};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

const COMMUNITY_PALETTE_HEX: &[&str] = &[
    "#38bdf8", "#34d399", "#a78bfa", "#fb7185", "#2dd4bf",
    "#60a5fa", "#818cf8", "#94a3b8", "#22d3ee", "#c084fc",
];

/// Result metrics emitted by `export --format markdown-vault`.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct MarkdownVaultExportStats {
    pub status: String,
    pub format: String,
    pub output_dir: String,
    pub community_notes: usize,
    pub symbol_notes: usize,
    pub vault_notes: usize,
    pub bridge_notes: usize,
    pub total_files: usize,
}

fn sanitize_note_stem(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut prev_sep = false;
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
            out.push(ch);
            prev_sep = false;
        } else if !prev_sep && !out.is_empty() {
            out.push('_');
            prev_sep = true;
        }
    }
    let trimmed = out.trim_matches('_');
    let capped: String = trimmed.chars().take(84).collect();
    let final_stem = capped.trim_matches('_');
    if final_stem.is_empty() || final_stem == "." || final_stem == ".." {
        "unnamed".to_string()
    } else {
        final_stem.to_string()
    }
}

fn yaml_escape(raw: &str) -> String {
    raw.replace('\\', "\\\\").replace('"', "\\\"")
}

fn alloc_unique_stem(used: &mut BTreeMap<String, usize>, raw: &str) -> String {
    let base = sanitize_note_stem(raw);
    let count = used.entry(base.clone()).or_insert(0);
    let final_name = if *count == 0 {
        base
    } else {
        format!("{base}_{count}")
    };
    *count += 1;
    final_name
}

fn parse_rgb_hex(hex: &str) -> u32 {
    u32::from_str_radix(hex.trim_start_matches('#'), 16).unwrap_or(0x38bdf8)
}

/// Generates a portable Markdown vault folder with YAML properties, `[[wikilinks]]`, and `graph-config.json`.
pub fn export_markdown_vault(
    identity: &RepoIdentity,
    _base_sha: &str,
    paths: &StoragePaths,
    dest_dir: &Path,
    limit: Option<usize>,
) -> Result<MarkdownVaultExportStats, CliError> {
    let max_symbols = limit.unwrap_or(400).clamp(1, 2_000);
    let base_opt = paths
        .base_db_path
        .is_file()
        .then_some(paths.base_db_path.as_path());
    let delta_opt = paths
        .delta_db_path
        .is_file()
        .then_some(paths.delta_db_path.as_path());

    let (all_nodes, all_edges, analytics) = if base_opt.is_some() {
        let overlay = OverlayReader::open(paths)?;
        let nodes = overlay.list_all_nodes()?;
        let edges = overlay.list_all_edges()?;
        let churn = compute_git_file_churn(&identity.worktree_root, 200);
        let report = analyze_graph_with_churn(&nodes, &edges, &LeidenConfig::default(), &churn);
        (nodes, edges, Some(report))
    } else {
        (Vec::new(), Vec::new(), None)
    };

    let comm_dir = dest_dir.join("communities");
    let sym_dir = dest_dir.join("symbols");
    let vault_base_dir = dest_dir.join("vault");
    let bridge_dir = vault_base_dir.join("bridges");

    fs::create_dir_all(&comm_dir)?;
    fs::create_dir_all(&sym_dir)?;
    fs::create_dir_all(&bridge_dir)?;

    let mut total_files = 0usize;

    // 1. Prioritize symbols to export (clean non-meta code first).
    let god_qns: BTreeSet<String> = analytics
        .as_ref()
        .map(|a| {
            a.god_nodes
                .iter()
                .filter(|g| !is_harness_meta_path(&g.file_path) && !is_trivial_god_symbol(&g.name, g.loc))
                .map(|g| g.qualified_name.clone())
                .collect()
        })
        .unwrap_or_default();

    let mut selected_nodes: Vec<&OverlayNode> = all_nodes
        .iter()
        .filter(|n| !is_harness_meta_path(&n.file_path))
        .collect();
    if selected_nodes.is_empty() {
        selected_nodes = all_nodes.iter().collect();
    }

    selected_nodes.sort_by(|a, b| {
        let ga = usize::from(god_qns.contains(&a.qualified_name));
        let gb = usize::from(god_qns.contains(&b.qualified_name));
        let ka = usize::from(classify_corpus_kind(&a.file_path) == "code");
        let kb = usize::from(classify_corpus_kind(&b.file_path) == "code");
        let da = analytics
            .as_ref()
            .and_then(|r| r.node_degrees.get(&a.qualified_name).copied())
            .unwrap_or(0);
        let db = analytics
            .as_ref()
            .and_then(|r| r.node_degrees.get(&b.qualified_name).copied())
            .unwrap_or(0);
        gb.cmp(&ga)
            .then_with(|| usize::from(b.in_delta).cmp(&usize::from(a.in_delta)))
            .then_with(|| kb.cmp(&ka))
            .then_with(|| db.cmp(&da))
            .then_with(|| a.qualified_name.cmp(&b.qualified_name))
    });
    selected_nodes.truncate(max_symbols);

    // Assign deterministic collision-free symbol note filenames.
    let mut sym_filename: BTreeMap<String, String> = BTreeMap::new();
    let mut used_sym_names: BTreeMap<String, usize> = BTreeMap::new();
    for n in &selected_nodes {
        let raw_short = n
            .qualified_name
            .rsplit('.')
            .next()
            .unwrap_or(&n.qualified_name);
        let final_name = alloc_unique_stem(&mut used_sym_names, raw_short);
        sym_filename.insert(n.qualified_name.clone(), final_name);
    }

    let mut file_to_sym_notes: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for n in &selected_nodes {
        if let Some(stem) = sym_filename.get(&n.qualified_name) {
            file_to_sym_notes
                .entry(n.file_path.clone())
                .or_default()
                .push(stem.clone());
        }
    }

    // Build adjacency among selected symbols.
    let mut outgoing_edges: BTreeMap<&str, Vec<&OverlayEdge>> = BTreeMap::new();
    let mut incoming_edges: BTreeMap<&str, Vec<&OverlayEdge>> = BTreeMap::new();
    for e in &all_edges {
        if sym_filename.contains_key(&e.source_qn) && sym_filename.contains_key(&e.target_qn) {
            outgoing_edges
                .entry(e.source_qn.as_str())
                .or_default()
                .push(e);
            incoming_edges
                .entry(e.target_qn.as_str())
                .or_default()
                .push(e);
        }
    }

    // Gather Vault patterns + bridge records so symbol notes can include backlinks.
    let freshness = evaluate_freshness(
        &identity.worktree_root,
        &paths.vault_root,
        base_opt,
        delta_opt,
    )?;
    let freshness_map: BTreeMap<String, (&str, Vec<String>)> = freshness
        .items
        .iter()
        .map(|it| {
            (
                it.item_id.clone(),
                (it.status.as_str(), it.stale_files.clone()),
            )
        })
        .collect();

    let mut pattern_entries = Vec::new();
    for kind in VaultPatternKind::all() {
        let mut entries = list_pattern_entries(&paths.vault_root, Some(kind))?;
        entries.sort_by(|a, b| a.harness_id.cmp(&b.harness_id).then_with(|| a.id.cmp(&b.id)));
        pattern_entries.extend(entries);
    }
    let mut bridge_records = read_artifact_bridge(&paths.vault_root)?;
    bridge_records.sort_by(|a, b| a.pointer_id.cmp(&b.pointer_id));

    let mut used_pat_names: BTreeMap<String, usize> = BTreeMap::new();
    let mut sym_to_vault_links: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut pattern_stems: Vec<String> = Vec::with_capacity(pattern_entries.len());
    let mut pat_stem_by_kind_id: BTreeMap<(VaultPatternKind, String), String> = BTreeMap::new();
    let mut pat_stem_by_id: BTreeMap<String, String> = BTreeMap::new();
    for p in &pattern_entries {
        let p_stem = alloc_unique_stem(
            &mut used_pat_names,
            &format!("{}_{}", p.kind.dir_name(), p.id),
        );
        pattern_stems.push(p_stem.clone());
        pat_stem_by_kind_id
            .entry((p.kind, p.id.clone()))
            .or_insert_with(|| p_stem.clone());
        pat_stem_by_id
            .entry(p.id.clone())
            .or_insert_with(|| p_stem.clone());
        for sym in &p.touched_symbols {
            if let Some(s_stem) = sym_filename.get(sym) {
                sym_to_vault_links
                    .entry(s_stem.clone())
                    .or_default()
                    .push(p_stem.clone());
            }
        }
        for f in &p.touched_files {
            if let Some(stems) = file_to_sym_notes.get(f) {
                for s_stem in stems.iter().take(6) {
                    sym_to_vault_links
                        .entry(s_stem.clone())
                        .or_default()
                        .push(p_stem.clone());
                }
            }
        }
    }

    // 2. Write Community overview notes (`communities/_COMMUNITY_<slug>.md`).
    let mut comm_slug_by_id: BTreeMap<String, String> = BTreeMap::new();
    let mut comm_label_by_id: BTreeMap<String, String> = BTreeMap::new();
    let mut community_notes = 0usize;

    let mut used_comm_slugs: BTreeMap<String, usize> = BTreeMap::new();
    if let Some(report) = &analytics {
        for c in &report.communities {
            let slug = alloc_unique_stem(&mut used_comm_slugs, &format!("{}_{}", c.id, c.label));
            let fname = format!("_COMMUNITY_{slug}.md");
            comm_slug_by_id.insert(c.id.clone(), fname.trim_end_matches(".md").to_string());
            comm_label_by_id.insert(c.id.clone(), c.label.clone());

            let mut md = String::new();
            let _ = writeln!(md, "---");
            let _ = writeln!(md, "type: \"community\"");
            let _ = writeln!(md, "community_id: \"{}\"", yaml_escape(&c.id));
            let _ = writeln!(md, "cohesion: {:.2}", c.cohesion);
            let _ = writeln!(md, "members: {}", c.member_count);
            let _ = writeln!(md, "tags:\n  - community/{slug}");
            let _ = writeln!(md, "---\n");
            let _ = writeln!(md, "# Community: {}\n", c.label);
            let _ = writeln!(
                md,
                "> Cohesion `{:.2}` · `{}` members · `{}` internal edges · `{}` external edges\n",
                c.cohesion, c.member_count, c.internal_edges, c.external_edges
            );

            let _ = writeln!(md, "## Key Abstractions\n");
            let mut wrote_member = false;
            for qn in &c.top_members {
                if let Some(stem) = sym_filename.get(qn) {
                    let _ = writeln!(md, "- [[{stem}]] — `{qn}`");
                    wrote_member = true;
                } else {
                    let _ = writeln!(md, "- `{qn}`");
                }
            }
            if !wrote_member && c.top_members.is_empty() {
                let _ = writeln!(md, "- *No exported member symbols*");
            }
            let _ = writeln!(md, "\n---\n*See [[00-Index]] to return to overview.*");

            fs::write(comm_dir.join(&fname), md)?;
            community_notes += 1;
            total_files += 1;
        }
    }

    // 3. Write Symbol notes (`symbols/<stem>.md`).
    let mut symbol_notes = 0usize;
    for n in &selected_nodes {
        let Some(stem) = sym_filename.get(&n.qualified_name) else {
            continue;
        };
        let cid = analytics
            .as_ref()
            .and_then(|r| r.node_community.get(&n.qualified_name))
            .cloned()
            .unwrap_or_else(|| "unclustered".to_string());
        let comm_label = comm_label_by_id
            .get(&cid)
            .cloned()
            .unwrap_or_else(|| cid.clone());
        let comm_note = comm_slug_by_id.get(&cid).cloned();
        let corpus_kind = classify_corpus_kind(&n.file_path);
        let deg = analytics
            .as_ref()
            .and_then(|r| r.node_degrees.get(&n.qualified_name).copied())
            .unwrap_or(0);
        let is_god = god_qns.contains(&n.qualified_name);

        let mut tags = vec![
            format!("corpus/{corpus_kind}"),
            format!("kind/{}", sanitize_note_stem(&n.label)),
        ];
        if let Some(cn) = &comm_note {
            tags.push(format!("community/{}", cn.trim_start_matches("_COMMUNITY_")));
        }
        if is_god {
            tags.push("god-node".to_string());
        }
        if n.in_delta {
            tags.push("worktree-delta".to_string());
        }

        let mut md = String::new();
        let _ = writeln!(md, "---");
        let _ = writeln!(md, "qualified_name: \"{}\"", yaml_escape(&n.qualified_name));
        let _ = writeln!(md, "source_file: \"{}\"", yaml_escape(&n.file_path));
        let _ = writeln!(md, "line: {}", n.start_line);
        let _ = writeln!(md, "symbol_kind: \"{}\"", yaml_escape(&n.label));
        let _ = writeln!(md, "community: \"{}\"", yaml_escape(&comm_label));
        let _ = writeln!(md, "degree: {deg}");
        let _ = writeln!(md, "is_god_node: {is_god}");
        let _ = writeln!(md, "tags:");
        for t in &tags {
            let _ = writeln!(md, "  - {t}");
        }
        let _ = writeln!(md, "---\n");
        let _ = writeln!(md, "# {}\n", n.qualified_name);
        let _ = writeln!(
            md,
            "> File `{}:{}` · Degree `{deg}`{}\n",
            n.file_path,
            n.start_line,
            if is_god { " · **God Node**" } else { "" }
        );
        if let Some(cn) = &comm_note {
            let _ = writeln!(md, "**Subsystem:** [[{cn}]]\n");
        }

        if let Some(outs) = outgoing_edges.get(n.qualified_name.as_str()) {
            let _ = writeln!(md, "## Outgoing Connections\n");
            for e in outs.iter().take(40) {
                if let Some(t_stem) = sym_filename.get(&e.target_qn) {
                    let (conf, _) = classify_edge_props(&e.edge_type, &e.props_json);
                    let _ = writeln!(
                        md,
                        "- [[{t_stem}]] — `{}` [{}]",
                        e.edge_type,
                        conf.as_str()
                    );
                }
            }
            let _ = writeln!(md);
        }

        if let Some(ins) = incoming_edges.get(n.qualified_name.as_str()) {
            let _ = writeln!(md, "## Incoming Callers\n");
            for e in ins.iter().take(40) {
                if let Some(s_stem) = sym_filename.get(&e.source_qn) {
                    let (conf, _) = classify_edge_props(&e.edge_type, &e.props_json);
                    let _ = writeln!(
                        md,
                        "- [[{s_stem}]] — `{}` [{}]",
                        e.edge_type,
                        conf.as_str()
                    );
                }
            }
            let _ = writeln!(md);
        }

        if let Some(vlinks) = sym_to_vault_links.get(stem) {
            let _ = writeln!(md, "## Linked Vault Knowledge\n");
            let uniq: BTreeSet<&String> = vlinks.iter().collect();
            for vl in uniq {
                let _ = writeln!(md, "- [[{vl}]]");
            }
            let _ = writeln!(md);
        }

        fs::write(sym_dir.join(format!("{stem}.md")), md)?;
        symbol_notes += 1;
        total_files += 1;
    }

    // 4. Write all 6 Vault Patterns (`vault/<kind>/<stem>.md`).
    let mut vault_notes = 0usize;
    for (p, stem) in pattern_entries.iter().zip(pattern_stems.iter()) {
        let kind_dir = vault_base_dir.join(p.kind.dir_name());
        fs::create_dir_all(&kind_dir)?;
        let fresh_key = format!("{}:{}", p.kind.as_str(), p.id);
        let is_super = p.superseded_by.is_some() || p.status == "superseded";
        let (fresh_status, stale_files) = if is_super {
            ("superseded", Vec::new())
        } else {
            freshness_map
                .get(&fresh_key)
                .or_else(|| freshness_map.get(&p.id))
                .map(|(s, sf)| (*s, sf.clone()))
                .unwrap_or(("FRESH", Vec::new()))
        };

        let mut md = String::new();
        let _ = writeln!(md, "---");
        let _ = writeln!(md, "vault_id: \"{}\"", yaml_escape(&p.id));
        let _ = writeln!(md, "vault_kind: \"{}\"", p.kind.dir_name());
        let _ = writeln!(md, "harness_id: \"{}\"", yaml_escape(&p.harness_id));
        let _ = writeln!(md, "status: \"{}\"", yaml_escape(&p.status));
        let _ = writeln!(md, "freshness: \"{fresh_status}\"");
        let _ = writeln!(md, "valid_from_sha: \"{}\"", yaml_escape(&p.valid_from_sha));
        if let Some(vto) = &p.valid_to_sha {
            let _ = writeln!(md, "valid_to_sha: \"{}\"", yaml_escape(vto));
        }
        if let Some(sup) = &p.superseded_by {
            let _ = writeln!(md, "superseded_by: \"{}\"", yaml_escape(sup));
        }
        let _ = writeln!(md, "tags:");
        let _ = writeln!(md, "  - vault/{}", p.kind.dir_name());
        for t in &p.tags {
            let _ = writeln!(md, "  - {}", sanitize_note_stem(t));
        }
        let _ = writeln!(md, "---\n");
        let _ = writeln!(md, "# {}\n", p.title);
        if fresh_status != "FRESH" && fresh_status != "superseded" {
            if !stale_files.is_empty() {
                let _ = writeln!(
                    md,
                    "> [!WARNING]\n> `{fresh_status}` — modified files: `{}`\n",
                    stale_files.join(", ")
                );
            } else {
                let _ = writeln!(
                    md,
                    "> [!WARNING]\n> `{fresh_status}` — linked code or artifact drift detected since capture.\n"
                );
            }
        }
        if !p.summary.is_empty() {
            let _ = writeln!(md, "{}\n", scrub_and_cap_text(&p.summary, 1024));
        }
        if !p.body.trim().is_empty() {
            let _ = writeln!(md, "{}\n", scrub_and_cap_text(&p.body, 8192));
        }

        let mut linked_stems: BTreeSet<String> = BTreeSet::new();
        for sym in &p.touched_symbols {
            if let Some(s) = sym_filename.get(sym) {
                linked_stems.insert(s.clone());
            }
        }
        for f in &p.touched_files {
            if let Some(stems) = file_to_sym_notes.get(f) {
                for s in stems.iter().take(6) {
                    linked_stems.insert(s.clone());
                }
            }
        }
        if !linked_stems.is_empty() || !p.touched_files.is_empty() {
            let _ = writeln!(md, "## Linked Code References\n");
            for s in &linked_stems {
                let _ = writeln!(md, "- [[{s}]]");
            }
            for f in &p.touched_files {
                let _ = writeln!(md, "- `{f}`");
            }
            let _ = writeln!(md);
        }
        if let Some(sup) = &p.superseded_by {
            if let Some(sup_stem) = pat_stem_by_kind_id
                .get(&(p.kind, sup.clone()))
                .or_else(|| pat_stem_by_id.get(sup))
            {
                let _ = writeln!(md, "**Superseded By:** [[{sup_stem}]]\n");
            }
        }

        fs::write(kind_dir.join(format!("{stem}.md")), md)?;
        vault_notes += 1;
        total_files += 1;
    }

    // 5. Write Cross-App Bridged Native Artifact notes (`vault/bridges/<stem>.md`).
    let mut used_bridge_stems: BTreeMap<String, usize> = BTreeMap::new();
    let mut bridge_notes = 0usize;
    for b in &bridge_records {
        let stem = alloc_unique_stem(
            &mut used_bridge_stems,
            &format!("{}_{}", b.harness_id, b.pointer_id),
        );
        let (fresh_status, stale_files) = freshness_map
            .get(&b.pointer_id)
            .map(|(s, sf)| (*s, sf.clone()))
            .unwrap_or(("FRESH", Vec::new()));
        let mut md = String::new();
        let _ = writeln!(md, "---");
        let _ = writeln!(md, "pointer_id: \"{}\"", yaml_escape(&b.pointer_id));
        let _ = writeln!(md, "harness_id: \"{}\"", yaml_escape(&b.harness_id));
        let _ = writeln!(md, "source_path: \"{}\"", yaml_escape(&b.source_path));
        let _ = writeln!(md, "freshness: \"{fresh_status}\"");
        let _ = writeln!(md, "git_sha: \"{}\"", yaml_escape(&b.git_sha));
        let _ = writeln!(
            md,
            "tags:\n  - vault/bridge\n  - bridge/{}",
            sanitize_note_stem(&b.harness_id)
        );
        let _ = writeln!(md, "---\n");
        let _ = writeln!(md, "# {} Bridge: `{}`\n", b.harness_id, b.source_path);
        let _ = writeln!(
            md,
            "> Freshness: `{fresh_status}` · SHA `{}` · Captured `{}`\n",
            b.git_sha, b.captured_at
        );
        if fresh_status != "FRESH" {
            if !stale_files.is_empty() {
                let _ = writeln!(
                    md,
                    "> [!WARNING]\n> `{fresh_status}` — modified files since bridge capture: `{}`\n",
                    stale_files.join(", ")
                );
            } else {
                let _ = writeln!(
                    md,
                    "> [!WARNING]\n> `{fresh_status}` — source artifact modified or missing since bridge capture.\n"
                );
            }
        }
        if !b.redacted_excerpt.trim().is_empty() {
            let _ = writeln!(md, "## Redacted Excerpt\n\n{}\n", b.redacted_excerpt);
        }
        if !b.linked_symbols.is_empty() || !b.linked_files.is_empty() {
            let _ = writeln!(md, "## Linked Code\n");
            for sym in &b.linked_symbols {
                if let Some(s_stem) = sym_filename.get(sym) {
                    let _ = writeln!(md, "- [[{s_stem}]]");
                } else {
                    let _ = writeln!(md, "- `{sym}`");
                }
            }
            for f in &b.linked_files {
                let _ = writeln!(md, "- `{f}`");
            }
        }

        fs::write(bridge_dir.join(format!("{stem}.md")), md)?;
        bridge_notes += 1;
        total_files += 1;
    }

    // 6. Write `00-Index.md`.
    let mut index_md = String::new();
    let _ = writeln!(index_md, "# Knowledge Graph & Vault Index (`{}`)\n", identity.repo_id);
    let _ = writeln!(
        index_md,
        "> Generated offline by `project-graph export --format markdown-vault` · Commit `{}` · Worktree `{}`\n",
        identity.head_sha, identity.worktree_id
    );
    let _ = writeln!(
        index_md,
        "- **Communities:** {community_notes}\n- **Exported Symbols:** {symbol_notes}\n- **Vault Patterns:** {vault_notes}\n- **Native Artifact Bridges:** {bridge_notes}\n"
    );
    if !god_qns.is_empty() {
        let _ = writeln!(index_md, "## Architectural Hotspots (God Nodes)\n");
        for qn in &god_qns {
            if let Some(s) = sym_filename.get(qn) {
                let _ = writeln!(index_md, "- [[{s}]] — `{qn}`");
            }
        }
        let _ = writeln!(index_md);
    }
    if !comm_slug_by_id.is_empty() {
        let _ = writeln!(index_md, "## Subsystems (Leiden Communities)\n");
        for (cid, cname) in &comm_slug_by_id {
            let lbl = comm_label_by_id.get(cid).map(String::as_str).unwrap_or(cid);
            let _ = writeln!(index_md, "- [[{cname}]] — {lbl}");
        }
        let _ = writeln!(index_md);
    }
    if !pattern_entries.is_empty() {
        let _ = writeln!(index_md, "## Vault Patterns\n");
        for (p, pstem) in pattern_entries.iter().zip(pattern_stems.iter()) {
            let _ = writeln!(
                index_md,
                "- [[{pstem}]] (`{}:{}` · `{}`)",
                p.kind.dir_name(),
                p.id,
                p.harness_id
            );
        }
    }
    fs::write(dest_dir.join("00-Index.md"), index_md)?;
    total_files += 1;

    // 7. Write `graph-config.json` with community colors & 2D force graph defaults.
    let mut color_groups: Vec<serde_json::Value> = Vec::new();
    color_groups.push(serde_json::json!({
        "query": "tag:#god-node",
        "color": { "a": 1, "rgb": parse_rgb_hex("#f87171") }
    }));
    color_groups.push(serde_json::json!({
        "query": "tag:#worktree-delta",
        "color": { "a": 1, "rgb": parse_rgb_hex("#38bdf8") }
    }));
    color_groups.push(serde_json::json!({
        "query": "path:vault/",
        "color": { "a": 1, "rgb": parse_rgb_hex("#a78bfa") }
    }));
    for (idx, (_cid, cname)) in comm_slug_by_id.iter().take(10).enumerate() {
        let slug = cname.trim_start_matches("_COMMUNITY_");
        let hex = COMMUNITY_PALETTE_HEX[idx % COMMUNITY_PALETTE_HEX.len()];
        color_groups.push(serde_json::json!({
            "query": format!("tag:#community/{slug}"),
            "color": { "a": 1, "rgb": parse_rgb_hex(hex) }
        }));
    }

    let graph_cfg = serde_json::json!({
        "collapse-filter": false,
        "search": "",
        "showTags": false,
        "showAttachments": false,
        "hideUnresolved": false,
        "showOrphans": true,
        "collapse-color-groups": false,
        "colorGroups": color_groups,
        "collapse-display": false,
        "showArrow": true,
        "textFadeMultiplier": 0,
        "nodeSizeMultiplier": 1,
        "lineSizeMultiplier": 1,
        "collapse-forces": true,
        "centerStrength": 0.52,
        "repelStrength": 10,
        "linkStrength": 1,
        "linkDistance": 220,
        "scale": 1,
        "close": true
    });
    fs::write(
        dest_dir.join("graph-config.json"),
        serde_json::to_string_pretty(&graph_cfg)?,
    )?;
    total_files += 1;

    let rel_out = to_posix_rel(&identity.worktree_root, dest_dir)
        .unwrap_or_else(|_| dest_dir.display().to_string());

    Ok(MarkdownVaultExportStats {
        status: "ok".to_string(),
        format: "markdown-vault".to_string(),
        output_dir: rel_out,
        community_notes,
        symbol_notes,
        vault_notes,
        bridge_notes,
        total_files,
    })
}

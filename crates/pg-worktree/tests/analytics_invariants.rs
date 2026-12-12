use pg_store::{classify_edge_confidence, EdgeConfidence};
use pg_worktree::{analyze_graph, LeidenConfig, OverlayEdge, OverlayNode};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

fn mk_node(qn: &str, file: &str) -> OverlayNode {
    let name = qn.rsplit('.').next().unwrap_or(qn).to_string();
    OverlayNode {
        label: "Function".to_string(),
        name,
        qualified_name: qn.to_string(),
        file_path: file.to_string(),
        start_line: 1,
        end_line: 10,
        props_json: "{}".to_string(),
        in_delta: false,
    }
}

fn mk_edge(src: &str, tgt: &str, edge_type: &str, props_json: &str) -> OverlayEdge {
    OverlayEdge {
        source_qn: src.to_string(),
        target_qn: tgt.to_string(),
        edge_type: edge_type.to_string(),
        url_path: None,
        local_name: String::new(),
        props_json: props_json.to_string(),
        in_delta: false,
    }
}

#[test]
fn leiden_separates_clusters_deterministically_and_preserves_internal_connectivity() {
    // Cluster A: 4 densely connected auth functions
    // Cluster B: 4 densely connected billing functions
    // Cluster C: 4 densely connected storage functions
    // Connected via a single hub node `hub.router` + sparse bridges
    let mut nodes = vec![
        mk_node("src.auth.login", "src/auth/login.rs"),
        mk_node("src.auth.verify", "src/auth/verify.rs"),
        mk_node("src.auth.session", "src/auth/session.rs"),
        mk_node("src.auth.tokens", "src/auth/tokens.rs"),
        mk_node("src.billing.charge", "src/billing/charge.rs"),
        mk_node("src.billing.invoice", "src/billing/invoice.rs"),
        mk_node("src.billing.refund", "src/billing/refund.rs"),
        mk_node("src.billing.ledger", "src/billing/ledger.rs"),
        mk_node("src.storage.read", "src/storage/read.rs"),
        mk_node("src.storage.write", "src/storage/write.rs"),
        mk_node("src.storage.seal", "src/storage/seal.rs"),
        mk_node("src.storage.compact", "src/storage/compact.rs"),
        mk_node("src.api.hub_router", "src/api/router.rs"),
    ];

    let mut edges = Vec::new();
    let clusters = [
        [
            "src.auth.login",
            "src.auth.verify",
            "src.auth.session",
            "src.auth.tokens",
        ],
        [
            "src.billing.charge",
            "src.billing.invoice",
            "src.billing.refund",
            "src.billing.ledger",
        ],
        [
            "src.storage.read",
            "src.storage.write",
            "src.storage.seal",
            "src.storage.compact",
        ],
    ];
    for c in &clusters {
        for i in 0..c.len() {
            for j in (i + 1)..c.len() {
                edges.push(mk_edge(
                    c[i],
                    c[j],
                    "CALLS",
                    r#"{"provenance":"static_ast_import","confidence":"EXTRACTED"}"#,
                ));
            }
        }
    }
    // Hub connects across all 3 clusters
    edges.push(mk_edge(
        "src.api.hub_router",
        "src.auth.login",
        "CALLS",
        r#"{"provenance":"static_ast_import"}"#,
    ));
    edges.push(mk_edge(
        "src.api.hub_router",
        "src.auth.verify",
        "CALLS",
        r#"{"provenance":"static_ast_import"}"#,
    ));
    edges.push(mk_edge(
        "src.api.hub_router",
        "src.billing.charge",
        "HTTP_CALLS",
        r#"{"provenance":"http_match"}"#,
    ));
    edges.push(mk_edge(
        "src.api.hub_router",
        "src.billing.invoice",
        "CALLS",
        r#"{"provenance":"static_ast_unique"}"#,
    ));
    edges.push(mk_edge(
        "src.api.hub_router",
        "src.storage.read",
        "READS_TABLE",
        r#"{"provenance":"schema_ref"}"#,
    ));
    edges.push(mk_edge(
        "src.api.hub_router",
        "src.storage.write",
        "WRITES",
        r#"{"provenance":"schema_ref"}"#,
    ));

    let cfg = LeidenConfig::default();
    let r1 = analyze_graph(&nodes, &edges, &cfg);

    // Reverse input ordering to prove 100% order independence
    nodes.reverse();
    edges.reverse();
    let r2 = analyze_graph(&nodes, &edges, &cfg);

    assert_eq!(r1.modularity_q, r2.modularity_q);
    assert_eq!(r1.communities, r2.communities);
    assert_eq!(r1.god_nodes, r2.god_nodes);
    assert_eq!(r1.node_community, r2.node_community);

    assert!(
        r1.modularity_q > 0.30,
        "expected strong modularity Q > 0.30, got {}",
        r1.modularity_q
    );
    assert!(
        r1.community_count >= 3,
        "expected >= 3 clusters, got {}",
        r1.community_count
    );

    // Verify Leiden internal connectivity invariant: every community is 1 connected component
    let mut comm_members: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for (qn, cid) in &r1.node_community {
        comm_members.entry(cid.as_str()).or_default().insert(qn.as_str());
    }
    let mut adj: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for e in &edges {
        adj.entry(e.source_qn.as_str())
            .or_default()
            .push(e.target_qn.as_str());
        adj.entry(e.target_qn.as_str())
            .or_default()
            .push(e.source_qn.as_str());
    }
    for (cid, members) in comm_members {
        let start = *members.iter().next().unwrap();
        let mut seen = BTreeSet::new();
        let mut q = VecDeque::new();
        seen.insert(start);
        q.push_back(start);
        while let Some(u) = q.pop_front() {
            if let Some(nbs) = adj.get(u) {
                for &v in nbs {
                    if members.contains(v) && seen.insert(v) {
                        q.push_back(v);
                    }
                }
            }
        }
        assert_eq!(
            seen.len(),
            members.len(),
            "community {cid} is not internally connected"
        );
    }

    // Verify God Node identifies `src.api.hub_router` as top cross-community hub
    assert!(!r1.god_nodes.is_empty());
    assert_eq!(r1.god_nodes[0].qualified_name, "src.api.hub_router");
    assert!(r1.god_nodes[0].cross_community_edges >= 2);
    assert!(r1.god_nodes[0].loc >= 10);
    assert_eq!(r1.god_nodes[0].churn, 0);
    assert!(r1.god_nodes[0].loc_degree_churn > 0.0);

    // Verify LOC * (degree + churn) increases hub_score deterministically when churn rises
    let mut churn_map = BTreeMap::new();
    churn_map.insert("src/api/router.rs".to_string(), 12usize);
    let r_churn = pg_worktree::analyze_graph_with_churn(&nodes, &edges, &cfg, &churn_map);
    assert_eq!(r_churn.god_nodes[0].churn, 12);
    assert!(r_churn.god_nodes[0].loc_degree_churn > r1.god_nodes[0].loc_degree_churn);
    assert!(r_churn.god_nodes[0].hub_score > r1.god_nodes[0].hub_score);
    assert!(
        r1.edge_confidence_counts.get("EXTRACTED").copied().unwrap_or(0) > 0
            && r1.edge_confidence_counts.get("INFERRED").copied().unwrap_or(0) > 0
    );
}

#[test]
fn edge_confidence_classifies_extracted_vs_inferred_deterministically() {
    let (c1, s1) = classify_edge_confidence("IMPORTS", "static_import", "{}");
    assert_eq!(c1, EdgeConfidence::Extracted);
    assert!(s1 >= 0.9);

    let (c2, _) = classify_edge_confidence("CALLS", "static_ast_local", "{}");
    assert_eq!(c2, EdgeConfidence::Extracted);

    let (c3, _) = classify_edge_confidence("CALLS", "static_ast_unique", "{}");
    assert_eq!(c3, EdgeConfidence::Inferred);

    let (c4, _) = classify_edge_confidence("HTTP_CALLS", "http_match", "{}");
    assert_eq!(c4, EdgeConfidence::Inferred);

    let (c5, _) = classify_edge_confidence("READS_TABLE", "schema_ref", "{}");
    assert_eq!(c5, EdgeConfidence::Inferred);

    let (c6, _) = classify_edge_confidence(
        "SEMANTICALLY_RELATED",
        "rotsq4_semantic",
        r#"{"similarity":0.74}"#,
    );
    assert_eq!(c6, EdgeConfidence::Inferred);

    let (c7, _) = classify_edge_confidence("CALLS", "", r#"{"confidence":"EXTRACTED"}"#);
    assert_eq!(c7, EdgeConfidence::Extracted);
}

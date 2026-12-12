//! Pure-Rust deterministic Leiden community detection, God Node hub scoring,
//! and edge-confidence aggregation over merged Base+Delta overlays.

use crate::overlay::{OverlayEdge, OverlayNode, OverlayReader};
use crate::WorktreeError;
use pg_store::classify_edge_props;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::Path;
use std::process::Command;

/// Tuning parameters for deterministic Leiden clustering and God Node detection.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LeidenConfig {
    pub resolution: f64,
    pub max_iterations: usize,
    pub include_files: bool,
    pub min_god_degree: Option<usize>,
    pub max_god_nodes: usize,
}

impl Default for LeidenConfig {
    fn default() -> Self {
        Self {
            resolution: 1.0,
            max_iterations: 20,
            include_files: false,
            min_god_degree: None,
            max_god_nodes: 25,
        }
    }
}

/// Summary of one internally connected Leiden community.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CommunitySummary {
    pub id: String,
    pub label: String,
    pub member_count: usize,
    pub internal_edges: usize,
    pub external_edges: usize,
    pub cohesion: f64,
    pub top_members: Vec<String>,
}

/// Architectural hub / God Node summary ranked by composite hub score (`LOC * (degree + churn)`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GodNodeSummary {
    pub qualified_name: String,
    pub name: String,
    pub label: String,
    pub file_path: String,
    pub community_id: String,
    pub loc: usize,
    pub churn: usize,
    pub in_degree: usize,
    pub out_degree: usize,
    pub total_degree: usize,
    pub cross_community_edges: usize,
    pub betweenness_proxy: f64,
    pub loc_degree_churn: f64,
    pub hub_score: f64,
    pub risk_tier: String,
}

/// Complete deterministic analytics output for an overlay snapshot.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GraphAnalyticsReport {
    pub modularity_q: f64,
    pub community_count: usize,
    pub communities: Vec<CommunitySummary>,
    pub god_nodes: Vec<GodNodeSummary>,
    pub node_community: BTreeMap<String, String>,
    pub node_degrees: BTreeMap<String, usize>,
    pub edge_confidence_counts: BTreeMap<String, usize>,
}

fn edge_weight(edge_type: &str) -> f64 {
    match edge_type {
        "CALLS" | "IMPORTS" | "HTTP_CALLS" | "READS_TABLE" | "WRITES" | "TESTS" => 1.0,
        "SEMANTICALLY_RELATED" => 0.6,
        "MENTIONS" | "SUPERSEDES" => 0.4,
        "CONTAINS" => 0.15,
        _ => 0.5,
    }
}

fn round4(val: f64) -> f64 {
    (val * 10_000.0).round() / 10_000.0
}

#[derive(Clone)]
struct WeightedGraph {
    n: usize,
    adj: Vec<Vec<(usize, f64)>>,
    self_loops: Vec<f64>,
    node_weight: Vec<f64>,
    total_2m: f64,
}

impl WeightedGraph {
    fn from_edges(n: usize, raw_edges: &[(usize, usize, f64)], self_loops: Vec<f64>) -> Self {
        let mut adj_maps: Vec<BTreeMap<usize, f64>> = vec![BTreeMap::new(); n];
        let mut loops = self_loops;
        loops.resize(n, 0.0);

        for &(u, v, w) in raw_edges {
            if u >= n || v >= n || w <= 0.0 {
                continue;
            }
            if u == v {
                loops[u] += w;
            } else {
                *adj_maps[u].entry(v).or_insert(0.0) += w;
                *adj_maps[v].entry(u).or_insert(0.0) += w;
            }
        }

        let mut adj = Vec::with_capacity(n);
        let mut node_weight = vec![0.0; n];
        let mut total_2m = 0.0;

        for (u, map) in adj_maps.into_iter().enumerate() {
            let mut neighbors = Vec::with_capacity(map.len());
            let mut deg = loops[u];
            for (v, w) in map {
                deg += w;
                neighbors.push((v, w));
            }
            node_weight[u] = deg;
            total_2m += deg;
            adj.push(neighbors);
        }

        Self {
            n,
            adj,
            self_loops: loops,
            node_weight,
            total_2m,
        }
    }
}

/// Phase 1: Deterministic local moving maximizing modularity gain.
fn leiden_local_move(graph: &WeightedGraph, resolution: f64) -> (Vec<usize>, bool) {
    let n = graph.n;
    let mut comm: Vec<usize> = (0..n).collect();
    if n <= 1 || graph.total_2m <= 0.0 {
        return (comm, false);
    }

    let mut comm_weight = graph.node_weight.clone();
    let mut queue: VecDeque<usize> = (0..n).collect();
    let mut in_queue = vec![true; n];
    let mut any_moved = false;
    let mut steps = 0usize;
    let max_steps = n.saturating_mul(12).max(64);
    let inv_2m = 1.0 / graph.total_2m;

    while let Some(u) = queue.pop_front() {
        in_queue[u] = false;
        steps += 1;
        if steps > max_steps {
            break;
        }

        let k_u = graph.node_weight[u];
        if k_u <= 0.0 {
            continue;
        }
        let old_c = comm[u];
        comm_weight[old_c] -= k_u;

        let mut neighbor_comm_weights: BTreeMap<usize, f64> = BTreeMap::new();
        neighbor_comm_weights.insert(old_c, 0.0);
        for &(v, w) in &graph.adj[u] {
            let c_v = comm[v];
            *neighbor_comm_weights.entry(c_v).or_insert(0.0) += w;
        }

        let k_u_old = neighbor_comm_weights.get(&old_c).copied().unwrap_or(0.0);
        let sigma_old = comm_weight[old_c];
        let mut best_c = old_c;
        let mut best_gain = 0.0f64;

        for (cand_c, k_u_cand) in neighbor_comm_weights {
            if cand_c == old_c {
                continue;
            }
            let sigma_cand = comm_weight[cand_c];
            let gain = (k_u_cand - k_u_old) - resolution * k_u * (sigma_cand - sigma_old) * inv_2m;
            if gain > best_gain + 1e-9 || ((gain - best_gain).abs() <= 1e-9 && gain > 1e-9 && cand_c < best_c) {
                best_gain = gain;
                best_c = cand_c;
            }
        }

        comm[u] = best_c;
        comm_weight[best_c] += k_u;

        if best_c != old_c {
            any_moved = true;
            for &(v, _) in &graph.adj[u] {
                if comm[v] != best_c && !in_queue[v] {
                    in_queue[v] = true;
                    queue.push_back(v);
                }
            }
        }
    }

    (comm, any_moved)
}

/// Phase 2: Leiden Refinement — guarantees every community is strictly internally connected.
fn leiden_refine_connected(graph: &WeightedGraph, comm: &[usize]) -> (Vec<usize>, usize, bool) {
    let n = graph.n;
    let mut by_comm: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (u, &c) in comm.iter().enumerate() {
        by_comm.entry(c).or_default().push(u);
    }

    let mut refined = vec![0usize; n];
    let mut next_id = 0usize;
    let mut visited = vec![false; n];
    let mut split_occurred = false;

    for (_old_c, members) in by_comm {
        let mut member_set = vec![false; n];
        for &m in &members {
            member_set[m] = true;
        }
        let mut components_for_c = 0usize;
        for &start in &members {
            if visited[start] {
                continue;
            }
            components_for_c += 1;
            let assigned_id = next_id;
            next_id += 1;
            let mut q = VecDeque::new();
            visited[start] = true;
            refined[start] = assigned_id;
            q.push_back(start);

            while let Some(u) = q.pop_front() {
                for &(v, _) in &graph.adj[u] {
                    if member_set[v] && !visited[v] {
                        visited[v] = true;
                        refined[v] = assigned_id;
                        q.push_back(v);
                    }
                }
            }
        }
        if components_for_c > 1 {
            split_occurred = true;
        }
    }

    (refined, next_id, split_occurred)
}

/// Phase 3: Graph Aggregation onto refined super-nodes.
fn aggregate_graph(graph: &WeightedGraph, refined: &[usize], num_comms: usize) -> WeightedGraph {
    let mut super_loops = vec![0.0; num_comms];
    let mut super_edges: BTreeMap<(usize, usize), f64> = BTreeMap::new();

    for u in 0..graph.n {
        let cu = refined[u];
        super_loops[cu] += graph.self_loops[u];
        for &(v, w) in &graph.adj[u] {
            if u < v {
                let cv = refined[v];
                if cu == cv {
                    super_loops[cu] += 2.0 * w;
                } else {
                    let key = if cu < cv { (cu, cv) } else { (cv, cu) };
                    *super_edges.entry(key).or_insert(0.0) += w;
                }
            }
        }
    }

    let raw_edges: Vec<(usize, usize, f64)> = super_edges
        .into_iter()
        .map(|((a, b), w)| (a, b, w))
        .collect();
    WeightedGraph::from_edges(num_comms, &raw_edges, super_loops)
}

fn compute_modularity(graph: &WeightedGraph, comm: &[usize], resolution: f64) -> f64 {
    if graph.total_2m <= 0.0 || graph.n == 0 {
        return 0.0;
    }
    let mut internal_2x: BTreeMap<usize, f64> = BTreeMap::new();
    let mut total_c: BTreeMap<usize, f64> = BTreeMap::new();

    for u in 0..graph.n {
        let cu = comm[u];
        *total_c.entry(cu).or_insert(0.0) += graph.node_weight[u];
        *internal_2x.entry(cu).or_insert(0.0) += graph.self_loops[u];
        for &(v, w) in &graph.adj[u] {
            if comm[v] == cu {
                *internal_2x.entry(cu).or_insert(0.0) += w;
            }
        }
    }

    let inv_2m = 1.0 / graph.total_2m;
    let mut q = 0.0;
    for (c, sig_c) in total_c {
        let w_in_2x = internal_2x.get(&c).copied().unwrap_or(0.0);
        q += (w_in_2x * inv_2m) - resolution * (sig_c * inv_2m) * (sig_c * inv_2m);
    }
    round4(q)
}

fn dominant_community_label(members: &[&OverlayNode]) -> String {
    let mut prefix_counts: BTreeMap<String, usize> = BTreeMap::new();
    for node in members {
        let fp = node.file_path.as_str();
        let seg = fp
            .split('/')
            .find(|s| !s.is_empty() && *s != "src" && *s != "crates")
            .or_else(|| fp.split('/').next())
            .unwrap_or("core");
        if !seg.is_empty() {
            *prefix_counts.entry(seg.to_string()).or_insert(0) += 1;
        }
    }
    let top_prefix = prefix_counts
        .into_iter()
        .max_by(|(pa, ca), (pb, cb)| ca.cmp(cb).then_with(|| pb.cmp(pa)))
        .map(|(p, _)| p)
        .unwrap_or_else(|| "cluster".to_string());
    let anchor_name = members
        .first()
        .map(|m| m.name.as_str())
        .unwrap_or("root");
    format!("{top_prefix} ({anchor_name})")
}

/// Bounded deterministic shortest-path centrality proxy (`[0.0, 1.0]`).
fn compute_betweenness_proxy(n: usize, adj: &[Vec<(usize, f64)>], degs: &[usize]) -> Vec<f64> {
    if n <= 2 {
        return vec![0.0; n];
    }
    let mut ranked_sources: Vec<usize> = (0..n).collect();
    ranked_sources.sort_by(|&a, &b| degs[b].cmp(&degs[a]).then_with(|| a.cmp(&b)));
    let max_sources = 32usize.min(n);
    let mut sources: Vec<usize> = ranked_sources.into_iter().take(max_sources / 2 + 1).collect();
    let step = (n / max_sources.max(1)).max(1);
    for idx in (0..n).step_by(step) {
        if sources.len() >= max_sources {
            break;
        }
        if !sources.contains(&idx) {
            sources.push(idx);
        }
    }
    sources.sort_unstable();
    sources.dedup();

    let mut cb = vec![0.0f64; n];
    for &s in &sources {
        let mut stack = Vec::new();
        let mut pred: Vec<Vec<usize>> = vec![Vec::new(); n];
        let mut sigma = vec![0.0f64; n];
        let mut dist = vec![-1i64; n];
        sigma[s] = 1.0;
        dist[s] = 0;

        let mut q = VecDeque::new();
        q.push_back(s);

        while let Some(v) = q.pop_front() {
            stack.push(v);
            for &(w, _) in &adj[v] {
                if dist[w] < 0 {
                    dist[w] = dist[v] + 1;
                    q.push_back(w);
                }
                if dist[w] == dist[v] + 1 {
                    sigma[w] += sigma[v];
                    pred[w].push(v);
                }
            }
        }

        let mut delta = vec![0.0f64; n];
        while let Some(w) = stack.pop() {
            for &v in &pred[w] {
                if sigma[w] > 0.0 {
                    delta[v] += (sigma[v] / sigma[w]) * (1.0 + delta[w]);
                }
            }
            if w != s {
                cb[w] += delta[w];
            }
        }
    }

    let max_cb = cb.iter().copied().fold(0.0f64, f64::max);
    if max_cb > 0.0 {
        for v in &mut cb {
            *v = round4(*v / max_cb);
        }
    }
    cb
}

/// Computes bounded per-file commit churn (`git log --format= --name-only`) for a repository.
/// Returns an empty map safely on non-git directories or when git is unavailable.
pub fn compute_git_file_churn(repo_root: &Path, max_commits: usize) -> BTreeMap<String, usize> {
    let mut churn = BTreeMap::new();
    let limit = max_commits.clamp(1, 500).to_string();
    let Ok(out) = Command::new("git")
        .arg("-C")
        .arg(repo_root)
        .args(["log", "--format=", "--name-only", "-n", &limit])
        .output()
    else {
        return churn;
    };
    if !out.status.success() {
        return churn;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    for line in text.lines() {
        let trimmed = line.trim().replace('\\', "/");
        if !trimmed.is_empty() {
            *churn.entry(trimmed).or_insert(0) += 1;
        }
    }
    churn
}

/// Runs pure-Rust deterministic Leiden community detection, God Node hub scoring,
/// and edge confidence aggregation over pre-loaded nodes & edges without git churn.
pub fn analyze_graph(
    nodes: &[OverlayNode],
    edges: &[OverlayEdge],
    config: &LeidenConfig,
) -> GraphAnalyticsReport {
    analyze_graph_with_churn(nodes, edges, config, &BTreeMap::new())
}

/// Runs deterministic Leiden community detection and `LOC * (degree + churn)` God Node hub scoring.
pub fn analyze_graph_with_churn(
    nodes: &[OverlayNode],
    edges: &[OverlayEdge],
    config: &LeidenConfig,
    file_churn: &BTreeMap<String, usize>,
) -> GraphAnalyticsReport {
    let mut confidence_counts = BTreeMap::new();
    confidence_counts.insert("EXTRACTED".to_string(), 0usize);
    confidence_counts.insert("INFERRED".to_string(), 0usize);
    for edge in edges {
        let (conf, _) = classify_edge_props(&edge.edge_type, &edge.props_json);
        *confidence_counts
            .entry(conf.as_str().to_string())
            .or_insert(0) += 1;
    }

    let has_non_files = nodes.iter().any(|n| n.label != "File");
    let mut selected_nodes: Vec<&OverlayNode> = nodes
        .iter()
        .filter(|n| config.include_files || !has_non_files || n.label != "File")
        .collect();
    selected_nodes.sort_by(|a, b| a.qualified_name.cmp(&b.qualified_name));

    let n = selected_nodes.len();
    if n == 0 {
        return GraphAnalyticsReport {
            modularity_q: 0.0,
            community_count: 0,
            communities: Vec::new(),
            god_nodes: Vec::new(),
            node_community: BTreeMap::new(),
            node_degrees: BTreeMap::new(),
            edge_confidence_counts: confidence_counts,
        };
    }

    let mut qn_to_idx: BTreeMap<&str, usize> = BTreeMap::new();
    for (idx, node) in selected_nodes.iter().enumerate() {
        qn_to_idx.insert(node.qualified_name.as_str(), idx);
    }

    let mut sorted_edges: Vec<&OverlayEdge> = edges.iter().collect();
    sorted_edges.sort_by(|a, b| {
        (&a.source_qn, &a.target_qn, &a.edge_type, &a.local_name).cmp(&(
            &b.source_qn,
            &b.target_qn,
            &b.edge_type,
            &b.local_name,
        ))
    });

    let mut raw_weighted: Vec<(usize, usize, f64)> = Vec::new();
    let mut in_deg = vec![0usize; n];
    let mut out_deg = vec![0usize; n];
    let mut unique_undirected: BTreeSet<(usize, usize)> = BTreeSet::new();

    for edge in &sorted_edges {
        let (Some(&u), Some(&v)) = (
            qn_to_idx.get(edge.source_qn.as_str()),
            qn_to_idx.get(edge.target_qn.as_str()),
        ) else {
            continue;
        };
        if u == v {
            continue;
        }
        out_deg[u] += 1;
        in_deg[v] += 1;
        let pair = if u < v { (u, v) } else { (v, u) };
        unique_undirected.insert(pair);
        raw_weighted.push((u, v, edge_weight(&edge.edge_type)));
    }

    let base_graph = WeightedGraph::from_edges(n, &raw_weighted, vec![0.0; n]);
    let mut current_graph = base_graph.clone();
    let mut node_to_comm: Vec<usize> = (0..n).collect();
    let resolution = if config.resolution.is_finite() && config.resolution > 0.0 {
        config.resolution
    } else {
        1.0
    };
    let max_iters = config.max_iterations.clamp(1, 50);

    for _iter in 0..max_iters {
        let (moved_comm, any_moved) = leiden_local_move(&current_graph, resolution);
        let (refined, num_comms, split_occurred) =
            leiden_refine_connected(&current_graph, &moved_comm);

        for slot in &mut node_to_comm {
            *slot = refined[*slot];
        }

        if (!any_moved && !split_occurred) || num_comms >= current_graph.n {
            break;
        }
        current_graph = aggregate_graph(&current_graph, &refined, num_comms);
    }

    // Final connectivity refinement on the original base graph so internal connectivity invariant always holds.
    let (final_comm, _, _) = leiden_refine_connected(&base_graph, &node_to_comm);
    let modularity_q = compute_modularity(&base_graph, &final_comm, resolution);

    let mut raw_groups: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (idx, &c) in final_comm.iter().enumerate() {
        raw_groups.entry(c).or_default().push(idx);
    }

    // Canonicalize community IDs deterministically: largest first, then smallest member QN.
    let mut groups: Vec<Vec<usize>> = raw_groups.into_values().collect();
    for g in &mut groups {
        g.sort_unstable();
    }
    groups.sort_by(|a, b| {
        b.len().cmp(&a.len()).then_with(|| {
            let qa = selected_nodes[a[0]].qualified_name.as_str();
            let qb = selected_nodes[b[0]].qualified_name.as_str();
            qa.cmp(qb)
        })
    });

    let mut canonical_comm_of = vec![String::new(); n];
    let mut node_community = BTreeMap::new();
    for (rank, members) in groups.iter().enumerate() {
        let cid = format!("comm-{rank:02}");
        for &u in members {
            canonical_comm_of[u] = cid.clone();
            node_community.insert(selected_nodes[u].qualified_name.clone(), cid.clone());
        }
    }

    let mut internal_counts = vec![0usize; groups.len()];
    let mut external_counts = vec![0usize; groups.len()];
    let mut comm_rank_of = vec![0usize; n];
    for (rank, members) in groups.iter().enumerate() {
        for &u in members {
            comm_rank_of[u] = rank;
        }
    }
    let mut cross_comm_edges = vec![0usize; n];
    for &(u, v) in &unique_undirected {
        if comm_rank_of[u] == comm_rank_of[v] {
            internal_counts[comm_rank_of[u]] += 1;
        } else {
            external_counts[comm_rank_of[u]] += 1;
            external_counts[comm_rank_of[v]] += 1;
            cross_comm_edges[u] += 1;
            cross_comm_edges[v] += 1;
        }
    }

    let total_deg: Vec<usize> = (0..n).map(|i| in_deg[i] + out_deg[i]).collect();
    let mut node_degrees = BTreeMap::new();
    for (i, node) in selected_nodes.iter().enumerate() {
        node_degrees.insert(node.qualified_name.clone(), total_deg[i]);
    }

    let mut communities = Vec::with_capacity(groups.len());
    for (rank, members) in groups.iter().enumerate() {
        let cid = format!("comm-{rank:02}");
        let mut ranked_members = members.clone();
        ranked_members.sort_by(|&a, &b| {
            total_deg[b]
                .cmp(&total_deg[a])
                .then_with(|| selected_nodes[a].qualified_name.cmp(&selected_nodes[b].qualified_name))
        });
        let member_refs: Vec<&OverlayNode> = ranked_members
            .iter()
            .map(|&idx| selected_nodes[idx])
            .collect();
        let label = dominant_community_label(&member_refs);
        let top_members = member_refs
            .iter()
            .take(5)
            .map(|m| m.qualified_name.clone())
            .collect();
        let int_e = internal_counts[rank];
        let ext_e = external_counts[rank];
        let denom = int_e + ext_e;
        let cohesion = if denom == 0 {
            1.0
        } else {
            round4(int_e as f64 / denom as f64)
        };
        communities.push(CommunitySummary {
            id: cid,
            label,
            member_count: members.len(),
            internal_edges: int_e,
            external_edges: ext_e,
            cohesion,
            top_members,
        });
    }

    // Adaptive God Node threshold + composite hub score
    let mean_deg = total_deg.iter().sum::<usize>() as f64 / n as f64;
    let var_deg = total_deg
        .iter()
        .map(|&d| {
            let diff = d as f64 - mean_deg;
            diff * diff
        })
        .sum::<f64>()
        / n as f64;
    let stddev_deg = var_deg.sqrt();
    let default_threshold = ((mean_deg + 1.5 * stddev_deg).ceil() as usize).max(4);
    let threshold = config.min_god_degree.unwrap_or(default_threshold).max(1);

    let betweenness = compute_betweenness_proxy(n, &base_graph.adj, &total_deg);
    let mut god_nodes: Vec<GodNodeSummary> = Vec::new();
    for (i, node) in selected_nodes.iter().enumerate() {
        let deg = total_deg[i];
        let cross = cross_comm_edges[i];
        let qualifies = if config.min_god_degree.is_some() {
            deg >= threshold
        } else {
            deg >= threshold || (deg >= 3 && cross >= 2)
        };
        if !qualifies {
            continue;
        }
        let btw = betweenness[i];
        let loc = (node.end_line.saturating_sub(node.start_line).saturating_add(1)).max(1) as usize;
        let churn = file_churn.get(&node.file_path).copied().unwrap_or(0);
        let loc_degree_churn = round4((loc as f64).ln_1p() * (deg as f64 + churn as f64));
        let hub_score = round4(
            deg as f64 + 1.5 * cross as f64 + 10.0 * btw + 0.5 * loc_degree_churn,
        );
        let risk_tier = if deg >= threshold.saturating_mul(2) || cross >= 5 {
            "CRITICAL"
        } else if cross >= 2 || deg >= threshold.saturating_add(2) {
            "HIGH"
        } else {
            "MEDIUM"
        };
        god_nodes.push(GodNodeSummary {
            qualified_name: node.qualified_name.clone(),
            name: node.name.clone(),
            label: node.label.clone(),
            file_path: node.file_path.clone(),
            community_id: canonical_comm_of[i].clone(),
            loc,
            churn,
            in_degree: in_deg[i],
            out_degree: out_deg[i],
            total_degree: deg,
            cross_community_edges: cross,
            betweenness_proxy: btw,
            loc_degree_churn,
            hub_score,
            risk_tier: risk_tier.to_string(),
        });
    }

    god_nodes.sort_by(|a, b| {
        b.hub_score
            .total_cmp(&a.hub_score)
            .then_with(|| b.total_degree.cmp(&a.total_degree))
            .then_with(|| a.qualified_name.cmp(&b.qualified_name))
    });
    let filtered_gods: Vec<GodNodeSummary> = god_nodes
        .iter()
        .filter(|g| !is_harness_meta_path(&g.file_path) && !is_trivial_god_symbol(&g.name, g.loc))
        .cloned()
        .collect();
    if !filtered_gods.is_empty() {
        god_nodes = filtered_gods;
    }
    if config.max_god_nodes > 0 {
        god_nodes.truncate(config.max_god_nodes);
    }

    GraphAnalyticsReport {
        modularity_q,
        community_count: communities.len(),
        communities,
        god_nodes,
        node_community,
        node_degrees,
        edge_confidence_counts: confidence_counts,
    }
}

/// Canonical classifier separating internal agent/harness metadata trees from repository source code.
pub fn is_harness_meta_path(path: &str) -> bool {
    let p = path.trim_start_matches("./");
    p.starts_with(".iwish/")
        || p.starts_with(".agents/")
        || p.starts_with(".claude/")
        || p.starts_with(".cursor/")
        || p.starts_with(".codex/")
        || p.starts_with("skills/")
        || p.starts_with("specs/")
        || p.starts_with("agents/")
}

/// Canonical trivial accessor / boilerplate stub filter for God Node & community hotspot ranking.
pub fn is_trivial_god_symbol(name: &str, loc: usize) -> bool {
    loc < 10
        && matches!(
            name,
            "new"
                | "default"
                | "len"
                | "is_empty"
                | "fmt"
                | "from"
                | "into"
                | "as_str"
                | "clone"
                | "drop"
                | "ok"
                | "err"
                | "id"
                | "name"
                | "path"
        )
}

/// Single canonical layer classifier shared across JSON IR, HTML workbench, Markdown vault export, and MCP.
pub fn classify_layer_hint(label: &str, file_path: &str) -> &'static str {
    let fp = file_path.to_ascii_lowercase();
    if label == "Route"
        || fp.contains("/api/")
        || fp.contains("/routes/")
        || fp.contains("routes.")
        || fp.contains("router.")
        || fp.contains("handler")
    {
        "api"
    } else if label == "Table"
        || fp.contains("/db/")
        || fp.contains("/store/")
        || fp.contains("/models/")
        || fp.ends_with(".sql")
        || fp.ends_with(".prisma")
    {
        "data"
    } else if label == "ADR"
        || label == "Section"
        || fp.ends_with(".md")
        || fp.starts_with("specs/")
        || fp.starts_with("docs/")
    {
        "docs"
    } else if label == "Test"
        || fp.contains("/test")
        || fp.contains("tests/")
        || fp.contains("_test.")
        || fp.contains(".test.")
        || fp.contains(".spec.")
    {
        "test"
    } else if fp.contains("/ui/")
        || fp.contains("/components/")
        || fp.ends_with(".tsx")
        || fp.ends_with(".jsx")
        || fp.ends_with(".vue")
        || fp.ends_with(".svelte")
    {
        "ui"
    } else if fp.contains("/service/") || fp.contains("/services/") {
        "service"
    } else {
        "core"
    }
}

/// Runs deterministic Leiden community detection and God Node analysis over an [`OverlayReader`].
pub fn analyze_overlay(
    overlay: &OverlayReader,
    config: &LeidenConfig,
) -> Result<GraphAnalyticsReport, WorktreeError> {
    analyze_overlay_with_repo(overlay, None, config)
}

/// Runs deterministic Leiden + `LOC * (degree + churn)` God Node analysis using git churn when available.
pub fn analyze_overlay_with_repo(
    overlay: &OverlayReader,
    repo_root: Option<&Path>,
    config: &LeidenConfig,
) -> Result<GraphAnalyticsReport, WorktreeError> {
    let nodes = overlay.list_all_nodes()?;
    let edges = overlay.list_all_edges()?;
    let churn = repo_root
        .map(|root| compute_git_file_churn(root, 200))
        .unwrap_or_default();
    Ok(analyze_graph_with_churn(&nodes, &edges, config, &churn))
}

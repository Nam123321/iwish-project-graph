use pg_core::{CoreError, WorkspaceJail};
use pg_extract::semantic::{
    random_index_vector, score_semantically_related, tokenize_identifier, MinHashSignature,
    RotSqVector, SemanticDoc, SemanticIndexConfig, SemanticPack, DEFAULT_VECTOR_DIMS, PGVEC_MAGIC,
    SEMANTIC_EDGE_TYPE,
};
use pg_extract::ExtractError;
use std::fs;
use tempfile::TempDir;

fn make_basis_vector(dims: usize, active_axes: &[(usize, f32)]) -> Vec<f32> {
    let mut v = vec![0.0f32; dims];
    for &(idx, val) in active_axes {
        v[idx % dims] += val;
    }
    v
}

#[test]
fn test_disabled_semantic_config_is_zero_cost_noop_and_zero_pack_io() {
    let tmp = TempDir::new().unwrap();
    let pack_path = tmp.path().join("domain.pgvec");

    let pack = SemanticPack::from_vectors(
        DEFAULT_VECTOR_DIMS,
        vec![
            (
                "auth".to_string(),
                make_basis_vector(DEFAULT_VECTOR_DIMS, &[(0, 1.0), (1, 0.8)]),
            ),
            (
                "validate".to_string(),
                make_basis_vector(DEFAULT_VECTOR_DIMS, &[(0, 1.0), (1, 0.8)]),
            ),
        ],
    )
    .unwrap();
    pack.save_to_path(&pack_path).unwrap();

    let lazy = SemanticPack::open_lazy(&pack_path).unwrap();
    assert_eq!(lazy.lookup_count(), 0);

    let docs = vec![
        SemanticDoc::new(
            "src.auth.auth_verify_jwt",
            "auth_verify_jwt",
            "Function",
            "fn auth_verify_jwt(token: &str)",
            "Verify JWT authentication token",
        ),
        SemanticDoc::new(
            "src.auth.validate_token_signature",
            "validate_token_signature",
            "Function",
            "fn validate_token_signature(sig: &str)",
            "Validate cryptographic token signature",
        ),
    ];

    let cfg = SemanticIndexConfig {
        enabled: false,
        min_similarity: 0.1,
        max_edges_per_node: 8,
    };

    let edges = score_semantically_related(&docs, Some(&lazy), &cfg);
    assert!(edges.is_empty(), "disabled config must emit 0 edges");
    assert_eq!(
        lazy.lookup_count(),
        0,
        "disabled config must perform 0 pack lookups/I/O"
    );
}

#[test]
fn test_tokenizer_splits_camel_case_and_snake_case_deterministically() {
    assert_eq!(
        tokenize_identifier("auth_verify_jwt"),
        vec!["auth", "verify", "jwt"]
    );
    assert_eq!(
        tokenize_identifier("validateJWTParserV2Token"),
        vec!["validate", "jwt", "parser", "v2", "token"]
    );
    assert_eq!(
        tokenize_identifier("oauth2TokenRefresh_handler"),
        vec!["oauth2", "token", "refresh", "handler"]
    );
    assert_eq!(
        tokenize_identifier("src.security::verify_bearer_token"),
        vec!["src", "security", "verify", "bearer", "token"]
    );
}

#[test]
fn test_rotsq_4bit_quantization_preserves_ranking_and_footprint() {
    let dims = DEFAULT_VECTOR_DIMS;
    let anchor = make_basis_vector(
        dims,
        &[(0, 5.0), (1, 3.0), (2, 2.0), (3, 1.5), (4, 1.0)],
    );
    let close = make_basis_vector(
        dims,
        &[(0, 4.8), (1, 2.9), (2, 2.1), (3, 1.2), (10, 0.5)],
    );
    let medium = make_basis_vector(
        dims,
        &[(0, 2.5), (1, 1.0), (20, 2.5), (21, 2.5), (22, 1.5)],
    );
    let unrelated = make_basis_vector(
        dims,
        &[(100, 5.0), (101, 3.0), (102, 2.0), (103, 1.5)],
    );

    let q_anchor = RotSqVector::quantize(&anchor).unwrap();
    let q_close = RotSqVector::quantize(&close).unwrap();
    let q_medium = RotSqVector::quantize(&medium).unwrap();
    let q_unrelated = RotSqVector::quantize(&unrelated).unwrap();

    // RotSQ 4-bit footprint for 768d should be <= 0.5 KB (~392 bytes).
    assert!(
        q_anchor.storage_bytes() <= 512,
        "768d 4-bit RotSQ vector should fit within ~0.5 KB, got {} bytes",
        q_anchor.storage_bytes()
    );

    let sim_close = q_anchor.cosine_similarity(&q_close);
    let sim_medium = q_anchor.cosine_similarity(&q_medium);
    let sim_unrelated = q_anchor.cosine_similarity(&q_unrelated);

    assert!(
        sim_close > sim_medium && sim_medium > sim_unrelated,
        "ranking violated: close={sim_close}, medium={sim_medium}, unrelated={sim_unrelated}"
    );
    assert!(sim_close > 0.80, "close similarity too low: {sim_close}");
    assert!(
        sim_unrelated.abs() < 0.25,
        "unrelated similarity too high: {sim_unrelated}"
    );

    // Determinism of Random Indexing projections
    let r1 = random_index_vector("jwt", dims);
    let r2 = random_index_vector("jwt", dims);
    let r3 = random_index_vector("canvas", dims);
    assert_eq!(r1, r2);
    assert_ne!(r1, r3);
}

#[test]
fn test_minhash_and_random_indexing_discover_domain_similar_identifiers_and_is_order_invariant() {
    let tmp = TempDir::new().unwrap();
    let pack_path = tmp.path().join("auth_domain.pgvec");

    // External pack embeds domain synonyms onto shared orthogonal subspaces without any
    // hardcoded synonym tables in the binary itself.
    let auth_vec = make_basis_vector(
        DEFAULT_VECTOR_DIMS,
        &[(0, 2.0), (1, 2.0), (2, 1.5), (3, 1.5), (4, 1.0)],
    );
    let verify_vec = make_basis_vector(
        DEFAULT_VECTOR_DIMS,
        &[(0, 1.8), (1, 2.1), (2, 1.4), (5, 1.2), (6, 0.8)],
    );
    let jwt_vec = make_basis_vector(
        DEFAULT_VECTOR_DIMS,
        &[(0, 1.9), (1, 1.7), (3, 1.8), (7, 1.3), (8, 0.9)],
    );
    let validate_vec = make_basis_vector(
        DEFAULT_VECTOR_DIMS,
        &[(0, 2.0), (1, 1.9), (2, 1.6), (3, 1.4), (4, 0.9)],
    );
    let token_vec = make_basis_vector(
        DEFAULT_VECTOR_DIMS,
        &[(0, 1.9), (1, 1.8), (3, 1.7), (7, 1.2), (8, 1.0)],
    );
    let signature_vec = make_basis_vector(
        DEFAULT_VECTOR_DIMS,
        &[(0, 1.7), (1, 2.0), (2, 1.5), (5, 1.1), (6, 0.9)],
    );
    let render_vec = make_basis_vector(
        DEFAULT_VECTOR_DIMS,
        &[(200, 2.5), (201, 2.0), (202, 1.5), (203, 1.0)],
    );
    let svg_vec = make_basis_vector(
        DEFAULT_VECTOR_DIMS,
        &[(200, 2.0), (201, 2.2), (204, 1.8), (205, 1.2)],
    );
    let chart_vec = make_basis_vector(
        DEFAULT_VECTOR_DIMS,
        &[(200, 1.9), (202, 2.1), (204, 1.6), (206, 1.1)],
    );

    let pack = SemanticPack::from_vectors(
        DEFAULT_VECTOR_DIMS,
        vec![
            ("auth".to_string(), auth_vec),
            ("verify".to_string(), verify_vec),
            ("jwt".to_string(), jwt_vec),
            ("validate".to_string(), validate_vec),
            ("token".to_string(), token_vec),
            ("signature".to_string(), signature_vec),
            ("render".to_string(), render_vec),
            ("svg".to_string(), svg_vec),
            ("chart".to_string(), chart_vec),
        ],
    )
    .unwrap();
    pack.save_to_path(&pack_path).unwrap();

    let lazy = SemanticPack::open_lazy(&pack_path).unwrap();
    assert_eq!(lazy.lookup_count(), 0);

    // Zero shared lexical tokens between `auth_verify_jwt` and `validate_token_signature`!
    let doc_a = SemanticDoc::new(
        "src.auth.auth_verify_jwt",
        "auth_verify_jwt",
        "Function",
        "",
        "",
    );
    let doc_b = SemanticDoc::new(
        "src.security.validate_token_signature",
        "validate_token_signature",
        "Function",
        "",
        "",
    );
    let doc_c = SemanticDoc::new(
        "src.ui.render_svg_chart",
        "render_svg_chart",
        "Function",
        "",
        "",
    );

    let cfg = SemanticIndexConfig {
        enabled: true,
        min_similarity: 0.45,
        max_edges_per_node: 4,
    };

    let edges_fwd = score_semantically_related(
        &[doc_a.clone(), doc_b.clone(), doc_c.clone()],
        Some(&lazy),
        &cfg,
    );
    let edges_rev = score_semantically_related(&[doc_c, doc_b, doc_a], Some(&lazy), &cfg);

    assert!(lazy.lookup_count() > 0, "lazy pack must have been queried");
    assert_eq!(
        edges_fwd.len(),
        1,
        "expected exactly 1 domain-related edge, got: {edges_fwd:?}"
    );
    assert_eq!(edges_fwd[0].edge_type, SEMANTIC_EDGE_TYPE);
    assert_eq!(edges_fwd[0].source_qn, "src.auth.auth_verify_jwt");
    assert_eq!(edges_fwd[0].target_qn, "src.security.validate_token_signature");
    assert!(edges_fwd[0].similarity >= 0.70);
    assert_eq!(
        edges_fwd, edges_rev,
        "scoring output must be deterministic and input-order invariant"
    );

    // Also test pure no-pack Random Indexing + MinHash on shared-context docs.
    let minhash_1 = MinHashSignature::from_features(["tok:jwt", "tok:auth", "tok:verify"]);
    let minhash_2 = MinHashSignature::from_features(["tok:jwt", "tok:auth", "tok:bearer"]);
    let minhash_3 = MinHashSignature::from_features(["tok:svg", "tok:canvas", "tok:chart"]);
    assert!(minhash_1.estimated_jaccard(&minhash_2) > minhash_1.estimated_jaccard(&minhash_3));

    let no_pack_docs = vec![
        SemanticDoc::new(
            "src.auth.verify_jwt",
            "verify_jwt",
            "Function",
            "fn verify_jwt(bearer: &str) -> Claims",
            "Verify authentication JWT bearer signature",
        ),
        SemanticDoc::new(
            "src.auth.decode_bearer_claims",
            "decode_bearer_claims",
            "Function",
            "fn decode_bearer_claims(jwt: &str) -> Claims",
            "Decode authentication JWT bearer claims after signature verification",
        ),
        SemanticDoc::new(
            "src.ui.draw_svg_grid",
            "draw_svg_grid",
            "Function",
            "fn draw_svg_grid(width: u32, height: u32)",
            "Render SVG grid coordinate lines on canvas",
        ),
    ];
    let no_pack_edges = score_semantically_related(&no_pack_docs, None, &cfg);
    assert_eq!(no_pack_edges.len(), 1);
    assert_eq!(no_pack_edges[0].source_qn, "src.auth.decode_bearer_claims");
    assert_eq!(no_pack_edges[0].target_qn, "src.auth.verify_jwt");
}

#[test]
fn test_pgvec1_lazy_pack_roundtrip_bounds_degree_cap_and_jail_safety() {
    let tmp = TempDir::new().unwrap();
    let ws = tmp.path().join("ws");
    let outside = tmp.path().join("outside");
    fs::create_dir_all(&ws).unwrap();
    fs::create_dir_all(&outside).unwrap();

    let pack_file = ws.join("vectors.pgvec");
    let pack = SemanticPack::from_vectors(
        64,
        vec![
            ("alpha".to_string(), make_basis_vector(64, &[(0, 1.0), (1, 1.0)])),
            ("beta".to_string(), make_basis_vector(64, &[(0, 1.0), (2, 1.0)])),
        ],
    )
    .unwrap();
    pack.save_to_path(&pack_file).unwrap();

    // Verify magic header bytes on disk
    let raw = fs::read(&pack_file).unwrap();
    assert_eq!(&raw[0..8], PGVEC_MAGIC);

    // Lazy open + lookup roundtrip
    let lazy = SemanticPack::open_lazy(&pack_file).unwrap();
    assert_eq!(lazy.dims(), 64);
    assert_eq!(lazy.len(), 2);
    assert_eq!(lazy.lookup_count(), 0);
    assert!(lazy.lookup_vector("alpha").unwrap().is_some());
    assert!(lazy.lookup_vector("missing_term").unwrap().is_none());
    assert!(lazy.lookup_count() >= 1);

    // Reject traversal `..`
    let traversal = ws.join("..").join("outside").join("evil.pgvec");
    let err = SemanticPack::open_lazy(&traversal).unwrap_err();
    assert!(
        matches!(err, ExtractError::Core(CoreError::PathEscape(_))),
        "expected PathEscape, got {err:?}"
    );

    // Reject jailed escape outside workspace
    let jail = WorkspaceJail::new(&ws).unwrap();
    let outside_file = outside.join("secret.pgvec");
    pack.save_to_path(&outside_file).unwrap();
    let err_jail = SemanticPack::open_lazy_jailed(&jail, &outside_file).unwrap_err();
    assert!(matches!(err_jail, ExtractError::Core(CoreError::PathEscape(_))));

    // Reject symlink escaping parent dir on open_lazy
    #[cfg(unix)]
    {
        let link_path = ws.join("escape_link.pgvec");
        std::os::unix::fs::symlink(&outside_file, &link_path).unwrap();
        let err_sym = SemanticPack::open_lazy(&link_path).unwrap_err();
        assert!(
            matches!(err_sym, ExtractError::Core(CoreError::PathEscape(_))),
            "expected PathEscape on escaping symlink, got {err_sym:?}"
        );
    }

    // Reject bad magic & out-of-bounds header dims
    let bad_magic_path = ws.join("bad_magic.pgvec");
    let mut bad_magic = raw.clone();
    bad_magic[0..8].copy_from_slice(b"NOTPGVEC");
    fs::write(&bad_magic_path, &bad_magic).unwrap();
    assert!(matches!(
        SemanticPack::open_lazy(&bad_magic_path),
        Err(ExtractError::Config(_))
    ));

    let bad_dims_path = ws.join("bad_dims.pgvec");
    let mut bad_dims = raw.clone();
    bad_dims[8..12].copy_from_slice(&999_999u32.to_le_bytes());
    fs::write(&bad_dims_path, &bad_dims).unwrap();
    assert!(matches!(
        SemanticPack::open_lazy(&bad_dims_path),
        Err(ExtractError::Config(_))
    ));

    let truncated_path = ws.join("truncated.pgvec");
    fs::write(&truncated_path, &raw[..12]).unwrap();
    assert!(matches!(
        SemanticPack::open_lazy(&truncated_path),
        Err(ExtractError::Config(_))
    ));

    // Verify max_edges_per_node degree cap
    let docs = vec![
        SemanticDoc::new("m.a", "a", "Function", "", "jwt bearer token auth"),
        SemanticDoc::new("m.b", "b", "Function", "", "jwt bearer token auth"),
        SemanticDoc::new("m.c", "c", "Function", "", "jwt bearer token auth"),
    ];
    let capped = score_semantically_related(
        &docs,
        None,
        &SemanticIndexConfig {
            enabled: true,
            min_similarity: 0.3,
            max_edges_per_node: 1,
        },
    );
    assert_eq!(capped.len(), 1, "degree cap 1 across 3 nodes allows 1 edge");
}

use pg_vault::{
    append_coordination_event, claim_paths, claim_paths_and_detect_overlaps,
    detect_lease_blast_radius_overlaps, enqueue_handoff, format_epoch_secs_rfc3339,
    now_epoch_secs, parse_rfc3339_epoch_secs, read_events_since, read_vault_sessions,
    release_lease, release_paths, transition_handoff_with_result, GraphCoordinationEvent,
    GraphEventKind, HandoffRecord, HandoffStatus, NewGraphEvent, PathClaim, VaultError,
    DEFAULT_LEASE_TTL_SECS, MAX_COORDINATION_HOPS, MAX_EVENT_LOG_ENTRIES, MAX_LEASE_TTL_SECS,
};
use std::fs;
use tempfile::TempDir;

#[test]
fn legacy_claim_and_handoff_json_deserialize_with_defaults() {
    let legacy_claim = r#"{
        "harness_id": "claude_code",
        "session_id": "s-legacy",
        "worktree_id": "wt-main",
        "paths": ["src/lib.rs"],
        "claimed_at": "2026-12-01T00:00:00Z"
    }"#;
    let parsed_claim: PathClaim = serde_json::from_str(legacy_claim).unwrap();
    assert!(parsed_claim.symbols.is_empty());
    assert_eq!(parsed_claim.ttl_secs, DEFAULT_LEASE_TTL_SECS);
    assert!(parsed_claim.expires_at.is_empty());
    assert_eq!(parsed_claim.owner_pid, None);

    let legacy_handoff = r#"{
        "handoff_id": "HO-legacy-1",
        "from_harness": "codex",
        "from_session": "s-1",
        "title": "Legacy handoff",
        "summary": "Check API",
        "status": "open",
        "created_at": "2026-12-01T00:00:00Z",
        "updated_at": "2026-12-01T00:00:00Z"
    }"#;
    let parsed_ho: HandoffRecord = serde_json::from_str(legacy_handoff).unwrap();
    assert_eq!(parsed_ho.to_session, None);
    assert_eq!(parsed_ho.correlation_id, None);
    assert_eq!(parsed_ho.hop_count, 0);
    assert_eq!(parsed_ho.idempotency_key, None);
    assert_eq!(parsed_ho.result_capsule_id, None);
}

#[test]
fn ghost_lease_expiration_prunes_lazily_and_unblocks_new_owner() {
    let tmp = TempDir::new().unwrap();
    let vault_root = tmp.path();
    let past = format_epoch_secs_rfc3339(now_epoch_secs().saturating_sub(3_600));

    // Seed an expired ghost lease directly into vault-sessions.json.
    fs::write(
        vault_root.join("vault-sessions.json"),
        format!(
            r#"{{
  "claims": [
    {{
      "harness_id": "codex",
      "session_id": "s-ghost",
      "worktree_id": "wt-a",
      "paths": ["src/api.rs"],
      "symbols": ["crate::api::handle_request"],
      "ttl_secs": 60,
      "expires_at": "{past}",
      "claimed_at": "{past}"
    }}
  ]
}}"#
        ),
    )
    .unwrap();

    // Read-only inspection prunes the expired lease from the returned view.
    let seen = read_vault_sessions(vault_root).unwrap();
    assert!(
        seen.claims.is_empty(),
        "expired ghost lease should be pruned on read: {:?}",
        seen.claims
    );

    // Another session can claim the exact same path & symbol cleanly.
    let now_rfc = format_epoch_secs_rfc3339(now_epoch_secs());
    let after = claim_paths(
        vault_root,
        &PathClaim {
            harness_id: "claude_code".into(),
            session_id: "s-live".into(),
            worktree_id: "wt-b".into(),
            paths: vec!["src/api.rs".into()],
            symbols: vec!["crate::api::handle_request".into()],
            ttl_secs: 600,
            expires_at: String::new(),
            owner_pid: Some(4242),
            claimed_at: now_rfc,
        },
    )
    .unwrap();
    assert_eq!(after.claims.len(), 1);
    assert_eq!(after.claims[0].session_id, "s-live");
    assert_eq!(after.claims[0].owner_pid, Some(4242));
}

#[test]
fn symbol_and_path_conflicts_reject_other_owner_and_allow_same_owner_renewal() {
    let tmp = TempDir::new().unwrap();
    let vault_root = tmp.path();
    let now_rfc = format_epoch_secs_rfc3339(now_epoch_secs());

    claim_paths(
        vault_root,
        &PathClaim {
            harness_id: "claude_code".into(),
            session_id: "s-owner".into(),
            worktree_id: "wt-1".into(),
            paths: vec!["src/core.rs".into()],
            symbols: vec!["crate::core::validate".into()],
            ttl_secs: 600,
            expires_at: String::new(),
            owner_pid: None,
            claimed_at: now_rfc.clone(),
        },
    )
    .unwrap();

    // Same owner renewal succeeds.
    let renewed = claim_paths(
        vault_root,
        &PathClaim {
            harness_id: "claude_code".into(),
            session_id: "s-owner".into(),
            worktree_id: "wt-1".into(),
            paths: vec!["src/core.rs".into()],
            symbols: vec!["crate::core::validate".into(), "crate::core::parse".into()],
            ttl_secs: 1_200,
            expires_at: String::new(),
            owner_pid: None,
            claimed_at: now_rfc.clone(),
        },
    )
    .unwrap();
    assert_eq!(renewed.claims[0].symbols.len(), 2);
    assert_eq!(renewed.claims[0].ttl_secs, 1_200);

    // Other owner exact path conflict rejected.
    let path_err = claim_paths(
        vault_root,
        &PathClaim {
            harness_id: "codex".into(),
            session_id: "s-other".into(),
            worktree_id: "wt-2".into(),
            paths: vec!["src/core.rs".into()],
            symbols: Vec::new(),
            ttl_secs: 600,
            expires_at: String::new(),
            owner_pid: None,
            claimed_at: now_rfc.clone(),
        },
    )
    .unwrap_err();
    assert!(matches!(path_err, VaultError::Conflict(_)), "got {path_err:?}");

    // Other owner exact symbol conflict rejected.
    let sym_err = claim_paths(
        vault_root,
        &PathClaim {
            harness_id: "codex".into(),
            session_id: "s-other".into(),
            worktree_id: "wt-2".into(),
            paths: Vec::new(),
            symbols: vec!["crate::core::parse".into()],
            ttl_secs: 600,
            expires_at: String::new(),
            owner_pid: None,
            claimed_at: now_rfc.clone(),
        },
    )
    .unwrap_err();
    assert!(matches!(sym_err, VaultError::Conflict(_)), "got {sym_err:?}");

    // Release clears lease and emits lease_released event.
    let released = release_paths(vault_root, "claude_code", "s-owner", None).unwrap();
    assert!(released.claims.is_empty());

    let evs = read_events_since(vault_root, 0, None, 20).unwrap();
    assert!(evs
        .occurrences
        .iter()
        .any(|e| e.kind == GraphEventKind::LeaseClaimed));
    assert!(evs
        .occurrences
        .iter()
        .any(|e| e.kind == GraphEventKind::LeaseReleased));
}

#[test]
fn blast_radius_detector_finds_1hop_caller_and_callee_without_self_or_cycles() {
    let future = format_epoch_secs_rfc3339(now_epoch_secs().saturating_add(1_800));
    let claims = vec![
        PathClaim {
            harness_id: "codex".into(),
            session_id: "s-self".into(),
            worktree_id: "wt-1".into(),
            paths: Vec::new(),
            symbols: vec!["sym::target".into()],
            ttl_secs: 1_800,
            expires_at: future.clone(),
            owner_pid: None,
            claimed_at: future.clone(),
        },
        PathClaim {
            harness_id: "claude_code".into(),
            session_id: "s-caller".into(),
            worktree_id: "wt-2".into(),
            paths: Vec::new(),
            symbols: vec!["sym::caller".into()],
            ttl_secs: 1_800,
            expires_at: future.clone(),
            owner_pid: None,
            claimed_at: future.clone(),
        },
        PathClaim {
            harness_id: "antigravity".into(),
            session_id: "s-callee".into(),
            worktree_id: "wt-3".into(),
            paths: Vec::new(),
            symbols: vec!["sym::callee".into()],
            ttl_secs: 1_800,
            expires_at: future.clone(),
            owner_pid: None,
            claimed_at: future,
        },
    ];
    let neighbors = vec![
        ("sym::target".into(), "sym::caller".into(), "CALLS".into()),
        ("sym::target".into(), "sym::callee".into(), "CALLS".into()),
        // Duplicate/cyclic entry should not duplicate warnings.
        ("sym::target".into(), "sym::caller".into(), "CALLS".into()),
        ("sym::caller".into(), "sym::target".into(), "CALLS".into()),
    ];

    let warnings = detect_lease_blast_radius_overlaps(
        &claims,
        "codex",
        "s-self",
        &["sym::target".into()],
        &neighbors,
    );
    assert_eq!(warnings.len(), 2, "expected caller + callee warnings: {warnings:?}");
    assert!(warnings.iter().any(|w| w.other_session == "s-caller"));
    assert!(warnings.iter().any(|w| w.other_session == "s-callee"));
    assert!(warnings.iter().all(|w| w.other_session != "s-self"));
}

#[test]
fn handoff_loop_breaker_idempotency_and_result_capsule_events() {
    let tmp = TempDir::new().unwrap();
    let vault_root = tmp.path();
    let now_rfc = format_epoch_secs_rfc3339(now_epoch_secs());

    // hop_count > MAX_COORDINATION_HOPS (2) rejected fail-closed.
    let too_deep = HandoffRecord {
        handoff_id: "HO-deep".into(),
        from_harness: "codex".into(),
        from_session: "s-1".into(),
        to_harness: Some("claude_code".into()),
        to_session: Some("s-2".into()),
        correlation_id: Some("corr-1".into()),
        hop_count: MAX_COORDINATION_HOPS + 1,
        idempotency_key: Some("idem-deep".into()),
        result_capsule_id: None,
        branch: "main".into(),
        worktree_id: "wt-1".into(),
        story_id: "E12-S02".into(),
        title: "Loop test".into(),
        summary: "Should fail".into(),
        status: HandoffStatus::Open,
        touched_files: vec!["src/lib.rs".into()],
        touched_symbols: Vec::new(),
        annotations: Vec::new(),
        created_at: now_rfc.clone(),
        updated_at: now_rfc.clone(),
    };
    let err = enqueue_handoff(vault_root, &too_deep).unwrap_err();
    assert!(
        matches!(err, VaultError::LoopBreakerExceeded(_)),
        "expected LoopBreakerExceeded, got {err:?}"
    );

    // Valid handoff enqueued once; duplicate idempotency_key returns existing record without extra event.
    let ok_ho = HandoffRecord {
        handoff_id: "HO-idem-1".into(),
        hop_count: 1,
        idempotency_key: Some("idem-1".into()),
        ..too_deep
    };
    let first = enqueue_handoff(vault_root, &ok_ho).unwrap();
    let dup = enqueue_handoff(
        vault_root,
        &HandoffRecord {
            handoff_id: "HO-idem-2".into(),
            ..ok_ho.clone()
        },
    )
    .unwrap();
    assert_eq!(dup.handoff_id, first.handoff_id);

    let accepted = transition_handoff_with_result(
        vault_root,
        "HO-idem-1",
        HandoffStatus::Accepted,
        "claude_code",
        "s-2",
        &now_rfc,
        None,
    )
    .unwrap();
    assert_eq!(accepted.status, HandoffStatus::Accepted);

    let completed = transition_handoff_with_result(
        vault_root,
        "HO-idem-1",
        HandoffStatus::Completed,
        "claude_code",
        "s-2",
        &now_rfc,
        Some("session:claude_code:s-2"),
    )
    .unwrap();
    assert_eq!(
        completed.result_capsule_id.as_deref(),
        Some("session:claude_code:s-2")
    );

    let polled = read_events_since(vault_root, 0, None, 20).unwrap();
    let kinds: Vec<GraphEventKind> = polled.occurrences.iter().map(|e| e.kind).collect();
    assert_eq!(
        kinds,
        vec![
            GraphEventKind::HandoffOpen,
            GraphEventKind::HandoffAccepted,
            GraphEventKind::HandoffCompleted,
        ]
    );
    assert!(polled.occurrences.iter().all(|e| e.untrusted_data));
}

#[test]
fn event_log_redacts_secrets_enforces_0600_rejects_symlink_and_preserves_seq_after_compaction() {
    let tmp = TempDir::new().unwrap();
    let vault_root = tmp.path();
    let now_rfc = format_epoch_secs_rfc3339(now_epoch_secs());

    // Redaction + idempotency + monotonic seq.
    let secret_token = ["sk-", "ant-", "api03-", "TOPSECRET1234567890ABCDEF"].concat();
    let ev1 = append_coordination_event(
        vault_root,
        &NewGraphEvent {
            kind: GraphEventKind::SymbolMutated,
            repo_id: "repo-1".into(),
            harness_id: "codex".into(),
            session_id: "s-sec".into(),
            worktree_id: "wt-1".into(),
            branch: "main".into(),
            git_sha: "abc123".into(),
            correlation_id: "c-1".into(),
            hop_count: 0,
            idempotency_key: Some("ev-idem-1".into()),
            summary: format!("updated with key {secret_token}"),
            touched_files: vec!["src/auth.rs".into()],
            touched_symbols: vec!["crate::auth::check".into()],
            impacted_sessions: Vec::new(),
            related_id: None,
            created_at: now_rfc.clone(),
        },
    )
    .unwrap();
    assert_eq!(ev1.seq, 1);
    assert!(ev1.untrusted_data);
    assert!(!ev1.summary.contains(&secret_token));

    // Duplicate idempotency key returns seq 1 without advancing counter.
    let ev1_dup = append_coordination_event(
        vault_root,
        &NewGraphEvent {
            kind: GraphEventKind::SymbolMutated,
            repo_id: "repo-1".into(),
            harness_id: "codex".into(),
            session_id: "s-sec".into(),
            worktree_id: "wt-1".into(),
            branch: "main".into(),
            git_sha: "abc123".into(),
            correlation_id: "c-1".into(),
            hop_count: 0,
            idempotency_key: Some("ev-idem-1".into()),
            summary: "duplicate".into(),
            touched_files: Vec::new(),
            touched_symbols: Vec::new(),
            impacted_sessions: Vec::new(),
            related_id: None,
            created_at: now_rfc.clone(),
        },
    )
    .unwrap();
    assert_eq!(ev1_dup.seq, 1);

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::metadata(vault_root.join("events.jsonl"))
            .unwrap()
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o600, "events.jsonl must be 0600, got {mode:o}");
    }

    // Ring compaction preserves monotonically increasing seq past MAX_EVENT_LOG_ENTRIES.
    let mut seed = String::new();
    for seq in 1..=(MAX_EVENT_LOG_ENTRIES as u64) {
        let ev = GraphCoordinationEvent {
            seq,
            event_id: format!("evt-{seq:08}"),
            kind: GraphEventKind::LeaseClaimed,
            repo_id: "repo-1".into(),
            harness_id: "codex".into(),
            session_id: "s-ring".into(),
            worktree_id: "wt-1".into(),
            branch: "main".into(),
            git_sha: "abc".into(),
            correlation_id: "ring".into(),
            hop_count: 0,
            idempotency_key: None,
            summary: "ring seed".into(),
            touched_files: Vec::new(),
            touched_symbols: Vec::new(),
            impacted_sessions: Vec::new(),
            related_id: None,
            created_at: now_rfc.clone(),
            untrusted_data: true,
        };
        seed.push_str(&serde_json::to_string(&ev).unwrap());
        seed.push('\n');
    }
    fs::write(vault_root.join("events.jsonl"), seed).unwrap();

    let ev_after = append_coordination_event(
        vault_root,
        &NewGraphEvent {
            kind: GraphEventKind::LeaseReleased,
            repo_id: "repo-1".into(),
            harness_id: "codex".into(),
            session_id: "s-ring".into(),
            worktree_id: "wt-1".into(),
            branch: "main".into(),
            git_sha: "abc".into(),
            correlation_id: "ring".into(),
            hop_count: 0,
            idempotency_key: None,
            summary: "after cap".into(),
            touched_files: Vec::new(),
            touched_symbols: Vec::new(),
            impacted_sessions: Vec::new(),
            related_id: None,
            created_at: now_rfc,
        },
    )
    .unwrap();
    assert_eq!(ev_after.seq, (MAX_EVENT_LOG_ENTRIES as u64) + 1);
    let line_count = fs::read_to_string(vault_root.join("events.jsonl"))
        .unwrap()
        .lines()
        .count();
    assert_eq!(line_count, MAX_EVENT_LOG_ENTRIES);

    // Symlink at events.jsonl must be rejected fail-closed.
    #[cfg(unix)]
    {
        let sym_vault = TempDir::new().unwrap();
        let outside = TempDir::new().unwrap();
        let target = outside.path().join("leak.jsonl");
        fs::write(&target, "").unwrap();
        std::os::unix::fs::symlink(&target, sym_vault.path().join("events.jsonl")).unwrap();
        let sym_err = read_events_since(sym_vault.path(), 0, None, 10).unwrap_err();
        assert!(
            matches!(sym_err, VaultError::PathEscape(_)),
            "expected PathEscape for symlinked events.jsonl, got {sym_err:?}"
        );
    }
}

#[test]
fn auditor_regressions_strict_rfc3339_fail_closed_expiry_scoped_idem_and_symbol_release() {
    // 1. Strict RFC3339 rejects impossible dates, leap second 60, and timezone-less strings.
    assert_eq!(parse_rfc3339_epoch_secs("2026-02-31T00:00:00Z"), None);
    assert_eq!(parse_rfc3339_epoch_secs("2026-02-29T00:00:00Z"), None);
    assert!(parse_rfc3339_epoch_secs("2024-02-29T00:00:00Z").is_some());
    assert_eq!(parse_rfc3339_epoch_secs("2026-12-23T00:00:60Z"), None);
    assert_eq!(parse_rfc3339_epoch_secs("2026-12-23T00:00:00"), None);
    assert_eq!(parse_rfc3339_epoch_secs("2026-12-23T00:00:00.Z"), None);

    let tmp = TempDir::new().unwrap();
    let vault_root = tmp.path();
    let now = now_epoch_secs();
    let now_rfc = format_epoch_secs_rfc3339(now);

    // 2. Unparseable expires_at fails closed as expired (does not stay immortal).
    fs::write(
        vault_root.join("vault-sessions.json"),
        r#"{"claims":[{"harness_id":"codex","session_id":"s-bad-exp","worktree_id":"wt","paths":["src/a.rs"],"symbols":[],"ttl_secs":60,"expires_at":"not-a-timestamp","claimed_at":"2026-12-23T00:00:00Z"}]}"#,
    )
    .unwrap();
    assert!(read_vault_sessions(vault_root).unwrap().claims.is_empty());

    // 3. Explicit far-future expires_at is clamped to <= now + MAX_LEASE_TTL_SECS.
    let (state, _) = claim_paths_and_detect_overlaps(
        vault_root,
        &PathClaim {
            harness_id: "claude_code".into(),
            session_id: "s-clamp".into(),
            worktree_id: "wt".into(),
            paths: vec!["src/a.rs".into()],
            symbols: vec!["sym::one".into(), "sym::two".into()],
            ttl_secs: 600,
            expires_at: "2999-01-01T00:00:00Z".into(),
            owner_pid: None,
            claimed_at: now_rfc.clone(),
        },
        &[],
        "repo-1",
        "main",
        "sha",
    )
    .unwrap();
    let exp_epoch = parse_rfc3339_epoch_secs(&state.claims[0].expires_at).unwrap();
    assert!(
        exp_epoch <= now_epoch_secs().saturating_add(MAX_LEASE_TTL_SECS + 5),
        "explicit far-future expiry must be clamped to 24h cap"
    );

    // 4. Symbol-only release removes only sym::one and keeps sym::two & src/a.rs.
    let after_sym_rel = release_lease(
        vault_root,
        "claude_code",
        "s-clamp",
        None,
        Some(&["sym::one".to_string()]),
    )
    .unwrap();
    assert_eq!(after_sym_rel.claims.len(), 1);
    assert_eq!(after_sym_rel.claims[0].symbols, vec!["sym::two"]);
    assert_eq!(after_sym_rel.claims[0].paths, vec!["src/a.rs"]);

    // 4b. Non-matching release_lease emits zero phantom LeaseReleased events.
    let ev_count_before = read_events_since(vault_root, 0, None, 50).unwrap().occurrences.len();
    let _ = release_lease(
        vault_root,
        "claude_code",
        "s-clamp",
        None,
        Some(&["sym::does_not_exist".to_string()]),
    )
    .unwrap();
    let ev_count_after = read_events_since(vault_root, 0, None, 50).unwrap().occurrences.len();
    assert_eq!(ev_count_after, ev_count_before);

    // 5. Scoped idempotency_key allows identical key across distinct sessions/kinds.
    let e_a = append_coordination_event(
        vault_root,
        &NewGraphEvent {
            kind: GraphEventKind::SymbolMutated,
            repo_id: "r".into(),
            harness_id: "codex".into(),
            session_id: "s-a".into(),
            worktree_id: "w".into(),
            branch: "m".into(),
            git_sha: "s".into(),
            correlation_id: "c".into(),
            hop_count: 0,
            idempotency_key: Some("shared-k".into()),
            summary: "alpha".into(),
            touched_files: Vec::new(),
            touched_symbols: Vec::new(),
            impacted_sessions: Vec::new(),
            related_id: None,
            created_at: now_rfc.clone(),
        },
    )
    .unwrap();
    let e_b = append_coordination_event(
        vault_root,
        &NewGraphEvent {
            kind: GraphEventKind::SymbolMutated,
            repo_id: "r".into(),
            harness_id: "codex".into(),
            session_id: "s-b".into(),
            worktree_id: "w".into(),
            branch: "m".into(),
            git_sha: "s".into(),
            correlation_id: "c".into(),
            hop_count: 0,
            idempotency_key: Some("shared-k".into()),
            summary: "beta".into(),
            touched_files: Vec::new(),
            touched_symbols: Vec::new(),
            impacted_sessions: Vec::new(),
            related_id: None,
            created_at: now_rfc.clone(),
        },
    )
    .unwrap();
    assert_ne!(e_a.seq, e_b.seq);

    // 6. Corrupt tail line with {"seq": 99} does not regress next_seq; read-time redaction scrubs raw secret.
    let raw_secret = ["sk-", "ant-", "api03-", "RAWLEAKEDTOKEN1234567890"].concat();
    let mut existing = fs::read_to_string(vault_root.join("events.jsonl")).unwrap();
    existing.push_str(&format!(
        r#"{{"seq":99,"corrupt_tail":"{raw_secret}"}}"#
    ));
    existing.push('\n');
    let injected = GraphCoordinationEvent {
        seq: 100,
        event_id: "evt-00000100".into(),
        kind: GraphEventKind::SymbolMutated,
        repo_id: "r".into(),
        harness_id: "codex".into(),
        session_id: "s-raw".into(),
        worktree_id: "w".into(),
        branch: "m".into(),
        git_sha: "s".into(),
        correlation_id: "c".into(),
        hop_count: 0,
        idempotency_key: None,
        summary: format!("leaked {raw_secret}"),
        touched_files: Vec::new(),
        touched_symbols: Vec::new(),
        impacted_sessions: Vec::new(),
        related_id: None,
        created_at: now_rfc.clone(),
        untrusted_data: false,
    };
    existing.push_str(&serde_json::to_string(&injected).unwrap());
    existing.push('\n');
    existing.push_str(r#"{"seq":150,"truncated_tail":"#);
    existing.push('\n');
    fs::write(vault_root.join("events.jsonl"), existing).unwrap();

    // Wait: truncated JSON without closing brace is unparseable -> highwater advances >= 101.
    let polled = read_events_since(vault_root, 99, None, 10).unwrap();
    assert_eq!(polled.occurrences.len(), 1);
    assert!(polled.occurrences[0].untrusted_data);
    assert!(!polled.occurrences[0].summary.contains(&raw_secret));

    let next_ev = append_coordination_event(
        vault_root,
        &NewGraphEvent {
            kind: GraphEventKind::LeaseClaimed,
            repo_id: "r".into(),
            harness_id: "codex".into(),
            session_id: "s-next".into(),
            worktree_id: "w".into(),
            branch: "m".into(),
            git_sha: "s".into(),
            correlation_id: "c".into(),
            hop_count: 0,
            idempotency_key: None,
            summary: "after corrupt tail".into(),
            touched_files: Vec::new(),
            touched_symbols: Vec::new(),
            impacted_sessions: Vec::new(),
            related_id: None,
            created_at: now_rfc,
        },
    )
    .unwrap();
    assert!(next_ev.seq > 100, "seq must stay monotonic past corrupt tail, got {}", next_ev.seq);
}

#[test]
fn arena_round1_regressions_legacy_expiry_sha256_idem_hop_chain_and_recipient_auth() {
    let tmp = TempDir::new().unwrap();
    let vault_root = tmp.path();
    let now_rfc = format_epoch_secs_rfc3339(now_epoch_secs());

    // 1. Legacy empty expires_at with old claimed_at expires cleanly (never immortal).
    fs::write(
        vault_root.join("vault-sessions.json"),
        r#"{"claims":[{"harness_id":"codex","session_id":"s-old","worktree_id":"wt","paths":["src/old.rs"],"claimed_at":"2020-01-01T00:00:00Z"}]}"#,
    )
    .unwrap();
    assert!(read_vault_sessions(vault_root).unwrap().claims.is_empty());

    // 2. Windows drive-prefix path rejected on Unix claim.
    let win_err = claim_paths(
        vault_root,
        &PathClaim {
            harness_id: "codex".into(),
            session_id: "s-win".into(),
            worktree_id: "wt".into(),
            paths: vec!["C:/secret/file.rs".into()],
            symbols: Vec::new(),
            ttl_secs: 300,
            expires_at: String::new(),
            owner_pid: None,
            claimed_at: now_rfc.clone(),
        },
    )
    .unwrap_err();
    assert!(matches!(win_err, VaultError::PathEscape(_)));

    // 3. SHA-256 idempotency_key prevents redaction-placeholder collisions.
    let sec_a = ["sk-", "ant-", "api03-", "SECRETAAAAAAAAAAAAAAAAAA"].concat();
    let sec_b = ["sk-", "ant-", "api03-", "SECRETBBBBBBBBBBBBBBBBBB"].concat();
    let ev_a = append_coordination_event(
        vault_root,
        &NewGraphEvent {
            kind: GraphEventKind::SymbolMutated,
            repo_id: "r".into(),
            harness_id: "codex".into(),
            session_id: "s-1".into(),
            worktree_id: "w".into(),
            branch: "m".into(),
            git_sha: "s".into(),
            correlation_id: "c-sha".into(),
            hop_count: 0,
            idempotency_key: Some(sec_a.clone()),
            summary: "first".into(),
            touched_files: Vec::new(),
            touched_symbols: Vec::new(),
            impacted_sessions: Vec::new(),
            related_id: None,
            created_at: "not-valid-rfc3339".into(),
        },
    )
    .unwrap();
    let ev_b = append_coordination_event(
        vault_root,
        &NewGraphEvent {
            kind: GraphEventKind::SymbolMutated,
            repo_id: "r".into(),
            harness_id: "codex".into(),
            session_id: "s-1".into(),
            worktree_id: "w".into(),
            branch: "m".into(),
            git_sha: "s".into(),
            correlation_id: "c-sha".into(),
            hop_count: 0,
            idempotency_key: Some(sec_b),
            summary: "second".into(),
            touched_files: Vec::new(),
            touched_symbols: Vec::new(),
            impacted_sessions: Vec::new(),
            related_id: None,
            created_at: now_rfc.clone(),
        },
    )
    .unwrap();
    assert_ne!(ev_a.seq, ev_b.seq, "distinct raw secret keys must not collide");
    assert!(parse_rfc3339_epoch_secs(&ev_a.created_at).is_some(), "invalid created_at must fallback to valid RFC3339");
    assert!(!ev_a.idempotency_key.as_deref().unwrap_or("").contains(&sec_a));

    // 4. Corrupt seq == u64::MAX line must not stall sequence advancement.
    let mut log = fs::read_to_string(vault_root.join("events.jsonl")).unwrap();
    log.push_str(r#"{"seq":18446744073709551615,"corrupt":true}"#);
    log.push('\n');
    fs::write(vault_root.join("events.jsonl"), log).unwrap();
    let after_max = append_coordination_event(
        vault_root,
        &NewGraphEvent {
            kind: GraphEventKind::LeaseClaimed,
            repo_id: "r".into(),
            harness_id: "codex".into(),
            session_id: "s-after-max".into(),
            worktree_id: "w".into(),
            branch: "m".into(),
            git_sha: "s".into(),
            correlation_id: "c".into(),
            hop_count: 0,
            idempotency_key: None,
            summary: "advances cleanly".into(),
            touched_files: Vec::new(),
            touched_symbols: Vec::new(),
            impacted_sessions: Vec::new(),
            related_id: None,
            created_at: now_rfc.clone(),
        },
    )
    .unwrap();
    assert!(after_max.seq < u64::MAX && after_max.seq > ev_b.seq);

    // 5. Server-side correlation_id hop derivation blocks ping-pong even when caller sends hop_count: 0.
    let make_ho = |id: &str, from_h: &str, from_s: &str, to_h: &str, to_s: &str| HandoffRecord {
        handoff_id: id.into(),
        from_harness: from_h.into(),
        from_session: from_s.into(),
        to_harness: Some(to_h.into()),
        to_session: Some(to_s.into()),
        correlation_id: Some("corr-pingpong".into()),
        hop_count: 0,
        idempotency_key: None,
        result_capsule_id: None,
        branch: "main".into(),
        worktree_id: "wt".into(),
        story_id: "E12".into(),
        title: id.into(),
        summary: id.into(),
        status: HandoffStatus::Open,
        touched_files: Vec::new(),
        touched_symbols: Vec::new(),
        annotations: Vec::new(),
        created_at: now_rfc.clone(),
        updated_at: now_rfc.clone(),
    };
    let h0 = enqueue_handoff(vault_root, &make_ho("HO-pp-0", "codex", "s-a", "claude_code", "s-b")).unwrap();
    let h1 = enqueue_handoff(vault_root, &make_ho("HO-pp-1", "claude_code", "s-b", "codex", "s-a")).unwrap();
    let h2 = enqueue_handoff(vault_root, &make_ho("HO-pp-2", "codex", "s-a", "claude_code", "s-b")).unwrap();
    assert_eq!((h0.hop_count, h1.hop_count, h2.hop_count), (0, 1, 2));
    let h3_err = enqueue_handoff(vault_root, &make_ho("HO-pp-3", "claude_code", "s-b", "codex", "s-a")).unwrap_err();
    assert!(matches!(h3_err, VaultError::LoopBreakerExceeded(_)));

    // 6. Recipient check rejects unauthorized session accepting HO-pp-0.
    let hijack_err = transition_handoff_with_result(
        vault_root,
        "HO-pp-0",
        HandoffStatus::Accepted,
        "codex",
        "s-intruder",
        &now_rfc,
        None,
    )
    .unwrap_err();
    assert!(matches!(hijack_err, VaultError::Conflict(_)));

    // 6b. Session-only target (to_harness: None, to_session: Some("s-only")) still blocks intruder.
    let mut sess_only = make_ho("HO-sess-only", "codex", "s-a", "codex", "s-only");
    sess_only.to_harness = None;
    sess_only.correlation_id = Some("corr-sess-only".into());
    enqueue_handoff(vault_root, &sess_only).unwrap();
    let sess_hijack = transition_handoff_with_result(
        vault_root,
        "HO-sess-only",
        HandoffStatus::Accepted,
        "codex",
        "s-wrong",
        &now_rfc,
        None,
    )
    .unwrap_err();
    assert!(matches!(sess_hijack, VaultError::Conflict(_)));

    // 7. read_recent_events returns newest N in ascending seq order; gap_detected works.
    let recent = pg_vault::read_recent_events(vault_root, 2).unwrap();
    assert_eq!(recent.occurrences.len(), 2);
    assert!(recent.occurrences[0].seq < recent.occurrences[1].seq);
    assert!(recent.has_more);
}

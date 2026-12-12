# Reference: Workspace-Jailed Session Recall Rubric (`recall`)

## 1. Strict Single-Workspace Jail (`BS-10` Isolation)
- NEVER read or synthesize transcripts belonging to another repository or sibling worktree.
- Always route transcript discovery through `CognitiveTraceEngine.recall_topic_sessions()`, which enforces `_transcript_matches_workspace_strict()` and redacts all secrets (`redact_secrets`) before returning snippets.

## 2. Chronological Pickup Template (`pstack/recall` + `session-pickup`)
1. **Topic Timeline (Oldest -> Newest):** Dated milestones with commit SHAs and receipt paths.
2. **Locked Decisions & Rejected Paths:** Prevent repeating previously discarded approaches.
3. **Current State & Open Items:** Verified against HEAD (`git status` / `ROADMAP.md`), not stale transcript claims.
4. **Immediate Pickup Action:** Exact command or file to open next.

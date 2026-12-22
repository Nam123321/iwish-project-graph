# Reference: Iteration Boundary Hooks (`before.sh` & `after.sh`) for `/optimize-loop`

Optional executable shell hooks run cleanly at iteration boundaries without polluting core loop state:

- **Lookup order:** `.iwish/hooks/loop/<loop_id>/{before,after}.sh`, falling back to `.iwish/hooks/loop/{before,after}.sh`.
- **Security rules:** Regular file inside `project_root` (symlinks rejected), executable bit (`chmod +x`) required (non-executable files are skipped safely), `15s` timeout.
- **Protocol:** Receives 1 JSON line on `stdin` (`event`, `loop_id`, `iteration`, `stall_streak`, `baseline_score`, `best_score`, `attack_the_premise_required`); may emit JSON on `stdout` (`{"steer_message": "...", "idea_rotation_hint": "..."}`).

## Anti-Thrash & Idea Rotation Example (`before.sh`)

```bash
#!/usr/bin/env bash
set -eu
payload="$(cat)"
python3 - "$payload" <<'PY'
import json, sys
d = json.loads(sys.argv[1])
streak = int(d.get("stall_streak", 0))
if streak >= 2:
    print(json.dumps({
        "steer_message": f"Anti-thrash alert: stall_streak={streak}. State the shared premise and test a structurally different optimization lever.",
        "idea_rotation_hint": "Switch variable: algorithm/caching -> I/O batching -> allocation elimination."
    }))
PY
```

## Persistent Retrospective Logging Example (`after.sh`)

```bash
#!/usr/bin/env bash
set -eu
cat >> .iwish/state/scratch/loop-after-events.jsonl
```

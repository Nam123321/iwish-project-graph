# Console Lifecycle & Port Isolation Reference

- **Start Daemon:** `iwish console start` allocates a collision-free loopback port via `PortManager`, boots the background HTTP server, verifies `/health`, and prints `console_url` (`http://127.0.0.1:<port>/#token=...`). Re-running on an active workspace returns `reused: true` with the live URL.
- **Inspect State:** `iwish console status` checks PID liveliness + loopback `/health` and cleans stale `.iwish/state/console-server.json` state when stopped.
- **Stop & Release Port:** `iwish console stop` sends `SIGTERM` and releases `iwish-console` from `.iwish/state/ports.json` and `~/.iwish/global-ports.json`.
- **Static Export:** `iwish console export` writes the offline `.iwish/state/console-snapshot.html` bundle.

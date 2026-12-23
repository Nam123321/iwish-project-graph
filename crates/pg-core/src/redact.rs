use regex::{Captures, Regex};
use std::sync::LazyLock;

static SECRET_PATTERNS: LazyLock<Vec<(Regex, &'static str)>> = LazyLock::new(|| {
    vec![
        (
            Regex::new(r"(?is)-----BEGIN [A-Z0-9 ]*PRIVATE KEY-----.*?-----END [A-Z0-9 ]*PRIVATE KEY-----").expect("valid regex"),
            "[REDACTED_PRIVATE_KEY]",
        ),
        // URL embedded credentials MUST run before email redaction so `scheme://user:pass@host`
        // is scrubbed as a URL credential rather than partially matched as an email address.
        (
            Regex::new(r#"(?i)([A-Za-z][A-Za-z0-9+.\-]*(?::[A-Za-z][A-Za-z0-9+.\-]*)?://)[^/\s:@'"]+:[^/\s@'"]+@"#).expect("valid regex"),
            "${1}[REDACTED_CREDENTIAL]@",
        ),
        (
            Regex::new(r"(?i)(authorization\s*[:=]\s*bearer\s+)[A-Za-z0-9._\-+/=]+").expect("valid regex"),
            "${1}[REDACTED_TOKEN]",
        ),
        (
            Regex::new(r"(?i)(authorization\s*[:=]\s*basic\s+)[A-Za-z0-9+/=]+").expect("valid regex"),
            "${1}[REDACTED_TOKEN]",
        ),
        (
            Regex::new(r"(?i)((?:cookie|set-cookie|x-api-key)\s*[:=]\s*)[^\r\n]+").expect("valid regex"),
            "${1}[REDACTED_CREDENTIAL]",
        ),
        (
            Regex::new(r"\b(sk-[A-Za-z0-9_\-]{16,}|ghp_[A-Za-z0-9]{20,}|gho_[A-Za-z0-9]{20,}|AIza[0-9A-Za-z\-_]{25,}|AKIA[0-9A-Z]{16}|glpat-[A-Za-z0-9_\-]{16,}|xox[baprs]-[A-Za-z0-9\-]{10,}|rk_live_[A-Za-z0-9]{16,}|sk_live_[A-Za-z0-9]{16,}|sq0[a-z]{3}-[A-Za-z0-9_\-]{16,}|github_pat_[A-Za-z0-9_]{20,}|npm_[A-Za-z0-9]{20,})\b").expect("valid regex"),
            "[REDACTED_KEY]",
        ),
        (
            Regex::new(r"\beyJ[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_-]{10,}\b").expect("valid regex"),
            "[REDACTED_JWT]",
        ),
        (
            Regex::new(r"/Users/[^/\s'\x22`<>]+").expect("valid regex"),
            "/Users/[REDACTED_USER]",
        ),
        (
            Regex::new(r"/home/[^/\s'\x22`<>]+").expect("valid regex"),
            "/home/[REDACTED_USER]",
        ),
        (
            Regex::new(r"C:\\Users\\[^\\\s'\x22`<>]+").expect("valid regex"),
            "C:\\Users\\[REDACTED_USER]",
        ),
    ]
});

static KV_SECRET_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?i)(["']?\b(?:password|passwd|pass|pwd|secret|token|credential|dsn|client[-_]?secret|webhook[-_]?secret|api[-_]?key|apikey|access[-_]?token|refresh[-_]?token|private[-_]?key|secret[-_]?key|auth[-_]?token|signing[-_]?secret|session[-_]?secret|bearer[-_]?token|database[-_]?url|db[-_]?password)\b["']?\s*[:=]\s*)(\[REDACTED[A-Z0-9_]*\]|"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])*'|[^\s,;\r\n}\]]+)"#,
    )
    .expect("valid regex")
});

static ENV_SECRET_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?im)^(\s*(?:export\s+)?[A-Za-z][A-Za-z0-9_]*(?:SECRET|TOKEN|KEY|PASSWORD|PASSWD|PASS|CREDENTIAL|DSN|AUTH)[A-Za-z0-9_]*\s*=\s*)("(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])*'|[^\r\n#]+)"#,
    )
    .expect("valid regex")
});

static EMAIL_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b[A-Za-z0-9._%+\-]+@[A-Za-z0-9.\-]+\.[A-Za-z]{2,}\b").expect("valid regex")
});

static PRIVATE_IP_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"\b(?:10\.(?:(?:25[0-5]|2[0-4]\d|1\d\d|[1-9]?\d)\.){2}(?:25[0-5]|2[0-4]\d|1\d\d|[1-9]?\d)|172\.(?:1[6-9]|2\d|3[01])\.(?:25[0-5]|2[0-4]\d|1\d\d|[1-9]?\d)\.(?:25[0-5]|2[0-4]\d|1\d\d|[1-9]?\d)|192\.168\.(?:25[0-5]|2[0-4]\d|1\d\d|[1-9]?\d)\.(?:25[0-5]|2[0-4]\d|1\d\d|[1-9]?\d)|100\.(?:6[4-9]|[7-9]\d|1[01]\d|12[0-7])\.(?:25[0-5]|2[0-4]\d|1\d\d|[1-9]?\d)\.(?:25[0-5]|2[0-4]\d|1\d\d|[1-9]?\d))\b",
    )
    .expect("valid regex")
});

fn is_placeholder_value(raw: &str) -> bool {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed == "\"\"" || trimmed == "''" {
        return true;
    }
    let unquoted = trimmed
        .strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .or_else(|| trimmed.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')))
        .unwrap_or(trimmed);
    if unquoted.is_empty() || unquoted.starts_with("[REDACTED") {
        return true;
    }
    matches!(unquoted.to_ascii_lowercase().as_str(), "null" | "true" | "false")
}

fn scrub_kv_and_env_secrets(input: &str) -> String {
    let after_kv = KV_SECRET_RE.replace_all(input, |caps: &Captures<'_>| {
        let prefix = &caps[1];
        let raw_val = &caps[2];
        if is_placeholder_value(raw_val) {
            return caps[0].to_string();
        }
        if raw_val.starts_with('"') && raw_val.ends_with('"') && raw_val.len() >= 2 {
            format!("{prefix}\"[REDACTED_SECRET]\"")
        } else if raw_val.starts_with('\'') && raw_val.ends_with('\'') && raw_val.len() >= 2 {
            format!("{prefix}'[REDACTED_SECRET]'")
        } else {
            format!("{prefix}[REDACTED_SECRET]")
        }
    });

    ENV_SECRET_RE
        .replace_all(&after_kv, |caps: &Captures<'_>| {
            let prefix = &caps[1];
            let raw_val = &caps[2];
            if is_placeholder_value(raw_val) {
                return caps[0].to_string();
            }
            let trimmed_end = raw_val.trim_end();
            let trailing_ws = &raw_val[trimmed_end.len()..];
            format!("{prefix}[REDACTED_SECRET]{trailing_ws}")
        })
        .into_owned()
}

/// Computes base-2 Shannon entropy (bits/char) across a byte slice.
fn shannon_entropy(s: &str) -> f64 {
    if s.is_empty() {
        return 0.0;
    }
    let mut counts = [0usize; 256];
    let bytes = s.as_bytes();
    for &b in bytes {
        counts[b as usize] += 1;
    }
    let len = bytes.len() as f64;
    let mut entropy = 0.0;
    for &c in &counts {
        if c > 0 {
            let p = c as f64 / len;
            entropy -= p * p.log2();
        }
    }
    entropy
}

fn looks_like_file_path(tok: &str) -> bool {
    if tok.starts_with("./") || tok.starts_with("../") || tok.starts_with('/') {
        return true;
    }
    const PATH_EXTENSIONS: &[&str] = &[
        ".rs", ".ts", ".tsx", ".js", ".jsx", ".py", ".go", ".md", ".json", ".yaml", ".yml",
        ".toml", ".html", ".css", ".sql", ".txt", ".lock", ".sh",
    ];
    let lower = tok.to_ascii_lowercase();
    if PATH_EXTENSIONS.iter().any(|ext| lower.ends_with(ext)) {
        return true;
    }
    let segments: Vec<&str> = tok.split('/').filter(|s| !s.is_empty()).collect();
    if segments.len() >= 2 && !tok.ends_with('=') {
        let lower_segs = segments
            .iter()
            .filter(|s| s.chars().all(|c| !c.is_ascii_uppercase()))
            .count();
        if lower_segs * 4 >= segments.len() * 3 {
            return true;
        }
        let alpha_total = tok.chars().filter(|c| c.is_ascii_alphabetic()).count();
        let upper_total = tok.chars().filter(|c| c.is_ascii_uppercase()).count();
        if alpha_total > 0 && upper_total * 10 < alpha_total {
            return true;
        }
    }
    false
}

fn looks_like_high_entropy_secret(tok: &str, preceded_by_rel_prefix: bool) -> bool {
    if tok.len() < 24 || tok.starts_with("[REDACTED") || tok.starts_with("http") {
        return false;
    }
    // Preserve pure hex hashes (SHA-256 / git SHAs / UUID-like hex) and dotted QNs without secret delimiters.
    if tok.chars().all(|c| c.is_ascii_hexdigit() || c == '-') {
        return false;
    }
    if tok.contains('\\') {
        return false;
    }
    let has_upper = tok.chars().any(|c| c.is_ascii_uppercase());
    let has_lower = tok.chars().any(|c| c.is_ascii_lowercase());
    let has_digit = tok.chars().any(|c| c.is_ascii_digit());
    if tok.contains('/') {
        if preceded_by_rel_prefix || looks_like_file_path(tok) {
            return false;
        }
        let has_padding = tok.ends_with('=');
        let mixed_uld = has_upper && has_lower && has_digit;
        let padded_mix = has_padding && ((has_upper && has_lower) || has_digit);
        if !(mixed_uld || padded_mix) {
            return false;
        }
        return shannon_entropy(tok) >= 4.3;
    }
    let has_symbol = tok.chars().any(|c| matches!(c, '-' | '_' | '+' | '='));
    let class_count =
        usize::from(has_upper) + usize::from(has_lower) + usize::from(has_digit) + usize::from(has_symbol);
    // Require mixed digits/symbols + letters (class_count >= 3 and digit present) so PascalCase symbols aren't flagged.
    if class_count < 3 || !has_digit {
        return false;
    }
    shannon_entropy(tok) >= 4.2
}

fn scrub_high_entropy_tokens(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let bytes = input.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        let Some(ch) = input[i..].chars().next() else {
            break;
        };
        if ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '+' | '/') {
            let start = i;
            let mut end = i;
            while end < bytes.len() {
                let Some(c) = input[end..].chars().next() else {
                    break;
                };
                if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '+' | '.' | '/') {
                    end += c.len_utf8();
                } else {
                    break;
                }
            }
            // Allow trailing base64 '=' padding to be absorbed as part of the secret token.
            while end < bytes.len() && bytes[end] == b'=' {
                end += 1;
            }
            let preceded_by_rel_prefix =
                input[..start].ends_with("./") || input[..start].ends_with("../");
            let tok = &input[start..end];
            // Strip a leading '/' for entropy evaluation when it isn't actually a file path
            // (e.g. `tok=/AbCdEf1234567890GhIjKlMnOpQr` or `/9j/4AAQSkZJRgABAQAAAQABAAD`).
            let is_non_path_slash_tok = tok.starts_with('/') && !looks_like_file_path_strict(tok);
            let eval_tok = if is_non_path_slash_tok {
                tok.trim_start_matches('/')
            } else {
                tok
            };
            let should_redact = if is_non_path_slash_tok && !preceded_by_rel_prefix {
                looks_like_high_entropy_secret(eval_tok, false)
                    || (tok.contains('/')
                        && eval_tok.len() >= 24
                        && tok.chars().any(|c| c.is_ascii_uppercase())
                        && tok.chars().any(|c| c.is_ascii_lowercase())
                        && tok.chars().any(|c| c.is_ascii_digit())
                        && shannon_entropy(tok) >= 4.3)
            } else {
                looks_like_high_entropy_secret(tok, preceded_by_rel_prefix)
            };
            if should_redact {
                out.push_str("[REDACTED_HIGH_ENTROPY]");
            } else {
                out.push_str(tok);
            }
            i = end;
        } else {
            out.push(ch);
            i += ch.len_utf8();
        }
    }
    out
}

fn looks_like_file_path_strict(tok: &str) -> bool {
    const PATH_EXTENSIONS: &[&str] = &[
        ".rs", ".ts", ".tsx", ".js", ".jsx", ".py", ".go", ".md", ".json", ".yaml", ".yml",
        ".toml", ".html", ".css", ".sql", ".txt", ".lock", ".sh",
    ];
    let lower = tok.to_ascii_lowercase();
    if PATH_EXTENSIONS.iter().any(|ext| lower.ends_with(ext)) {
        return true;
    }
    let segments: Vec<&str> = tok.split('/').filter(|s| !s.is_empty()).collect();
    if segments.len() >= 2 && !tok.ends_with('=') {
        let lower_segs = segments
            .iter()
            .filter(|s| s.chars().all(|c| !c.is_ascii_uppercase()))
            .count();
        if lower_segs * 4 >= segments.len() * 3 {
            return true;
        }
        let alpha_total = tok.chars().filter(|c| c.is_ascii_alphabetic()).count();
        let upper_total = tok.chars().filter(|c| c.is_ascii_uppercase()).count();
        if alpha_total > 0 && upper_total * 10 < alpha_total {
            return true;
        }
    }
    false
}

/// Scrubs credentials, URL userinfo, bearer/basic/provider API keys, JSON/YAML/KV and `.env`
/// secrets, high-entropy opaque/base64 tokens, JWTs, PEM blocks, emails, private RFC1918/Tailscale
/// IPs, and local workstation `$HOME` usernames before any snippet or Vault note is persisted or returned.
pub fn redact_secrets_and_paths(input: &str) -> String {
    let mut out = input.to_string();
    for (re, replacement) in SECRET_PATTERNS.iter() {
        out = re.replace_all(&out, *replacement).into_owned();
    }
    out = scrub_kv_and_env_secrets(&out);
    out = EMAIL_RE.replace_all(&out, "[REDACTED_EMAIL]").into_owned();
    out = PRIVATE_IP_RE.replace_all(&out, "[REDACTED_IP]").into_owned();
    scrub_high_entropy_tokens(&out)
}

#[cfg(test)]
mod tests {
    use super::redact_secrets_and_paths;

    #[test]
    fn redacts_url_embedded_credentials_before_email_regex() {
        let samples = [
            ("https://alice:hunter2@api.example.com/v1", "https://[REDACTED_CREDENTIAL]@api.example.com/v1"),
            ("postgres://admin:s3cr3t@db.internal:5432/app", "postgres://[REDACTED_CREDENTIAL]@db.internal:5432/app"),
            ("postgresql://usr:p:a:s:s@host.local/db", "postgresql://[REDACTED_CREDENTIAL]@host.local/db"),
            ("mongodb+srv://root:pass99@cluster0.example.net/prod", "mongodb+srv://[REDACTED_CREDENTIAL]@cluster0.example.net/prod"),
            ("redis://default:tok123@cache.local:6379/0", "redis://[REDACTED_CREDENTIAL]@cache.local:6379/0"),
            ("mysql://u:p@127.0.0.1:3306/db", "mysql://[REDACTED_CREDENTIAL]@127.0.0.1:3306/db"),
            ("amqp://guest:guest@broker.local:5672/", "amqp://[REDACTED_CREDENTIAL]@broker.local:5672/"),
            ("ftp://bob:pw@files.example.com/pub", "ftp://[REDACTED_CREDENTIAL]@files.example.com/pub"),
            ("ssh://git:tok@git.example.com/repo", "ssh://[REDACTED_CREDENTIAL]@git.example.com/repo"),
        ];
        for (input, expected) in samples {
            let out = redact_secrets_and_paths(input);
            assert_eq!(out, expected, "input={input}");
            assert!(!out.contains("[REDACTED_EMAIL]"), "URL misclassified as email: {out}");
        }
    }

    #[test]
    fn redacts_basic_auth_and_provider_tokens() {
        let basic = format!("Authorization: Basic {}", "YWxpY2U6c2VjcmV0");
        assert_eq!(redact_secrets_and_paths(&basic), "Authorization: Basic [REDACTED_TOKEN]");

        let tokens = [
            format!("glpat-{}", "aBcDeFgHiJkLmNoP1234"),
            format!("xoxb-{}", "1234567890-abcdef"),
            format!("xoxp-{}", "1234567890-abcdef"),
            format!("rk_live_{}", "1234567890abcdef"),
            format!("sk_live_{}", "1234567890abcdef"),
            format!("sq0atp-{}", "AbCdEfGhIjKlMnOp1234"),
            format!("github_pat_{}", "1234567890abcdefghij12"),
            format!("npm_{}", "1234567890abcdefghij12"),
        ];
        for tok in tokens {
            let out = redact_secrets_and_paths(&format!("tok={tok}"));
            assert_eq!(out, "tok=[REDACTED_KEY]", "leaked provider token: {tok}");
        }
    }

    #[test]
    fn redacts_kv_json_yaml_and_env_secrets_without_clobbering_placeholders() {
        let input = concat!(
            r#"{"password": "my-secret-pw", "client_secret": "cs-val-9", "api_key": "", "webhook_secret": null}"#,
            "\n",
            "db_password: 'yaml-pw'\n",
            "signing_secret: true\n",
            "access_token: false\n",
            "refresh_token: [REDACTED_TOKEN]\n",
            "database_url=postgres://u:p@db.example.com/app\n",
            "export STRIPE_API_KEY=customrawvalue123 # inline comment\n",
            "APP_AUTH_TOKEN=[REDACTED_SECRET]\n",
        );
        let out = redact_secrets_and_paths(input);
        assert!(out.contains(r#""password": "[REDACTED_SECRET]""#), "{out}");
        assert!(out.contains(r#""client_secret": "[REDACTED_SECRET]""#), "{out}");
        assert!(out.contains(r#""api_key": """#), "{out}");
        assert!(out.contains(r#""webhook_secret": null"#), "{out}");
        assert!(out.contains("db_password: '[REDACTED_SECRET]'"), "{out}");
        assert!(out.contains("signing_secret: true"), "{out}");
        assert!(out.contains("access_token: false"), "{out}");
        assert!(out.contains("refresh_token: [REDACTED_TOKEN]"), "{out}");
        assert!(out.contains("database_url=[REDACTED_SECRET]"), "{out}");
        assert!(out.contains("export STRIPE_API_KEY=[REDACTED_SECRET] # inline comment"), "{out}");
        assert!(out.contains("APP_AUTH_TOKEN=[REDACTED_SECRET]"), "{out}");
    }

    #[test]
    fn redacts_base64_with_slash_and_preserves_file_paths() {
        let b64_mixed = format!("{}/{}/{}", "wJalrXUtnFEMI", "K7MDENG", "bPxRfiCYEXAMPLEKEY");
        let b64_padded = format!("{}/{}=", "dGhpcyBpcyBhIHNlY3JldA", "dG9rZW4xMg");
        let input = format!(
            "a={b64_mixed} b={b64_padded} p1=src/api/handler.rs p2=crates/pg-vault/src/layer1.rs p3=./docs/guide/intro p4=crates/pg-core/src/portable_io"
        );
        let out = redact_secrets_and_paths(&input);
        assert!(!out.contains(&b64_mixed), "leaked mixed base64: {out}");
        assert!(!out.contains(&b64_padded), "leaked padded base64: {out}");
        assert!(out.contains("p1=src/api/handler.rs"), "{out}");
        assert!(out.contains("p2=crates/pg-vault/src/layer1.rs"), "{out}");
        assert!(out.contains("p3=./docs/guide/intro"), "{out}");
        assert!(out.contains("p4=crates/pg-core/src/portable_io"), "{out}");
    }

    #[test]
    fn redacts_emails_and_private_or_tailscale_ips_only() {
        let input = "email=dev.team+ops@example.co.uk rfc10=10.0.1.25 rfc172=172.16.4.8 rfc172hi=172.31.255.1 rfc192=192.168.10.20 ts=100.64.0.1 tshi=100.127.255.254 loop=127.0.0.1 any=0.0.0.0 pub172=172.15.0.1 pub100=100.63.0.1 bad=10.999.0.1";
        let out = redact_secrets_and_paths(input);
        assert!(out.contains("email=[REDACTED_EMAIL]"), "{out}");
        assert!(out.contains("rfc10=[REDACTED_IP]"), "{out}");
        assert!(out.contains("rfc172=[REDACTED_IP]"), "{out}");
        assert!(out.contains("rfc172hi=[REDACTED_IP]"), "{out}");
        assert!(out.contains("rfc192=[REDACTED_IP]"), "{out}");
        assert!(out.contains("ts=[REDACTED_IP]"), "{out}");
        assert!(out.contains("tshi=[REDACTED_IP]"), "{out}");
        assert!(out.contains("loop=127.0.0.1"), "{out}");
        assert!(out.contains("any=0.0.0.0"), "{out}");
        assert!(out.contains("pub172=172.15.0.1"), "{out}");
        assert!(out.contains("pub100=100.63.0.1"), "{out}");
        assert!(out.contains("bad=10.999.0.1"), "{out}");
    }

    #[test]
    fn preserves_shas_uuids_urls_paths_and_code_symbols() {
        let sha40 = "0123456789abcdef0123456789abcdef01234567";
        let sha64 = "a1b2c3d4e5f60718293a4b5c6d7e8f90a1b2c3d4e5f60718293a4b5c6d7e8f90";
        let uuid = "550e8400-e29b-41d4-a716-446655440000";
        let url = "https://docs.example.com/api/v1/reference";
        let home = format!("/{}/alice/dev/repo", "Users");
        let input = format!(
            "{sha40} {sha64} {uuid} {url} OrderStateMachine handle_request camelCaseSym {home}"
        );
        let out = redact_secrets_and_paths(&input);
        assert!(out.contains(sha40));
        assert!(out.contains(sha64));
        assert!(out.contains(uuid));
        assert!(out.contains(url));
        assert!(out.contains("OrderStateMachine"));
        assert!(out.contains("handle_request"));
        assert!(out.contains("camelCaseSym"));
        assert!(out.contains(&format!("/{}/[REDACTED_USER]/dev/repo", "Users")));
        assert!(!out.contains("alice"));
    }

    #[test]
    fn redacts_e11_audit_bypass_cases() {
        // 1. Multi-pair Cookie header must not leak trailing pairs
        let cookie = "Cookie: session=abc123xyz; auth_token=def456; csrf=ghi789";
        let out_cookie = redact_secrets_and_paths(cookie);
        assert!(!out_cookie.contains("abc123xyz"), "{out_cookie}");
        assert!(!out_cookie.contains("def456"), "{out_cookie}");
        assert!(!out_cookie.contains("ghi789"), "{out_cookie}");

        // 2. Quoted .env value containing '#' must not leak suffix
        let env_hash = "DB_PASSWORD=\"foo#bar999\"";
        let out_env = redact_secrets_and_paths(env_hash);
        assert!(!out_env.contains("bar999"), "{out_env}");

        // 3. Unpadded base64 starting with '/' must be redacted
        let slash_b64 = format!("tok=/{}", "AbCdEf1234567890GhIjKlMnOpQr");
        let out_b64 = redact_secrets_and_paths(&slash_b64);
        assert!(!out_b64.contains("AbCdEf1234567890"), "{out_b64}");

        // 4. Generic secret/token/hyphenated keys & additional URL schemes
        let generic = "jdbc:postgresql://admin:hunter2@db.internal:5432/app wss://u:p@ws.example/s token: tokval123 api-key: keyval456 {\"secret\": \"shh999\"}";
        let out_gen = redact_secrets_and_paths(generic);
        assert!(!out_gen.contains("hunter2"), "{out_gen}");
        assert!(!out_gen.contains("u:p@"), "{out_gen}");
        assert!(!out_gen.contains("tokval123"), "{out_gen}");
        assert!(!out_gen.contains("keyval456"), "{out_gen}");
        assert!(!out_gen.contains("shh999"), "{out_gen}");
    }
}

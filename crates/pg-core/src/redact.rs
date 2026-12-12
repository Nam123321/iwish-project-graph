use regex::Regex;
use std::sync::LazyLock;

static SECRET_PATTERNS: LazyLock<Vec<(Regex, &'static str)>> = LazyLock::new(|| {
    vec![
        (
            Regex::new(r"(?is)-----BEGIN [A-Z0-9 ]*PRIVATE KEY-----.*?-----END [A-Z0-9 ]*PRIVATE KEY-----").expect("valid regex"),
            "[REDACTED_PRIVATE_KEY]",
        ),
        (
            Regex::new(r"(?i)(authorization\s*[:=]\s*bearer\s+)[A-Za-z0-9._\-+/=]+").expect("valid regex"),
            "${1}[REDACTED_TOKEN]",
        ),
        (
            Regex::new(r"(?i)((?:cookie|set-cookie|x-api-key)\s*[:=]\s*)[^\r\n;]+").expect("valid regex"),
            "${1}[REDACTED_CREDENTIAL]",
        ),
        (
            Regex::new(r"\b(sk-[A-Za-z0-9_\-]{16,}|ghp_[A-Za-z0-9]{20,}|gho_[A-Za-z0-9]{20,}|AIza[0-9A-Za-z\-_]{25,}|AKIA[0-9A-Z]{16})\b").expect("valid regex"),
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

fn looks_like_high_entropy_secret(tok: &str) -> bool {
    if tok.len() < 24 || tok.starts_with("[REDACTED") || tok.starts_with("http") {
        return false;
    }
    // Preserve pure hex hashes (SHA-256 / git SHAs / UUID-like hex) and dotted QNs without secret delimiters.
    if tok.chars().all(|c| c.is_ascii_hexdigit() || c == '-') {
        return false;
    }
    if tok.contains('/') || tok.contains('\\') {
        return false;
    }
    let has_upper = tok.chars().any(|c| c.is_ascii_uppercase());
    let has_lower = tok.chars().any(|c| c.is_ascii_lowercase());
    let has_digit = tok.chars().any(|c| c.is_ascii_digit());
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
        if ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '+') {
            let start = i;
            let mut end = i;
            while end < bytes.len() {
                let Some(c) = input[end..].chars().next() else {
                    break;
                };
                if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '+' | '.') {
                    end += c.len_utf8();
                } else {
                    break;
                }
            }
            // Allow trailing base64 '=' padding to be absorbed as part of the secret token.
            while end < bytes.len() && bytes[end] == b'=' {
                end += 1;
            }
            let tok = &input[start..end];
            if looks_like_high_entropy_secret(tok) {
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

/// Scrubs credentials, bearer/API keys, high-entropy opaque tokens, JWTs, PEM blocks,
/// and local workstation `$HOME` usernames before any snippet or Vault note is persisted or returned.
pub fn redact_secrets_and_paths(input: &str) -> String {
    let mut out = input.to_string();
    for (re, replacement) in SECRET_PATTERNS.iter() {
        out = re.replace_all(&out, *replacement).into_owned();
    }
    scrub_high_entropy_tokens(&out)
}

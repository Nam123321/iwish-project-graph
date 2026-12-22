use std::collections::HashSet;

const MIN_SEGMENT_CHARS: usize = 2;
const MAX_SEGMENT_CHARS: usize = 32;
const MAX_SEGMENTS: usize = 16;

fn is_combining_mark(ch: char) -> bool {
    matches!(ch, '\u{0300}'..='\u{036F}')
}

fn fold_single_lower(ch: char, out: &mut String) {
    match ch {
        'à' | 'á' | 'ả' | 'ã' | 'ạ' | 'ă' | 'ằ' | 'ắ' | 'ẳ' | 'ẵ' | 'ặ' | 'â' | 'ầ' | 'ấ' | 'ẩ'
        | 'ẫ' | 'ậ' | 'ä' | 'å' | 'ā' | 'ą' => out.push('a'),
        'è' | 'é' | 'ẻ' | 'ẽ' | 'ẹ' | 'ê' | 'ề' | 'ế' | 'ể' | 'ễ' | 'ệ' | 'ë' | 'ē' | 'ĕ' | 'ė'
        | 'ę' | 'ě' => out.push('e'),
        'ì' | 'í' | 'ỉ' | 'ĩ' | 'ị' | 'î' | 'ï' | 'ī' | 'ĭ' | 'į' | 'ı' => out.push('i'),
        'ò' | 'ó' | 'ỏ' | 'õ' | 'ọ' | 'ô' | 'ồ' | 'ố' | 'ổ' | 'ỗ' | 'ộ' | 'ơ' | 'ờ' | 'ớ' | 'ở'
        | 'ỡ' | 'ợ' | 'ö' | 'ø' | 'ō' | 'ŏ' | 'ő' => out.push('o'),
        'ù' | 'ú' | 'ủ' | 'ũ' | 'ụ' | 'ư' | 'ừ' | 'ứ' | 'ử' | 'ữ' | 'ự' | 'ü' | 'ū' | 'ŭ' | 'ů'
        | 'ű' | 'ų' => out.push('u'),
        'ỳ' | 'ý' | 'ỷ' | 'ỹ' | 'ỵ' | 'ÿ' | 'ŷ' => out.push('y'),
        'đ' | 'ð' | 'ď' => out.push('d'),
        'ç' | 'ć' | 'č' | 'ĉ' | 'ċ' => out.push('c'),
        'ñ' | 'ń' | 'ň' | 'ņ' => out.push('n'),
        'ś' | 'š' | 'ş' | 'ŝ' => out.push('s'),
        'ź' | 'ž' | 'ż' => out.push('z'),
        'ł' | 'ĺ' | 'ľ' => out.push('l'),
        'ŕ' | 'ř' => out.push('r'),
        'ť' | 'ţ' => out.push('t'),
        'ğ' | 'ĝ' | 'ġ' | 'ģ' => out.push('g'),
        'ĥ' | 'ħ' => out.push('h'),
        'ĵ' => out.push('j'),
        'ķ' => out.push('k'),
        'ŵ' => out.push('w'),
        'ß' => out.push_str("ss"),
        'æ' => out.push_str("ae"),
        'œ' => out.push_str("oe"),
        other => out.push(other),
    }
}

/// Deterministically folds common Latin and Vietnamese accented characters to lowercase ASCII
/// and strips combining diacritic marks (`U+0300..=U+036F`).
pub fn fold_latin_diacritics(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        if is_combining_mark(ch) {
            continue;
        }
        if ch.is_ascii() {
            out.push(ch.to_ascii_lowercase());
            continue;
        }
        for lc in ch.to_lowercase() {
            if is_combining_mark(lc) {
                continue;
            }
            fold_single_lower(lc, &mut out);
        }
    }
    out
}

fn push_candidate(
    raw_token: &str,
    seen: &mut HashSet<String>,
    out: &mut Vec<String>,
) -> bool {
    if out.len() >= MAX_SEGMENTS || raw_token.is_empty() {
        return false;
    }
    let folded = fold_latin_diacritics(raw_token);
    let char_len = folded.chars().count();
    if !(MIN_SEGMENT_CHARS..=MAX_SEGMENT_CHARS).contains(&char_len) {
        return false;
    }
    if folded.chars().all(|c| c.is_ascii_digit()) {
        return false;
    }
    if seen.insert(folded.clone()) {
        out.push(folded);
        return true;
    }
    false
}

/// Splits an identifier or path into up to 16 unique normalized segments.
///
/// Handles `camelCase`, `PascalCase`, acronym runs (`HTMLParser`, `getHTTPResponse`),
/// `snake_case`, `kebab-case`, dots, slashes, colons, and whitespace while folding
/// Latin/Vietnamese diacritics and dropping pure-digit or out-of-range tokens.
pub fn split_identifier_segments(raw: &str) -> Vec<String> {
    let cleaned: Vec<char> = raw.chars().filter(|c| !is_combining_mark(*c)).collect();
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    let mut current = String::new();

    for (idx, &ch) in cleaned.iter().enumerate() {
        if out.len() >= MAX_SEGMENTS {
            break;
        }
        if !ch.is_alphanumeric() {
            if !current.is_empty() {
                push_candidate(&current, &mut seen, &mut out);
                current.clear();
            }
            continue;
        }

        if !current.is_empty() && ch.is_uppercase() {
            let prev = cleaned[idx - 1];
            let next_is_lower = cleaned
                .get(idx + 1)
                .map(|n| n.is_lowercase())
                .unwrap_or(false);
            if prev.is_lowercase() || prev.is_numeric() || (prev.is_uppercase() && next_is_lower) {
                push_candidate(&current, &mut seen, &mut out);
                current.clear();
            }
        }
        current.push(ch);
    }

    if !current.is_empty() && out.len() < MAX_SEGMENTS {
        push_candidate(&current, &mut seen, &mut out);
    }

    out
}

/// Builds a space-delimited string of up to 16 unique normalized segments across
/// `(name, qualified_name, file_path)` preserving first-seen order.
pub fn build_node_segments(name: &str, qualified_name: &str, file_path: &str) -> String {
    let mut out = Vec::new();
    let mut seen = HashSet::new();

    for source in [name, qualified_name, file_path] {
        for seg in split_identifier_segments(source) {
            if out.len() >= MAX_SEGMENTS {
                return out.join(" ");
            }
            if seen.insert(seg.clone()) {
                out.push(seg);
            }
        }
    }

    out.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folds_vietnamese_and_latin_diacritics_and_combining_marks() {
        assert_eq!(
            fold_latin_diacritics("ĐẶNG Nguyễn Hồ Chí Minh"),
            "dang nguyen ho chi minh"
        );
        assert_eq!(
            fold_latin_diacritics("àáảãạăằắẳẵặâầấẩẫậ"),
            "aaaaaaaaaaaaaaaaa"
        );
        assert_eq!(
            fold_latin_diacritics("èéẻẽẹêềếểễệìíỉĩị"),
            "eeeeeeeeeeeiiiii"
        );
        assert_eq!(
            fold_latin_diacritics("òóỏõọôồốổỗộơờớởỡợ"),
            "ooooooooooooooooo"
        );
        assert_eq!(
            fold_latin_diacritics("ùúủũụưừứửữựỳýỷỹỵđ"),
            "uuuuuuuuuuuyyyyyd"
        );
        assert_eq!(fold_latin_diacritics("Café Naïve Façade Niño"), "cafe naive facade nino");
        assert_eq!(fold_latin_diacritics("e\u{0301}a\u{0300}o\u{0303}"), "eao");
        assert_eq!(fold_latin_diacritics("Straße Æon Œuvre"), "strasse aeon oeuvre");
    }

    #[test]
    fn splits_camel_pascal_acronyms_and_delimiters() {
        assert_eq!(
            split_identifier_segments("OrderStateMachine"),
            vec!["order", "state", "machine"]
        );
        assert_eq!(
            split_identifier_segments("HTMLParser"),
            vec!["html", "parser"]
        );
        assert_eq!(
            split_identifier_segments("getHTTPResponse"),
            vec!["get", "http", "response"]
        );
        assert_eq!(
            split_identifier_segments("compute_retry_delay"),
            vec!["compute", "retry", "delay"]
        );
        assert_eq!(
            split_identifier_segments("src/auth-service/mod::UserRepo.ts"),
            vec!["src", "auth", "service", "mod", "user", "repo", "ts"]
        );
        assert_eq!(
            split_identifier_segments("ĐơnHàngMới"),
            vec!["don", "hang", "moi"]
        );
        assert_eq!(
            split_identifier_segments("cafe\u{0301}Handler"),
            vec!["cafe", "handler"]
        );
    }

    #[test]
    fn filters_digits_length_bounds_deduplicates_and_caps_at_sixteen() {
        let too_long = "a".repeat(33);
        let input = format!("a 123 0042 valid valid ok {too_long} keep_me");
        assert_eq!(
            split_identifier_segments(&input),
            vec!["valid", "ok", "keep", "me"]
        );

        let many = (0..25)
            .map(|i| format!("seg{}", (b'a' + (i as u8)) as char))
            .collect::<Vec<_>>()
            .join("_");
        let segs = split_identifier_segments(&many);
        assert_eq!(segs.len(), 16);
        assert_eq!(segs[0], "sega");
        assert_eq!(segs[15], "segp");
    }

    #[test]
    fn build_node_segments_deduplicates_and_caps_across_inputs() {
        let joined = build_node_segments(
            "OrderStateMachine",
            "app::orders::OrderStateMachine",
            "crates/orders/src/state_machine.rs",
        );
        assert_eq!(
            joined,
            "order state machine app orders crates src rs"
        );

        let many_a = (0..10)
            .map(|i| format!("alpha{}", (b'a' + i) as char))
            .collect::<Vec<_>>()
            .join("_");
        let many_b = (0..10)
            .map(|i| format!("beta{}", (b'a' + i) as char))
            .collect::<Vec<_>>()
            .join("_");
        let capped = build_node_segments(&many_a, &many_b, "extra/path/tail.rs");
        let tokens: Vec<&str> = capped.split(' ').collect();
        assert_eq!(tokens.len(), 16);
        assert_eq!(tokens[0], "alphaa");
        assert_eq!(tokens[9], "alphaj");
        assert_eq!(tokens[10], "betaa");
        assert_eq!(tokens[15], "betaf");
    }
}

#!/usr/bin/env python3
"""Offline-first catalog manager for `awesome-re` (`entries.canonical.json` + `entries.personal.json`).

Implements the Personal Library Enrich + Canonical Upstream Overwrite protocol:
  1. `enrich_personal_entry(...)`: Adds or updates newly discovered reverse-engineered repos/apps
     (from `/rea` or `/deep-research`) in `data/entries.personal.json` when not already present in
     `data/entries.canonical.json`.
  2. `merge_and_reconcile_catalogs(...)`: Normalizes identity across BOTH
     (a) normalized GitHub/forge `owner/repo` URL and (b) normalized `target_app_slug`.
     Whenever upstream `awesome-re` (`entries.canonical.json`) contains a matching repo OR target app,
     canonical `awesome-re` wins and supersedes the personal entry—moving it into `superseded_archive`
     with `superseded_by_canonical_id` + UTC timestamp while preserving non-conflicting local notes.
  3. Fast `<50ms` stdlib search (`--query`) across reconciled canonical + active personal catalogs,
     plus upstream JSON/README sync (`--sync-upstream-readme`).

Zero external dependencies (Python 3.10+ standard library only).
"""
from __future__ import annotations

import argparse
from datetime import datetime, timezone
import json
import math
import os
from pathlib import Path
import re
import sys
import tempfile
import time
from typing import Any, Dict, Iterable, List, Mapping, Optional, Sequence, Set, Tuple
import urllib.error
import urllib.parse
import urllib.request

SKILL_ROOT = Path(__file__).resolve().parents[1]
DEFAULT_CANONICAL_PATH = SKILL_ROOT / "data" / "entries.canonical.json"
FALLBACK_REFERENCE_CANONICAL_PATH = SKILL_ROOT / "references" / "entries.canonical.json"
DEFAULT_PERSONAL_PATH = SKILL_ROOT / "data" / "entries.personal.json"

PERSONAL_SCHEMA_DESCRIPTION = (
    "Project/personal reverse-engineering discoveries enriched via /rea and /deep-research. "
    "Automatically superseded when upstream awesome-re adds a matching repo or target app."
)

KNOWN_FORGE_HOSTS = ("github.com", "gitlab.com", "codeberg.org", "bitbucket.org", "sr.ht")

GENERIC_NON_APP_SLUGS: Set[str] = {
    "a",
    "ai",
    "all",
    "android",
    "any",
    "api",
    "apis",
    "app",
    "apple",
    "application",
    "applications",
    "apps",
    "binary",
    "binaries",
    "ble",
    "bluetooth",
    "browser",
    "c",
    "cli",
    "client",
    "clients",
    "cloud",
    "code",
    "cpp",
    "csharp",
    "data",
    "database",
    "desktop",
    "device",
    "devices",
    "driver",
    "drivers",
    "embedded",
    "file",
    "file-format",
    "file-formats",
    "files",
    "firmware",
    "format",
    "formats",
    "frontend",
    "game",
    "games",
    "go",
    "graphql",
    "grpc",
    "hardware",
    "http",
    "https",
    "iot",
    "ios",
    "java",
    "javascript",
    "kotlin",
    "library",
    "linux",
    "llm",
    "llms",
    "local",
    "mac",
    "macos",
    "mcp",
    "mobile",
    "model",
    "models",
    "mqtt",
    "native",
    "network",
    "node",
    "open-source",
    "parser",
    "platform",
    "plugin",
    "private-api",
    "private-apis",
    "project",
    "projects",
    "protocol",
    "protocols",
    "proxy",
    "python",
    "reverse-engineering",
    "rust",
    "sdk",
    "server",
    "service",
    "services",
    "software",
    "sqlite",
    "swift",
    "system",
    "the-web",
    "tool",
    "tooling",
    "tools",
    "typescript",
    "unofficial",
    "usb",
    "various",
    "wasm",
    "web",
    "websocket",
    "wifi",
    "windows",
}

SEARCH_SYNONYMS: Dict[str, List[str]] = {
    "twitter": ["x"],
    "x": ["twitter"],
    "ble": ["bluetooth"],
    "bluetooth": ["ble"],
    "car": ["vehicle", "automotive"],
    "vehicle": ["car"],
    "decomp": ["decompilation"],
    "decompile": ["decompilation"],
    "chatgpt": ["openai"],
    "openai": ["chatgpt"],
    "gemini": ["bard"],
    "instagram": ["meta"],
    "facebook": ["meta"],
    "imessage": ["apple"],
    "n64": ["nintendo 64"],
    "gamecube": ["gc"],
    "ps1": ["playstation 1", "psx"],
    "ps2": ["playstation 2"],
    "local": ["local control", "cloud-free"],
    "vacuum": ["robot"],
}

_DESC_TARGET_PATTERNS = (
    re.compile(
        r"\b(?:unofficial|reverse[- ]engineered|open[- ]source|self[- ]hosted|local[- ]first|alternative|third[- ]party)"
        r"\s+(?:[a-z0-9_+/-]+\s+){0,4}?(?:for|of|to)\s+(?:the\s+)?([A-Za-z0-9][A-Za-z0-9 .+'/_-]{1,48})",
        re.IGNORECASE,
    ),
    re.compile(
        r"\breverse[- ]engineering\s+(?:of\s+)?(?:the\s+)?([A-Za-z0-9][A-Za-z0-9 .+'/_-]{1,48})",
        re.IGNORECASE,
    ),
)

_DESC_STOP_TOKENS = {
    "and",
    "or",
    "with",
    "using",
    "via",
    "through",
    "over",
    "written",
    "in",
    "from",
    "into",
    "that",
    "which",
    "allowing",
    "enabling",
    "supporting",
    "based",
    "without",
    "after",
    "before",
    "under",
    "by",
    "on",
}

_TRAILING_ROLE_WORDS = {
    "api",
    "apis",
    "client",
    "clients",
    "sdk",
    "protocol",
    "protocols",
    "driver",
    "drivers",
    "firmware",
    "plugin",
    "proxy",
    "server",
    "cli",
    "parser",
    "bridge",
    "scraper",
    "wrapper",
}


def utc_now_iso() -> str:
    """Returns current UTC timestamp in ISO-8601 `Z` format."""
    return datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


def _atomic_write_json(target_path: Path, payload: Mapping[str, Any], compact_entries: bool = False) -> None:
    """Writes JSON atomically via a sibling temporary file."""
    target_path = Path(target_path)
    target_path.parent.mkdir(parents=True, exist_ok=True)

    if compact_entries and isinstance(payload.get("entries"), list):
        entries_list = payload["entries"]
        lines = ["{"]
        header_items = [(k, v) for k, v in payload.items() if k != "entries"]
        for k, v in header_items:
            lines.append(f"  {json.dumps(k)}: {json.dumps(v, ensure_ascii=False)},")
        lines.append('  "entries": [')
        for idx, item in enumerate(entries_list):
            comma = "," if idx + 1 < len(entries_list) else ""
            lines.append("    " + json.dumps(item, separators=(",", ":"), ensure_ascii=False) + comma)
        lines.append("  ]")
        lines.append("}\n")
        serialized = "\n".join(lines)
    else:
        serialized = json.dumps(payload, indent=2, ensure_ascii=False) + "\n"

    fd, tmp_name = tempfile.mkstemp(prefix=f".{target_path.name}.", suffix=".tmp", dir=str(target_path.parent))
    tmp_path = Path(tmp_name)
    try:
        with os.fdopen(fd, "w", encoding="utf-8") as handle:
            handle.write(serialized)
        os.replace(tmp_path, target_path)
    except OSError:
        if tmp_path.exists():
            tmp_path.unlink(missing_ok=True)
        raise


def normalize_repo_identity(url_or_repo: Any) -> str:
    """Normalizes a GitHub/forge URL or `owner/repo` string to `<host>/<owner>/<repo>`.

    Examples:
      - `https://github.com/Sigma67/ytmusicapi.git/` -> `github.com/sigma67/ytmusicapi`
      - `git@github.com:make-all/tuya-local.git` -> `github.com/make-all/tuya-local`
      - `make-all/tuya-local` -> `github.com/make-all/tuya-local`
      - `` or non-repo URL -> ``
    """
    raw = str(url_or_repo or "").strip()
    if not raw:
        return ""

    # Strip git+ prefix and SSH SCP-like syntax (git@github.com:owner/repo.git)
    cleaned = re.sub(r"^git\+", "", raw, flags=re.IGNORECASE)
    ssh_match = re.match(r"^(?:ssh://)?git@([A-Za-z0-9.-]+)[:/](.+)$", cleaned)
    if ssh_match:
        host = ssh_match.group(1).lower()
        path_part = ssh_match.group(2)
    elif "://" in cleaned:
        parsed = urllib.parse.urlsplit(cleaned)
        host = (parsed.hostname or "").lower()
        if host.startswith("www."):
            host = host[4:]
        path_part = parsed.path
    else:
        no_www = re.sub(r"^www\.", "", cleaned, flags=re.IGNORECASE)
        first_slash = no_www.find("/")
        if first_slash <= 0:
            return ""
        first_seg = no_www[:first_slash].lower()
        rest = no_www[first_slash + 1 :]
        if "." in first_seg:
            host = first_seg
            path_part = rest
        else:
            # Shorthand `owner/repo` defaults to github.com
            host = "github.com"
            path_part = no_www

    segments = [seg for seg in path_part.strip("/").split("/") if seg]
    if len(segments) < 2 or not host:
        return ""

    owner = segments[0].lower()
    repo = segments[1].lower()
    if repo.endswith(".git"):
        repo = repo[:-4]
    if not owner or not repo:
        return ""

    if host in KNOWN_FORGE_HOSTS:
        return f"{host}/{owner}/{repo}"

    # Preserve non-forge multi-segment paths normalized without trailing slash
    norm_tail = "/".join(s.lower() for s in segments)
    if norm_tail.endswith(".git"):
        norm_tail = norm_tail[:-4]
    return f"{host}/{norm_tail}"


def normalize_target_app_slug(raw_target: Any) -> str:
    """Normalizes a target application/product/protocol name into a canonical kebab-case slug."""
    txt = str(raw_target or "").strip()
    if not txt:
        return ""
    # Drop parenthetical qualifiers like "Rabbit R1 (Pinball3D)" -> "Rabbit R1"
    txt = re.sub(r"\([^)]*\)", " ", txt)
    slug = re.sub(r"[^a-z0-9]+", "-", txt.lower()).strip("-")
    slug = re.sub(r"-{2,}", "-", slug)
    return slug


def _strip_role_suffix_slug(slug: str) -> str:
    """Strips trailing generic wrapper words like `-api`, `-client`, `-sdk` when a product core remains."""
    if not slug:
        return ""
    parts = [p for p in slug.split("-") if p]
    while len(parts) >= 2 and parts[-1] in _TRAILING_ROLE_WORDS:
        parts.pop()
    candidate = "-".join(parts)
    if len(candidate) < 3 or candidate in GENERIC_NON_APP_SLUGS:
        return ""
    return candidate


def extract_target_from_description(desc: str) -> str:
    """Extracts a target product/app slug heuristically from a one-line RE description."""
    text = str(desc or "").strip()
    if not text:
        return ""
    for pat in _DESC_TARGET_PATTERNS:
        m = pat.search(text)
        if not m:
            continue
        phrase = m.group(1)
        phrase = re.split(r"[,.;:!?()\[\]|]", phrase, maxsplit=1)[0].strip()
        words: List[str] = []
        for tok in phrase.split():
            low = tok.lower().strip("'\"")
            if low in _DESC_STOP_TOKENS:
                break
            words.append(tok)
            if len(words) >= 4:
                break
        if not words:
            continue
        raw_slug = normalize_target_app_slug(" ".join(words))
        trimmed = _strip_role_suffix_slug(raw_slug) or raw_slug
        if len(trimmed) >= 3 and trimmed not in GENERIC_NON_APP_SLUGS:
            return trimmed
    return ""


def canonical_entry_id(entry: Mapping[str, Any]) -> str:
    """Computes a stable canonical ID (`owner/repo` when available, else explicit `id` or `name` slug)."""
    for key in ("canonical_id", "id"):
        val = str(entry.get(key) or "").strip()
        if val:
            return val
    repo_id = normalize_repo_identity(entry.get("url") or entry.get("repo_url") or entry.get("repo") or "")
    if repo_id.startswith("github.com/"):
        return repo_id[len("github.com/") :]
    if repo_id:
        return repo_id
    return normalize_target_app_slug(entry.get("name") or entry.get("target_app") or "unknown-entry")


def extract_entry_identities(entry: Mapping[str, Any], *, is_personal: bool = False) -> Tuple[str, Set[str]]:
    """Returns `(normalized_repo_identity, set_of_normalized_target_app_slugs)` for an entry."""
    repo_key = normalize_repo_identity(
        entry.get("url") or entry.get("repo_url") or entry.get("repo") or ""
    )

    explicit_app_fields = (
        "target_app_slug",
        "target_app",
        "app_slug",
        "target_product",
        "product",
    )
    app_slugs: Set[str] = set()
    for field in explicit_app_fields:
        raw_val = entry.get(field)
        if raw_val:
            norm = normalize_target_app_slug(raw_val)
            if norm and norm not in GENERIC_NON_APP_SLUGS:
                app_slugs.add(norm)
                stripped = _strip_role_suffix_slug(norm)
                if stripped:
                    app_slugs.add(stripped)

    # Heuristic extraction for canonical entries (and personal entries missing explicit target_app_slug)
    if not is_personal or not app_slugs:
        name_slug = normalize_target_app_slug(entry.get("name") or "")
        if len(name_slug) >= 3 and name_slug not in GENERIC_NON_APP_SLUGS:
            app_slugs.add(name_slug)
            stripped_name = _strip_role_suffix_slug(name_slug)
            if stripped_name and "-" in stripped_name:
                app_slugs.add(stripped_name)

        desc_slug = extract_target_from_description(str(entry.get("desc") or entry.get("summary") or ""))
        if desc_slug:
            app_slugs.add(desc_slug)

        if not is_personal:
            topics = entry.get("topics")
            if isinstance(topics, list):
                for topic in topics:
                    t_slug = normalize_target_app_slug(topic)
                    if "-" in t_slug and len(t_slug) >= 5 and t_slug not in GENERIC_NON_APP_SLUGS:
                        app_slugs.add(t_slug)
                        t_stripped = _strip_role_suffix_slug(t_slug)
                        if t_stripped and "-" in t_stripped and len(t_stripped) >= 5:
                            app_slugs.add(t_stripped)

    return repo_key, app_slugs


def _resolve_canonical_path(canonical_path: Optional[Path | str] = None) -> Path:
    if canonical_path is not None:
        return Path(canonical_path)
    if DEFAULT_CANONICAL_PATH.exists():
        return DEFAULT_CANONICAL_PATH
    if FALLBACK_REFERENCE_CANONICAL_PATH.exists():
        return FALLBACK_REFERENCE_CANONICAL_PATH
    return DEFAULT_CANONICAL_PATH


def load_canonical_catalog(canonical_path: Optional[Path | str] = None) -> Tuple[Dict[str, Any], List[Dict[str, Any]]]:
    """Loads `entries.canonical.json` (accepting either envelope dict `{entries: [...]}` or raw list `[...]`)."""
    resolved = _resolve_canonical_path(canonical_path)
    if not resolved.exists():
        empty_meta = {
            "schema_version": "1.0",
            "upstream_repo": "https://github.com/alexgaoth/awesome-reverse-engineered",
            "total_entries": 0,
            "entries": [],
        }
        return empty_meta, []

    raw_data = json.loads(resolved.read_text(encoding="utf-8"))
    if isinstance(raw_data, list):
        entries = [dict(item) for item in raw_data if isinstance(item, Mapping)]
        meta = {
            "schema_version": "1.0",
            "upstream_repo": "https://github.com/alexgaoth/awesome-reverse-engineered",
            "total_entries": len(entries),
            "entries": entries,
        }
        return meta, entries
    if isinstance(raw_data, Mapping):
        raw_entries = raw_data.get("entries")
        entries = [dict(item) for item in raw_entries if isinstance(item, Mapping)] if isinstance(raw_entries, list) else []
        meta = dict(raw_data)
        meta["entries"] = entries
        meta["total_entries"] = len(entries)
        return meta, entries
    raise ValueError(f"Unsupported canonical catalog JSON root in {resolved}: expected object or array.")


def load_personal_catalog(personal_path: Optional[Path | str] = None) -> Dict[str, Any]:
    """Loads `entries.personal.json`, initializing the v1.0 schema structure if missing."""
    resolved = Path(personal_path) if personal_path is not None else DEFAULT_PERSONAL_PATH
    if not resolved.exists():
        return {
            "schema_version": "1.0",
            "description": PERSONAL_SCHEMA_DESCRIPTION,
            "entries": [],
            "superseded_archive": [],
        }

    raw_data = json.loads(resolved.read_text(encoding="utf-8"))
    if isinstance(raw_data, list):
        return {
            "schema_version": "1.0",
            "description": PERSONAL_SCHEMA_DESCRIPTION,
            "entries": [dict(x) for x in raw_data if isinstance(x, Mapping)],
            "superseded_archive": [],
        }
    if not isinstance(raw_data, Mapping):
        raise ValueError(f"Unsupported personal catalog JSON root in {resolved}: expected object.")

    entries_raw = raw_data.get("entries")
    archive_raw = raw_data.get("superseded_archive")
    return {
        "schema_version": str(raw_data.get("schema_version") or "1.0"),
        "description": str(raw_data.get("description") or PERSONAL_SCHEMA_DESCRIPTION),
        "entries": [dict(x) for x in entries_raw if isinstance(x, Mapping)] if isinstance(entries_raw, list) else [],
        "superseded_archive": (
            [dict(x) for x in archive_raw if isinstance(x, Mapping)] if isinstance(archive_raw, list) else []
        ),
    }


def _build_canonical_lookup(
    canonical_entries: Sequence[Mapping[str, Any]],
) -> Tuple[Dict[str, Dict[str, Any]], Dict[str, Dict[str, Any]]]:
    """Builds `(by_repo_key, by_target_app_slug)` lookup maps preferring highest-star canonical entries."""
    by_repo: Dict[str, Dict[str, Any]] = {}
    by_app_slug: Dict[str, Dict[str, Any]] = {}

    # Sort by stars descending so the strongest canonical project claims shared target_app_slugs
    ordered = sorted(
        (dict(e) for e in canonical_entries),
        key=lambda item: (-(int(item.get("stars") or 0)), str(item.get("name") or "").lower()),
    )
    for entry in ordered:
        repo_key, app_slugs = extract_entry_identities(entry, is_personal=False)
        if repo_key and repo_key not in by_repo:
            by_repo[repo_key] = entry
        for slug in app_slugs:
            if slug and slug not in by_app_slug:
                by_app_slug[slug] = entry

    return by_repo, by_app_slug


def _match_canonical_collision(
    personal_entry: Mapping[str, Any],
    by_repo: Mapping[str, Dict[str, Any]],
    by_app_slug: Mapping[str, Dict[str, Any]],
) -> Tuple[Optional[Dict[str, Any]], str]:
    """Checks whether `personal_entry` collides with canonical `awesome-re` by repo URL or target app slug."""
    repo_key, app_slugs = extract_entry_identities(personal_entry, is_personal=True)
    repo_hit = by_repo.get(repo_key) if repo_key else None
    app_hit: Optional[Dict[str, Any]] = None
    matched_slug = ""
    for slug in sorted(app_slugs):
        if slug in by_app_slug:
            app_hit = by_app_slug[slug]
            matched_slug = slug
            break

    if repo_hit is not None and app_hit is not None:
        return repo_hit, f"repo_url+target_app_slug({matched_slug})"
    if repo_hit is not None:
        return repo_hit, "repo_url"
    if app_hit is not None:
        return app_hit, f"target_app_slug({matched_slug})"
    return None, ""


def _extract_non_conflicting_notes(entry: Mapping[str, Any]) -> Dict[str, Any]:
    """Extracts local clean-room observations (`local_notes`, `notes`, `ev_ids`, `discovered_via`) to preserve."""
    preserved: Dict[str, Any] = {}
    for key in ("local_notes", "notes", "ev_ids", "unk_ids", "discovered_via", "clean_room_summary", "official_api_status"):
        val = entry.get(key)
        if val not in (None, "", [], {}):
            preserved[key] = val
    return preserved


def _normalize_personal_record(entry: Mapping[str, Any]) -> Dict[str, Any]:
    """Normalizes and validates a personal catalog entry before storage."""
    record = dict(entry)
    name = str(record.get("name") or record.get("target_app") or record.get("target_app_slug") or "").strip()
    url = str(record.get("url") or record.get("repo_url") or "").strip()
    if not name and url:
        name = url.rstrip("/").split("/")[-1]
    if not name:
        raise ValueError("Personal catalog entry requires at least `name`, `target_app`, `target_app_slug`, or `url`.")

    record["name"] = name
    record["url"] = url
    if "repo_url" in record and not record["url"]:
        record["url"] = str(record["repo_url"]).strip()

    repo_key, app_slugs = extract_entry_identities(record, is_personal=True)
    primary_slug = normalize_target_app_slug(
        record.get("target_app_slug") or record.get("target_app") or ""
    )
    if not primary_slug and app_slugs:
        primary_slug = sorted(app_slugs)[0]
    if not primary_slug:
        primary_slug = normalize_target_app_slug(name)

    record["target_app_slug"] = primary_slug
    if repo_key:
        record["normalized_repo"] = repo_key
    record.setdefault("category", "Personal & Empirical RE Discoveries")
    record.setdefault("subcategory", str(record.get("discovered_via") or "rea-clean-room"))
    record.setdefault("desc", str(record.get("summary") or record.get("clean_room_summary") or ""))
    record.setdefault("discovered_via", "rea")
    record.setdefault("added", datetime.now(timezone.utc).strftime("%Y-%m-%d"))
    record.setdefault("updated_at", utc_now_iso())
    return record


def enrich_personal_entry(
    entry: Mapping[str, Any],
    personal_path: Path | str = DEFAULT_PERSONAL_PATH,
    canonical_path: Path | str = DEFAULT_CANONICAL_PATH,
) -> Dict[str, Any]:
    """Adds or updates a discovery from `/rea` or `/deep-research` into `entries.personal.json`.

    If `entries.canonical.json` ALREADY contains a matching normalized GitHub `owner/repo` URL
    or normalized `target_app_slug`, canonical `awesome-re` takes precedence: the active
    `entries` array in `entries.personal.json` is kept duplicate-free (moving any prior personal
    entry or local notes to `superseded_archive`).
    """
    normalized = _normalize_personal_record(entry)
    _, canonical_entries = load_canonical_catalog(canonical_path)
    personal_doc = load_personal_catalog(personal_path)
    by_repo, by_app_slug = _build_canonical_lookup(canonical_entries)

    canon_hit, match_reason = _match_canonical_collision(normalized, by_repo, by_app_slug)
    now_iso = utc_now_iso()

    if canon_hit is not None:
        cid = canonical_entry_id(canon_hit)
        # Reconcile any existing matching personal entry out of active entries, and archive local notes if present
        remaining_entries: List[Dict[str, Any]] = []
        archived_any = False
        p_repo, p_slugs = extract_entry_identities(normalized, is_personal=True)
        for existing in personal_doc["entries"]:
            e_repo, e_slugs = extract_entry_identities(existing, is_personal=True)
            same_repo = bool(p_repo and e_repo and p_repo == e_repo)
            same_app = bool(p_slugs and e_slugs and (p_slugs & e_slugs))
            if same_repo or same_app:
                archived_rec = dict(existing)
                archived_rec.update(_extract_non_conflicting_notes(normalized))
                archived_rec["superseded_by_canonical_id"] = cid
                archived_rec["superseded_by_canonical_url"] = str(canon_hit.get("url") or "")
                archived_rec["match_reason"] = match_reason
                archived_rec["superseded_at"] = now_iso
                personal_doc["superseded_archive"].append(archived_rec)
                archived_any = True
            else:
                remaining_entries.append(existing)

        local_notes = _extract_non_conflicting_notes(normalized)
        if not archived_any and (
            local_notes.get("local_notes") or local_notes.get("notes") or local_notes.get("ev_ids")
        ):
            archived_rec = dict(normalized)
            archived_rec["superseded_by_canonical_id"] = cid
            archived_rec["superseded_by_canonical_url"] = str(canon_hit.get("url") or "")
            archived_rec["match_reason"] = match_reason
            archived_rec["superseded_at"] = now_iso
            personal_doc["superseded_archive"].append(archived_rec)
            archived_any = True

        personal_doc["entries"] = remaining_entries
        _atomic_write_json(Path(personal_path), personal_doc, compact_entries=False)
        return {
            "status": "superseded_by_canonical",
            "added": False,
            "updated": False,
            "superseded": True,
            "archived_notes": archived_any,
            "match_reason": match_reason,
            "superseded_by_canonical_id": cid,
            "canonical_entry": canon_hit,
            "entry": normalized,
        }

    # Not in canonical -> insert or update in personal["entries"]
    p_repo, p_slugs = extract_entry_identities(normalized, is_personal=True)
    updated_existing = False
    new_entries: List[Dict[str, Any]] = []
    stored_record = normalized

    for existing in personal_doc["entries"]:
        e_repo, e_slugs = extract_entry_identities(existing, is_personal=True)
        same_repo = bool(p_repo and e_repo and p_repo == e_repo)
        same_app = bool(p_slugs and e_slugs and (p_slugs & e_slugs))
        if not updated_existing and (same_repo or same_app):
            merged_rec = dict(existing)
            merged_rec.update(normalized)
            merged_rec["added"] = existing.get("added") or normalized["added"]
            merged_rec["updated_at"] = now_iso
            new_entries.append(merged_rec)
            stored_record = merged_rec
            updated_existing = True
        else:
            new_entries.append(existing)

    if not updated_existing:
        new_entries.append(normalized)

    personal_doc["entries"] = new_entries
    _atomic_write_json(Path(personal_path), personal_doc, compact_entries=False)
    return {
        "status": "updated_personal" if updated_existing else "added_personal",
        "added": not updated_existing,
        "updated": updated_existing,
        "superseded": False,
        "match_reason": "",
        "superseded_by_canonical_id": None,
        "entry": stored_record,
    }


def merge_and_reconcile_catalogs(
    canonical_path: Path | str = DEFAULT_CANONICAL_PATH,
    personal_path: Path | str = DEFAULT_PERSONAL_PATH,
    *,
    write_personal: bool = True,
) -> Dict[str, Any]:
    """Reconciles `entries.canonical.json` and `entries.personal.json`.

    Whenever `entries.canonical.json` contains a matching normalized GitHub/forge `owner/repo` URL
    OR normalized `target_app_slug` present in `entries.personal.json`, canonical `awesome-re`
    overwrites/supersedes the personal entry—moving it into `superseded_archive` with
    `superseded_by_canonical_id` + UTC timestamp while preserving non-conflicting local notes.
    """
    _, canonical_entries = load_canonical_catalog(canonical_path)
    personal_doc = load_personal_catalog(personal_path)
    raw_personal_entries = list(personal_doc.get("entries") or [])
    by_repo, by_app_slug = (
        _build_canonical_lookup(canonical_entries) if raw_personal_entries else ({}, {})
    )

    now_iso = utc_now_iso()
    active_personal: List[Dict[str, Any]] = []
    newly_superseded: List[Dict[str, Any]] = []
    archive_list: List[Dict[str, Any]] = list(personal_doc.get("superseded_archive") or [])

    # Dedup key set for superseded_archive so repeated `--reconcile` calls stay idempotent
    seen_archive_keys: Set[Tuple[str, str, str]] = set()
    for arch in archive_list:
        a_repo, a_slugs = extract_entry_identities(arch, is_personal=True)
        primary_a_slug = str(arch.get("target_app_slug") or (sorted(a_slugs)[0] if a_slugs else ""))
        seen_archive_keys.add(
            (a_repo, primary_a_slug, str(arch.get("superseded_by_canonical_id") or ""))
        )

    seen_active_repos: Set[str] = set()
    seen_active_slugs: Set[str] = set()

    for p_entry in raw_personal_entries:
        canon_hit, match_reason = _match_canonical_collision(p_entry, by_repo, by_app_slug)
        if canon_hit is not None:
            cid = canonical_entry_id(canon_hit)
            archived = dict(p_entry)
            archived["superseded_by_canonical_id"] = cid
            archived["superseded_by_canonical_url"] = str(canon_hit.get("url") or "")
            archived["match_reason"] = match_reason
            archived["superseded_at"] = now_iso
            p_repo, p_slugs = extract_entry_identities(p_entry, is_personal=True)
            primary_p_slug = str(p_entry.get("target_app_slug") or (sorted(p_slugs)[0] if p_slugs else ""))
            arch_key = (p_repo, primary_p_slug, cid)
            if arch_key not in seen_archive_keys:
                archive_list.append(archived)
                seen_archive_keys.add(arch_key)
            newly_superseded.append(archived)
            continue

        # Deduplicate remaining active personal entries by repo_key / target_app_slug
        p_repo, p_slugs = extract_entry_identities(p_entry, is_personal=True)
        if p_repo and p_repo in seen_active_repos:
            continue
        if p_slugs and (p_slugs & seen_active_slugs):
            continue
        if p_repo:
            seen_active_repos.add(p_repo)
        seen_active_slugs.update(p_slugs)
        active_personal.append(dict(p_entry))

    personal_doc["entries"] = active_personal
    personal_doc["superseded_archive"] = archive_list

    personal_file = Path(personal_path)
    if write_personal and (personal_file.exists() or newly_superseded or active_personal):
        _atomic_write_json(personal_file, personal_doc, compact_entries=False)

    # Map preserved local notes from superseded_archive onto canonical entries by canonical_id
    notes_by_cid: Dict[str, List[Dict[str, Any]]] = {}
    for arch in archive_list:
        cid = str(arch.get("superseded_by_canonical_id") or "")
        notes = _extract_non_conflicting_notes(arch)
        if cid and notes:
            notes_by_cid.setdefault(cid, []).append(notes)

    merged_entries: List[Dict[str, Any]] = []
    if not notes_by_cid:
        for c_entry in canonical_entries:
            item = dict(c_entry)
            item["catalog_source"] = "canonical"
            merged_entries.append(item)
    else:
        for c_entry in canonical_entries:
            item = dict(c_entry)
            item["catalog_source"] = "canonical"
            cid = canonical_entry_id(c_entry)
            if cid in notes_by_cid:
                item["preserved_local_notes"] = notes_by_cid[cid]
            merged_entries.append(item)

    for p_entry in active_personal:
        item = dict(p_entry)
        item["catalog_source"] = "personal"
        merged_entries.append(item)

    return {
        "status": "OK",
        "canonical_count": len(canonical_entries),
        "active_personal_count": len(active_personal),
        "newly_superseded_count": len(newly_superseded),
        "total_superseded_archive_count": len(archive_list),
        "merged_count": len(merged_entries),
        "newly_superseded": newly_superseded,
        "active_personal_entries": active_personal,
        "superseded_archive": archive_list,
        "merged_entries": merged_entries,
    }


def _compile_term_matchers(
    terms: Sequence[str],
) -> List[List[Tuple[float, str, Optional[re.Pattern[str]]]]]:
    compiled: List[List[Tuple[float, str, Optional[re.Pattern[str]]]]] = []
    for term in terms:
        variants: List[Tuple[float, str, Optional[re.Pattern[str]]]] = []
        for idx, alt in enumerate([term, *SEARCH_SYNONYMS.get(term, [])]):
            factor = 1.0 if idx == 0 else 0.7
            pat = (
                re.compile(rf"(?<![a-z0-9]){re.escape(alt)}(?![a-z0-9])")
                if len(alt) <= 3
                else None
            )
            variants.append((factor, alt, pat))
        compiled.append(variants)
    return compiled


def _score_entry(
    entry: Mapping[str, Any],
    compiled_terms: Sequence[Sequence[Tuple[float, str, Optional[re.Pattern[str]]]]],
    stale_cutoff_year: str,
) -> Optional[Tuple[int, float]]:
    url_str = str(entry.get("url") or "")
    url_slug = url_str.rstrip("/").split("/")[-1].lower().replace("-", " ").replace("_", " ")
    name_low = str(entry.get("name") or "").lower()
    target_slug = str(entry.get("target_app_slug") or "").lower().replace("-", " ")
    topics_low = " ".join(str(t) for t in (entry.get("topics") or [])).lower().replace("-", " ")
    desc_low = str(entry.get("desc") or "").lower()
    subcat_low = str(entry.get("subcategory") or "").lower()
    cat_low = str(entry.get("category") or "").lower()

    # Fast pre-check on combined text using primary & synonym substrings before field weighting
    combined_blob = f"{name_low} {url_slug} {target_slug} {topics_low} {desc_low} {subcat_low} {cat_low}"
    if not any(
        alt in combined_blob
        for term_variants in compiled_terms
        for _, alt, _ in term_variants
    ):
        return None

    weighted_fields = (
        (3.0, name_low),
        (3.0, url_slug),
        (2.8, target_slug),
        (2.0, topics_low),
        (1.5, desc_low),
        (1.0, subcat_low),
        (1.0, cat_low),
    )

    matched_terms = 0
    total_score = 0.0
    for term_variants in compiled_terms:
        best = 0.0
        for factor, alt, pat in term_variants:
            if alt not in combined_blob:
                continue
            for weight, field_text in weighted_fields:
                if not field_text or alt not in field_text:
                    continue
                if pat is not None and pat.search(field_text) is None:
                    continue
                cand = weight * factor
                if cand > best:
                    best = cand
        if best > 0.0:
            matched_terms += 1
            total_score += best

    if matched_terms == 0:
        return None

    stars = max(0, int(entry.get("stars") or 0))
    total_score += 0.8 * math.log10(stars + 1)
    if entry.get("archived"):
        total_score -= 1.0
    pushed = str(entry.get("pushed") or "9999")
    if pushed < stale_cutoff_year:
        total_score -= 0.5
    return matched_terms, round(total_score, 4)


def query_catalog(
    query: str,
    *,
    canonical_path: Path | str = DEFAULT_CANONICAL_PATH,
    personal_path: Path | str = DEFAULT_PERSONAL_PATH,
    category: Optional[str] = None,
    lang: Optional[str] = None,
    min_stars: int = 0,
    include_archived: bool = False,
    limit: int = 12,
) -> Dict[str, Any]:
    """Searches reconciled canonical + active personal entries using weighted relevance ranking."""
    reconciled = merge_and_reconcile_catalogs(
        canonical_path=canonical_path,
        personal_path=personal_path,
        write_personal=False,
    )
    t0 = time.perf_counter()
    terms = [tok for tok in re.split(r"[\s,]+", str(query or "").lower()) if tok]
    if not terms:
        return {
            "query": query,
            "terms": [],
            "elapsed_ms": round((time.perf_counter() - t0) * 1000.0, 2),
            "total_searched": reconciled["merged_count"],
            "full_match_count": 0,
            "results": [],
        }

    compiled_terms = _compile_term_matchers(terms)
    stale_cutoff_year = time.strftime("%Y", time.gmtime(time.time() - 3 * 365 * 86400))
    cat_filter = category.lower() if category else None
    lang_filter = lang.lower() if lang else None

    scored: List[Tuple[Tuple[int, float], Dict[str, Any]]] = []
    for entry in reconciled["merged_entries"]:
        if cat_filter:
            combined_cat = f"{entry.get('category', '')} {entry.get('subcategory', '')}".lower()
            if cat_filter not in combined_cat:
                continue
        if lang_filter and str(entry.get("lang") or "").lower() != lang_filter:
            continue
        if int(entry.get("stars") or 0) < min_stars:
            continue
        if entry.get("archived") and not include_archived:
            continue

        sc = _score_entry(entry, compiled_terms, stale_cutoff_year)
        if sc is not None:
            scored.append((sc, entry))

    scored.sort(key=lambda item: (-item[0][0], -item[0][1], str(item[1].get("name") or "").lower()))
    full_matches = [entry for (m_cnt, _), entry in scored if m_cnt == len(terms)]
    partial_matches = [entry for (m_cnt, _), entry in scored if m_cnt < len(terms)]
    top_results = (full_matches + partial_matches)[: max(1, int(limit))]

    return {
        "query": query,
        "terms": terms,
        "elapsed_ms": round((time.perf_counter() - t0) * 1000.0, 2),
        "total_searched": reconciled["merged_count"],
        "canonical_count": reconciled["canonical_count"],
        "active_personal_count": reconciled["active_personal_count"],
        "full_match_count": len(full_matches),
        "results": top_results,
    }


def parse_markdown_catalog_entries(markdown_text: str, default_category: str = "Imported Markdown") -> List[Dict[str, Any]]:
    """Parses `awesome-reverse-engineered` README / category Markdown tables and bullet lists into entries."""
    entries_by_key: Dict[str, Dict[str, Any]] = {}
    current_category = default_category
    current_subcategory = ""

    # 1. Parse category heading + subcategory heading + pipe table rows:
    #    | [Project](https://github.com/owner/repo) | What it does | 1,234 | 🟢 | Python |
    table_row_re = re.compile(
        r"^\|\s*(?:\d+\s*\|\s*)?\[([^\]]+)\]\((https?://[^)\s]+)\)\s*\|\s*([^|]*)\|"
        r"(?:\s*([\d,]+)\s*\|)?(?:\s*([^|]*)\|)?(?:\s*([^|]*)\|)?",
    )
    bullet_re = re.compile(
        r"^\s*[-*]\s+\[([^\]]+)\]\((https?://[^)\s]+)\)\s*(?:[-—:]\s*(.+))?$"
    )

    for raw_line in markdown_text.splitlines():
        line = raw_line.strip()
        if line.startswith("# ") and not line.startswith("## "):
            heading = line[2:].strip()
            if heading and "awesome" not in heading.lower():
                current_category = heading
            continue
        if line.startswith("## "):
            sub = line[3:].strip()
            if sub.lower() not in ("what's inside", "hot this week", "most starred", "resurrected", "health", "scope", "contributing", "license"):
                current_subcategory = sub
            continue

        m_table = table_row_re.match(line)
        if m_table:
            name, url, desc, stars_str, health_col, lang_col = m_table.groups()
            repo_key = normalize_repo_identity(url)
            dedup_k = repo_key or url.strip().lower()
            stars = int(stars_str.replace(",", "")) if stars_str and stars_str.strip().replace(",", "").isdigit() else 0
            archived = bool(health_col and "🗄" in health_col)
            entry = {
                "name": name.strip(),
                "url": url.strip(),
                "desc": (desc or "").strip(),
                "category": current_category,
                "subcategory": current_subcategory,
                "stars": stars,
                "archived": archived,
                "pushed": "",
                "lang": (lang_col or "").strip(),
                "license": "",
                "topics": [],
                "added": datetime.now(timezone.utc).strftime("%Y-%m-%d"),
            }
            if dedup_k not in entries_by_key or stars > int(entries_by_key[dedup_k].get("stars") or 0):
                entries_by_key[dedup_k] = entry
            continue

        m_bullet = bullet_re.match(line)
        if m_bullet:
            name, url, desc = m_bullet.groups()
            if not any(host in url.lower() for host in KNOWN_FORGE_HOSTS):
                continue
            repo_key = normalize_repo_identity(url)
            dedup_k = repo_key or url.strip().lower()
            if dedup_k not in entries_by_key:
                entries_by_key[dedup_k] = {
                    "name": name.strip(),
                    "url": url.strip(),
                    "desc": (desc or "").strip(),
                    "category": current_category,
                    "subcategory": current_subcategory,
                    "stars": 0,
                    "archived": False,
                    "pushed": "",
                    "lang": "",
                    "license": "",
                    "topics": [],
                    "added": datetime.now(timezone.utc).strftime("%Y-%m-%d"),
                }

    return list(entries_by_key.values())


def _read_source_text(source_path_or_url: str) -> Tuple[str, Optional[Path]]:
    src = str(source_path_or_url or "").strip()
    if src.startswith(("https://", "http://")):
        req = urllib.request.Request(src, headers={"User-Agent": "iwish-awesome-re-sync/1.0"})
        with urllib.request.urlopen(req, timeout=30) as resp:
            return resp.read().decode("utf-8", errors="replace"), None

    local_path = Path(src)
    if not local_path.exists():
        raise FileNotFoundError(f"Upstream source path does not exist: {local_path}")
    if local_path.is_dir():
        return "", local_path
    return local_path.read_text(encoding="utf-8"), local_path


def sync_upstream_source(
    source_path_or_url: str,
    *,
    canonical_path: Path | str = DEFAULT_CANONICAL_PATH,
    personal_path: Path | str = DEFAULT_PERSONAL_PATH,
    upstream_commit: str = "",
) -> Dict[str, Any]:
    """Updates `entries.canonical.json` from an upstream JSON file, README/category Markdown, or clone dir,
    then runs `merge_and_reconcile_catalogs(...)` so newly canonicalized entries supersede matching personal ones.
    """
    existing_meta, existing_entries = load_canonical_catalog(canonical_path)
    text, local_obj = _read_source_text(source_path_or_url)

    imported_entries: List[Dict[str, Any]] = []
    stats_meta: Dict[str, Any] = dict(existing_meta.get("stats") or {})
    resurrected_count = int(existing_meta.get("resurrected_count") or 0)

    if local_obj is not None and local_obj.is_dir():
        data_json = local_obj / "data" / "entries.json"
        if data_json.exists():
            raw_list = json.loads(data_json.read_text(encoding="utf-8"))
            if isinstance(raw_list, list):
                imported_entries = [dict(x) for x in raw_list if isinstance(x, Mapping)]
            elif isinstance(raw_list, Mapping) and isinstance(raw_list.get("entries"), list):
                imported_entries = [dict(x) for x in raw_list["entries"] if isinstance(x, Mapping)]
            stats_file = local_obj / "data" / "stats.json"
            if stats_file.exists():
                loaded_stats = json.loads(stats_file.read_text(encoding="utf-8"))
                if isinstance(loaded_stats, Mapping):
                    stats_meta = dict(loaded_stats)
            res_file = local_obj / "data" / "resurrected.json"
            if res_file.exists():
                loaded_res = json.loads(res_file.read_text(encoding="utf-8"))
                if isinstance(loaded_res, list):
                    resurrected_count = len(loaded_res)
        else:
            md_files = sorted((local_obj / "categories").glob("*.md")) if (local_obj / "categories").is_dir() else []
            if not md_files and (local_obj / "README.md").exists():
                md_files = [local_obj / "README.md"]
            for mf in md_files:
                imported_entries.extend(parse_markdown_catalog_entries(mf.read_text(encoding="utf-8"), mf.stem))
    else:
        stripped = text.lstrip()
        if stripped.startswith(("{", "[")):
            parsed = json.loads(text)
            if isinstance(parsed, list):
                imported_entries = [dict(x) for x in parsed if isinstance(x, Mapping)]
            elif isinstance(parsed, Mapping) and isinstance(parsed.get("entries"), list):
                imported_entries = [dict(x) for x in parsed["entries"] if isinstance(x, Mapping)]
                if not upstream_commit and parsed.get("upstream_commit"):
                    upstream_commit = str(parsed["upstream_commit"])
        else:
            # Merge parsed Markdown entries over existing canonical entries so partial README syncs remain additive
            md_entries = parse_markdown_catalog_entries(text)
            merged_by_repo: Dict[str, Dict[str, Any]] = {}
            passthrough: List[Dict[str, Any]] = []
            for item in existing_entries:
                rk = normalize_repo_identity(item.get("url") or "")
                if rk:
                    merged_by_repo[rk] = dict(item)
                else:
                    passthrough.append(dict(item))
            for item in md_entries:
                rk = normalize_repo_identity(item.get("url") or "")
                if rk and rk in merged_by_repo:
                    updated = dict(merged_by_repo[rk])
                    for k, v in item.items():
                        if v not in ("", None, [], 0):
                            updated[k] = v
                    merged_by_repo[rk] = updated
                elif rk:
                    merged_by_repo[rk] = dict(item)
                else:
                    passthrough.append(dict(item))
            imported_entries = list(merged_by_repo.values()) + passthrough

    canonical_payload: Dict[str, Any] = {
        "schema_version": "1.0",
        "upstream_repo": str(existing_meta.get("upstream_repo") or "https://github.com/alexgaoth/awesome-reverse-engineered"),
        "upstream_commit": upstream_commit or str(existing_meta.get("upstream_commit") or ""),
        "upstream_pr": str(existing_meta.get("upstream_pr") or ""),
        "upstream_refreshed_at": datetime.now(timezone.utc).strftime("%Y-%m-%d"),
        "license_code": "MIT",
        "license_data": "CC0-1.0",
        "total_entries": len(imported_entries),
        "resurrected_count": resurrected_count,
        "stats": stats_meta,
        "entries": imported_entries,
    }
    _atomic_write_json(Path(canonical_path), canonical_payload, compact_entries=True)

    reconcile_summary = merge_and_reconcile_catalogs(
        canonical_path=canonical_path,
        personal_path=personal_path,
        write_personal=True,
    )
    return {
        "status": "OK",
        "synced_canonical_count": len(imported_entries),
        "upstream_commit": canonical_payload["upstream_commit"],
        "newly_superseded_count": reconcile_summary["newly_superseded_count"],
        "active_personal_count": reconcile_summary["active_personal_count"],
        "newly_superseded": reconcile_summary["newly_superseded"],
    }


def _parse_json_arg(raw_arg: str) -> Dict[str, Any]:
    candidate = raw_arg.strip()
    if candidate.startswith("@"):
        file_path = Path(candidate[1:])
        loaded = json.loads(file_path.read_text(encoding="utf-8"))
    elif not candidate.startswith("{") and Path(candidate).is_file():
        loaded = json.loads(Path(candidate).read_text(encoding="utf-8"))
    else:
        loaded = json.loads(candidate)
    if not isinstance(loaded, Mapping):
        raise ValueError("--add-personal-json payload must be a JSON object.")
    return dict(loaded)


def build_cli_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        description="Manage and query `awesome-re` canonical + personal reverse-engineering catalogs."
    )
    parser.add_argument(
        "--reconcile",
        action="store_true",
        help="Reconcile entries.canonical.json and entries.personal.json (canonical supersedes matching personal entries).",
    )
    parser.add_argument(
        "--add-personal-json",
        metavar="JSON_OR_FILE",
        help="Enrich entries.personal.json with a JSON object (inline JSON or @file.json) if not already canonical.",
    )
    parser.add_argument(
        "--query",
        metavar="KEYWORDS",
        help="Search reconciled canonical + personal catalog offline (<50ms scoring).",
    )
    parser.add_argument(
        "--sync-upstream-readme",
        metavar="PATH_OR_URL",
        help="Sync upstream awesome-re entries.json, README/category Markdown, or clone directory into entries.canonical.json and reconcile.",
    )
    parser.add_argument("--upstream-commit", default="", help="Optional upstream Git commit SHA when syncing.")
    parser.add_argument("--category", default=None, help="Optional category substring filter for --query.")
    parser.add_argument("--lang", default=None, help="Optional exact primary language filter for --query.")
    parser.add_argument("--min-stars", type=int, default=0, help="Minimum GitHub stars filter for --query.")
    parser.add_argument("--include-archived", action="store_true", help="Include archived repos in --query.")
    parser.add_argument("--limit", type=int, default=12, help="Maximum results to return for --query.")
    parser.add_argument("--canonical-path", default=str(DEFAULT_CANONICAL_PATH), help="Path to entries.canonical.json.")
    parser.add_argument("--personal-path", default=str(DEFAULT_PERSONAL_PATH), help="Path to entries.personal.json.")
    parser.add_argument("--json", action="store_true", help="Emit machine-readable JSON output.")
    return parser


def _format_human_results(report: Mapping[str, Any]) -> str:
    results = report.get("results") or []
    header = (
        f"Searched {report.get('total_searched', 0):,} entries "
        f"(canonical={report.get('canonical_count', 0):,}, personal={report.get('active_personal_count', 0):,}) "
        f"in {report.get('elapsed_ms', 0)} ms — {len(results)} match(es):"
    )
    if not results:
        return header + "\nNo matches. Try broader product/vendor keywords or check official vendor APIs first."
    lines = [header]
    for idx, item in enumerate(results, start=1):
        src_badge = str(item.get("catalog_source") or "canonical").upper()
        stars = item.get("stars")
        meta_bits = [
            f"[{src_badge}]",
            f"★{int(stars):,}" if stars is not None else None,
            item.get("lang") or None,
            item.get("license") or "NO-LICENSE",
            f"pushed {item['pushed']}" if item.get("pushed") else None,
            "ARCHIVED" if item.get("archived") else None,
        ]
        where = str(item.get("category") or "")
        if item.get("subcategory"):
            where = f"{where} > {item['subcategory']}"
        lines.append(
            f"{idx}. {item.get('name', 'unnamed')}  " + " · ".join(b for b in meta_bits if b)
        )
        if item.get("url"):
            lines.append(f"   {item['url']}")
        lines.append(f"   {item.get('desc', '')}  [{where}]")
    return "\n".join(lines)


def main(argv: Optional[Sequence[str]] = None) -> int:
    parser = build_cli_parser()
    args = parser.parse_args(argv)
    canonical_path = Path(args.canonical_path)
    personal_path = Path(args.personal_path)

    if not any((args.reconcile, args.add_personal_json, args.query is not None, args.sync_upstream_readme)):
        parser.print_help(sys.stderr)
        return 2

    if args.sync_upstream_readme:
        sync_res = sync_upstream_source(
            args.sync_upstream_readme,
            canonical_path=canonical_path,
            personal_path=personal_path,
            upstream_commit=args.upstream_commit,
        )
        print(json.dumps(sync_res, indent=2, ensure_ascii=False))
        return 0

    if args.add_personal_json:
        payload = _parse_json_arg(args.add_personal_json)
        enrich_res = enrich_personal_entry(
            payload,
            personal_path=personal_path,
            canonical_path=canonical_path,
        )
        print(json.dumps(enrich_res, indent=2, ensure_ascii=False))
        return 0

    if args.reconcile:
        rec_res = merge_and_reconcile_catalogs(
            canonical_path=canonical_path,
            personal_path=personal_path,
            write_personal=True,
        )
        summary_out = {k: v for k, v in rec_res.items() if k != "merged_entries"}
        print(json.dumps(summary_out, indent=2, ensure_ascii=False))
        return 0

    if args.query is not None:
        q_res = query_catalog(
            args.query,
            canonical_path=canonical_path,
            personal_path=personal_path,
            category=args.category,
            lang=args.lang,
            min_stars=args.min_stars,
            include_archived=args.include_archived,
            limit=args.limit,
        )
        if args.json:
            print(json.dumps(q_res, indent=2, ensure_ascii=False))
        else:
            print(_format_human_results(q_res))
        return 0

    return 0


if __name__ == "__main__":
    sys.exit(main())

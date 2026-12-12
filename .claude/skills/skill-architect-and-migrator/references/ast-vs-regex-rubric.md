# AST vs. Regex Selection & Skill Script Security Rubric (`ast-vs-regex-rubric.md`)

## 1. When to Use Regex (Group A: Lexical Tokens)
Use regular expressions (`re` module) ONLY for flat lexical tokens that do not have nested structure, code fences, or multiline structural grammar:
- **Identifier Slugs & Anchors:** `^[@a-zA-Z0-9_.-]+$` (e.g., `[@fr:FR-01]`, `EP-01`, `host/owner/repo`)
- **Primitive Formatting:** ISO 8601 timestamps, UUIDs, SHA-256 hex digests
- **Single-Word Keywords:** Exact word boundaries `\b(ACTIVE|DRAFT|SUPERSEDED)\b`
- **Clean String Sanitization:** Replacing illegal filesystem characters `[^a-zA-Z0-9_.-]`

---

## 2. When to Use AST / Safe Parsers (Group B: Structural Markup)
Regular expressions fail silently on nested, fenced, or recursive syntax. Use AST or structured parsers (`MarkdownASTParser`, `html.parser`, `ast`, Tree-sitter, `yaml.safe_load`, `json.loads`) for:

| Structural Target | Signature ID | Why Regex Fails | Recommended Replacement |
| :--- | :--- | :--- | :--- |
| **Markdown Headings** | `SIG_MD_HEADING` | Matches `#` inside fenced code blocks or table cells | `MarkdownASTParser.parse_sections(content)` |
| **Markdown Tables** | `SIG_MD_TABLE` | Breaks on escaped pipes and inline backticks | `MarkdownASTParser.parse_table_rows_by_header(text, headers)` |
| **YAML Frontmatter** | `SIG_FRONTMATTER_OR_YAML` | Triggers on horizontal rules `---` in document body | `MarkdownASTParser.parse_frontmatter(content)` / `yaml.safe_load()` |
| **HTML / DOM Nodes** | `SIG_HTML_DOM` | Fails on nested tags, attributes with `>`, self-closing tags | `html.parser.HTMLParser` or DOM queries |
| **Code Declarations** | `SIG_CODE_DECLARATION` | Cannot track syntax scope, comments, or docstrings | Python `ast.parse()`, Tree-sitter, or `MarkdownASTParser.extract_code_blocks()` |
| **Multiline Blocks** | `SIG_MULTILINE_BLOCK` | Vulnerable to catastrophic backtracking (ReDoS) and spikes | `MarkdownASTParser` or line-oriented state machine |

---

## 3. Security & Reliability Hotspot Audit for Skill Scripts & `tool.yaml` (`skills/*/scripts/*`, `.iwish/tools/*`)
Whenever a skill bundles helper scripts or declares a V10 Native Tool (`tool.yaml` conforming to `schemas/tool-manifest.schema.json`):
1. **Zero Arbitrary Execution:** Ban `eval()`, `exec()`, `pickle.loads()`, `yaml.load()` without `SafeLoader`, and remote `curl ... | python3 / bash` fallback pipes.
2. **No Shell Injection:** Invoke subprocesses with list arguments (`shell=False`) and explicit path resolution/normalization; verify custom tools cleanly with `iwish tool smoke-test` before promotion (`iwish_tool_exec`).
3. **No Silent Failure Swallowing:** Ban `except Exception: pass` / bare `except:` masking internal runtime failures. Catch narrow exception types, log structured diagnostics, and degrade or exit deterministically.
4. **Zero Hardcoded Secrets/Models/Paths:** Never embed user tokens, IDE-specific local binary paths without fallback, or closed model IDs inside scripts or `harnesses/*.py`.

---

## 4. Zero-Bureaucracy Sentinel Policy
- Static analysis identifies structural regex and emits `SENTINEL_AST_SUGGESTION` (exit 0) with a 1-line `MarkdownASTParser` snippet.
- Already-seen warnings are cached out-of-band in `.iwish/state/scratch/ast_policy_seen.json` (zero in-file `# pragma` clutter).

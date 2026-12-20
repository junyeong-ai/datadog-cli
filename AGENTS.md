# Development guide

`datadog-cli` is a read-only Datadog client. Never add a command, operation, or MCP tool that modifies Datadog resources or returns credential material.

## Access and credentials

- Approve an operation in `api/policy.json` or a tool in `api/mcp-tools.json` from its official documentation, never from its name, HTTP method, or server annotation: some GET endpoints return credentials. `api/README.md` describes the review.
- Credentials come only from config files and the environment. A command-line flag would expose them in shell history, process listings, and agent transcripts. Errors, logs, and `config show` never contain a credential or an excerpt of a config file.
- Only the global config selects an authentication method or an OAuth site, so that a cloned repository's `.datadog.toml` cannot start a credential process or redirect a token. When a credential provider fails, stop; never fall back to another key, token, session, or site.
- Build every authenticated HTTP client with `client_builder` in `src/datadog/transport.rs`. It blocks redirects, on which reqwest would forward the API keys to another host.
- This repository is public. Tests, examples, and changelog entries use invented data, never a response from a real organization.

## New commands and endpoints

The existing tests do not cover a command you add:

- Read the endpoint's contract at https://docs.datadoghq.com/api/latest/ before writing its path, body, limits, or pagination. Commands with similar names use different envelopes.
- Send query strings unchanged; never parse or rewrite them.
- A missing or mistyped required field is an error. An empty list would read as "no incidents".
- Return the API's `meta` through `with_api_meta`, which puts timeouts and warnings in `.meta.api` and on stderr.
- Set `.pagination.total_count` only from a total the server reports.
- When a summary drops a field, leave another way to retrieve it.
- Release builds abort on panic and wrap on integer overflow: validate input, and use checked arithmetic on user and API values.

## Public contract

- Flags, exit codes, and JSON paths have one current form. Replace a superseded one instead of adding an alias, and write the migration steps under `[Unreleased]` in `CHANGELOG.md`.
- A change users can observe updates `README.md`, `README.en.md`, `.env.example`, and `.claude/skills/datadog-query/SKILL.md` in the same change. Run the commands and `jq` paths you document.

## Checks

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```

| Changed | Also run |
| --- | --- |
| `src/cli/` | `cargo run --locked --example command_reference > docs/command-reference.md` |
| `Cargo.toml`, `Cargo.lock` | `cargo deny check` |
| `api/`, `scripts/*.py` | `python3 -m unittest discover -s tests -p '*_test.py'` |
| `scripts/*.sh` | `shellcheck scripts/*.sh tests/install_test.sh && bash tests/install_test.sh` |
| `.github/` | `actionlint && zizmor .github` |

## Releases

Pushing a `v*` tag publishes a signed public release. Release only on an explicit request: `/release` in Claude Code, or the steps in `.claude/skills/release/SKILL.md` in another agent.

# Datadog CLI

[한국어](README.md) · [Command reference](docs/command-reference.md) · [Changelog](CHANGELOG.md)

A Rust CLI that queries Datadog logs, metrics, traces, and operational resources from a terminal or an AI agent.
**It only reads.** No command modifies Datadog resources or returns credentials.

```mermaid
flowchart LR
    user["You · AI agent"] --> cli(["datadog-cli"])
    cli --> cmd["<b>Dedicated commands</b><br/>logs · metrics · spans …"]
    cli --> query["<b>query</b><br/>900+ API queries"]
    cli --> mcp["<b>mcp</b><br/>300+ specialist tools<br/>DBM · profiling · Kubernetes …"]
    cmd --> api[("Datadog API")]
    query --> api
    mcp --> server[("Datadog MCP server")]
```

Look for a dedicated command first, then use `query`, then `mcp`.

## Installation

```bash
# Latest release (Linux, macOS)
curl -fsSL https://raw.githubusercontent.com/junyeong-ai/datadog-cli/main/scripts/install.sh | bash

# A specific release
curl -fsSL https://raw.githubusercontent.com/junyeong-ai/datadog-cli/main/scripts/install.sh | DATADOG_CLI_VERSION=0.14.0 bash

# From source (requires Rustup and C build tools)
git clone https://github.com/junyeong-ai/datadog-cli
./datadog-cli/scripts/install.sh --source
```

On Windows (x86_64), install the ZIP from [Releases](https://github.com/junyeong-ai/datadog-cli/releases).

| Installed item | Default location | Override |
| --- | --- | --- |
| Binary | `~/.local/bin` | `INSTALL_DIR` |
| [Agent skill](.claude/skills/datadog-query/SKILL.md) | `~/.claude/skills/datadog-query` | `DATADOG_CLI_SKILL_DIR` |

> [!WARNING]
> An installed skill is replaced without a backup. Copy it first if you have edited it.

In Claude Code, the skill pre-approves `datadog-cli` and `jq`. For another agent, copy the skill folder into its skill directory.

To uninstall, run `scripts/uninstall.sh` from the repository, with the same environment variables if you changed a location.

## Getting started

```bash
datadog-cli config init    # creates ~/.config/datadog-cli/config.toml
datadog-cli config edit    # enter api_key and app_key
datadog-cli logs search "service:api status:error" --from 1h
```

To use a token or a browser login instead of keys, see [Authentication](#authentication).

## Dedicated commands

| Data | Example (prefix with `datadog-cli`) |
| --- | --- |
| Log search | `logs search "service:api status:error"` |
| Log aggregation and trend | `logs aggregate "status:error" --group-by service`<br>`logs timeseries "status:error" --from 24h --interval 1h` |
| Metrics | `metrics "avg:system.cpu.user{*}.rollup(avg, 3600)"` |
| Metric formulas and single values | `timeseries "sum:errors{*}" "sum:hits{*}" --formula "a / b * 100"`<br>`scalar "avg:system.cpu.user{*} by {host}"` |
| APM spans and services | `spans "service:api status:error"`<br>`services --owner platform-team` |
| RUM and error tracking | `rum "@type:error"`<br>`error-tracking search "service:api"` |
| Monitors, downtimes, and events | `monitors list`<br>`downtimes --current-only`<br>`events "source:alert status:error"` |
| Incidents and SLOs | `incidents list`<br>`slo list --query checkout` |
| Dashboards, hosts, and teams | `dashboards list`<br>`hosts --filter "env:production"`<br>`teams --keyword platform` |
| Audit trail and LLMs | `audit "@action:login"`<br>`llm-obs --ml-app chatbot --span-kind llm` |

Every option is in `datadog-cli COMMAND --help` and the [command reference](docs/command-reference.md).

### Times

`--from` and `--to` accept three forms.

| Form | Example | Note |
| --- | --- | --- |
| Relative | `15m` `1h` `7d` `now-1h` | Always in the past |
| Absolute | `2026-01-15T09:00:00+09:00` | Requires a UTC offset |
| Unix | `1768435200` | **Seconds**, not milliseconds |

A relative time moves with every command. To compare results or read the next page, pass the `from` and `to` in `.meta.time_range` of the earlier result.

## Other APIs and MCP tools

| Step | API queries | MCP specialist tools |
| --- | --- | --- |
| 1. Find | `capabilities list --search container` | `mcp list --search kafka` |
| 2. Check the input | `capabilities show v2.ListContainers` | `mcp show TOOL` |
| 3. Run | `query v2.ListContainers` | `mcp call TOOL --input '{}'` |

`capabilities` and `mcp list` work without credentials. Input is JSON.

```bash
datadog-cli query v1.GetMetricMetadata --input '{"path":{"metric_name":"system.cpu.user"}}'
datadog-cli query v2.SearchCIAppPipelineEvents --from 1h --max-pages 3
```

- For `query`, `.data` is the original API response. Dedicated commands reshape theirs, so their `jq` paths differ.
- Input is validated against the schema before it is sent, and misnamed fields are rejected.
- By default, `query` stops at 60 seconds, 4 calls, or 8 MiB. Change these with `--deadline`, `--max-calls`, and `--max-bytes`.
- A listed operation can still fail, depending on your organization's products and permissions.
- `capabilities list --all` shows excluded APIs with the reason. The [contract policy](api/README.md) explains the selection.

## Authentication

| Method | Requires | Suited to |
| --- | --- | --- |
| `api-keys` | `DD_API_KEY` and `DD_APP_KEY` | General use; service account keys for unattended runs |
| `token` | `DD_TOKEN` (PAT, SAT, or OAuth access token) | SATs for unattended runs |
| `oauth` | A session logged in with [Pup 2.0+](https://github.com/DataDog/pup) | Browser login without creating keys |

`--auth-method` selects the method, then `[auth].method` in the global config. With neither, a token is used, or API keys if there is no token.
If the selected method fails, the command stops. It never tries another key or session.

### OAuth setup

```bash
pup auth login --site datadoghq.com --org cli-read --scopes timeseries_query,logs_read_data
```

```toml
# ~/.config/datadog-cli/config.toml
site = "datadoghq.com"    # must match the login site

[auth]
method = "oauth"
pup_org = "cli-read"      # Pup session name; you choose the actual organization in the browser
```

The scope each API needs is at `.data.security` in `capabilities show OPERATION`.

## Configuration

Later sources win. Each overrides only the fields it sets.

| Order | Source | Note |
| --- | --- | --- |
| 1 | `~/.config/datadog-cli/config.toml` | The only place for `[auth]` |
| 2 | `.datadog.toml` | The first one found from the current directory upward |
| 3 | `DD_SITE`, `DD_TAG_FILTER`, and the credential variables above | `.env` files are not read |
| 4 | Options such as `--site` and `--format` | Credentials are not accepted as options |

Credentials are the exception: when a source sets only keys, tokens from earlier sources are ignored.

```bash
datadog-cli config show    # effective configuration with secrets masked
datadog-cli config path    # the file config edit opens: the project file if there is one
```

- Supported sites are in the [command reference](docs/command-reference.md#supported-sites).
- `tag_filter` selects which tags are printed. It does not filter results.
- Transient network errors and HTTP 408, 429, and 5xx are retried. If the server asks for a wait over 30 seconds, the command fails at once.
- HTTP(S) proxy settings are honored.

## Output

| `--format` | Content |
| --- | --- |
| `json` (default) | Data, pagination, and metadata |
| `jsonl` | One record per line, without pagination or metadata |
| `table` | A table for reading in a terminal |

> [!IMPORTANT]
> Exit code 0 can still mean partial results. Check the warnings on stderr or `.meta.api`.

### Next page

Lists return one page. Pass the value from `.pagination` back in the option of the same name.

```bash
datadog-cli spans "service:api" --limit 100 --format json > page.json
jq -r '.pagination.next_cursor // empty' page.json    # pass this to --cursor
```

Some APIs use `next_offset` with `--offset`, or `next_page` with `--page`. `null` marks the last page. A `null` `total_count` means the total is unknown.

### Exit codes

| Code | Meaning | Code | Meaning |
| --- | --- | --- | --- |
| `0` | Success | `5` | Rate limit |
| `1` | Input or configuration error | `6` | Network error or timeout |
| `2` | Command syntax error | `7` | Unexpected response format |
| `3` | Credentials, authentication, or permission | `130` | Ctrl+C |
| `4` | API error | | |

`--error-format json` prints the error as one JSON line on stderr. `.error.kind` separates missing credentials (`credentials`), rejected credentials (`authentication`), and missing permissions (`permission_denied`).

## Development

See [AGENTS.md](AGENTS.md) for development rules and checks.

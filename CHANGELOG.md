# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.14.0] - 2026-12-25

### Changed

- Dependencies are updated, including jsonschema 0.67.0, rmcp 3.17.0, and tokio 1.55.0. Building from source requires Rust 1.101.0.
- The bundled API contract follows datadog-api-client-rust 40ea22f (2026-12-23): 2,270 operations, 971 queries.
- `query` takes only the operation ID, which determines the API. Remove the domain: `query containers v2.ListContainers` becomes `query v2.ListContainers`.
- `--search` of `capabilities list` and `mcp list` finds entries that contain every word in any order, instead of one literal phrase, and also reads descriptions, domains, and toolsets. Entries with every word in their name come first, and a search that finds nothing says where else to look on stderr.
- Errors for an unknown operation, domain, or MCP tool name the closest entries.
- `capabilities list` entries contain `id`, `domains`, `summary`, and `preview`, and with `--all` also `access` and `reason`. Read `method`, `path`, `security`, and `deprecated` from `capabilities show`.
- Every command with `--from` and `--to` reports the range it queried in `.meta.time_range`, in a form both options accept, so a relative range can be repeated exactly. It replaces `.meta.from` and `.meta.to` of `metrics`, `timeseries`, `scalar`, `logs aggregate`, and `logs timeseries`, and `.meta.context.time_range` of `query`.
- Metric point timestamps and `last_reported` of `hosts` are RFC3339, such as `2026-01-15T09:00:00+00:00` instead of `2026-01-15 09:00:00 UTC`. A metric point without a time has a null `timestamp` instead of `N/A`.
- `metrics` no longer reports `.unit`, which repeated only the first of `.units` and lost the denominator of a rate. Read `.units`.
- An MCP tool that the server does not offer is reported with the permissions that may be missing and the tools its toolset does offer. Help lists global options separately from the options of a command.
- Datadog renamed three MCP tools. Call `get_monitor_templates`, `monitor_groups_search`, and `validate_monitor_definition` instead of `get_datadog_monitor_templates`, `search_datadog_monitor_groups`, and `validate_datadog_monitor`.

### Added

- 19 reviewed query operations: the users and accounts an Error Tracking issue affects, metrics filtering rules and entries, notebook folders, signal grouping strategies, Fleet Automation access scopes, and OpenAI Compliance integration accounts. The two Error Tracking impact queries accept `--from` and `--to`.
- Three reviewed MCP tools: `recommend_monitor_threshold`, `get_datadog_folder`, and `search_datadog_folders`.

## [0.13.0] - 2026-12-20

### Changed

- The `datadog-query` skill is one `SKILL.md`, and it leaves command syntax to `datadog-cli COMMAND --help`, which describes the installed version. `examples.md` is removed, and `reference.md` moves to `docs/command-reference.md`.
- The installer copies the skill directory from the selected release's source archive, so it installs every skill file that release contains.
- Dependencies are updated, including serde_json 1.0.157, rmcp 3.16.0, jsonschema 0.66.1, jiff 1.1.1, and tokio 1.54.2. serde_json 1.0.157 resolves RUSTSEC-2026-0649, RUSTSEC-2026-0650, and RUSTSEC-2026-0659.
- The bundled API contract follows datadog-api-client-rust ee0eabe (2026-12-18): 2,220 operations, 952 queries. Calls to `datadog-cli query` change as follows:
  - Ten RUM queries spell `RUM` in capitals. Replace `v2.GetRumConfig`, `v2.GetRumMetric`, `v2.GetRumQuotaConfig`, `v2.GetRumReplayPlaylist`, `v2.GetRumSdkConfig`, `v2.ListRumMetrics`, `v2.ListRumReplayPlaylists`, `v2.ListRumReplayPlaylistSessions`, `v2.ListRumReplaySessionWatchers`, and `v2.ListRumReplayViewershipHistorySessions` with the same name spelled `RUM`, such as `v2.GetRUMConfig`.
  - `v2.ListAgentHealthIssues` pages with `page[limit]` and `page[offset]`. Replace `page[size]=N` with `page[limit]=N` and `page[number]` with the offset of the first issue.
  - `v2.AggregateCases` needs a time range, without which the API returns 400. Add `--from` and `--to`.
  - `v2.ListLLMObsCustomEvalConfigs` and `v2.GetLLMObsCustomEvalConfig` request `/api/v2/llm-obs/v1/evaluators/custom` instead of the unstable route.
- `v2.SearchCostRecommendations` accepts `--from` and `--to`.
- Four MCP tool descriptions in `mcp list` follow the current official reference.

### Removed

- `v2.GetChangeRequest`, `v2.GetCloudWorkloadSecurityAgentRule`, and `v2.ListCloudWorkloadSecurityAgentRules`, which Datadog removed from its API contract. Use `v2.GetCSMThreatsAgentRule` and `v2.ListCSMThreatsAgentRules` for Workload Protection agent rules.
- `v2.GetJourneyRecommendedTests`, which Datadog deprecated and which returns no new recommendations. Read the `test_suite` of `v2.GetJourney` for the tests configured for a journey.

### Added

- 98 reviewed query operations, including On-Call teams, detection rule health, remediation groups, Workload Protection agent events, Error Tracking ingestion, RUM session timeseries, experiment holdouts and bandits, GPU benchmarks, telemetry quotas, tag aggregation rules, and cloud and AI provider integration accounts. The RUM timeseries, Error Tracking ingestion, bandit, cost aggregation, and agent event queries accept `--from` and `--to`.
- 49 reviewed MCP read and analysis tools, including On-Call schedules and pages (`on-call`), Amazon ECS resources (`ecs`), Kafka configurations and schemas (`data-streams`), Fleet Automation agents and deployments (`fleet-automation`), Bits guardrails (`bits-guardrails`), Autonomous Ops runs (`investigator`), and APM sampling and retention settings. The `on-call` and `fleet-automation` toolsets are in Preview and need access from Datadog.

### Fixed

- The skill ranks span, CI, and RUM groups by count. Its CI pipeline example omitted `sort`, so the API returned the first ten pipelines in alphabetical order instead of those with the most failures.
- Span examples select errors with `status:error`, as the Datadog documentation does, instead of `error:true`.

## [0.12.0] - 2026-11-28

### Changed

- The latest accepted time is 9999-12-30T22:00:00Z instead of 9999-12-31T23:59:59Z, because times are now parsed with jiff, which represents instants up to that bound. Scripts that pass a later sentinel such as `9999-12-31T23:59:59Z` or `253402300799` fail with exit code 2; pass `9999-12-30T22:00:00Z`, `253402207200`, or `now` instead.
- Absolute times accept ISO 8601 calendar date-times with a UTC offset besides RFC3339, such as `2024-01-01T09:00+0900` from `date +%z`. An RFC 9557 time zone annotation is accepted, and the offset determines the instant. Times without an offset remain CLI usage errors.
- Rust 1.100.1 is the required version, matching `rust-toolchain.toml`; 0.11.0 declared Rust 1.97. Dependencies are updated, including rmcp 3.12.0, jsonschema 0.63.2, clap 4.6.10, and toml 1.2.3, and chrono is removed because it is unmaintained (RUSTSEC-2026-0543). CI actions and tools use their latest releases.
- The bundled API contract follows datadog-api-client-rust 5c2a920 (2026-11-16): 2,033 operations, 858 queries. `v2.SnoozeIssue` is excluded because it changes an error-tracking issue's state.

### Fixed

- `mcp show` and `mcp call` report `Advertised tools: none` when the server exposes no tools to the identity, instead of ending the error with an empty list. Advertised tool names are bounded and escaped like other server-supplied names.

## [0.11.0] - 2026-11-16

### Changed

- Credentials are read only from config files and the environment. The global `--api-key`, `--app-key`, and `--token` options are removed because command-line values appear in process listings, shell history, and agent transcripts; set `DD_API_KEY` and `DD_APP_KEY`, `DD_TOKEN`, or the config file fields instead. `--site`, `--auth-method`, and `--pup-org` still apply per command.
- `--auth-provider pup` is removed; use `--auth-method oauth`.
- `defaults.format` accepts only `json`, `jsonl`, and `table`, like `--format`. `jsonlines` and case variants such as `JSON` fail with exit code 1.
- `dashboards list` and `dashboards get` return API fields unchanged. The `created`, `modified`, and `author` aliases are removed; read `created_at`, `modified_at`, `author_handle`, and `author_name`.
- `config show` reports configurations without `[auth].method` as `automatic (token/key precedence)` with source `default`.
- The bundled API contract follows datadog-api-client-rust 27c8a13 (2026-11-16): 2,032 operations, 858 queries. Upstream removed `v2.DownloadCloudWorkloadPolicyFile` and `v2.ListNetworkHealthInsights`, moved CSM ownership operations to `/api/v2/security/ownership` and cloud authentication operations to `/api/v2/wif`, and deprecated `v1.CreateEvent`.
- MCP `list_assistant_conversations` and `get_assistant_conversation_history` are replaced by `list_chat_conversations` and `get_chat_conversation_history` in the `chat` toolset, following the official reference. The `assistant` toolset is removed.
- Development uses Rust 1.100.0; Rust 1.97 remains the minimum supported version. Dependencies are updated, including rmcp 3.10.0, jsonschema 0.61.2, and toml 1.2.1, and CI actions and tools use their latest releases.

### Added

- 66 reviewed query operations, including Agent Health issues, AI Gateway configuration and usage, Bits Security Analyst investigations, On-Call pages and escalation policies, feature flag history, RUM archives and recovery, team hierarchy members, Custom OIDC workload identity federation, and `v2.GetIssueImpact` with `--from`/`--to`.
- 21 reviewed MCP read and analysis tools: log archive, index, and pipeline configuration (`logs-configuration`), GPU and LLM inference monitoring (`gpu-monitoring`), Live Processes search (`processes`), Markdown notebook reads, APM error dependency analysis, documentation search (`documentation`), and Bits Chat conversation reads.

### Fixed

- HTTP clients bypass proxies only for loopback destinations. With `HTTP(S)_PROXY` set and loopback absent from `NO_PROXY`, tests against local mock servers failed or stalled; Datadog requests still honor proxy settings.
- Nine `ddsql` and `reference-tables` MCP tool descriptions in `mcp list` no longer include the reference's toolset header.

## [0.10.0] - 2026-10-24

### Changed

- Time arguments use one grammar: `now`, past offsets (`15m`, `1h`, `7d`, `now-1h`, `2 hours ago`; units s, m, h, d, w), RFC3339, or Unix seconds. Offsets always point into the past, and `--from` defaults to `1h`. Other forms, including weekday names, months, and future offsets, are rejected as CLI usage errors with exit code 2 instead of being interpreted. Previously `1h` resolved to one hour in the future and `monday` to the next Monday.
- Times must fall between 1970-01-01T00:00:00Z and 9999-12-31T23:59:59Z. Reversed time ranges and offsets that resolve outside that range fail with exit code 1 before configuration or credential providers run. The `invalid_time` error kind is removed.
- Query request objects that declare properties reject undeclared fields, and `capabilities show` input schemas state this with `additionalProperties: false`. Datadog ignored some misspelled fields, such as `filter.qurey` in `v2.ListLogs`, and returned unfiltered results with exit code 0.
- `--error-format json` distinguishes unavailable local credentials and OAuth provider failures (`credentials`) from credentials Datadog rejected (`authentication`, now with `http_status: 401`). Both keep exit code 3; the text prefix for local failures is `Credentials unavailable:`.
- Every list output reports one `.pagination` object: `returned`, `total_count`, `has_next`, `has_next_is_estimate`, and one continuation, `next_cursor`, `next_offset`, or `next_page`, which is `null` on the last page. `mcp list` moves it from `.meta.pagination` to `.pagination`. `query` is not a list output: its cursor collection state moves from `.meta.pagination` to `.meta.result` as `pages`, `has_next`, and `next_cursor`. The `total`, `page`, and `page_size` fields are removed; `total` repeated the returned count when the server reported no total.
- Paging flags are `--limit` for the page size and `--cursor`, `--offset`, or `--page` for continuation. `--count` becomes `--limit` and `--start` becomes `--offset` for `hosts`, `services`, `downtimes`, `dashboards list`, and `incidents list`; `--page-size` becomes `--limit` for `monitors list` and `teams`.
- `capabilities domains` entries report `id`, `queries`, `preview_queries`, and `excluded`. The `name` field repeated the ID's words, and `operations` equaled `queries` unless `--all` was given; the default output shrinks from 15.3 KB to 11.1 KB.
- Query responses that deviate from the bundled contract are returned with `meta.result.schema_violations` and a stderr warning instead of failing with exit code 7. On 2026-10-24, `v2.ListTeams`, `v1.ListHosts`, and `v1.ListLogIndexes` returned null in documented numeric fields and failed entirely. Malformed pagination cursors and DDSQL states still fail with exit code 7, processing errors that metric queries report inside the response fail with exit code 4, and unmapped processing states are reported as `unknown`.

### Fixed

- `query` no longer applies the dedicated commands' stricter response models to metric, metric formula, Agent Observability span, and incident operations. For example, `v1.QueryMetrics` series without `scope` or `expression` failed with exit code 7; such responses are now returned, and any deviation from the contract is reported like other responses.
- Offset continuations of `hosts`, `services`, `downtimes`, and `slo list` start after the records actually returned, so a page the server shortens no longer skips records.
- Host metrics (`cpu`, `iowait`, `load`), log index daily limit settings, and team list `next_offset`/`prev_offset` accept the null values returned by the API.

## [0.9.5] - 2026-10-24

### Changed

- Schema validation errors for query inputs, query responses, and MCP arguments and results list up to ten violations with their location and expected constraint, such as allowed values, limits, missing properties, and unexpected property names. Supplied values stay masked; names, locations, and schema text are escaped and length-bounded.
- Config commands reject `--format` with exit code 1 instead of ignoring it.
- The query skill pre-approves only `datadog-cli` and `jq` commands in Claude Code. Agent guidance names dedicated commands consistently, documents exit code 1 and JSONL output for array responses, and requests JSON explicitly when parsing.
- Dependencies are updated, including tokio 1.54.1, rmcp 3.7.0, and jsonschema 0.60.1.
- Release builds no longer restore CI caches, releases are published with the GitHub CLI, and workflows are audited with zizmor.

### Fixed

- Monitor list queries accept the null `options.notify_by` returned by the API.
- Unknown MCP toolsets list the reviewed toolsets, and a query with the wrong domain names the operation's domains. Paging options state their maximums in help.
- Missing-credential errors name the environment variables and config fields of the selected authentication method instead of command-line secret flags.

### Removed

- Parsing microbenchmarks.

### Documentation

- Both READMEs share one section order and describe current behavior; per-version migration steps are recorded in this changelog.

## [0.9.4] - 2026-10-19

### Fixed

- Nullable API enums accept null while retaining their declared non-null values, including report delivery formats and incident field categories.
- Nullable composed schemas preserve null independently of their non-null alternatives. Agent Observability dataset and experiment values retain arbitrary JSON as documented by the official model.

## [0.9.3] - 2026-10-19

### Fixed

- Nullable referenced API fields accept documented null values, including dashboard default timeframes and custom rules without revisions. Referenced non-null constraints and directional field annotations remain validated.

## [0.9.2] - 2026-10-19

### Fixed

- Webhook configuration reads are excluded because configured URLs can include reusable Basic authentication credentials. The analysis catalog retains 794 reviewed queries.
- Interrupted prebuilt downloads remove their temporary files while preserving the installed binary and skill.

## [0.9.1] - 2026-10-19

### Fixed

- MCP stream reconnection is rejected before sending HTTP requests, including server-directed SSE retries and interrupted background streams. Initial connections remain supported; clean optional stream completion preserves tool results, and network failures remain errors.
- Query request deadlines cap network timeouts to the remaining execution budget before adding them to the platform clock, preventing overflow after delayed authentication.
- Agent guidance identifies `pagination.returned` as the response record count.

## [0.9.0] - 2026-10-19

### Added

- Offline `capabilities` discovery and schema-validated `query` execution for 795 reviewed read and analysis operations from a pinned official Datadog OpenAPI snapshot. Excluded operations retain explicit policy reasons.
- Official MCP integration for 258 reviewed tools, including specialist DBM, profiling, Kubernetes, data lineage, and server skill discovery. Calls validate current server schemas and use the configured identity and site.
- Shared execution deadlines, call and response-byte budgets, reviewed time mappings, exact JSON Pointer projections, bounded cursor collection, and DDSQL completion polling. Downloads preserve original bytes without overwriting existing files.
- Server-side log grouping through `--group-by` and `--group-limit`, plus structured final runtime errors through `--error-format json`.

### Changed

- Log attributes, monitor evaluation settings, metric unit arrays, span context, and host metadata retain investigation details. Existing CLI result paths remain compatible; the new `query` namespace preserves native API response nesting.
- Rust Agent Observability callers use `LlmObsSearchParams` and `LlmObsFilter` to choose query or structured filters. The modes are mutually exclusive in the CLI and API executor.
- Agent guidance includes product-specific investigation examples and progressively loaded command/schema discovery. Command reference syntax remains generated from Clap.

### Fixed

- Pagination distinguishes authoritative totals and continuations from estimates. Malformed required responses, metric processing errors, and misaligned result arrays fail explicitly.
- HTTP 403 has a distinct machine-readable error kind while retaining exit code 3. Server warnings and timeout diagnostics remain visible across output formats and collected pages.
- OAuth credential processes share a bounded per-site OS lock, preventing concurrent token refresh writes without changing the selected identity.
- OpenAPI request/response-only requirements are interpreted separately, preserving valid monitor-validation requests and Microsoft Sentinel destination responses. Credential-bearing configuration endpoints are excluded from the analysis policy.
- Verified nullable metric metadata and organization attributes match observed API responses without weakening unrelated schema validation. Network timeouts outside the platform clock range are rejected.

## [0.8.0] - 2026-10-17

### Added

- Global `[auth]` selects `api-keys`, `token`, or `oauth` with a named Pup session. `--auth-method` and explicit CLI credentials override the default; environment values supply only the selected credential type. Configurations without `[auth]` retain legacy precedence.
- `config show` reports the selected authentication method, source, and session without invoking Pup. Rust callers can use asynchronous `Config::load_with_options(ConfigOptions)`.

### Changed

- OAuth session requirements are validated after configuration resolution. Project `[auth]` is rejected, and a conflicting project OAuth site requires an explicit trusted override. `--auth-provider pup` remains supported.
- Synchronous `Config::load` returns an error for OAuth configurations; Rust callers use asynchronous `Config::load_with_options`.

### Fixed

- Global configuration uses the standard library's home-directory resolution, honoring `USERPROFILE` on Windows and removing the `dirs` dependency.
- Skill installation and removal no longer create discoverable backup copies. Installation stages replacement files in temporary storage outside the skill directory.

## [0.7.0] - 2026-10-17

### Added

- Explicit Pup OAuth integration through `--auth-provider pup --pup-org <session>`. The selected site and named session are fixed, static credentials are ignored, provider execution is bounded, and failures never fall back to another identity. Pup owns login, storage, and refresh.

### Changed

- Dashboard models retain optional configuration in `extra` maps. `DashboardSummary` is a JSON Map alias; `AuthorInfo`, `TemplateVariable`, and `WidgetLayout` were removed.

### Fixed

- Dashboard output preserves author fields, multi-value template defaults, variable types, column breaks, and extension settings while retaining existing timestamp and author aliases.
- Configuration warnings and final errors use fallible stderr writers. Closed diagnostic pipes preserve valid results and original failure exit codes.

## [0.6.0] - 2026-10-17

### Changed

- RUM records preserve the full event details map at `attributes`, including application, view, session, resource, error, and custom fields. Stack truncation and `--full-stack-trace` apply to `attributes.error.stack`.
- Rust RUM models follow the official nested API schema. The separate detail models were removed; cursor metadata and page models now retain extension fields in `extra` maps.

### Fixed

- Cursor searches and log aggregations retain server metadata at `meta.api`. Server timeouts and response warnings are also written to stderr independently of logging filters, including JSONL and table output. Nonfatal warnings retain successful partial results and exit code 0.
- Incident detail queries preserve requested related resources at `meta.included`, consistently with incident lists.

## [0.5.0] - 2026-10-17

### Changed

- Scalar JSON preserves ordered API columns at `data.columns`, including duplicate or absent names, types, values, unit metadata, and extension fields. JSONL emits one columnar response body; table output projects columns into rows with indexed headers.
- Rust timeseries and scalar client methods return validated typed attributes instead of raw response envelopes.

### Fixed

- Metric processing errors, including HTTP 200 formula errors, return exit code 4 rather than successful empty data. Invalid response shapes and misaligned arrays return decode errors; explicit empty arrays remain valid.
- Foreground editor interrupts are registered before launch and handled outside API cancellation. The parent waits for the editor, preserves editors that continue after Ctrl+C, and returns 130 when the editor exits interrupted.

## [0.4.1] - 2026-10-17

### Fixed

- Configuration editing supports editor arguments and quoted executable paths using platform-specific argument parsing, without invoking a shell. Empty commands and invalid POSIX quoting fail explicitly.
- Public timeseries and scalar query methods validate 1–26 metric queries before making requests. CLI and client share the query limit, and query names no longer use unchecked integer conversion.
- Environment examples correctly describe inherited tag filters when `DD_TAG_FILTER` is unset.

## [0.4.0] - 2026-10-17

### Removed

- `metrics --max-points` and automatic query rewriting. Metric expressions now pass through unchanged. Use explicit `.rollup(aggregation, seconds)` or `timeseries --interval seconds` instead; neither option promises an exact maximum point count.

### Fixed

- Source installation delegates artifact discovery to Cargo and stages the native executable, honoring custom target directories while overriding configured cross-compilation targets.
- Retryable HTTP responses honor `Retry-After`, including 503. Conflicting rate-limit headers use the longer wait; waits beyond 30 seconds return the original error and exit code.
- Installation documentation separates script-managed binaries from Cargo-managed binaries and pairs each method with its matching uninstall command.

## [0.3.0] - 2026-10-17

### Changed

- Development toolchain pinned to Rust 1.99.1; Rust 1.97 remains the minimum supported version.
- Runtime and development dependencies updated against the October 17, 2026 registry; unused test dependencies and benchmark features removed.
- Global and project config fields now merge before environment and CLI overrides. Explicit credentials in a higher source select the authentication method; unknown config fields and zero timeouts fail validation.
- Obsolete `[defaults]` keys `time_range`, `limit`, and `page_size`, which queries never applied, fail validation as unknown fields. Set time ranges and counts with command options.
- HTTP transport separated from endpoint definitions, with sensitive authentication headers, disabled redirects, one retry policy, full-jitter backoff, `Retry-After` handling, and a configurable total timeout.
- JSONL consistently emits data without envelopes for detail and aggregate results; use JSON to retain metadata. Configuration display fully redacts credentials.
- Tables support detail objects and propagate output errors. Configuration output/edit/path consistently use the nearest project file when present.
- Query skill narrowed to supported read operations; command reference generated from Clap and checked in CI. English/Korean documentation and environment examples aligned with behavior.
- CI actions and installed tools updated and pinned; tests include Windows and release builds include Intel macOS. Duplicate Codecov configuration removed.
- Installer fails on binary download/checksum errors, keeps release-matched skill files, and compares skills by content rather than a duplicated version field.

### Fixed

- Reversed time ranges, integer timestamp overflow, empty tag-filter prefixes matching every tag, and `RUST_LOG` directives being overridden by the default level.
- Broken-pipe errors in table/config output and stale jq/cursor paths in skill examples.
- Overflow from extreme timeseries intervals, existing config format aliases, and latest-alias checksums.
- Binary installs stage replacements before overwriting an existing executable. Source installs honor the repository toolchain and lockfile. Configuration initialization creates files exclusively with private Unix permissions.

## [0.2.0] - 2026-07-10

### Added

- Personal access token authentication (`--token`, `DD_TOKEN`, config `token`) sent as `Authorization: Bearer`; takes precedence over the api/app key pair
- `timeseries` and `scalar` commands: v2 cross-product metric queries with multi-query formulas (`--formula "a / b * 100"`)
- New read commands: `slo list|get`, `incidents list|get`, `error-tracking search|get`, `downtimes`, `audit`, `teams`
- `llm-obs` command: LLM Observability span search (preview API) with `--ml-app` / `--span-kind` filters
- `logs search --storage-tier` (indexes, online-archives, flex)
- Cursor pagination now returns the next cursor at `pagination.next_cursor` (logs, events, spans, rum, audit, llm-obs)
- Differentiated process exit codes: 3 auth, 4 API, 5 rate limit, 6 network/timeout, 7 decode
- Integration test suite (wiremock) covering the HTTP layer, retry policy, and per-endpoint request shapes; criterion benchmarks

### Changed

- `[defaults]` config keys `time_range`, `limit`, and `page_size` removed: they were parsed but never applied to any command (command flags carry the defaults)
- Rust 1.97 (pinned via `rust-toolchain.toml`); reqwest 0.13, toml 1.x, and all dependencies updated
- Events migrated from the deprecated v1 API to `POST /api/v2/events/search` (query-based CLI surface)
- Spans search migrated to the canonical `POST /api/v2/spans/events/search` envelope
- Services now list Software Catalog entities (`GET /api/v2/catalog/entity`) with `--kind/--name/--owner/--include`
- Retry policy redesigned: only transient failures retry (transport errors, 408/429/5xx); 429 honors `x-ratelimit-reset`; capped exponential backoff
- Typed clap argument structs flow end-to-end (validation at the CLI boundary; ranges and enums enforced)
- Config split into on-disk optional schema and resolved validated `Config`; malformed config files now fail loudly
- Site validation uses the complete whitelist of 9 Datadog regional sites (adds ap2, uk1, us2-fed)
- JSON output is compact when piped, pretty on a terminal; table output renders the union of row fields
- `--format` accepted after subcommands (global flag)
- Install script is safe for `curl | bash`: non-interactive defaults, required checksum verification, temp-dir downloads, skill fetched from the release tag

### Fixed

- Multibyte UTF-8 input no longer aborts the process in token masking (`config show`) and span field truncation
- Bare-integer timestamps outside the Unix-seconds range (e.g. millisecond timestamps) are rejected with a clear error instead of querying a garbage time window
- Transport errors (connection failures, timeouts) are now retried; 4xx and decode errors fail immediately instead of retrying
- Dashboards list pagination reported `has_next: false` on every page
- `--max-points 0` and `--count 0` caused divide-by-zero aborts
- Broken pipe on stdout (e.g. piping into `head`) exits quietly instead of reporting an IO error
- Tracing output moved to stderr so piped JSON output stays clean

## [0.1.0] - 2025-12-01

Initial release.

# Datadog query contracts

`source.json` pins the official OpenAPI documents by commit and SHA-256. `policy.json`
records the reviewed method, path, access decision, and any execution policy for every
operation. New or changed endpoints require a policy review before regeneration. A query
uses GET or POST, and a POST query states `retry`: `read` when repeating the request has no
effect, `never` when a second submission starts a second job.

`catalog.json` and `v*.schemas.json` are generated, bundled contracts. Queries use the
official parameter and body schemas; schema validation cannot establish access to a
product or the completeness of the organization's telemetry.

Regenerate with the command at the top of `scripts/update_api_catalog.py`.

The weekly Supply Chain workflow runs `scripts/check_contract_drift.py`, which compares `policy.json` and `mcp-reference-tools.json` with the latest upstream contracts and keeps one `contract-drift` issue open while operations or MCP tools await review.

OpenAPI 3.0 schemas are converted to JSON Schema Draft 7 by translating local
references, typed `nullable`, Datadog's nullable references, and boolean exclusive bounds. Nullable enums include null; references and compositions use a union with null, matching documented states such as [custom rules without revisions](https://docs.datadoghq.com/api/latest/static-analysis/show-custom-rule/). Validation constraints,
property names, enum values, and additional properties retain their API meanings.
Request schemas omit `readOnly` properties from required fields; response schemas omit `writeOnly` properties from required fields. Other required fields and property types remain validated. This normalization visits schema positions only, including local referenced definitions, without rewriting default or enum instance data. Examples and OpenAPI-only annotations are omitted. Requests reject unknown parameter
names and undeclared fields of objects that declare properties, because Datadog ignores some
misspelled body fields; objects whose schema permits additional properties stay extensible.
Responses are checked against the published schema; deviations are reported in
`meta.result.schema_violations` and on stderr while the response body is preserved.

`overrides.json` records field or model corrections supported by observed responses
or explicit official model contracts, with source references. Corrections are OpenAPI
keywords, such as `nullable`, applied before conversion so they follow the same
translation as published fields. `AnyValue` preserves
arbitrary JSON as documented by the official SDK despite its contradictory OpenAPI
object constraint. Apply only the evidenced constraint; retain
type validation for other values. Operation-specific documented limits and additional
statuses belong to `policy.json`.

Reviewed time, processing-state, and mutually exclusive filter mappings are explicit
policy entries. Generation verifies that each mapped JSON Pointer exists in the
published schema and that time field types agree with their declared encoding.
These mappings do not infer query syntax, units, or causality from telemetry text.

Credential-bearing resources, remote mutations, deprecated operations, internal APIs,
and operations on a different origin are listed with an exclusion reason. POST search
and aggregation endpoints are individually reviewed. A GET method does not by itself
authorize execution. Credential-bearing integration/action connections, webhook settings, and full Synthetic configurations are excluded even when retrieved by GET; dedicated Synthetic execution-result and version-history endpoints remain available. [Webhook authentication](https://docs.datadoghq.com/integrations/webhooks/#authentication) can store Basic credentials in the configured URL.

Upstream contracts are licensed under Apache-2.0; see `LICENSE` and `NOTICE`.

Cursor automation is opt-in and follows explicit request/response pointers validated against both schemas. Searches with time mappings need fixed bounds across pages. DDSQL submission never retries; completion polling uses only the returned opaque ID under the original identity and shared execution budget.

## Official MCP tools

`mcp-tools.json` contains individually reviewed read/analysis tools from the official tools reference; `mcp-source.json` records that reference and its digest. `mcp-reference-tools.json` lists every tool name the reviewed reference documents, including excluded tools; record it after a review with `python3 scripts/check_contract_drift.py --write-mcp-reference`. Names outside this policy cannot execute, even when a server advertises them as read-only. Mutations, remote actions, onboarding and arbitrary code execution are excluded. A contradictory `readOnlyHint: false` blocks execution. Input and declared structured output schemas come from the authenticated server and validate offline without external reference retrieval.

The official Rust MCP SDK owns protocol/session handling. The HTTP backend fixes the selected site origin, protects credential headers, disables redirects/reconnection/session replay, and bounds total calls/bytes/time including session cleanup. Requests use MCP protocol `2025-11-25`; the server negotiates the supported response version. No sampling, roots, elicitation, local subprocesses or resource fetching are enabled. A successful handshake does not establish availability of any specialist tool.

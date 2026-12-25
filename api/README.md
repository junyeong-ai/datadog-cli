# Datadog query contracts

| File | Content |
| --- | --- |
| `policy.json` | The review decision for every operation in the official OpenAPI documents pinned by `source.json` |
| `overrides.json` | Corrections to the published schemas |
| `catalog.json`, `v*.schemas.json` | Generated from the files above |
| `mcp-tools.json` | The MCP tools approved for execution |
| `mcp-reference-tools.json`, `mcp-source.json` | Every tool name in the reviewed official reference, and the reference's digest |

## What is approved

An operation or tool is approved when its documentation shows that it reads or analyzes data and changes nothing. Mutations, remote actions, onboarding, code execution, internal and deprecated APIs, and APIs on another origin are excluded. `policy.json` records the reason for each excluded operation.

A response that can carry a credential excludes an operation even when it is a GET. This covers integration and action connections, webhook settings, whose URL can hold [Basic credentials](https://docs.datadoghq.com/integrations/webhooks/#authentication), and full Synthetic configurations. Synthetic results and the list of test versions stay available.

Approval does not mean that an organization has the product or that an identity may read it.

## Following upstream

The weekly Supply Chain workflow keeps one `contract-drift` issue open while operations or tools await review.

1. Review each reported operation in its documentation and record the decision in `policy.json`. Pin the reviewed commit and digests in `source.json`.
2. Regenerate with the command at the top of `scripts/update_api_catalog.py`.
3. Read the diff of `v*.schemas.json`. The issue does not report new response fields of operations approved earlier, and such a field can hold a credential.
4. For MCP tools, update `mcp-tools.json` and `mcp-source.json`, then record the reference with `python3 scripts/check_contract_drift.py --write-mcp-reference`.

An override needs evidence, cited in its entry: an observed response or an official model. Relax only the constraint the evidence contradicts. Limits documented for a single operation belong in `policy.json`.

The upstream contracts are licensed under Apache-2.0; see `LICENSE` and `NOTICE`.

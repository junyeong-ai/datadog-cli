---
name: release
description: Prepares, publishes, and verifies a datadog-cli release. Use when asked to release or tag a version.
disable-model-invocation: true
---

# Release vX.Y.Z

1. Commit `chore: prepare vX.Y.Z`: `version` in `Cargo.toml` and `Cargo.lock`, the install examples in both READMEs, and the `[Unreleased]` section of `CHANGELOG.md` renamed to the version and date, with migration steps.
2. Push `main` and wait until CI, Lint, Supply Chain, and CodeQL succeed on that commit. The release workflow refuses a commit whose checks failed, which would leave a public tag without a release.
3. Push the annotated tag `vX.Y.Z` with the message `Datadog CLI vX.Y.Z`.
4. Download a published archive with its `.bundle` and `datadog-cli.intoto.jsonl`, and verify it:

```bash
cosign verify-blob --bundle "$ARCHIVE.bundle" --certificate-identity "https://github.com/junyeong-ai/datadog-cli/.github/workflows/release.yml@refs/tags/$TAG" --certificate-oidc-issuer https://token.actions.githubusercontent.com "$ARCHIVE"
slsa-verifier verify-artifact "$ARCHIVE" --provenance-path datadog-cli.intoto.jsonl --source-uri github.com/junyeong-ai/datadog-cli --source-tag "$TAG"
```

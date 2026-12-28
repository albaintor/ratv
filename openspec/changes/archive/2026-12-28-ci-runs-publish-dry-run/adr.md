# ADR Review Manifest

## ADR Review Completed

- Date: 2026-12-28
- Reviewer: `@henrikwidlund`
- Change: ci-runs-publish-dry-run

## In-Force ADR Context Reviewed

- docs/adr/0031-releases-come-from-tags.md - the tag release, its dry run without a token and the CI check for the tag commit stay as they are; a pull request that changes the crates still gets a publish dry run, from CI.

## Repository-Level ADRs Created

None. The change moves a check between two workflows; the decisions of ADR 0031 stay.

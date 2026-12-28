# Proposal

## Why

The publish dry run runs only on pull requests that change a path from a list in
`.github/workflows/release.yml`. The list is kept by hand, so a new file that goes into a package
can be missed, and a direct push to `main` gets no dry run at all. A packaging error then shows
only when a tag is pushed.

## What Changes

- CI runs `cargo publish --workspace --dry-run --locked` in a new job, on each pull request and
  each push to `main`.
- The release workflow runs only for a pushed version tag. Its pull request trigger, the path
  list and the pull request dry run job are removed. The dry run in its check job stays.
- The requirement "Publish dry run on pull requests" moves from `release-and-licensing` to
  `quality-gates` as "Publish dry run in CI".

Not a breaking change. No change to the library code. Users notice nothing, so no `CHANGELOG.md`
entry.

Protocol messages: none. No test with a real Apple TV: nothing on the wire changes.

No new dependencies. No new action.

## Capabilities

### New Capabilities

### Modified Capabilities

- `quality-gates`: CI runs the publish dry run on each pull request and each push to `main`.
- `release-and-licensing`: the release workflow has no pull request run.

## Impact

- CI: `.github/workflows/ci.yml` gets the job "Publish dry run". Each CI run packages and builds
  the seven crates one more time. `.github/workflows/release.yml` loses the pull request
  trigger and the job `dry-run`.
- Release: the check job of the release needs a CI run of the push to `main` that passed for the
  tag commit. That run includes the dry run.
- Docs: the release section and the list of local checks in `CONTRIBUTING.md`, and the lists of
  checks in `openspec/config.yaml` and `docs/workflow.md`.
- Specs: `openspec/specs/quality-gates/spec.md` and
  `openspec/specs/release-and-licensing/spec.md` when the change is archived.

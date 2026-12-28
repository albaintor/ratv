# Design

## Context

Current State Analysis at commit `5a21f0b`:

- `.github/workflows/release.yml` runs for a pushed version tag and for a pull request that
  changes `crates/**`, `Cargo.toml`, `Cargo.lock`, `README.md` or the workflow file. On a pull
  request only the job `dry-run` runs: `cargo publish --workspace --dry-run --locked`.
- A push to `main` runs no dry run.
- The check job of a tag run needs a CI run of the push to `main` that passed for the tag
  commit, and runs the dry run again without a token.
- `.github/workflows/ci.yml` runs on each push to `main` and each pull request, with
  `RUSTFLAGS: -D warnings` for all jobs. The release workflow sets no `RUSTFLAGS`.

## Goals / Non-Goals

**Goals:**
- A packaging error shows on each pull request and each push to `main`, with no path list to
  keep.

**Non-Goals:**
- A change to the tag release: its checks, the publish and the attestation stay as they are.
- A cache for the new job.

## Decisions

### D1: A job in the CI workflow

The dry run becomes the job `publish` ("Publish dry run") in `ci.yml`. It uses the triggers of
CI, so no path list is needed.

Alternative: keep the job in `release.yml` and add a push trigger for `main` without paths.
Rejected: the release workflow would then run on each push, and the release check looks only at
the CI workflow for the tag commit.

### D2: No `-D warnings` in the dry run job

The job sets `RUSTFLAGS: ""`, as the docs.rs job does. The dry run then builds with the flags of
the release, so a pass in CI means the same as a pass in the tag run.

Alternative: keep `-D warnings` of CI. Rejected: the lint job already fails on warnings, and
the dry run would fail in CI for a reason that does not stop a release.

### D3: The requirement moves to `quality-gates`

"Publish dry run on pull requests" is removed from `release-and-licensing`, and
`quality-gates` gets "Publish dry run in CI". The CI jobs are specified in `quality-gates`.

## Risks / Trade-offs

- Each CI run packages and builds the seven crates one more time, with no cache. The job has a
  time limit of 30 minutes.

## Migration Plan

None. Archive the change after it is on `main`.

# Tasks

## 1. Workflows

- [x] 1.1 `.github/workflows/ci.yml`: new job `publish` ("Publish dry run") with `RUSTFLAGS: ""`
- [x] 1.2 `.github/workflows/release.yml`: remove the pull request trigger, the path list and the job `dry-run`; the concurrency group is `release-publish`

## 2. Docs and spec

- [x] 2.1 `CONTRIBUTING.md`: the release section says that CI runs the dry run; the local command is `RUSTFLAGS= cargo publish --workspace --dry-run --locked`
- [x] 2.2 `openspec/config.yaml` and `docs/workflow.md`: the dry run is in the list of checks of every pull request
- [x] 2.3 `quality-gates`: new requirement "Publish dry run in CI"; `release-and-licensing`: remove "Publish dry run on pull requests"
- [x] 2.4 `npx -y @fission-ai/openspec@2.4.1 validate ci-runs-publish-dry-run --strict --no-interactive` passes

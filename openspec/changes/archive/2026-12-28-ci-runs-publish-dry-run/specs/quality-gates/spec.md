# Spec Delta

## ADDED Requirements

### Requirement: Publish dry run in CI
CI SHALL run `cargo publish --workspace --dry-run --locked` in a job of its own on each pull
request and each push to `main`, without `-D warnings`, and SHALL NOT publish.

#### Scenario: Pull request with a packaging error
- **WHEN** a pull request makes a crate that does not package or does not build from its package
- **THEN** the publish dry run job of CI fails

#### Scenario: Push to main
- **WHEN** a commit is pushed to `main`
- **THEN** the CI run of the push includes the publish dry run job

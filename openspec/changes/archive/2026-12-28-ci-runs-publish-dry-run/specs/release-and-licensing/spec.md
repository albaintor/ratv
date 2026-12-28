# Spec Delta

## REMOVED Requirements

### Requirement: Publish dry run on pull requests
**Reason**: CI runs the dry run on each pull request and each push to `main`, so the release workflow needs no pull request run and no path list.
**Migration**: None. See "Publish dry run in CI" in `quality-gates`.

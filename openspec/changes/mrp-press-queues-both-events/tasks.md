# Tasks

## 1. Library

- [x] 1.1 `mrp::Client::press` queues the down and the up event under one outbox lock
- [x] 1.2 Docs: `Error::is_not_sent`, `AppleTv::press`, `docs/ARCHITECTURE.md`
- [x] 1.3 `CHANGELOG.md` entry

## 2. Checks

- [x] 2.1 The MRP tests of `crates/ratv/tests/mrp.rs` and the log tests of `crates/ratv/tests/logs.rs` pass
- [x] 2.2 `npx -y @fission-ai/openspec@2.4.1 validate mrp-press-queues-both-events --strict --no-interactive` passes

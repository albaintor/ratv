# Proposal

## Why

A caller cannot tell from the error whether a failed `AppleTv::press` sent something. Over
Companion, `press` queues the down and the up event together, so `Error::Closed` means that no
event was queued. Over MRP, `press` queues the down event and then the up event in two steps. When
the connection closes between the two steps, the call fails with `Error::Closed` and the down
event may have been sent. The caller does not see which protocol the call used, so it cannot send
the press again safely. A driver that uses ratv had to add its own check for this.

## What Changes

- `mrp::Client::press` queues the down and the up event in one step: both are queued or neither.
  So `Error::is_not_sent` holds for a `press` over both protocols.
- `AppleTv::press`, `AppleTv::click` over MRP and MRP `double_tap` use `mrp::Client::press`, so
  each press of them gets the same rule. `double_tap` can still fail after its first press.

Not a breaking change: no signature changes, and a call that worked still works.

Protocol messages: none new. The device gets the same two `SendButtonEventMessage` messages in
the same order. No test with a real Apple TV: nothing on the wire changes.

No new dependencies.

## Capabilities

### New Capabilities

### Modified Capabilities

- `keys-and-touch`: an MRP press queues both events or neither.
- `error-model`: `press` is not an example of a call that can be sent in part.

## Impact

- Code: `crates/ratv/src/mrp.rs` (`Client::press`).
- Docs: `Error::is_not_sent`, `AppleTv::press`, `docs/ARCHITECTURE.md`, `CHANGELOG.md`.
- Specs: `openspec/specs/keys-and-touch/spec.md` and `openspec/specs/error-model/spec.md` when
  the change is archived.

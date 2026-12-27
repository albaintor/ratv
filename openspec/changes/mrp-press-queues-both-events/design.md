# Design

## Context

Current State Analysis at commit `eba0c1d`:

- `mrp::Client::press` (`crates/ratv/src/mrp.rs`) calls `button_down` and then
  `ButtonHold::release`. Each takes the outbox lock on its own, checks that the link is open and
  appends one message. Between the two, the connection can close: the down event is then in the
  outbox or already written, and the release fails with `Error::Closed`.
- `companion::Client::press` queues both events under one outbox lock. The requirement "A press
  is a down and an up event" of `keys-and-touch` states this for Companion only.
- The doc of `Error::is_not_sent` and the requirement "is_not_sent covers only the failing
  message" of `error-model` name `press` as a call that can be sent in part.
- The device does not answer MRP button events, so an MRP `press` does not wait.

## Goals / Non-Goals

**Goals:**
- A failed MRP `press` has queued no event.

**Non-Goals:**
- A change to `hold`, `button_down`, `double_tap` or the low-level `button` call. They send
  their events at different times, so they can still be sent in part.
- A promise about the write: when the connection closes after both events were queued, `press`
  has already returned `Ok`, as before ("Ok means queued when the device does not answer").

## Decisions

### D1: One outbox lock for both events

`press` encodes the down and the up event into the outbox while it holds the lock one time. The
open check and the size limit are checked once, before the down event. The up event skips the
limit, as the Companion `press` does and as the requirement "Releases skip the outbox limit"
says. Each event keeps its own unique identifier.

Alternative: keep the two steps and document the case. Rejected: the caller of `AppleTv::press`
cannot see the protocol, so it cannot use the documented difference.

### D2: No new test for the gap between the two steps

The gap was between two lock scopes with no wait between them. A test cannot place a close there
without a hook in the library code. The existing tests of `crates/ratv/tests/mrp.rs` cover what
can be seen: a press on a closed connection fails with `Error::Closed`, a press with a full
outbox fails with `Error::QueueFull` and the device gets no event, and a press that works gives
the device the down and the up event, each with its own unique identifier.

## Risks / Trade-offs

- None known. The messages and their order are the same.

## Migration Plan

None. Archive the change after it is on `main`.

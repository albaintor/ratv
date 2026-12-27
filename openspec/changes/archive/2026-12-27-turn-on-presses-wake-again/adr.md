# ADR Review Manifest

## ADR Review Completed

- Date: 2026-12-27
- Reviewer: `@henrikwidlund`
- Change: turn-on-presses-wake-again

## In-Force ADR Context Reviewed

- docs/adr/0007-one-background-task-per-connection.md - one task owns the sockets of a connection. The new task owns no socket: it queues a Wake press into the outbox as a caller does, and it holds no client while it waits.
- docs/adr/0039-tvos-quirks-are-handled-only-with-device-evidence-reports-included.md - a tvOS quirk needs device evidence. The ignored Wake and the effect of a second Wake were measured on a device; `design.md` has the numbers.

## Repository-Level ADRs Created

None. The times and the count are details of one call and are in `design.md`.

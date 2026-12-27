# ADR Review Manifest

## ADR Review Completed

- Date: 2026-12-27
- Reviewer: `@henrikwidlund`
- Change: mrp-press-queues-both-events

## In-Force ADR Context Reviewed

- docs/adr/0033-a-pressed-key-is-always-released-no-release-without-a-press.md - a press that was not sent gets no release; the change keeps this, because both events are queued or neither.
- docs/adr/0046-mrp-follows-the-ios-mediaremoted.md - the MRP messages and their identifiers; the two button events keep their form and each its own unique identifier.

## Repository-Level ADRs Created

None. The change applies the rule of the Companion `press` to MRP; no durable decision is new.

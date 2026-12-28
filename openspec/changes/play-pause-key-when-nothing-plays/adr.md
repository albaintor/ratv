# ADR Review Manifest

## ADR Review Completed

- Date: 2026-12-28
- Reviewer: `@henrikwidlund`
- Change: play-pause-key-when-nothing-plays

## In-Force ADR Context Reviewed

- docs/adr/0020-playback-follows-the-apps-command-list.md - item 1 sends the MRP command when the list is not known; the new ADR replaces that for `play_pause` with the option on and an empty value.
- docs/adr/0039-tvos-quirks-are-handled-only-with-device-evidence-reports-included.md - the rule rests on device runs on tvOS 27.3.
- docs/adr/0042-ratv-stays-a-generic-apple-tv-library.md - device behavior that every user meets goes into the library; the option is not shaped for one host.
- docs/adr/0024-the-library-reports-facts-hosts-own-display-policy.md - the rule reads the MRP value, not a value that a host or the merge emptied.
- docs/adr/0014-apple-tv-picks-the-protocol-per-call.md - the key goes over Companion when it is open, else over MRP.
- docs/adr/0038-a-skip-while-paused-is-a-seek.md - the same shape: a rule in `AppleTv` behind a `ClientOptions` field.
- docs/adr/0037-performance-first-every-allocation-test-checks-the-effect.md - no allocation on the `play_pause` path.

## Repository-Level ADRs Created

- docs/adr/0048-play-pause-can-press-the-key-when-nothing-plays.md (supersedes part of ADR 0020)

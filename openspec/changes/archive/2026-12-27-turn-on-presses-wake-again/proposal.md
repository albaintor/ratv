# Proposal

## Why

Power on sometimes leaves the Apple TV asleep. `turn_on` presses the Wake key one time and does
not look at the power state after it. tvOS 27.3 sometimes ignores that press, for example when
the sleep started right after a wake, or when the sleep start is not known to the connection and
the press comes in the first seconds of the sleep. The user then has to press power on a second
time. A driver that uses ratv saw this in a test run, and the owner sees it in daily use.

## What Changes

- When the last power state is asleep at the Wake press of `turn_on`, the client presses Wake
  again every 10 s while the state still reads asleep, at most 3 times.
- `turn_on` returns after its own Wake press, as it does today. It does not wait for the wake.
- The extra presses stop at an awake, screensaver or idle event, at a Sleep key press or click
  that worked (also `turn_off`), at the next `turn_on`, when one of them fails, when the
  connection closes and when all clones of the client are dropped.

Not a breaking change: no signature changes. A device that does not read asleep gets one Wake
press, as today.

Protocol messages: none new. The extra presses are the `_hidC` Wake key down and up that
`turn_on` already sends.

Tested with a real Apple TV 4K (AppleTV18,1), tvOS 27.3. The results are in `design.md`.

No new dependencies.

## Capabilities

### New Capabilities

### Modified Capabilities

- `device-services`: `turn_on` presses Wake again while the device still reads asleep.

## Impact

- Code: `crates/ratv/src/companion/client.rs` (`Client::turn_on`, `wake_again`,
  `Shared::wake_epoch`).
- Tests: `crates/ratv/tests/companion.rs`.
- Examples: `crates/ratv/examples/refresh_probe.rs` gets power commands for the device test.
- Docs: `companion::Client::turn_on`, the README note "Power", `docs/ARCHITECTURE.md`,
  `CHANGELOG.md`.
- Specs: `openspec/specs/device-services/spec.md` when the change is archived.

# Tasks

## 1. Library

- [x] 1.1 `Shared::wake_epoch`: changes with each `turn_on`, each Sleep press or click that worked, and each awake, screensaver or idle event
- [x] 1.2 `Client::turn_on` starts `wake_again` when the last power state is asleep at its Wake press
- [x] 1.3 Tests in `crates/ratv/tests/companion.rs`: stays asleep, wakes, `turn_off` after `turn_on`, `turn_on` again, events during the wait, dropped client, failed press, not asleep
- [x] 1.4 Docs: `companion::Client::turn_on`, README note "Power", `docs/ARCHITECTURE.md`, `CHANGELOG.md`

## 2. Device

- [x] 2.1 Measure on a real Apple TV: time from Wake to the awake state, an ignored Wake, a second Wake, Wake keys while waking and while awake
- [x] 2.2 Run the case "sleep right after a wake, then `turn_on`" with the change on a real Apple TV

## 3. Checks

- [x] 3.1 The checks that CI runs pass
- [x] 3.2 `npx -y @fission-ai/openspec@2.4.1 validate turn-on-presses-wake-again --strict --no-interactive` passes

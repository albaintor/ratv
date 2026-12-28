# Tasks

## 1. Code

- [x] 1.1 `ClientOptions::play_pause_key_when_nothing_plays`, default false, in `crates/ratv/src/options.rs`, with its default test; `Policy` keeps it
- [x] 1.2 `AppleTv::play_pause` presses `Key::PlayPause` when the rule applies, after the screensaver rule and the wait for the command list
- [x] 1.3 Rustdoc of the option, `AppleTv::play_pause`, `AppleTv::from_clients` and `AppleTv::connect_missing`

## 2. Tests

- [x] 2.1 Fake MRP device tests in `crates/ratv/tests/mrp.rs`: empty value presses the MRP `PlayPause` button; app named but no item presses it; an item sends the listed MRP command; option off sends `TogglePlayPause`; no value from MRP yet sends `TogglePlayPause`
- [x] 2.2 Test with both fake devices in `crates/ratv/tests/both.rs`: empty value presses the Companion `PlayPause` key and sends no MRP command; the screensaver rule still comes first
- [x] 2.3 `connect_missing` and `from_clients` keep the option (`connect_missing` in `crates/ratv/tests/both.rs`; `from_clients` builds its settings in the same way as `connect`)
- [x] 2.4 Existing `play_pause` tests still pass
- [x] 2.5 Fuzz: no parser changes; no change. Allocations: `play_pause` is not in an allocation test; the check reads three fields and allocates nothing

## 3. Docs, release notes and checks

- [x] 3.1 ADR 0048 and its row in `docs/adr/README.md`; the row of ADR 0020 names the part that ADR 0048 supersedes
- [x] 3.2 `crates/ratv/README.md` ("Notes about apps") and `CHANGELOG.md` entry
- [x] 3.3 `refresh_probe`: command `pp` for `AppleTv::play_pause` and a way to turn the option on
- [x] 3.4 Test with a real Apple TV, tvOS 27.3, option on, one `play_pause` each: Apple TV app with nothing playing played the last show; Disney+ and the Home Screen with nothing playing did nothing; Music app on the screen (value with a command list) played a song; new connection with a paused song on the Home Screen resumed it
- [x] 3.5 Run the verification lines of the project context
- [x] 3.6 `npx -y @fission-ai/openspec@2.4.1 validate play-pause-key-when-nothing-plays --strict --no-interactive` passes

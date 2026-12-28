# Proposal

## Why

When the Apple TV reports that nothing plays, the MRP command `TogglePlayPause` does not act on the
app on the screen. On tvOS 27.3 it started a song of the Music app in the background while Disney+
was on the screen, it got no answer for 5 s while the Apple TV app was on the screen, and it needed
three calls to start a song in the Music app. The `PlayPause` key goes to the app on the screen, as
the key of the Siri Remote does. A user who opens an app and then uses play/pause expects that app
to react.

A host cannot apply this rule well: it decides from its own copy of now playing, which can be old
when the command is planned. `AppleTv` reads the live MRP value when it sends.

## What Changes

- New option `ClientOptions::play_pause_key_when_nothing_plays`, off by default.
- With the option on, `AppleTv::play_pause` presses the `PlayPause` key when MRP is open, MRP has
  sent its first value, and that value has no playback state, no title and an empty command list.
  In every other case it acts as today. The screensaver rule of `play_pause` stays first.

Not a breaking change: `ClientOptions` is `#[non_exhaustive]`, so the new field is additive, and
the default keeps the behavior of today.

Cost with the option on: on the Home Screen, while no app holds an item, `play_pause` does
nothing. Today the MRP command starts a song of the Music app there. This case is rare: it was
seen only after all apps were closed in the app switcher. While the Music app runs, it holds its
last song, the value is not empty, and `play_pause` resumes the song as today.

Protocol messages: the Companion `_hidC` command with the `PlayPause` code, or the MRP HID event of
the `PlayPause` button without Companion, instead of MRP `SendCommand` with `TogglePlayPause`.
Checked on tvOS 27.3 with nothing playing, the MRP command and the key each on the Home Screen,
in the Apple TV app, in the Music app and in Disney+.

No new dependencies.

## Capabilities

### New Capabilities

### Modified Capabilities

- `playback-control`: with the option on, `play_pause` presses the `PlayPause` key when nothing
  plays.

## Impact

- Code: `crates/ratv/src/options.rs` (the option), `crates/ratv/src/apple_tv.rs` (`Policy`,
  `play_pause`).
- Tests: tests against the fake devices in `crates/ratv/tests/mrp.rs` and
  `crates/ratv/tests/both.rs`.
- Docs: rustdoc of the option, `AppleTv::play_pause`, `AppleTv::from_clients` and
  `AppleTv::connect_missing`, `crates/ratv/README.md`, `CHANGELOG.md`, new ADR.

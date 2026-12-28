# Design

## Context

Current State Analysis at commit `fea0fa2`:

- `AppleTv::play_pause` (`crates/ratv/src/apple_tv.rs:1174`) first handles the screensaver
  (`:1176`), then waits for the command list (`wait_for_commands`, `:1181`), then reads
  `support(Command::TogglePlayPause)` (`:1182`). `Support::of` (`:369`) gives `Unknown` for an
  empty list. With `Unknown`, `media_route` (`:1000`) picks MRP when it is open, and the MRP
  command `TogglePlayPause` is sent (`:1196`). The `PlayPause` key is used only when the list
  lacks the toggle and the matching `Play` or `Pause` (`:1191`), or after handler status 404
  (`:1203`).
- `with_now_playing` (`:1010`) reads the MRP now playing value. `mrp::Client::now_playing_sent`
  says that MRP sent its first value (used by `now_playing_known`, `:846`).
- `Policy` (`:328`) holds `state_wait`, `skip_only_apps` and `seek_skips_while_paused` from
  `ClientOptions` (`crates/ratv/src/options.rs:107`). `from_clients` and `connect_missing` build
  and keep it.
- `press` routes `Key::PlayPause` to the Companion `_hidC` command when Companion is open, else
  to the MRP HID button (`:228`, `:254`).
- Device facts, tvOS 27.3, two runs of `refresh_probe` on 2026-12-28. In each row the MRP value
  had no state, no title and 0 commands before the call; one call each:

  | On the screen | MRP `TogglePlayPause` | `PlayPause` key |
  | --- | --- | --- |
  | Home Screen | a song of the Music app started in the background after 1.8 s | nothing |
  | Apple TV app | nothing; no answer within the 5 s timeout | the last show played |
  | Disney+ (profile picker) | a song of the Music app started in the background | nothing |
  | Music app | three calls until a song played (uc-intg-appletv driver) | the first item on the screen played |

  With the Apple TV app on the screen, the MRP value named the app (`com.apple.TVWatchList`) and
  was empty otherwise. With a paused song of the Music app in the background, the key played the
  last series in the Apple TV app and did nothing on the Disney+ profile picker.
- On a new connection with the Home Screen on top and a paused song in the Music app, the MRP
  value had the item at once (paused, title, 28 commands). The MRP command resumed the song; the
  key did nothing. The rule does not apply there.
- Not checked: other apps, a sleeping device, and an app that holds a paused item which a new
  MRP connection does not get.

## Goals / Non-Goals

**Goals:**

- With the option on, `play_pause` acts on the app on the screen when nothing plays.

**Non-Goals:**

- `play` and `pause`: not measured with an empty value; they stay as they are.
- An app on the screen while another app holds a paused item: the MRP value is not empty, so the
  MRP command goes to that other app. The library does not know which app is on the screen.
- The power state: the screensaver rule of `play_pause` stays as it is. A host that wants the key
  only while the device is on checks that itself.

## Decisions

- **The rule lives in `AppleTv::play_pause`,** after the screensaver rule and after
  `wait_for_commands`, before the command list check. `AppleTv` reads the MRP value when it
  sends. Alternative: the host decides. Rejected: the host plans a command from its own copy,
  which can be old (for example when an app launch runs right before the command) or cleared by
  the host.
- **The rule reads the MRP value, not the merged value.** The merge empties its value after Home
  in some cases while MRP still has an item (ADR 0024). The MRP value is what the device sent.
- **Condition:** option on, MRP open, `now_playing_sent`, and the MRP value has `state == None`,
  `title == None` and an empty command list. The app name is not checked: the Apple TV app is
  named with an empty value. A value with a command list keeps the rules of today, so an app
  that lists `TogglePlayPause` gets it.
- **Before the first MRP value the rule does not apply.** Right after the connect,
  `wait_for_commands` has waited up to `state_wait`; an item of the device is in the value by
  then. Without a value, the call is as today.
- **No new wait.** `wait_for_commands` waits only until `state_wait` (default 1 s) after the
  end of the MRP connect, and returns at once after that time. So a call with nothing playing
  waits only right after the connect; later calls press the key at once. Right after an app
  launch the value can still hold the old item for a short time (90 to 130 ms in a log of the
  uc-intg-appletv driver); a call in that time sends the MRP command as today.
- **The option is set at connect.** `ClientOptions::play_pause_key_when_nothing_plays`, default
  false, is read by `AppleTv::connect` and `AppleTv::from_clients`. `connect_missing` keeps the
  value of the old handle. It cannot be set per call.
- **The key goes through `press(Key::PlayPause)`,** so Companion is used when it is open and the
  MRP HID button otherwise, as for every key.
- **Off by default.** The evidence is from one tvOS version and four screens, and the Home
  Screen loses the start of the Music app while no app holds an item. Alternative: on by default, as `seek_skips_while_paused`.
  Rejected by the maintainer on 2026-12-28.
- **Log:** one `debug` line `play/pause while nothing plays: key`, inside the span of the caller.

Public API, additive:

```rust
#[non_exhaustive]
pub struct ClientOptions {
    // ...
    /// Used by `AppleTv::play_pause`: when nothing plays, it presses the
    /// `PlayPause` key. Off by default.
    pub play_pause_key_when_nothing_plays: bool,
}

let mut options = ClientOptions::default();
options.play_pause_key_when_nothing_plays = true;
```

Bounds: none added. No queue, no task, no new wait. The key press has the timeout of every key
press.

## Risks / Trade-offs

- [Home Screen while no app holds an item: `play_pause` does nothing] → Rare: the value was
  empty there only after all apps were closed in the app switcher. While the Music app runs, it
  holds its last song and `play_pause` resumes it as today. The rustdoc and the README name the
  case. The option is off by default.
- [An app holds a paused item that a new MRP connection does not get] → The value is empty, the
  key is pressed, and the item is not resumed when another screen is on top. Seen before with one
  app on tvOS 27.3; not checked with this rule. The rustdoc names it.
- [An app on the screen that ignores the key] → Nothing happens, as with the Siri Remote.
- [The value changes between the check and the press] → The same holds for the command list
  check of today; the window is one read.
- [Public API] → One additive field in a `#[non_exhaustive]` struct.
- [Allocation on the `play_pause` path] → None: the check reads three fields under the borrow.

## Migration Plan

Verification: tests against the fake MRP device in `crates/ratv/tests/mrp.rs` and against both
fake devices in `crates/ratv/tests/both.rs` (the scenarios of the spec delta, and the screensaver
rule first). Feature sets: the default set and the CI feature loop. No parser change, so no fuzz
target change.

Test with a real Apple TV, done on tvOS 27.3 with `refresh_probe` and the option on, one
`play_pause` each. With an empty value: the Apple TV app played the last show, Disney+ (profile
picker) and the Home Screen did nothing and no song started. With the Music app on the screen the
value had a command list, so the MRP command was sent, and a song played. On a new connection
with a paused song and the Home Screen on top, the song resumed.

## Open Questions

None.

# ADR 0048 — Play/pause can press the key when nothing plays

|                |                                                        |
| -------------- | ------------------------------------------------------ |
| **Status**     | Accepted, supersedes part of ADR 0020                  |
| **Supersedes** | [ADR 0020](0020-playback-follows-the-apps-command-list.md), item 1, only for `play_pause` with `ClientOptions::play_pause_key_when_nothing_plays` on while the MRP value has no item |
| **Date**       | 2026-12-28                                             |
| **Deciders**   | `@henrikwidlund`                                       |
| **Related**    | [ADR 0024](0024-the-library-reports-facts-hosts-own-display-policy.md), [ADR 0039](0039-tvos-quirks-are-handled-only-with-device-evidence-reports-included.md), [ADR 0042](0042-ratv-stays-a-generic-apple-tv-library.md), `playback-control`, OpenSpec change `play-pause-key-when-nothing-plays` |

## Context

ADR 0020 item 1 sends the MRP command when the command list of the app is not known. When the
Apple TV reports that nothing plays, the list is empty, so `play_pause` sends the MRP command
`TogglePlayPause`. That command does not go to the app on the screen. On tvOS 27.3, one call each,
with an MRP value that had no state, no title and no commands:

- Disney+ on the screen: a song of the Music app started in the background.
- The Apple TV app on the screen: nothing happened, and no answer came within 5 s.
- The Music app on the screen: three calls were needed until a song played.
- Home Screen: a song of the Music app started in the background.

The `PlayPause` key goes to the app on the screen, as the key of the Siri Remote does. In the
Music app it played the first item on the screen, and in the Apple TV app the last show. On the
profile picker of Disney+ and on the Home Screen it did nothing.

A host cannot apply this rule well. It decides from its own copy of now playing, which can be old
when it plans the command, or cleared by the host while the device still has a paused item.

## Decision

**With `ClientOptions::play_pause_key_when_nothing_plays` on, `AppleTv::play_pause` presses the
`PlayPause` key when nothing plays:** MRP is open, MRP has sent its first now playing value, and
that value has no playback state, no title and an empty command list. The app name is not
checked: the Apple TV app was named in a value with no item. The screensaver rule of `play_pause`
comes first. In every other case ADR 0020 holds.

**The rule reads the value that MRP sent,** not the merged value, which the library empties in
some cases while MRP still has an item (ADR 0024).

**The option is off by default.** The maintainer chose this on 2026-12-28: the evidence is from
one tvOS version and four screens.

Alternatives considered:

- **Leave it to the host.** Rejected: the host's copy of now playing can be old or cleared, and
  each host would need the same device knowledge (ADR 0042).
- **On by default.** Rejected by the maintainer on 2026-12-28.

## Consequences

**Positive**

- With the option on, play/pause acts on the app on the screen when nothing plays, and starts no
  song of the Music app behind another app.

**Negative / costs**

- With the option on, `play_pause` does nothing on the Home Screen while no app holds an item.
  This was seen only after all apps were closed in the app switcher: while the Music app runs,
  it holds its last song and `play_pause` resumes it.
- When an app holds a paused item that MRP does not report on a new connection, the key is
  pressed and the item is not resumed while another screen is on top. Not checked on a device.
- `play` and `pause` keep ADR 0020: they were not measured with an empty value.

## ADDED Requirements

### Requirement: Play/pause presses the key when nothing plays
With `ClientOptions::play_pause_key_when_nothing_plays` on, `play_pause` SHALL press the
`PlayPause` key and send no MRP playback command when MRP is open, MRP has sent its first now
playing value, and that value has no playback state, no title and an empty command list. The
screensaver rule SHALL come first. In every other case, and with the option off (the default),
`play_pause` SHALL follow its other rules.

#### Scenario: Nothing plays
- **WHEN** the option is on, both protocols are open, the MRP now playing value is empty and the caller calls `play_pause`
- **THEN** the library presses the `PlayPause` key over Companion and sends no MRP command `TogglePlayPause`

#### Scenario: App named but no item
- **WHEN** the option is on and the MRP value names an app but has no state, no title and an empty command list
- **THEN** `play_pause` presses the `PlayPause` key

#### Scenario: Item present
- **WHEN** the option is on and the MRP value has a playing item whose app lists `Pause` but not `TogglePlayPause`
- **THEN** `play_pause` sends the MRP command `Pause` and presses no key

#### Scenario: Option off
- **WHEN** the option is off, the MRP now playing value is empty and the caller calls `play_pause`
- **THEN** the library sends the MRP command `TogglePlayPause` and presses no key

#### Scenario: No value from MRP yet
- **WHEN** the option is on, MRP is open but has sent no now playing value, and the caller calls `play_pause` after the wait for the command list
- **THEN** the library sends the MRP command `TogglePlayPause` and presses no key

## MODIFIED Requirements

### Requirement: Play/pause uses the listed command
Unless the key rule for nothing playing applies, `play_pause` SHALL send the MRP command
`TogglePlayPause` when the app lists it or the list is not known, and the Companion `PlayPause`
key when Companion is chosen. When the list lacks `TogglePlayPause`, it SHALL send MRP `Pause` if
the device plays and the app lists `Pause`, MRP `Play` if it does not play and the app lists
`Play`, and else the `PlayPause` key.

#### Scenario: Toggle not listed
- **WHEN** the app lists `Play` and `Pause` but not `TogglePlayPause`, and the device is paused
- **THEN** `play_pause` sends the MRP command `Play`

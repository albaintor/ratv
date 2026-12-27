# Spec Delta

## ADDED Requirements

### Requirement: Turn on presses Wake again while the device reads asleep
tvOS 27.3 sometimes ignores the `Wake` of `turn_on`. When the last power state is `Asleep` at that
`Wake`, the client SHALL press `Wake` again every 10 s while the state still reads `Asleep`, at
most 3 times. `turn_on` SHALL NOT wait for these presses. They SHALL stop at an `Awake`,
`Screensaver` or `Idle` event, at a `Sleep` press or click that works, at the next `turn_on`, when
one of them fails, and when the connection closes or all clones are dropped.

#### Scenario: The device stays asleep
- **WHEN** the device sent an `Asleep` event, the caller calls `turn_on`, and the device sends no other power state
- **THEN** the `Wake` key is pressed again about 10 s, 20 s and 30 s after the `Wake` of `turn_on`, and not after that

#### Scenario: The device wakes
- **WHEN** the device sends an `Awake` event after the `Wake` of `turn_on` and then an `Asleep` event
- **THEN** no other `Wake` key is pressed

#### Scenario: Turn off after turn on
- **WHEN** the device reads asleep and the caller calls `turn_on` and then `turn_off`
- **THEN** no other `Wake` key is pressed

#### Scenario: Turn on again
- **WHEN** the device reads asleep and the caller calls `turn_on` and 5 s later `turn_on` again
- **THEN** the next `Wake` key is pressed about 10 s after the second `turn_on`, and 3 follow it in total

#### Scenario: Power events while turn on waits
- **WHEN** `turn_on` waits for the 6 s after a sleep, and the device sends an `Awake` and then an `Asleep` event during that wait
- **THEN** the `Wake` key is pressed again about 10 s after the `Wake` of `turn_on`

#### Scenario: The client is dropped
- **WHEN** the device reads asleep, the caller calls `turn_on` and drops the client right after it
- **THEN** the connection closes at once and no other `Wake` key is pressed

#### Scenario: An extra press fails
- **WHEN** the device reads asleep after `turn_on` and answers the next `Wake` key with an error
- **THEN** no other `Wake` key is pressed after that one

#### Scenario: The device does not read asleep
- **WHEN** the last power state is not `Asleep` and the caller calls `turn_on`
- **THEN** the `Wake` key is pressed one time

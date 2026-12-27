# Design

## Context

Current State Analysis at commit `22809b4`:

- `companion::Client::turn_on` (`crates/ratv/src/companion/client.rs`) waits until 6 s have
  passed since the known sleep start, presses the Wake key one time and returns. `Ok` does not
  mean that the device woke.
- The sleep start is known only from a Sleep key or an asleep event on the same connection
  (`Shared::clicked`, `Shared::power_event`). A sleep that started before the connect is not
  known, so the Wake can come inside the time in which tvOS ignores it.
- The last power state is in `Shared::attention`, set by `SystemStatus` events and the connect
  fetch.

Device results, Apple TV 4K (AppleTV18,1), tvOS 27.3, 2026-12-27, one connection that sent
everything, power state read from the `SystemStatus` events:

- A Wake key 20 s or more after the sleep: the awake event came 5.4 s to 5.5 s after the Wake
  (6 times).
- `turn_off` and `turn_on` right after it: the Wake went out 6 s after the sleep, the awake event
  came 8.9 s after the Wake.
- A Wake key 2 s after the sleep: no awake event in 21 s. A second Wake key then: awake after
  5.5 s. About 5 s after that the device reported asleep again by itself (seen one time, cause
  not known).
- Sleep right after an awake event, then `turn_on` (Wake 6 s after the sleep), two tries: in the
  first the awake event came 19.3 s after the Wake; in the second no awake event came in 37 s,
  and a second Wake key then woke the device in 5.5 s.
- Two more Wake keys 2 s and 4 s after a Wake that worked: the awake event came 5.5 s after the
  first Wake and the device stayed awake. A Wake key while awake: the state stayed awake.

In all runs the asleep event came 30 ms to 80 ms after the Sleep key, so the state reads `Asleep`
at the Wake of a `turn_on` that follows a `turn_off`.

With the change, same device, the case "sleep right after an awake event, then `turn_on`", 4
tries: the device woke in all 4. The first Wake was ignored in all 4. In 3 tries the first extra
Wake woke it (awake event 15.5 s after the Wake of `turn_on`, 5.5 s after the extra Wake). In one
try the second extra Wake woke it (awake event 26.6 s after the Wake of `turn_on`).

A driver that uses ratv logged the same failure on the same day: `turn_off` 17 ms after an awake
event, then `turn_on`, and no awake event for 35 s (not checked in this repo beyond the runs
above).

## Goals / Non-Goals

**Goals:**
- A `turn_on` whose Wake was ignored still wakes the device, without a second call.
- `turn_on` returns as fast as it does today.
- A device that is awake, or that does not report its power state, gets one Wake press as today.

**Non-Goals:**
- An error from `turn_on` when the device never wakes. The caller reads the power state for that
  (`last_power_state`, `Event::SystemStatus`).
- A change to `press(Key::Wake)`, `click(Key::Wake)` or the wake of `play_pause`.
- Finding the cause in tvOS.

## Decisions

### D1: Extra Wake presses in a task, `turn_on` does not wait

After its Wake press, `turn_on` starts a task when the last power state is `Asleep`. The task
waits 10 s, and presses Wake again if the state still reads `Asleep`. It does this at most 3
times, so the last press is 30 s after the Wake of `turn_on`.

- 10 s: a Wake that worked showed the awake state after 5.4 s to 8.9 s, so a device that wakes
  normally gets no extra press. An extra press is safe anyway: Wake keys while the device wakes
  or is awake had no effect.
- 3 presses: bounds the task. A device that does not wake after 4 Wake keys in 30 s is not
  helped by more.
- Only when the state reads `Asleep`: a device that does not report its state (`Unknown`) would
  get presses that the client can never stop for a reason.

Alternatives:
- `turn_on` waits for the awake state and returns an error when it does not come. Rejected by
  the owner: the call would take 5.5 s to 9 s longer in the normal case, and commands after
  `turn_on` work before the awake state.
- A new call next to `turn_on`. Rejected by the owner: two calls for the same intent.
- The existing background task of the connection sends the presses. Rejected: it would add a
  timer and power logic to the task that owns the socket; a press from a second task is the same
  as a press from any caller.

### D2: What stops the extra presses

`Shared::wake_epoch` is a counter. `turn_on` takes a new value. The counter also changes at each
awake, screensaver or idle event and at each Sleep press or click that worked. The task stops
when the counter differs from its value, when the state does not read `Asleep`, when the
connection is closed, and when a press fails.

- `turn_on` takes its value after the 6 s wait, right before the Wake. So an event that came
  during the wait does not stop the presses: it is older than the Wake.

- An awake event stops it also when an asleep event follows before the next check: the device
  woke, so the Wake worked.
- A Sleep key stops it: the caller wants the device asleep.
- The task holds a weak reference while it waits, so it does not keep the connection open. It
  holds a client only during a press.

### D3: Tests

Eight tests with the fake device and a paused clock in `crates/ratv/tests/companion.rs`, one for
each scenario of the spec delta. The test for the dropped client checks that the connection
closes at once, so the task holds no client while it waits.

## Risks / Trade-offs

- A Sleep key press that is still waiting for its answer does not stop the presses yet, and a
  sleep by `hold`, `double_tap` or `button_down` of Sleep, by MRP or by another remote does not
  stop them at all while the device still reads asleep. Then a Wake can follow that sleep. The
  sleep start has the same limits.
- The device can report asleep while it wakes slowly (19.3 s in one try). Then one or two extra
  Wake keys are sent while it wakes. Measured: no effect.
- A device that reports awake and then asleep again by itself gets no more Wake presses. This
  was seen one time, after a Wake key 2 s after the sleep, not after a `turn_on`.
- During one of its presses the task holds a client. When the last clone is dropped in that
  time, the connection closes after that press, at most one request time limit later.
- A `turn_on` that fails at its Wake press, or whose future is dropped there, has ended the
  presses of an older `turn_on` and starts none.
- The task needs a Tokio runtime. `turn_on` is async and the client already runs a Tokio task,
  so one is there.

## Migration Plan

None. Archive the change after it is on `main`.

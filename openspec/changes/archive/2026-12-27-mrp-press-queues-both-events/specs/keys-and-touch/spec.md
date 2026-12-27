# Spec Delta

## ADDED Requirements

### Requirement: An MRP press queues both events together
`press` of `mrp::Client`, and `press` and `click` of the handle over MRP, SHALL queue the down
event and the up event together, so both are queued or neither. When the call fails, it SHALL
have queued no event of the button.

#### Scenario: MRP press on a closed connection
- **WHEN** the MRP connection is closed and the caller presses `Button::Select`
- **THEN** the call fails with `Error::Closed`, `Error::is_not_sent` is true, and no event of the button is queued

#### Scenario: Full outbox before an MRP press
- **WHEN** the MRP outbox is over 1 MiB and the caller presses `Button::Menu`
- **THEN** the call fails with `Error::QueueFull` and the device gets no event of the button

## ADDED Requirements

### Requirement: The inbox keeps no rule's wait

The inbox SHALL refuse a capture that a take gives it with a rule's wait, naming `wait`, and a capture that answers a wait, naming `wait_signal`, since each tool's own store keeps a rule's wait. It SHALL refuse a rule's move of any signal but the capture's own `<key>#1`, naming `signal`. Nothing SHALL be written for a capture it refuses (a-rules-soak-waits-as-a-row-in-millpond).

#### Scenario: A capture given with a rule's wait
- **WHEN** a take gives the inbox a release's capture, its own signal and `after-production`'s wait on `<key>#1` until `2026-12-17T09:00:00Z`
- **THEN** it is refused naming `wait`, and nothing is written

#### Scenario: A capture that answers a wait
- **WHEN** a take gives the inbox a capture whose record names `wait_signal: release/x/1.4.1#1`, with no signal, and `after-production`'s join of `release/x/1.4.1#1`
- **THEN** it is refused naming `wait_signal`, and nothing is written

#### Scenario: A rule's move of another capture's signal
- **WHEN** a take gives the inbox a release's capture, its own signal and a rule's drop of `release/y/2.0.0#1`
- **THEN** it is refused naming `signal`, and nothing is written

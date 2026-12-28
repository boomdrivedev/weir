# Spec Delta

## MODIFIED Requirements

### Requirement: A host's facts are spelled as the calls spell them

weir SHALL give a host's facts, the hosts connected to a store and the cloud's refusal of facts as types of its own, whose JSON is that of `HostFacts`, `ConnectedHostsAnswer` and `Refusal` of the calls `sync`. The types are written by hand, and weir's check SHALL hold them to the examples of the three forms.

#### Scenario: The examples of the forms
- **WHEN** weir reads each example of the three forms and writes it back
- **THEN** each is the same JSON, `6` cores as `6` and `0.5` as `0.5`

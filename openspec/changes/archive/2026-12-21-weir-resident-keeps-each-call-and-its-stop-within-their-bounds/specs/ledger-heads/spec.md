# Spec Delta

## ADDED Requirements

### Requirement: A take of a head runs as one group

weir SHALL run a take's read of the head key, its ask of a sync token, its snapshot ask and its wait for the copy as one group, to one limit of `weir-bounded`'s `TRY_FOR` and to the store's shut. Where the limit passes during the calls, the take SHALL fail, naming the store and the limit. Where the store shuts first, it SHALL fail, saying that the store is shut. Either way it SHALL take no head, refuse none and keep the last head.

#### Scenario: A snapshot ask that is never answered
- **WHEN** the fake cloud answers the head key, takes the snapshot ask and never answers it, and the take's group has a limit of 1 second, each call's own being 30
- **THEN** the take fails at the group's limit, naming `ledger_acct-1` and `1s`, no head is taken and none refused, and the last head stays

#### Scenario: A store shut during a take
- **WHEN** the fake cloud takes the snapshot ask and never answers it, and the store shuts
- **THEN** the take fails, saying that the store is shut, and the last head stays

## MODIFIED Requirements

### Requirement: A take waits for the copy to hold the head's events

Where the copy holds fewer synced events than the larger of n and m, weir SHALL wait for its sync to pull them, for the shorter of the bound that the tool names and what is left of the take's limit. Where that passes first, weir SHALL take no head and refuse none, the last head SHALL stay, and the take SHALL fail, naming the store, the events the copy holds, those it needs and how long it waited.

#### Scenario: A copy that catches up
- **WHEN** the fake cloud holds events 1 to 4, answers a head at size 4, and the copy pulls its events after the ask
- **THEN** weir takes the head at size 4 once the copy holds the four events

#### Scenario: A copy that stays behind
- **WHEN** the fake cloud answers a head at size 4 and holds the copy's pulls past its first 2 events, with a bound of 1 second
- **THEN** after the bound no head is taken and none refused, and the take fails, naming `ledger_acct-1`, 2 events held and 4 needed

#### Scenario: A bound longer than what is left of the limit
- **WHEN** the fake cloud answers a head at size 4 and holds the copy's pulls past its first 2 events, with a bound of 10 minutes, and the take's group has a limit of 2 seconds
- **THEN** the take fails at the group's limit, naming 2 events held, 4 needed and a wait no longer than 2 seconds

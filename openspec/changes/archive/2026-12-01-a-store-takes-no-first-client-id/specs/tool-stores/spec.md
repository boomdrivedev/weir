## ADDED Requirements

### Requirement: A store's client id is the one its folder keeps

weir SHALL read the store's client id from `client-id` in its folder. Where the folder holds none, weir SHALL write 32 random lowercase hex digits, whole, and use them from then on. weir SHALL take no client id from its tool.

#### Scenario: A client id made at the first opening
- **WHEN** a tool opens `notes_local` for the first time
- **THEN** the folder's `client-id` holds 32 lowercase hex digits, and the store's client id is the same

#### Scenario: A client id kept
- **WHEN** a tool opens `notes_local`, shuts it, and opens it again
- **THEN** the store's client id is the one its folder kept at the first opening

#### Scenario: A client id that the folder holds before the first opening
- **WHEN** a tool opens `notes_local` whose folder already holds `client-id` with `atlas`
- **THEN** the store's client id is `atlas`, and the folder's `client-id` still holds `atlas`

## REMOVED Requirements

### Requirement: A store keeps its client id in its folder

**Reason**: It lets a tool give the first client id, whose one use is to carry over a store that the tool wrote before weir opened it. That is a transition, and no code carries a transition (`what-boomdrive-delivers`). The requirement "A store's client id is the one its folder keeps" takes its place, with no client id from the tool.

**Migration**: A tool gives no first client id. Where a tool needs a store's client id to be one it chose, an agent writes it into `client-id` in the store's folder before the first opening.

### Requirement: A store that a tool wrote before keeps its events

**Reason**: It carries over the stores that a tool wrote before weir opened them, which is a transition. No code carries a transition (`what-boomdrive-delivers`).

**Migration**: When a tool moves to weir-resident, an agent writes the client id that the tool wrote under into `client-id` in the store's folder, once, before the tool first opens the store through weir. weir then takes that client id, as the scenario "A client id that the folder holds before the first opening" says.

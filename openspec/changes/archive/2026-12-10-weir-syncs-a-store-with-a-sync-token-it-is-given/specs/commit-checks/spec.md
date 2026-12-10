## MODIFIED Requirements

### Requirement: An event that names its maker names the store's principal

A store's principal SHALL be the host that `host.toml` attaches as its backend in the cloud, or the principal of the sync that its tool gives. Where the tool names the field of an event that names its maker, and the store has a principal, the event SHALL pass its maker check only where that field is text equal to the principal. A store with no backend SHALL check no maker.

#### Scenario: An event made by its host
- **WHEN** a store synced as the host `hst-21fe31dfa154a261626bf854046fd227` commits an event whose maker's field names that host
- **THEN** the event passes its maker check

#### Scenario: An event made by another
- **WHEN** a store synced as the host `hst-21fe31dfa154a261626bf854046fd227` commits an event whose maker's field names another host
- **THEN** weir refuses it, naming the field and not its value

#### Scenario: An event with no maker
- **WHEN** a store synced as a host commits an event that the tool names a maker's field for, and the event holds no text in that field
- **THEN** weir refuses it, naming the field

#### Scenario: A store with no backend checks no maker
- **WHEN** a store with no backend commits an event whose maker's field names any host
- **THEN** the event passes its maker check

#### Scenario: An event made by the principal given
- **WHEN** a store that syncs as its tool gives, as the principal `principal-1`, commits an event whose maker's field names `principal-1`
- **THEN** the event passes its maker check

#### Scenario: An event made by another than the principal given
- **WHEN** a store that syncs as its tool gives, as the principal `principal-1`, commits an event whose maker's field names the host `hst-21fe31dfa154a261626bf854046fd227`
- **THEN** weir refuses it, naming the field and not its value

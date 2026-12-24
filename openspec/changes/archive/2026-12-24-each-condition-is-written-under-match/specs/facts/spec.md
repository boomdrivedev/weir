# Spec Delta

## MODIFIED Requirements

### Requirement: Each fact's name has one sort

A fact's name SHALL be read, `says`, `speaker`, `about`, `owner` or `due`; joined, `attendee.` or `speaker.` then `name`, `role`, `teams`, `org` or `client`; or stated, lowercase letters, digits, `_` and `-` but `source`, `title`, `event_at` and a read name. An offer's `facts` SHALL hold stated names alone, none of them a word of a condition, and any other SHALL be refused naming it (a-fact-is-a-name-with-values-of-one-of-three-sorts, every-condition-is-a-match-in-one-form).

#### Scenario: A fact named in capitals
- **WHEN** an offer's `facts` holds `Level`
- **THEN** it is refused, naming `facts.Level`

#### Scenario: A stated fact under a read fact's name
- **WHEN** an offer's `facts` holds `says`
- **THEN** it is refused, naming `facts.says`

#### Scenario: A stated fact under a joined fact's name
- **WHEN** an offer's `facts` holds `attendee.client`
- **THEN** it is refused, naming `facts.attendee.client`

#### Scenario: A stated fact under an offer's own field
- **WHEN** an offer's `facts` holds `title`
- **THEN** it is refused, naming `facts.title`, since the offer's own `title` is that fact

#### Scenario: A stated fact under a word of a condition
- **WHEN** an offer's `facts` holds `all`, `any`, `not`, `older`, `soak_time`, `contains`, `exists`, `fact`, `is` or `in`
- **THEN** it is refused, naming that fact, as `facts.any`, its reason saying to give the fact another name

#### Scenario: A stated installation
- **WHEN** an offer's `facts` holds `installation` as `"production"`
- **THEN** it is a stated fact

#### Scenario: A recorded fact under a word of a condition
- **WHEN** a capture at rest holds `fact: any "x"`
- **THEN** it reads back as written

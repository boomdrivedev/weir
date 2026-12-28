# duration Specification

## Purpose
The one form in which a person writes a length of time in a settings file or a command, the least and the greatest time that a key can set, and the refusal that says what to write in place of any other form.

## Requirements

### Requirement: A length of time is a whole number and one unit

A length of time SHALL be read from a whole number followed by one unit and nothing else: `s` for seconds, `m` for minutes, `h` for hours, `d` for days of 24 hours or `w` for weeks of 7 days. `0s` SHALL be no time at all, and nought of any other unit the same (a-length-of-time-is-a-whole-number-and-one-unit).

#### Scenario: Each unit
- **WHEN** `90s`, `90m`, `36h`, `2d` and `1w` are read
- **THEN** they are 90, 5400, 129600, 172800 and 604800 seconds

#### Scenario: No time at all
- **WHEN** `0s` and `0m` are read for a key with no least time
- **THEN** each is a time of nought seconds

#### Scenario: Every whole number of every unit
- **WHEN** any whole number with no needless zero is written with any of the five units, and its time is one that the reader holds
- **THEN** it reads as that number of that unit

### Requirement: Any other text is refused with what is wrong

A text of any other form SHALL be refused. The refusal SHALL be one line that names the text and says what is wrong with it and what to write. A control character of the text SHALL be shown escaped.

#### Scenario: A text of no known form
- **WHEN** an empty text, `s`, `soon`, `1.5h`, `-5m`, `+5m`, `45 m`, ` 45m`, `45M`, `500ms`, `2 days` or `１m` is read for a key with no limits
- **THEN** each is refused, saying that it is not a whole number and one unit, `s`, `m`, `h`, `d` or `w`, and giving `90m` as an example

#### Scenario: A text over two lines
- **WHEN** a text that holds a line break is read
- **THEN** it is refused in one line

### Requirement: A refusal gives the right form of what was written

Where the refused text has one meaning, the refusal SHALL give that time in the right form, and SHALL give the form apart from its words too. A time of several parts SHALL be given as their sum in the largest unit that holds it whole, and a number with needless zeros without them.

#### Scenario: A time of several parts
- **WHEN** `1h30m`, `1d12h`, `1m30s` and `1h60m` are read
- **THEN** the refusals say that each has more than one part, and give `90m`, `36h`, `90s` and `2h`

#### Scenario: A needless zero
- **WHEN** `007s` and `00m` are read
- **THEN** the refusals say that each starts with a needless zero, and give `7s` and `0m`

#### Scenario: A form given reads
- **WHEN** any text is refused with a form to write in its place, for a key of any limits
- **THEN** that form is read for the same key with no refusal

### Requirement: A number with no unit is refused

A number with no unit SHALL be refused, saying that it has none. The refusal SHALL give the number in seconds where the caller says that the key counted seconds, `0s` for `0` of any key, and otherwise the number with each unit that the key's limits allow.

#### Scenario: A key that counted seconds
- **WHEN** `30` is read for a key that counted seconds
- **THEN** it is refused, giving `30s`

#### Scenario: A key that counted nothing before
- **WHEN** `30` is read for a key with no limits, and for a key whose greatest time is `1h`
- **THEN** the first refusal gives `30s`, `30m`, `30h`, `30d` and `30w`, and the second `30s` and `30m`

#### Scenario: A bare nought
- **WHEN** `0` is read for a key with no limits
- **THEN** it is refused, giving `0s`

### Requirement: A key can set a least and a greatest time

A caller SHALL be able to give a least time, a greatest time, both or neither. A time under the least or over the greatest SHALL be refused, naming each limit that the key has. Each limit itself SHALL be read. A time longer than the reader holds SHALL be refused as over the greatest.

#### Scenario: A time out of range
- **WHEN** `30s` and `2h` are read for a key from `1m` to `1h`
- **THEN** the first is refused as under the least time and the second as over the greatest, each naming `1m` and `1h`

#### Scenario: One limit alone
- **WHEN** `0s` is read for a key whose least time is `1s`, and `2h` for one whose greatest is `1h`
- **THEN** the first refusal says to write `1s` or more, and the second `1h` or less

#### Scenario: A limit itself
- **WHEN** `60s`, `1m`, `60m` and `1h` are read for a key from `1m` to `1h`
- **THEN** each is read

#### Scenario: A wrong form whose time is out of range
- **WHEN** `1h30m` is read for a key whose greatest time is `1h`
- **THEN** it is refused, saying that it is `90m`, which is over the greatest time, and to write `1h` or less, with no form to write in its place

#### Scenario: A time longer than the reader holds
- **WHEN** `99999999999999999999w` is read for a key with no limits
- **THEN** it is refused as over the greatest time

### Requirement: The reader of a length of time is taken alone

The reader SHALL be a package of its own that needs no other package, keeps no state, and builds for WebAssembly as for a machine.

#### Scenario: A build for WebAssembly
- **WHEN** the package is built for `wasm32-unknown-unknown`
- **THEN** the build passes

#### Scenario: No other package
- **WHEN** the package's manifest is read
- **THEN** it names no package that a build of it needs

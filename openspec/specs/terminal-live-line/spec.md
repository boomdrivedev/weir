# terminal-live-line Specification

## Purpose
The one line at the end of a tool's output that shows a person that work goes on and for how long, and that leaves nothing behind when it ends.

## Requirements

### Requirement: One live line shows the time so far

weir SHALL keep at most one live line, below all that is printed. The line SHALL hold a turning mark in cyan, the caller's words with the time so far among them, and a note at the right edge. Each time its caller turns it with the time so far, weir SHALL draw the mark's next form and the new time in its place.

#### Scenario: The time goes on
- **WHEN** a test turns the line `1 at work for`, `, 1 asks you` at 12 min 59 s and at 13 min
- **THEN** the terminal holds one live line, which reads `12 min` and then `13 min`

### Requirement: The time reads in one form

weir SHALL write the time so far in whole units: seconds under a minute, minutes under an hour, and else hours with the minutes that are left.

#### Scenario: Each form
- **WHEN** a test asks for 0 s, 59 s, 60 s, 59 min 59 s, 60 min and 125 min
- **THEN** the forms are `0 s`, `59 s`, `1 min`, `59 min`, `1 h` and `2 h 5 min`

### Requirement: The live line stays one line

weir SHALL never wrap the live line. Where the words and the note do not fit together, it SHALL leave the note out. Where the words alone do not fit, it SHALL cut them and end them with ` ...`.

#### Scenario: A narrow terminal
- **WHEN** a test draws one live line at 92, at 58 and at 20 columns
- **THEN** the first has its note, the second has none, the third ends in ` ...`, and each is one line within its width

### Requirement: The live line is for a person at a terminal

weir SHALL draw the live line on the standard error, and only where that is a terminal and the output is not plain. Else it SHALL draw nothing, and print the pages as it does with a live line.

#### Scenario: Where it shows
- **WHEN** a test turns a live line with a terminal on both, with plain output, and with a standard error that is no terminal
- **THEN** the first draws it, and the other two write nothing to the standard error

### Requirement: What is printed goes above the live line

While a live line stands, weir SHALL clear it, write the page whole to the standard output, and draw the line again below it.

#### Scenario: A page while work goes on
- **WHEN** a test turns a live line, prints a page and turns the line again
- **THEN** the terminal holds the page and then one live line, and the standard output holds the page alone

### Requirement: The live line leaves nothing behind

weir SHALL clear the live line when its caller ends it, and when the screen that holds it goes, as at an error.

#### Scenario: Both ends
- **WHEN** a test turns a live line and ends it, and turns another and drops its screen
- **THEN** the terminal holds nothing of either line, and the cursor is at the start of the line where it stood

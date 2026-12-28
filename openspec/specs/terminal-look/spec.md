# terminal-look Specification

## Purpose
How each tool prints for a person: five states, four weights of words, and a few parts laid out for the terminal's width, so that a plan, a run and a list read the same way in every tool.

## Requirements

### Requirement: A state is a mark in one color

weir SHALL print each of five states as one mark in one color: done as `✓` in green, at work as `▶` in cyan, waiting for the person as `?` in yellow, failed as `✗` in red, and next as `·` in dim.

#### Scenario: The five marks
- **WHEN** a test prints one item in each state with color
- **THEN** each item starts with its mark, in its color, and the color ends right behind the mark

### Requirement: A mark never stands alone

weir SHALL print words beside each mark. Where the caller's words are empty, or are empty once they are cleaned, it SHALL print the state's own word in their place: `done`, `at work`, `waits for you`, `failed` or `next`.

#### Scenario: Empty words
- **WHEN** a test prints a failed item whose title is empty, and one whose title is one control character
- **THEN** each reads `✗ failed`

### Requirement: Words have four weights

weir SHALL print words in one of four weights: bold, plain, dim, and cyan for a command to copy. A heading and the title of a numbered item SHALL be bold, and a note SHALL be dim. The note of an item that waits for the person or that failed SHALL be bold, and the title of an item that is done SHALL be dim.

#### Scenario: The weights of a list
- **WHEN** a test prints a list with an item in each state, each with a note
- **THEN** the notes of the waiting and the failed item are bold, the other notes are dim, and only the done item's title is dim

### Requirement: Only the terminal's own colors are used

weir SHALL use the terminal's own sixteen colors, bold and dim, and no other color. Yellow, green and red SHALL color a mark alone, never words. Each style SHALL end on the line where it starts.

#### Scenario: Any page
- **WHEN** a property test prints any page with color
- **THEN** its codes are only those of bold, dim, green, cyan, yellow, red and the reset, each line ends with no style open, and yellow, green and red hold one mark each

### Requirement: The width is the terminal's, at most 96

weir SHALL lay a page out for the terminal's width, and for 96 columns where the terminal is wider. It SHALL start each line with one empty column and leave the last column empty. Where the standard output is no terminal, it SHALL lay the page out for 96 columns.

#### Scenario: Widths
- **WHEN** a test asks for the look of a terminal of 58, of 92 and of 200 columns, and of an output that is no terminal
- **THEN** the widths are 58, 92, 96 and 96

### Requirement: Words wrap under themselves

weir SHALL break words only at a space, and SHALL start each next line in the column where the words start. A name with hyphens SHALL stay whole. A word longer than its line SHALL stay whole on a line of its own.

#### Scenario: A name with hyphens
- **WHEN** a test prints an item at 58 columns whose words end in two names with hyphens that do not both fit on the line
- **THEN** the second name starts a line of its own, whole, in the column of the words

#### Scenario: Any words
- **WHEN** a property test prints any words at any width from 20 to 96
- **THEN** each line fits the width or holds one word alone, and the words read in their order with none broken

### Requirement: A heading has a note at the right edge

weir SHALL print a heading with its note ending at the right edge, on the heading's line. Where the two do not fit on one line with two spaces between them, the note SHALL go below the heading.

#### Scenario: A heading at two widths
- **WHEN** a test prints the heading `Build these 6 pieces?` with the note `11 points, because you asked` at 92 and at 58 columns, and one with a heading of 50 letters at 58
- **THEN** the first two have the note at the right edge, and the last has it on the next line

### Requirement: An item has a mark or a number

weir SHALL print an item as a state's mark or a number, then a title, a note at the right edge of the title's first line, and lines of words under the title, in the title's column. An item SHALL be able to stand two columns in, under a heading.

#### Scenario: A title that wraps
- **WHEN** a test prints a numbered item at 92 columns whose title is longer than the line
- **THEN** the note is at the right edge of the first line, and no line of the title runs under the note

### Requirement: A narrow terminal puts an item's note below its title

Under 70 columns, weir SHALL print an item's note on a line of its own below the title, in the title's column. It SHALL do so at any width for a note longer than half of the line.

#### Scenario: Either side of 70 columns
- **WHEN** a test prints an item with a note at 69 and at 70 columns
- **THEN** the note is below the title at 69, and at the right edge at 70

### Requirement: A line can have a time in front

weir SHALL print a line with a time in front, in dim, in a column of its own, and an empty column where the caller gives no time. The line SHALL hold a title in bold, a state with its words, or words alone, which start in the column of a state's words.

#### Scenario: A run
- **WHEN** a test prints a title at `3:52`, a state's words with no time, and words alone at `3:55`
- **THEN** the title and the mark start in one column, and the words of the last two lines start in another

### Requirement: A long command still runs when it is copied

weir SHALL print a command in cyan, behind a label where the caller gives one. A command that does not fit SHALL break only between the pieces that the caller gave, with ` \` at the end of each line but the last. No piece SHALL be broken.

#### Scenario: A command over two lines
- **WHEN** a test prints a command of four pieces, one of them `--words "<your answer>"`, that is longer than the line
- **THEN** the first line ends in ` \`, the next starts under the command's first word, and that piece is whole

#### Scenario: Any command
- **WHEN** a property test prints any pieces at any width from 20 to 96, then joins the lines as a shell does
- **THEN** the pieces are what the caller gave, in their order

### Requirement: A command that does not fit beside its label goes below it

Where a command fits a line, but not the line of its label, weir SHALL print it whole on the next line, three columns in. Where one line of the page holds several commands, each with its label, one that does not fit SHALL start the next line with its label.

#### Scenario: Labels at two widths
- **WHEN** a test prints a command of 27 columns behind a label of 32 at 92 and at 58 columns
- **THEN** it is beside its label at 92, and whole on the next line at 58

### Requirement: The output is plain where no person sees color

weir SHALL print plain where the standard output is no terminal, where `NO_COLOR` is set and not empty, or where `TERM` is `dumb`. Plain output SHALL hold no code of the terminal.

#### Scenario: Each cause of plain output
- **WHEN** a test asks for the look of a terminal with neither variable, with `NO_COLOR=1`, with an empty `NO_COLOR`, with `TERM=dumb`, and of an output that is no terminal
- **THEN** the first and the third have color, and the others are plain

### Requirement: Plain output names each state by its word

In plain output, weir SHALL print each state's word in place of its mark: `done`, `at work`, `waits for you`, `failed` or `next`, the same in every tool. The words beside it SHALL start in one column for all five.

#### Scenario: A list for a script
- **WHEN** a test prints a list with an item in each state in plain
- **THEN** no mark stands in it, each item starts with its state's word, and all the titles start in one column

### Requirement: Words are cleaned before they are printed

weir SHALL clean all words that it is given, whoever wrote them: it SHALL take out each code of the terminal, each control character and each mark of text direction, and SHALL print a line's end or a tab as a space. All other characters SHALL stay.

#### Scenario: Words that would steer the terminal
- **WHEN** a test prints a title that holds a color's code, a code that sets the window's title, a line's end, a tab, a bell and a right-to-left override
- **THEN** the title is on one line, with its visible words and none of the rest

#### Scenario: Any text in any part
- **WHEN** a property test puts any text into every field of every part and prints them in plain
- **THEN** the output holds no control character but its line ends, and no mark of text direction

### Requirement: A plan, a run and a list read in one look

weir's parts SHALL be enough to print a plan that waits for a yes, a run that is followed and a list of work, at a wide and at a narrow width.

#### Scenario: The three pages
- **WHEN** a test prints the three pages at 92 and at 58 columns, with color and plain
- **THEN** each of the twelve is, letter for letter, the text that the test holds

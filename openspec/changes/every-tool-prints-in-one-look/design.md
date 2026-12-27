# Design

## Context

See proposal.md for the motivation. No crate of weir prints for a person today. What weir has near it:

- `weir-duration` (`src/lib.rs`, `DurationError::new`) and `weir-resident` (`src/store.rs`, `OpenError`) show a control character escaped in a refusal that quotes a text. Neither takes one out.
- `weir-words` finds and cleans paths and secrets, for events. It leaves control characters.
- Nothing in weir knows a mark of text direction.
- `anstream` 1.0.0 and `anstyle` 1.0.14 are in `Cargo.lock`, through clap.

Claims this design relies on:

- `no-crate-keeps-state-or-outlives-its-call@0d4a60ac6bb9`: a crate starts no thread and no timer, and reads no environment variable. Decisions 2 and 7 follow from it.
- `weirs-code-names-no-tool-of-the-family-and-no-source@3e9d1926a474`: the pages of the tests name no tool.
- `a-rule-two-tools-apply-has-one-owner@9141538ac2c2` and `a-pattern-lives-in-code-that-agents-call@6a95e9f9f58a`: the look is this crate's, and each tool calls it.
- `a-tools-dependencies-leave-its-license-free@2803a3e46579`.
- `each-part-is-a-moon-project@561ca40fb85c`, `one-task-per-check@b09b9c7af93a`, `a-rule-over-every-input-is-one-property-test@e907c4f925b9` and `logic-is-tested-as-units-and-few-tests-run-the-binary@9ba7a748b86b`.

## Goals / Non-Goals

**Goals:**
- The whole layout is one function from a page and a look to a text, so that a test needs no terminal.
- A tool cannot print words uncleaned, a mark without words, or a page across the live line.

**Non-Goals:**
- A change in any tool, or in the `weir` command line.
- A full screen, a table, a progress bar with a share done, or a question that reads a key.
- The JSON that a tool prints for a program.
- Cleaning of paths and secrets, which `weir-words` does before an event is made.

## Decisions

### 1. The libraries

| Library | In `Cargo.toml` | For |
|---|---|---|
| `anstyle` | `"1"`, locked at 1.0.14 | the sixteen colors, bold, dim |
| `anstream` | `"1"`, locked at 1.0.0 | the write to the standard output, which also serves an old Windows console, and `adapter::strip_str` |
| `textwrap` | `"0.16"`, 0.16.4, no default feature, `unicode-width` and `terminal_size` | the wrap, the width of a text, the width of the terminal |
| `indicatif` | `"0.18"`, 0.18.6, no default feature, `unicode-width` | the drawing and clearing of the live line |

The versions of `anstream` and `anstyle` that weir locks serve, so neither moves. The other two are the newest releases. A scratch build of the four with those features compiled on weir's toolchain. They bring `console`, `portable-atomic`, `unit-prefix` and `terminal_size`, whose own needs weir's lock mostly holds already. The crate names no fifth library. A test reads its manifest and holds it to the four.

`textwrap`'s default `unicode-linebreak` and `smawk` are left out: a break at a space alone is what keeps a name with hyphens whole.

### 2. The caller hands over the two variables

```rust
let mut screen = Screen::new(std::env::var_os("NO_COLOR"), std::env::var_os("TERM"));
```

`Screen::new` asks the standard output and the standard error whether each is a terminal, and the terminal for its width, since those are the streams that it writes to. It does not read the environment, by the first claim above. The judgment is `Look::decide`, a function of plain values, which the tests call. `Look::color(width)` and `Look::plain(width)` give a look for a tool's own tests.

- An empty `NO_COLOR` counts as not set, as no-color.org has it and as `anstream` reads it.
- An output that is no terminal gets 96 columns, whatever the width of the terminal behind the standard error, so a script reads the same text on every host.
- A width under 20 counts as 20.
- `anstream`'s `AutoStream` is given the choice, `Always` or `Never`. It never decides for itself, so `CLICOLOR_FORCE` changes nothing.

Not taken: `AutoStream::auto`, which reads the environment itself and knows nothing of the live line.

### 3. The calls

```rust
let mut page = Page::new();
page.push(Heading::new("Build these 6 pieces?").note("11 points, because you asked"));
page.blank();
page.push(Item::numbered(3, "It takes the present release")
    .note("change, 3 points")
    .words("It behaves as before, but a call that hangs no longer stops it for good."));
page.push(Item::new(State::AtWork, "It takes the present release").note("checks run").inset(2));
page.push(Line::title("3:52", "It takes the present release"));
page.push(Line::state("", State::AtWork, "an agent plans, with your words"));
page.push(Line::words("3:55", "wrote: fix: take the unused import out"));
page.push(Command::new("answer: ", ["example retry", "--stage propose", "--words \"<your answer>\""]).inset(8));
page.push(Words::new(Weight::Dim, "new branch starts-any-piece-from-words"));
screen.print(&page)?;                      // io::Result<()>
let text: String = page.render(&Look::plain(58));
```

- `Item::bold()` makes the title of a state's item bold, for what waits for the person above a list.
- `Command::and(label, pieces)` puts another command on the same line of the page.
- `Command::label_weight(weight)` prints the labels in another weight than dim, as plain above a list, where the label is what a person reads.
- `Words::inset(columns)` moves words in, as under the title of an item.
- A label is printed with the spaces that the caller gave, so a caller lines commands up by padding its labels. Spaces at the start of a label that opens a line are dropped.
- A piece is written as a shell reads it, quotes included. The crate adds no quotes: a caller that puts a value from outside into a command quotes it first, and the doc of `Command` says so.
- `print` returns the error of the write, a closed pipe among them. The tool decides on it.

### 4. The layout

The page of `W` columns has one empty column at each side, so a line holds `W - 2`. The table gives columns from the first that can hold a letter.

| Part | Color | Plain |
|---|---|---|
| a state's mark | 1 column and a space | the word in 13 columns, the length of `waits for you`, and two spaces |
| a number | 3 columns, or the number and a space where it is longer | the same |
| a time | 6 columns, or the time and a space where it is longer | the same |
| a line's title | right behind the time | the same |
| a line's words alone | where a state's words start | the same |
| a heading's note below it | 3 columns in | the same |
| a command below its label | 3 columns in from the label | the same |

- A title is wrapped to the room that its note leaves, two spaces between them, on each of its lines.
- A heading keeps its note at the right edge at any width where both fit on one line, as the drawn look has it at 58 columns. The limit of 70 columns is an item's.
- A command too long for a line of its own stays beside its label and breaks there. Each next line starts under the command's first word.
- The words are wrapped first, with no code in them, and the styles are laid on the lines after. So no style crosses a line's end, and no code is counted as width.
- The width of a text is `textwrap::core::display_width`'s, so a wide letter counts as two.

### 5. Plain names the state, not the caller's word

In plain, a state's word is the crate's own, the same in every tool, and the caller's words follow it as they do behind a mark. A script can then look for `failed` in any tool's list. Two spaces part it from the title, since `waits for you` holds spaces itself. These five words are part of the look. The crate holds no others but the units of the live line's time.

Not taken: the caller's note in place of the mark, such as `came back twice`, which a script cannot know beforehand.

### 6. Cleaning is in the parts, not in the caller

Each part cleans each text as it takes it, so no call can print one uncleaned. The function is private, in `clean.rs`:

1. `anstream::adapter::strip_str` takes out each code of the terminal whole, so that no `[31m` is left behind.
2. Each line's end, tab, `U+0085`, `U+2028` and `U+2029` becomes a space.
3. Each other control character goes, `U+0080` to `U+009F` among them, which `strip_str` leaves.
4. The marks of text direction go: `U+061C`, `U+200E`, `U+200F`, `U+202A` to `U+202E` and `U+2066` to `U+2069`.

It is not in `weir-words`: an event keeps its words as they came, but for paths and secrets, and that crate takes no package. The two refusals named in the context keep their escapes, since a person has to see what was wrong in the text.

Not taken: removal of all characters that show nothing. The joiner `U+200D` holds many emoji together.

### 7. The caller turns the live line

```rust
let line = LiveLine::new("1 at work for", ", 1 asks you").note("Ctrl-C: nothing new starts");
screen.live(&line, since.elapsed());   // about ten times a second, from the tool's own loop
screen.end_live();
```

A crate of weir may start no thread and no timer, and `indicatif`'s steady tick is a thread. So the tool turns the line from the loop in which it already waits, and hands over the time so far, which makes each drawing a function of its inputs too. The line's mark moves by one form at each turn. The words change by handing over another `LiveLine`.

`Screen` holds the bar, `indicatif::ProgressBar`, and is the only way to print, so a page never lands inside the line: `print` runs its write, flushed, in the bar's `suspend`. The crate lays the line out itself and gives the bar one finished message. `Drop` clears the line, as `end_live` does.

The tests give `Screen` a buffer for the standard output and their own `indicatif::TermLike`, which keeps the lines of a small terminal. `indicatif`'s `in_memory` feature is not taken, since it brings a terminal's whole parser.

Not taken: a thread inside `Screen`, which would depart from the claim for the sake of one call in each tool's loop.

### 8. What the tests hold

The three pages are those of the drawn look, a plan, a run and a list, with no tool named in them. Twelve texts stand in the test files as Rust strings: each page at 92 and at 58 columns, with color and plain. In a text with color, the test writes each code as a tag, such as `<bold>`, `<cyan>` and `</>`, and panics at a code that has no tag. One test of its own holds the codes' bytes.

The pages follow the drawing letter for letter with color, but for these:

- Each name of a tool, and each command, is another.
- `Ctrl-C leaves, and nothing changes.` stands under the question at both widths, as the drawing has it at 58.
- At 58 columns the second command of the list's last line starts a line of its own, where the drawing runs past the edge.
- The run's last line is the live line, which has its own tests.
- The run has one more line, in the state `Next`, so that it holds all five states.
- At 58 columns a command below its label stands three columns in from it, where the drawing has two.
- At 58 columns words behind a time use the whole line, where the drawing breaks them two columns before its end.
- At 58 columns the command that answers the question breaks at each of its pieces, where the drawing runs past the edge.

## Risks / Trade-offs

- [A tool forgets to turn the live line, and the time stands still] → the doc of `Screen::live` says how often, with the loop as its example.
- [The person ends the tool with Ctrl-C, or a signal kills it, and `Drop` does not run] → the crate sets no handler, since that is the process's own. The doc says that a tool which takes Ctrl-C calls `end_live` first. Without that, the last form of the line stays.
- [A code that is opened and never closed, in words from outside, swallows the words behind it] → those words are the same writer's, and the state's own word stands where nothing is left.
- [Another writer to the standard error, such as a child, writes into the live line] → the next turn draws the line again below it. A tool takes a child's output itself.
- [Plain output at 58 columns has 15 columns less for its titles] → a person sees it only with `NO_COLOR` or a dumb terminal, and a script gets 96.

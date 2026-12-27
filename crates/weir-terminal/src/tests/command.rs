use proptest::prelude::*;

use super::{colored, plain};
use crate::{Command, Weight};

/// The words that a shell reads in `text`: a backslash at a line's end joins
/// the next line to it, and a space in double quotes parts nothing.
fn read_by_a_shell(text: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut word = String::new();
    let mut quoted = false;
    for c in text.replace("\\\n", "").chars() {
        match c {
            '"' => quoted = !quoted,
            ' ' if !quoted => words.extend(Some(std::mem::take(&mut word))),
            c => word.push(c),
        }
    }
    words.push(word);
    words.retain(|word| !word.is_empty());
    words
}

#[test]
fn a_command_over_two_lines() {
    let pieces = [
        "example retry change--you-see-what",
        "--stage propose",
        "--words \"<your answer>\"",
        "--repository ~/src/example",
    ];
    let command = Command::new("answer: ", pieces).inset(8);
    assert_eq!(
        colored(command, 92),
        [
            "         <dim>answer: </><cyan>example retry change--you-see-what --stage propose \\</>",
            "                 <cyan>--words \"<your answer>\" --repository ~/src/example</>",
        ]
    );
}

#[test]
fn labels_at_two_widths() {
    let label = format!("{:<32}", "An agent asks a question");
    let command = Command::new(&label, ["example show", "a-longer-name1"]).inset(2);
    assert_eq!(
        plain(command.clone(), 92),
        [format!("   {label}example show a-longer-name1")]
    );
    assert_eq!(
        plain(command, 58),
        [
            "   An agent asks a question",
            "      example show a-longer-name1"
        ]
    );
}

#[test]
fn several_commands_on_one_line() {
    let commands = Command::new("  One piece: ", ["example show <name>"])
        .and("   the done ones: ", ["example plan --done"]);
    assert_eq!(
        colored(commands.clone(), 92),
        [
            " <dim>One piece: </><cyan>example show <name></><dim>   the done ones: </>\
             <cyan>example plan --done</>"
        ]
    );
    assert_eq!(
        plain(commands, 58),
        [
            " One piece: example show <name>",
            " the done ones: example plan --done"
        ]
    );
}

#[test]
fn a_piece_longer_than_the_line() {
    let long = "--path=/a/folder/with/a/long/name";
    assert_eq!(
        plain(Command::new("", ["example", long, "--now"]), 20),
        [
            " example \\".to_owned(),
            format!(" {long} \\"),
            " --now".to_owned()
        ]
    );
}

#[test]
fn a_label_longer_than_the_line() {
    assert_eq!(
        plain(
            Command::new("Every word that they get: ", ["example show"]),
            20
        ),
        [" Every word that", " they get:", "    example show"]
    );
}

#[test]
fn a_command_with_no_label() {
    assert_eq!(
        colored(Command::new("", ["example", "", "show"]), 58),
        [" <cyan>example show</>"]
    );
}

#[test]
fn a_label_in_another_weight() {
    let command = Command::new("A question  ", ["example show"]).label_weight(Weight::Plain);
    assert_eq!(colored(command, 58), [" A question  <cyan>example show</>"]);
}

proptest! {
    #[test]
    fn any_command(
        label in "([a-z ]{0,29} )?",
        pieces in prop::collection::vec(
            prop_oneof!["[a-z/=\\-]{1,30}", "--[a-z]{1,9} \"[a-z ]{1,20}[a-z]\""],
            1..9,
        ),
        width in 20usize..=96,
        inset in 0usize..12,
    ) {
        let shown = plain(Command::new(&label, &pieces).inset(inset), width).join("\n");
        // The label comes first, and what a person copies stands behind it.
        let mut expected: Vec<String> = label.split_whitespace().map(str::to_owned).collect();
        expected.extend(read_by_a_shell(&pieces.join(" ")));
        let shown = shown
            .replace("\\\n", "\\\u{0}")
            .replace('\n', " ")
            .replace("\\\u{0}", "\\\n");
        prop_assert_eq!(read_by_a_shell(&shown), expected);
        for piece in &pieces {
            prop_assert!(shown.contains(piece.as_str()), "{piece:?} is broken in {shown:?}");
        }
    }
}

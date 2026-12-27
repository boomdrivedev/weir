use super::{colored, plain};
use crate::{Heading, Weight, Words};

#[test]
fn a_heading_at_two_widths() {
    let short = Heading::new("Build these 6 pieces?").note("11 points, because you asked");
    for (width, gap) in [(92, 41), (58, 7)] {
        let gap = " ".repeat(gap);
        let lines = plain(short.clone(), width);
        assert_eq!(
            lines,
            [format!(
                " Build these 6 pieces?{gap}11 points, because you asked"
            )]
        );
        // The last column stays empty.
        assert_eq!(lines[0].len(), width - 1);
    }
    let long = Heading::new("A heading that has as many as fifty letters, of it")
        .note("11 points, because you asked");
    assert_eq!(
        colored(long, 58),
        [
            " <bold>A heading that has as many as fifty letters, of it</>",
            "    <dim>11 points, because you asked</>",
        ]
    );
}

#[test]
fn two_spaces_part_a_heading_from_its_note() {
    let note = "123456789";
    assert_eq!(
        plain(Heading::new("1234567").note(note), 20),
        [" 1234567  123456789"]
    );
    assert_eq!(
        plain(Heading::new("12345678").note(note), 20),
        [" 12345678", "    123456789"]
    );
}

#[test]
fn a_heading_with_no_note() {
    assert_eq!(
        colored(Heading::new("Your plan"), 58),
        [" <bold>Your plan</>"]
    );
    assert_eq!(
        colored(Heading::new("Your plan").note("\u{7}"), 58),
        [" <bold>Your plan</>"]
    );
    assert_eq!(
        plain(Heading::new("A heading that wraps under itself"), 20),
        [" A heading that", " wraps under itself"]
    );
}

#[test]
fn words_in_each_weight() {
    let weights = [
        (Weight::Bold, " <bold>two words</>"),
        (Weight::Plain, " two words"),
        (Weight::Dim, " <dim>two words</>"),
        (Weight::Command, " <cyan>two words</>"),
    ];
    for (weight, line) in weights {
        assert_eq!(colored(Words::new(weight, "two words"), 58), [line]);
        assert_eq!(plain(Words::new(weight, "two words"), 58), [" two words"]);
    }
}

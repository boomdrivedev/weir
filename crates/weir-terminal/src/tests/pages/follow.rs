use super::hold;
use crate::{Command, Heading, Line, Look, Page, State};

/// A run that a person follows: each piece's title and what happened to it,
/// behind the times, and a question with the command that answers it.
fn follow() -> Page {
    let mut page = Page::new();
    page.push(Heading::new("Work goes on at 6 pieces").note("3 at work, 3 to come"));
    page.blank();
    page.push(Line::title(
        "3:52",
        "You see what each agent reads and does",
    ));
    page.push(Line::state(
        "",
        State::AtWork,
        "an agent plans, with your words",
    ));
    page.blank();
    page.push(Line::title("3:52", "It takes the present release"));
    page.push(Line::state(
        "",
        State::AtWork,
        "an agent plans, with your words and the rule a-call-that-can-wait-never-holds-a-queue",
    ));
    page.blank();
    page.push(Line::title(
        "3:52",
        "The local drive reads the rules of its own drive",
    ));
    page.push(Line::state(
        "",
        State::AtWork,
        "an agent writes, with your words",
    ));
    page.push(Line::words(
        "3:55",
        "wrote: fix: the local drive names no drive to the others",
    ));
    page.push(Line::state(
        "3:56",
        State::Done,
        "done, 1 commit in 3 min 40 s",
    ));
    page.push(Line::state("3:56", State::AtWork, "the queue tests it"));
    page.push(Line::state(
        "3:58",
        State::Failed,
        "check-static failed: unused import in rules.rs, line 41",
    ));
    page.push(Line::state(
        "3:58",
        State::AtWork,
        "an agent mends it, second try",
    ));
    page.push(Line::words(
        "4:00",
        "wrote: fix: take the unused import out",
    ));
    page.push(Line::state(
        "4:02",
        State::Done,
        "landed on the branch, 5f1c0ae",
    ));
    page.push(Line::state("", State::Next, "the pieces that wait for it"));
    page.blank();
    page.push(Line::title(
        "4:03",
        "You see what each agent reads and does",
    ));
    page.push(Line::words("", "3 of 9 tasks done"));
    page.push(Line::state(
        "4:05",
        State::Waits,
        "asks you: \"In a narrow window, may a long title take two lines?\"",
    ));
    page.push(
        Command::new(
            "answer: ",
            [
                "example retry change--you-see-what",
                "--stage propose",
                "--words \"<your answer>\"",
                "--repository ~/src/example",
            ],
        )
        .inset(8),
    );
    page
}

#[test]
fn wide() {
    hold(&follow(), Look::color(92), WIDE);
}

#[test]
fn narrow() {
    hold(&follow(), Look::color(58), NARROW);
}

#[test]
fn wide_plain() {
    hold(&follow(), Look::plain(92), WIDE_PLAIN);
}

#[test]
fn narrow_plain() {
    hold(&follow(), Look::plain(58), NARROW_PLAIN);
}

const WIDE: &str = r#"
 <bold>Work goes on at 6 pieces</>                                              <dim>3 at work, 3 to come</>

 <dim>3:52</>  <bold>You see what each agent reads and does</>
       <cyan>▶</> an agent plans, with your words

 <dim>3:52</>  <bold>It takes the present release</>
       <cyan>▶</> an agent plans, with your words and the rule
         a-call-that-can-wait-never-holds-a-queue

 <dim>3:52</>  <bold>The local drive reads the rules of its own drive</>
       <cyan>▶</> an agent writes, with your words
 <dim>3:55</>    wrote: fix: the local drive names no drive to the others
 <dim>3:56</>  <green>✓</> done, 1 commit in 3 min 40 s
 <dim>3:56</>  <cyan>▶</> the queue tests it
 <dim>3:58</>  <red>✗</> check-static failed: unused import in rules.rs, line 41
 <dim>3:58</>  <cyan>▶</> an agent mends it, second try
 <dim>4:00</>    wrote: fix: take the unused import out
 <dim>4:02</>  <green>✓</> landed on the branch, 5f1c0ae
       <dim>·</> the pieces that wait for it

 <dim>4:03</>  <bold>You see what each agent reads and does</>
         3 of 9 tasks done
 <dim>4:05</>  <yellow>?</> <bold>asks you: "In a narrow window, may a long title take two lines?"</>
         <dim>answer: </><cyan>example retry change--you-see-what --stage propose \</>
                 <cyan>--words "<your answer>" --repository ~/src/example</>
"#;

const NARROW: &str = r#"
 <bold>Work goes on at 6 pieces</>            <dim>3 at work, 3 to come</>

 <dim>3:52</>  <bold>You see what each agent reads and does</>
       <cyan>▶</> an agent plans, with your words

 <dim>3:52</>  <bold>It takes the present release</>
       <cyan>▶</> an agent plans, with your words and the rule
         a-call-that-can-wait-never-holds-a-queue

 <dim>3:52</>  <bold>The local drive reads the rules of its own drive</>
       <cyan>▶</> an agent writes, with your words
 <dim>3:55</>    wrote: fix: the local drive names no drive to
         the others
 <dim>3:56</>  <green>✓</> done, 1 commit in 3 min 40 s
 <dim>3:56</>  <cyan>▶</> the queue tests it
 <dim>3:58</>  <red>✗</> check-static failed: unused import in rules.rs,
         line 41
 <dim>3:58</>  <cyan>▶</> an agent mends it, second try
 <dim>4:00</>    wrote: fix: take the unused import out
 <dim>4:02</>  <green>✓</> landed on the branch, 5f1c0ae
       <dim>·</> the pieces that wait for it

 <dim>4:03</>  <bold>You see what each agent reads and does</>
         3 of 9 tasks done
 <dim>4:05</>  <yellow>?</> <bold>asks you: "In a narrow window, may a long title</>
         <bold>take two lines?"</>
         <dim>answer: </><cyan>example retry change--you-see-what \</>
                 <cyan>--stage propose \</>
                 <cyan>--words "<your answer>" \</>
                 <cyan>--repository ~/src/example</>
"#;

const WIDE_PLAIN: &str = r#"
 Work goes on at 6 pieces                                              3 at work, 3 to come

 3:52  You see what each agent reads and does
       at work        an agent plans, with your words

 3:52  It takes the present release
       at work        an agent plans, with your words and the rule
                      a-call-that-can-wait-never-holds-a-queue

 3:52  The local drive reads the rules of its own drive
       at work        an agent writes, with your words
 3:55                 wrote: fix: the local drive names no drive to the others
 3:56  done           done, 1 commit in 3 min 40 s
 3:56  at work        the queue tests it
 3:58  failed         check-static failed: unused import in rules.rs, line 41
 3:58  at work        an agent mends it, second try
 4:00                 wrote: fix: take the unused import out
 4:02  done           landed on the branch, 5f1c0ae
       next           the pieces that wait for it

 4:03  You see what each agent reads and does
                      3 of 9 tasks done
 4:05  waits for you  asks you: "In a narrow window, may a long title take two lines?"
         answer: example retry change--you-see-what --stage propose \
                 --words "<your answer>" --repository ~/src/example
"#;

const NARROW_PLAIN: &str = r#"
 Work goes on at 6 pieces            3 at work, 3 to come

 3:52  You see what each agent reads and does
       at work        an agent plans, with your words

 3:52  It takes the present release
       at work        an agent plans, with your words and
                      the rule
                      a-call-that-can-wait-never-holds-a-queue

 3:52  The local drive reads the rules of its own drive
       at work        an agent writes, with your words
 3:55                 wrote: fix: the local drive names
                      no drive to the others
 3:56  done           done, 1 commit in 3 min 40 s
 3:56  at work        the queue tests it
 3:58  failed         check-static failed: unused import
                      in rules.rs, line 41
 3:58  at work        an agent mends it, second try
 4:00                 wrote: fix: take the unused import
                      out
 4:02  done           landed on the branch, 5f1c0ae
       next           the pieces that wait for it

 4:03  You see what each agent reads and does
                      3 of 9 tasks done
 4:05  waits for you  asks you: "In a narrow window, may
                      a long title take two lines?"
         answer: example retry change--you-see-what \
                 --stage propose \
                 --words "<your answer>" \
                 --repository ~/src/example
"#;

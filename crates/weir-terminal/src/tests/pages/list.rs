use super::hold;
use crate::{Command, Heading, Item, Look, Page, State, Weight};

/// A list of work: what waits for the person, with the command that shows
/// each, and four headings with items in all five states.
fn list() -> Page {
    let mut page = Page::new();
    page.push(Heading::new("Your plan").note("4 done, 2 at work, 6 to come"));
    page.blank();
    page.push(Item::new(State::Waits, "2 wait for you").bold());
    for (label, name) in [
        ("An agent asks a question", "you-see-what"),
        ("The release came back twice", "a-release-takes"),
    ] {
        page.push(
            Command::new(format!("{label:<32}"), ["example show", name])
                .label_weight(Weight::Plain)
                .inset(2),
        );
    }
    let headings = [
        (
            Heading::new("lantern").note("1 more done"),
            vec![
                (
                    State::AtWork,
                    "Each piece of work lands under a plain title",
                    "at work",
                ),
                (State::Next, "Agents make one commit for each task", "next"),
            ],
        ),
        (
            Heading::new("anchor"),
            vec![(
                State::Done,
                "A failed check says why to whoever mends it",
                "on main",
            )],
        ),
        (
            Heading::new("example").note("2 more done"),
            vec![
                (
                    State::Waits,
                    "You see what each agent reads and does",
                    "asks you",
                ),
                (State::AtWork, "It takes the present release", "checks run"),
                (
                    State::Next,
                    "One command starts a piece of any kind",
                    "after the present release",
                ),
                (
                    State::Next,
                    "A plan's question goes once you answer it",
                    "after the present release",
                ),
                (
                    State::Next,
                    "Everyday builds write less to disk",
                    "after the present release",
                ),
            ],
        ),
        (
            Heading::new("harbor"),
            vec![
                (
                    State::Failed,
                    "A release takes the build that passed at the landing",
                    "came back twice",
                ),
                (
                    State::Next,
                    "It takes the present release",
                    "after the release",
                ),
                (
                    State::Next,
                    "It puts a program on a computer",
                    "after the present release",
                ),
            ],
        ),
    ];
    for (heading, items) in headings {
        page.blank();
        page.push(heading);
        for (state, title, note) in items {
            page.push(Item::new(state, title).note(note).inset(2));
        }
    }
    page.blank();
    page.push(
        Command::new("One piece: ", ["example show <name>"])
            .and("   the done ones: ", ["example plan --done"]),
    );
    page
}

#[test]
fn wide() {
    hold(&list(), Look::color(92), WIDE);
}

#[test]
fn narrow() {
    hold(&list(), Look::color(58), NARROW);
}

#[test]
fn wide_plain() {
    hold(&list(), Look::plain(92), WIDE_PLAIN);
}

#[test]
fn narrow_plain() {
    hold(&list(), Look::plain(58), NARROW_PLAIN);
}

const WIDE: &str = r#"
 <bold>Your plan</>                                                     <dim>4 done, 2 at work, 6 to come</>

 <yellow>?</> <bold>2 wait for you</>
   An agent asks a question        <cyan>example show you-see-what</>
   The release came back twice     <cyan>example show a-release-takes</>

 <bold>lantern</>                                                                        <dim>1 more done</>
   <cyan>▶</> Each piece of work lands under a plain title                                   <dim>at work</>
   <dim>·</> Agents make one commit for each task                                              <dim>next</>

 <bold>anchor</>
   <green>✓</> <dim>A failed check says why to whoever mends it</>                                    <dim>on main</>

 <bold>example</>                                                                        <dim>2 more done</>
   <yellow>?</> You see what each agent reads and does                                        <bold>asks you</>
   <cyan>▶</> It takes the present release                                                <dim>checks run</>
   <dim>·</> One command starts a piece of any kind                       <dim>after the present release</>
   <dim>·</> A plan's question goes once you answer it                    <dim>after the present release</>
   <dim>·</> Everyday builds write less to disk                           <dim>after the present release</>

 <bold>harbor</>
   <red>✗</> A release takes the build that passed at the landing                   <bold>came back twice</>
   <dim>·</> It takes the present release                                         <dim>after the release</>
   <dim>·</> It puts a program on a computer                              <dim>after the present release</>

 <dim>One piece: </><cyan>example show <name></><dim>   the done ones: </><cyan>example plan --done</>
"#;

const NARROW: &str = r#"
 <bold>Your plan</>                   <dim>4 done, 2 at work, 6 to come</>

 <yellow>?</> <bold>2 wait for you</>
   An agent asks a question
      <cyan>example show you-see-what</>
   The release came back twice
      <cyan>example show a-release-takes</>

 <bold>lantern</>                                      <dim>1 more done</>
   <cyan>▶</> Each piece of work lands under a plain title
     <dim>at work</>
   <dim>·</> Agents make one commit for each task
     <dim>next</>

 <bold>anchor</>
   <green>✓</> <dim>A failed check says why to whoever mends it</>
     <dim>on main</>

 <bold>example</>                                      <dim>2 more done</>
   <yellow>?</> You see what each agent reads and does
     <bold>asks you</>
   <cyan>▶</> It takes the present release
     <dim>checks run</>
   <dim>·</> One command starts a piece of any kind
     <dim>after the present release</>
   <dim>·</> A plan's question goes once you answer it
     <dim>after the present release</>
   <dim>·</> Everyday builds write less to disk
     <dim>after the present release</>

 <bold>harbor</>
   <red>✗</> A release takes the build that passed at the landing
     <bold>came back twice</>
   <dim>·</> It takes the present release
     <dim>after the release</>
   <dim>·</> It puts a program on a computer
     <dim>after the present release</>

 <dim>One piece: </><cyan>example show <name></>
 <dim>the done ones: </><cyan>example plan --done</>
"#;

const WIDE_PLAIN: &str = r#"
 Your plan                                                     4 done, 2 at work, 6 to come

 waits for you  2 wait for you
   An agent asks a question        example show you-see-what
   The release came back twice     example show a-release-takes

 lantern                                                                        1 more done
   at work        Each piece of work lands under a plain title                      at work
   next           Agents make one commit for each task                                 next

 anchor
   done           A failed check says why to whoever mends it                       on main

 example                                                                        2 more done
   waits for you  You see what each agent reads and does                           asks you
   at work        It takes the present release                                   checks run
   next           One command starts a piece of any kind          after the present release
   next           A plan's question goes once you answer it       after the present release
   next           Everyday builds write less to disk              after the present release

 harbor
   failed         A release takes the build that passed at the landing      came back twice
   next           It takes the present release                            after the release
   next           It puts a program on a computer                 after the present release

 One piece: example show <name>   the done ones: example plan --done
"#;

const NARROW_PLAIN: &str = r#"
 Your plan                   4 done, 2 at work, 6 to come

 waits for you  2 wait for you
   An agent asks a question
      example show you-see-what
   The release came back twice
      example show a-release-takes

 lantern                                      1 more done
   at work        Each piece of work lands under a plain
                  title
                  at work
   next           Agents make one commit for each task
                  next

 anchor
   done           A failed check says why to whoever
                  mends it
                  on main

 example                                      2 more done
   waits for you  You see what each agent reads and does
                  asks you
   at work        It takes the present release
                  checks run
   next           One command starts a piece of any kind
                  after the present release
   next           A plan's question goes once you answer
                  it
                  after the present release
   next           Everyday builds write less to disk
                  after the present release

 harbor
   failed         A release takes the build that passed
                  at the landing
                  came back twice
   next           It takes the present release
                  after the release
   next           It puts a program on a computer
                  after the present release

 One piece: example show <name>
 the done ones: example plan --done
"#;

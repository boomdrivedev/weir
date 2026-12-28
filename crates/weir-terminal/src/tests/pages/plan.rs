use super::hold;
use crate::{Command, Heading, Item, Look, Page, State, Weight, Words};

/// A question with six numbered pieces and their rules, which waits for the
/// person's yes.
fn plan() -> Page {
    let mut page = Page::new();
    page.push(Heading::new("Build these 6 pieces?").note("11 points, because you asked"));
    page.blank();
    page.push(Heading::new("example"));
    page.push(Words::new(
        Weight::Plain,
        "A person starts a piece of any kind with one command",
    ));
    page.push(Words::new(
        Weight::Dim,
        "new branch starts-any-piece-from-words",
    ));
    page.blank();
    let pieces = [
        Item::numbered(1, "You see what each agent reads and does")
            .note("change, 2 points")
            .words(
                "While work runs, you see what an agent was given, each commit it makes, and how \
                 it ended.",
            ),
        Item::numbered(2, "The local drive reads the rules of its own drive")
            .note("fix, 1 point")
            .words("It finds your rules on this computer by itself."),
        Item::numbered(3, "It takes the present release")
            .note("change, 3 points")
            .words("It behaves as before, but a call that hangs no longer stops it for good.")
            .words("rule: a-call-that-can-wait-never-holds-a-queue"),
        Item::numbered(4, "One command starts a piece of any kind")
            .note("change, 3 points")
            .words(
                "You type a kind, a repository and your words, touch your key once, and the piece \
                 starts.",
            )
            .words(
                "rules: a-kind-declares-the-one-input-it-takes, a-chore-may-stand-with-no-branch",
            )
            .words("after 3"),
        Item::numbered(5, "A plan's question goes once you answer it")
            .note("fix, 1 point")
            .words("\"Waits on your answer\" leaves the list with your yes, your no or your drop.")
            .words("after 3"),
        Item::numbered(6, "Everyday builds write less to disk")
            .note("chore, 1 point")
            .words("Builds for tests keep their line numbers and leave out the rest.")
            .words("after 3"),
    ];
    for piece in pieces {
        page.push(piece);
        page.blank();
    }
    page.push(Words::new(
        Weight::Plain,
        "The branch goes to main by itself when all six have passed their checks.",
    ));
    page.blank();
    page.push(Item::new(State::Waits, "Touch your key to approve.").bold());
    page.push(Words::new(Weight::Dim, "Ctrl-C leaves, and nothing changes.").inset(2));
    page.push(
        Command::new(
            "Every word that the agents get: ",
            ["example show", "--full"],
        )
        .inset(2),
    );
    page.push(
        Command::new("Not like this: ", ["example send-back"])
            .and(", or ", ["example drop"])
            .inset(2),
    );
    page
}

#[test]
fn wide() {
    hold(&plan(), Look::color(92), WIDE);
}

#[test]
fn narrow() {
    hold(&plan(), Look::color(58), NARROW);
}

#[test]
fn wide_plain() {
    hold(&plan(), Look::plain(92), WIDE_PLAIN);
}

#[test]
fn narrow_plain() {
    hold(&plan(), Look::plain(58), NARROW_PLAIN);
}

const WIDE: &str = r#"
 <bold>Build these 6 pieces?</>                                         <dim>11 points, because you asked</>

 <bold>example</>
 A person starts a piece of any kind with one command
 <dim>new branch starts-any-piece-from-words</>

 <cyan>1</>  <bold>You see what each agent reads and does</>                                 <dim>change, 2 points</>
    While work runs, you see what an agent was given, each commit it makes, and how it
    ended.

 <cyan>2</>  <bold>The local drive reads the rules of its own drive</>                           <dim>fix, 1 point</>
    It finds your rules on this computer by itself.

 <cyan>3</>  <bold>It takes the present release</>                                           <dim>change, 3 points</>
    It behaves as before, but a call that hangs no longer stops it for good.
    rule: a-call-that-can-wait-never-holds-a-queue

 <cyan>4</>  <bold>One command starts a piece of any kind</>                                 <dim>change, 3 points</>
    You type a kind, a repository and your words, touch your key once, and the piece
    starts.
    rules: a-kind-declares-the-one-input-it-takes, a-chore-may-stand-with-no-branch
    after 3

 <cyan>5</>  <bold>A plan's question goes once you answer it</>                                  <dim>fix, 1 point</>
    "Waits on your answer" leaves the list with your yes, your no or your drop.
    after 3

 <cyan>6</>  <bold>Everyday builds write less to disk</>                                       <dim>chore, 1 point</>
    Builds for tests keep their line numbers and leave out the rest.
    after 3

 The branch goes to main by itself when all six have passed their checks.

 <yellow>?</> <bold>Touch your key to approve.</>
   <dim>Ctrl-C leaves, and nothing changes.</>
   <dim>Every word that the agents get: </><cyan>example show --full</>
   <dim>Not like this: </><cyan>example send-back</><dim>, or </><cyan>example drop</>
"#;

const NARROW: &str = r#"
 <bold>Build these 6 pieces?</>       <dim>11 points, because you asked</>

 <bold>example</>
 A person starts a piece of any kind with one command
 <dim>new branch starts-any-piece-from-words</>

 <cyan>1</>  <bold>You see what each agent reads and does</>
    <dim>change, 2 points</>
    While work runs, you see what an agent was given,
    each commit it makes, and how it ended.

 <cyan>2</>  <bold>The local drive reads the rules of its own drive</>
    <dim>fix, 1 point</>
    It finds your rules on this computer by itself.

 <cyan>3</>  <bold>It takes the present release</>
    <dim>change, 3 points</>
    It behaves as before, but a call that hangs no longer
    stops it for good.
    rule: a-call-that-can-wait-never-holds-a-queue

 <cyan>4</>  <bold>One command starts a piece of any kind</>
    <dim>change, 3 points</>
    You type a kind, a repository and your words, touch
    your key once, and the piece starts.
    rules: a-kind-declares-the-one-input-it-takes,
    a-chore-may-stand-with-no-branch
    after 3

 <cyan>5</>  <bold>A plan's question goes once you answer it</>
    <dim>fix, 1 point</>
    "Waits on your answer" leaves the list with your yes,
    your no or your drop.
    after 3

 <cyan>6</>  <bold>Everyday builds write less to disk</>
    <dim>chore, 1 point</>
    Builds for tests keep their line numbers and leave
    out the rest.
    after 3

 The branch goes to main by itself when all six have
 passed their checks.

 <yellow>?</> <bold>Touch your key to approve.</>
   <dim>Ctrl-C leaves, and nothing changes.</>
   <dim>Every word that the agents get: </><cyan>example show --full</>
   <dim>Not like this: </><cyan>example send-back</><dim>, or </><cyan>example drop</>
"#;

const WIDE_PLAIN: &str = r#"
 Build these 6 pieces?                                         11 points, because you asked

 example
 A person starts a piece of any kind with one command
 new branch starts-any-piece-from-words

 1  You see what each agent reads and does                                 change, 2 points
    While work runs, you see what an agent was given, each commit it makes, and how it
    ended.

 2  The local drive reads the rules of its own drive                           fix, 1 point
    It finds your rules on this computer by itself.

 3  It takes the present release                                           change, 3 points
    It behaves as before, but a call that hangs no longer stops it for good.
    rule: a-call-that-can-wait-never-holds-a-queue

 4  One command starts a piece of any kind                                 change, 3 points
    You type a kind, a repository and your words, touch your key once, and the piece
    starts.
    rules: a-kind-declares-the-one-input-it-takes, a-chore-may-stand-with-no-branch
    after 3

 5  A plan's question goes once you answer it                                  fix, 1 point
    "Waits on your answer" leaves the list with your yes, your no or your drop.
    after 3

 6  Everyday builds write less to disk                                       chore, 1 point
    Builds for tests keep their line numbers and leave out the rest.
    after 3

 The branch goes to main by itself when all six have passed their checks.

 waits for you  Touch your key to approve.
   Ctrl-C leaves, and nothing changes.
   Every word that the agents get: example show --full
   Not like this: example send-back, or example drop
"#;

const NARROW_PLAIN: &str = r#"
 Build these 6 pieces?       11 points, because you asked

 example
 A person starts a piece of any kind with one command
 new branch starts-any-piece-from-words

 1  You see what each agent reads and does
    change, 2 points
    While work runs, you see what an agent was given,
    each commit it makes, and how it ended.

 2  The local drive reads the rules of its own drive
    fix, 1 point
    It finds your rules on this computer by itself.

 3  It takes the present release
    change, 3 points
    It behaves as before, but a call that hangs no longer
    stops it for good.
    rule: a-call-that-can-wait-never-holds-a-queue

 4  One command starts a piece of any kind
    change, 3 points
    You type a kind, a repository and your words, touch
    your key once, and the piece starts.
    rules: a-kind-declares-the-one-input-it-takes,
    a-chore-may-stand-with-no-branch
    after 3

 5  A plan's question goes once you answer it
    fix, 1 point
    "Waits on your answer" leaves the list with your yes,
    your no or your drop.
    after 3

 6  Everyday builds write less to disk
    chore, 1 point
    Builds for tests keep their line numbers and leave
    out the rest.
    after 3

 The branch goes to main by itself when all six have
 passed their checks.

 waits for you  Touch your key to approve.
   Ctrl-C leaves, and nothing changes.
   Every word that the agents get: example show --full
   Not like this: example send-back, or example drop
"#;

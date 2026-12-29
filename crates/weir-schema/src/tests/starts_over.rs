//! A store that starts over: what goes, changes and comes, worked out
//! whole, every other file as it was, and each refusal
//! (until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format).

use time::{Date, Month};

use super::event;
use crate::{compare_sets_but, start_over, Set, StartOver, Tree, STARTED_OVER};

const MARKS: &str = "[\n  {\n    \"version\": 1,\n    \"mark\": \"stable\"\n  }\n]\n";
const BETA: &str = "[\n  {\n    \"version\": 1,\n    \"mark\": \"beta\"\n  }\n]\n";

/// `stores/notes` versions 1 and 2, beside `stores/notes-host`,
/// `calls/host` and the root's licence.
fn published() -> Tree {
    others()
        .file("stores/notes/marks.json", "[]\n")
        .file("stores/notes/v1/NoteWritten.schema.json", event("a"))
        .file("stores/notes/v1/NoteKept.schema.json", event("a"))
        .file("stores/notes/v2/NoteWritten.schema.json", event("a"))
}

/// Every published file but the store's.
fn others() -> Tree {
    Tree::new()
        .file("LICENSE", "a licence\n")
        .file("calls/host/marks.json", MARKS)
        .file("calls/host/v1/Hello.schema.json", event("a"))
        .file("stores/notes-host/marks.json", MARKS)
        .file("stores/notes-host/v1/Kept.schema.json", event("a"))
}

/// The store alone, begun again with one version.
fn brought() -> Tree {
    Tree::new()
        .file("stores/notes/v1/NoteWritten.schema.json", event("b"))
        .file("stores/notes/v1/NoteKept.schema.json", event("a"))
        .file("stores/notes/v1/NoteMoved.schema.json", event("b"))
}

fn worked_out(published: Tree, store: &str, brought: Tree) -> Result<StartOver, Vec<String>> {
    start_over(
        &Set::new(published),
        "the set",
        Some("c0ffee"),
        store,
        &Set::new(brought),
        Date::from_calendar_date(2026, Month::December, 29).unwrap(),
    )
    .map_err(|refusals| refusals.iter().map(ToString::to_string).collect())
}

#[test]
fn what_goes_changes_and_comes_and_every_other_file_as_it_was() {
    let done = worked_out(published(), "notes", brought()).unwrap();
    let line = "- 2026-12-29: stores/notes started over. Gone: its versions of before, 1, 2, \
                last held at commit c0ffee. New, marked beta: version 1.";
    assert_eq!(
        done.lines(),
        [
            "stores/notes starts over in the set: files that go: 1, that change: 2, that come: 1",
            "goes: stores/notes/v2/NoteWritten.schema.json",
            "changes: stores/notes/marks.json",
            "changes: stores/notes/v1/NoteWritten.schema.json",
            "comes: stores/notes/v1/NoteMoved.schema.json",
            "marked beta: version 1",
            &format!("started-over.md gains: {line}"),
            "every other file stays byte for byte: 5",
        ]
    );
    let mut after = done.files().clone();
    let kept = after.remove(STARTED_OVER).unwrap();
    assert!(kept.starts_with("# Stores that started over\n"), "{kept}");
    assert!(kept.ends_with(&format!("\n\n{line}\n")), "{kept}");
    let wanted: weir_branch::Files = others()
        .file("stores/notes/marks.json", BETA)
        .file("stores/notes/v1/NoteWritten.schema.json", event("b"))
        .file("stores/notes/v1/NoteKept.schema.json", event("a"))
        .file("stores/notes/v1/NoteMoved.schema.json", event("b"))
        .all_files()
        .into_iter()
        .map(|(path, bytes)| (path.to_string(), String::from_utf8(bytes.to_vec()).unwrap()))
        .collect();
    assert_eq!(after, wanted);
}

/// A set that holds no `marks.json`, as on `beta` and `stable`, gains none,
/// one that the maker brings left out.
#[test]
fn a_set_with_no_marks_gains_none() {
    let unmarked = || {
        Tree::new()
            .file("LICENSE", "a licence\n")
            .file("stores/notes-host/v1/Kept.schema.json", event("a"))
    };
    let held = unmarked()
        .file("stores/notes/v1/NoteWritten.schema.json", event("a"))
        .file("stores/notes/v2/NoteWritten.schema.json", event("a"));
    let with_marks = brought().file("stores/notes/marks.json", BETA);
    let done = worked_out(held, "notes", with_marks).unwrap();
    let line = "- 2026-12-29: stores/notes started over. Gone: its versions of before, 1, 2, \
                last held at commit c0ffee. New: version 1.";
    assert_eq!(
        done.lines(),
        [
            "stores/notes starts over in the set: files that go: 1, that change: 1, that come: 2",
            "goes: stores/notes/v2/NoteWritten.schema.json",
            "changes: stores/notes/v1/NoteWritten.schema.json",
            "comes: stores/notes/v1/NoteKept.schema.json",
            "comes: stores/notes/v1/NoteMoved.schema.json",
            "with no mark, as the set holds none: version 1",
            &format!("started-over.md gains: {line}"),
            "every other file stays byte for byte: 2",
        ]
    );
    let paths: Vec<&str> = done.files().keys().map(String::as_str).collect();
    assert_eq!(
        paths,
        [
            "LICENSE",
            "started-over.md",
            "stores/notes-host/v1/Kept.schema.json",
            "stores/notes/v1/NoteKept.schema.json",
            "stores/notes/v1/NoteMoved.schema.json",
            "stores/notes/v1/NoteWritten.schema.json",
        ]
    );

    let as_brought = unmarked()
        .file("stores/notes/v1/NoteWritten.schema.json", event("b"))
        .file("stores/notes/v1/NoteKept.schema.json", event("a"))
        .file("stores/notes/v1/NoteMoved.schema.json", event("b"));
    let again = worked_out(as_brought, "notes", brought()).unwrap();
    assert!(again.is_held());
    assert_eq!(
        again.lines(),
        ["the set already holds stores/notes as the folder does, so nothing changes"]
    );
}

#[test]
fn a_second_store_adds_its_line_below_the_first() {
    let kept = "# Stores that started over\n\n- the first";
    let done = worked_out(published().file(STARTED_OVER, kept), "notes", brought()).unwrap();
    assert_eq!(
        done.files()[STARTED_OVER],
        format!("{kept}\n{}\n", done.line)
    );
    assert_eq!(done.stays, 5);
}

#[test]
fn a_store_already_as_brought_changes_nothing() {
    let held = others()
        .file("stores/notes/marks.json", BETA)
        .file("stores/notes/v1/NoteWritten.schema.json", event("b"))
        .file("stores/notes/v1/NoteKept.schema.json", event("a"))
        .file("stores/notes/v1/NoteMoved.schema.json", event("b"));
    let done = worked_out(held, "notes", brought()).unwrap();
    assert!(done.is_held());
    assert_eq!(
        done.lines(),
        ["the set already holds stores/notes as the folder does, marked beta, so nothing changes"]
    );
    assert!(!done.files().contains_key(STARTED_OVER));
}

#[test]
fn a_folder_that_holds_more_of_the_set_as_published() {
    let more = brought()
        .file("LICENSE", "a licence\n")
        .file("calls/host/v1/Hello.schema.json", event("a"));
    assert_eq!(
        worked_out(published(), "notes", more),
        worked_out(published(), "notes", brought())
    );
}

#[test]
fn each_refusal() {
    let cases: Vec<(&str, &str, Tree, &[&str])> = vec![
        (
            "Another store changed, its neighbour in name",
            "notes",
            brought().file("stores/notes-host/v1/Kept.schema.json", event("b")),
            &["stores/notes-host/v1/Kept.schema.json: would change, and only stores/notes starts over"],
        ),
        (
            "Another schema's marks changed, and a schema that comes",
            "notes",
            brought()
                .file("calls/host/marks.json", BETA)
                .file("calls/host/v1/Hello.schema.json", event("a"))
                .file("stores/tasks/v1/TaskAdded.schema.json", event("a")),
            &[
                "calls/host/marks.json: would change, and only stores/notes starts over",
                "stores/tasks/v1/TaskAdded.schema.json: would come, and only stores/notes starts over",
            ],
        ),
        (
            "A file of another schema that the folder holds goes",
            "notes",
            brought().file("calls/host/v2/Hello.schema.json", event("a")),
            &[
                "calls/host/v1/Hello.schema.json: would go, and only stores/notes starts over",
                "calls/host/v2/Hello.schema.json: would come, and only stores/notes starts over",
            ],
        ),
        (
            "A store the folder does not hold",
            "notes-host",
            brought(),
            &["the folder holds no version of stores/notes-host, so it cannot start over"],
        ),
        (
            "A store the set does not hold",
            "tasks",
            Tree::new().file("stores/tasks/v1/TaskAdded.schema.json", event("a")),
            &["the set holds no version of stores/tasks, so it cannot start over"],
        ),
        (
            "A path for a name",
            "stores/notes",
            brought(),
            &["`stores/notes` is no store's name: `timber` names `stores/timber`"],
        ),
        (
            "A file that is no text",
            "notes",
            brought().file("stores/notes/v1/latin1.txt", b"caf\xe9\n".to_vec()),
            &["stores/notes/v1/latin1.txt: is not UTF-8"],
        ),
    ];
    for (scenario, store, brought, words) in cases {
        let refused = worked_out(published(), store, brought).unwrap_err();
        assert_eq!(refused, words, "{scenario}");
    }
}

#[test]
fn a_compare_passes_over_the_named_store_alone() {
    let candidate = brought()
        .file("calls/host/v1/Hello.schema.json", event("b"))
        .file("stores/notes-host/v1/Kept.schema.json", event("a"));
    let compared = compare_sets_but(
        &Set::new(published()),
        "the set",
        &Set::new(candidate),
        &["stores/notes".to_string()],
    );
    let changes: Vec<String> = compared.changes.iter().map(ToString::to_string).collect();
    assert_eq!(
        changes,
        ["calls/host: v1.Hello: changed since the stable set the set"]
    );
    assert_eq!(
        compared.versions,
        [
            ("calls/host".to_string(), 1),
            ("stores/notes-host".to_string(), 1)
        ]
    );
}

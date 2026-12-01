//! The crate's records held to GNU recutils itself: each test here runs
//! `recfix` or `recsel` over what the crate forms
//! (records-are-recutils-at-rest-and-json-in-flight), the seam with a real
//! tool. Every other test of the crate is a unit in `src/tests`, starting no
//! process (logic-is-tested-as-units-and-few-tests-run-the-binary). The tests'
//! recutils helper: what it holds to `recfix` and reads with `recsel` is GNU
//! recutils' own reading.

mod batches;
mod closes;
mod common;
mod import;
mod items;
mod moves;
mod pack;
mod records;
mod rules;
mod sends;
mod signals;

use common::{recfix, recsel_value, run};

#[test]
fn a_record_passes_recfix_and_reads_back_through_recsel() {
    let text = "format: weir-move/1\ntarget: two lines\n+ of reason\n";
    recfix(text);
    assert_eq!(recsel_value(text, "target"), "two lines\nof reason");
}

#[test]
#[should_panic(expected = "recfix refused")]
fn a_text_recfix_refuses_fails_the_test() {
    recfix("format: weir-move/1\nno colon here\n");
}

#[test]
#[should_panic(expected = "is not on PATH")]
fn a_program_not_on_the_path_fails_the_test() {
    run("recfix-is-not-this", &[], "");
}

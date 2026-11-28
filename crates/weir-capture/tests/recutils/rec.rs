use super::common::{recfix, recsel_value};
use weir_capture::rec::*;

fn record(fields: &[(&str, &str)]) -> Record {
    let mut record = Record::new();
    for (name, value) in fields {
        record.push(name, *value);
    }
    record
}

#[test]
fn a_multi_line_value_is_continued_and_read_back() {
    let value = "## Fixes\n\n- the shim\n  indented\n+ a plus\n# a hash\n";
    let written = write(&[record(&[("format", "x/1"), ("excerpt", value)])]);
    assert_eq!(
        written,
        "format: x/1\nexcerpt: ## Fixes\n+\n+ - the shim\n+   indented\n+ + a plus\n+ # a hash\n+\n"
    );
    recfix(&written);
    assert_eq!(recsel_value(&written, "excerpt"), value);
    assert_eq!(read(&written).unwrap()[0].get("excerpt"), Some(value));
}

#[test]
fn an_empty_list_writes_no_field_and_reads_back_empty() {
    let mut signal = record(&[("signal", "release/x#1")]);
    signal.push_list::<String>("argues_with", &[]);
    signal.push_list("subjects", &["release", "mise"]);
    let written = write(&[signal.clone()]);
    assert_eq!(
        written,
        "signal: release/x#1\nsubjects: release\nsubjects: mise\n"
    );
    recfix(&written);
    let read = read(&written).unwrap();
    assert_eq!(read, [signal]);
    assert!(read[0].get_all("argues_with").is_empty());
    assert_eq!(read[0].get_all("subjects"), ["release", "mise"]);
}

#[test]
fn records_are_separated_by_a_blank_line() {
    let records = [
        record(&[("move", "drop"), ("target", "noise")]),
        record(&[("move", "join"), ("target", "items-x")]),
    ];
    let written = write(&records);
    assert_eq!(
        written,
        "move: drop\ntarget: noise\n\nmove: join\ntarget: items-x\n"
    );
    recfix(&written);
    assert_eq!(read(&written).unwrap(), records);
    assert_eq!(read("").unwrap(), []);
}

#[test]
fn edges_of_a_value_read_back_as_written() {
    for value in [
        "",
        " a leading space",
        "\na first line empty",
        "a last line empty\n",
        "ends in a backslash\\",
        "C:\\path\\\nand on",
        "two\\\\\n\\",
        "tab\tinside",
    ] {
        let written = write(&[record(&[
            ("format", "x/1"),
            ("value", value),
            ("after", "y"),
        ])]);
        recfix(&written);
        assert_eq!(recsel_value(&written, "value"), value, "{written}");
        assert_eq!(recsel_value(&written, "after"), "y", "{written}");
        let read = read(&written).unwrap();
        assert_eq!(read.len(), 1, "{written}");
        assert_eq!(read[0].get("value"), Some(value), "{written}");
        assert_eq!(read[0].get("after"), Some("y"), "{written}");
    }
}

//! A condition out of its form is refused naming the path of the wrong key,
//! with what to write in its place, and no condition is read in another form
//! (every-condition-is-a-match-in-one-form,
//! a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused,
//! until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format).

use crate::{Match, Policy, Reads, SettingsError};
use toml::Table;

/// The condition `spelled`, read at `at`.
fn read(spelled: &str, at: &str, reads: Reads) -> Result<Match, SettingsError> {
    let table: Table = format!("match = {spelled}")
        .parse()
        .unwrap_or_else(|error| panic!("{spelled}: {error}"));
    Match::read(&table["match"], at, reads)
}

/// Each condition with its refusal as a person sees it, and the condition
/// once what the reason gives is written in place of the wrong part.
const IN_A_RULE: &[(&str, &str, &str)] = &[
    // The old form.
    (
        r#"{ fact = "level", in = ["patch", "minor"] }"#,
        r#"`rules[0].match.fact` is not a word of a condition: the fact is the key and its test is the value. Write `level = ["patch", "minor"]`"#,
        r#"{ level = ["patch", "minor"] }"#,
    ),
    (
        r#"{ fact = "speaker.role", is = "executive" }"#,
        r#"`rules[0].match.fact` is not a word of a condition: the fact is the key and its test is the value. Write `"speaker.role" = "executive"`"#,
        r#"{ "speaker.role" = "executive" }"#,
    ),
    (
        r#"{ fact = "advisories", exists = true }"#,
        r#"`rules[0].match.fact` is not a word of a condition: the fact is the key and its test is the value. Write `advisories = { exists = true }`"#,
        r#"{ advisories = { exists = true } }"#,
    ),
    (
        r#"{ fact = "title", contains = "stand-up" }"#,
        r#"`rules[0].match.fact` is not a word of a condition: the fact is the key and its test is the value. Write `title = { contains = "stand-up" }`"#,
        r#"{ title = { contains = "stand-up" } }"#,
    ),
    // The old form out of its own shape is answered with an example.
    (
        r#"{ fact = "level", is = 1, in = [1] }"#,
        r#"`rules[0].match.fact` is not a word of a condition: the fact is the key and its test is the value. Write `level = "patch"`"#,
        r#"{ level = "patch" }"#,
    ),
    (
        r#"{ fact = "Level", is = "patch" }"#,
        r#"`rules[0].match.fact` is not a word of a condition: the fact is the key and its test is the value. Write `level = "patch"`"#,
        r#"{ level = "patch" }"#,
    ),
    (
        r#"{ any = [{ fact = "level", in = "patch" }] }"#,
        r#"`rules[0].match.any[0].fact` is not a word of a condition: the fact is the key and its test is the value. Write `level = "patch"`"#,
        r#"{ any = [{ level = "patch" }] }"#,
    ),
    // A test with no fact.
    (
        r#"{ is = "patch" }"#,
        r#"`rules[0].match.is` is not a word of a condition: write the fact as the key and its value beside it, such as `level = "patch"`"#,
        r#"{ level = "patch" }"#,
    ),
    (
        r#"{ all = [{ is = "patch" }] }"#,
        r#"`rules[0].match.all[0].is` is not a word of a condition: write the fact as the key and its value beside it, such as `level = "patch"`"#,
        r#"{ all = [{ level = "patch" }] }"#,
    ),
    (
        r#"{ in = ["patch"] }"#,
        r#"`rules[0].match.in` is not a word of a condition: write the fact as the key and its value beside it, such as `level = ["patch"]`"#,
        r#"{ level = ["patch"] }"#,
    ),
    (
        r#"{ contains = "stand-up" }"#,
        r#"`rules[0].match.contains` tests a fact and names none: write it in the fact's value, such as `title = { contains = "stand-up" }`"#,
        r#"{ title = { contains = "stand-up" } }"#,
    ),
    (
        r#"{ exists = false }"#,
        r#"`rules[0].match.exists` tests a fact and names none: write it in the fact's value, such as `title = { exists = false }`"#,
        r#"{ title = { exists = false } }"#,
    ),
    // A test out of its form.
    (
        r#"{ level = { in = ["patch"] } }"#,
        r#"`rules[0].match.level.in` is not a test: write `level = ["patch"]`"#,
        r#"{ level = ["patch"] }"#,
    ),
    (
        r#"{ title = { contain = "stand-up" } }"#,
        r#"`rules[0].match.title.contain` is not a test: write `contains`"#,
        r#"{ title = { contains = "stand-up" } }"#,
    ),
    (
        r#"{ level = { above = 3 } }"#,
        r#"`rules[0].match.level.above` is not a test: write a value, a list of values, `{ contains = "…" }` or `{ exists = true }`"#,
        r#"{ level = { exists = true } }"#,
    ),
    (
        r#"{ level = {} }"#,
        r#"`rules[0].match.level` is empty: write a value, a list of values, `{ contains = "…" }` or `{ exists = true }`"#,
        r#"{ level = { contains = "…" } }"#,
    ),
    (
        r#"{ title = { contains = "x", exists = true } }"#,
        r#"`rules[0].match.title` holds both `contains` and `exists`: write one of them"#,
        r#"{ title = { contains = "x" } }"#,
    ),
    (
        r#"{ level = { exists = "yes" } }"#,
        r#"`rules[0].match.level.exists` is not true or false: write `exists = true` or `exists = false`"#,
        r#"{ level = { exists = true } }"#,
    ),
    (
        r#"{ title = { contains = 1 } }"#,
        r#"`rules[0].match.title.contains` is not a text: write one in quotes, such as `contains = "stand-up"`"#,
        r#"{ title = { contains = "stand-up" } }"#,
    ),
    // A fact's name.
    (
        r#"{ Level = "patch" }"#,
        r#"`rules[0].match.Level` is not a fact's name: write `level`"#,
        r#"{ level = "patch" }"#,
    ),
    (
        r#"{ any = [{ "speaker.rol" = "executive" }] }"#,
        r#"`rules[0].match.any[0]."speaker.rol"` is not a fact's name: write `"speaker.role"`"#,
        r#"{ any = [{ "speaker.role" = "executive" }] }"#,
    ),
    (
        r#"{ Any = [{ level = "patch" }] }"#,
        r#"`rules[0].match.Any` is not a fact's name: write `any`"#,
        r#"{ any = [{ level = "patch" }] }"#,
    ),
    (
        r#"{ Older = "1d" }"#,
        r#"`rules[0].match.Older` is not a fact's name: write `older`"#,
        r#"{ older = "1d" }"#,
    ),
    (
        r#"{ speaker.role = "executive" }"#,
        r#"`rules[0].match.speaker.role` is a fact whose name holds a dot: quote the name, as `"speaker.role" = "executive"`"#,
        r#"{ "speaker.role" = "executive" }"#,
    ),
    (
        r#"{ attendee.org = { contains = "Glob" } }"#,
        r#"`rules[0].match.attendee.org` is a fact whose name holds a dot: quote the name, as `"attendee.org" = { contains = "Glob" }`"#,
        r#"{ "attendee.org" = { contains = "Glob" } }"#,
    ),
    // A soak.
    (
        r#"{ soak_time = "1d" }"#,
        r#"`rules[0].match.soak_time` names no installation: write `installation = "production"` beside it"#,
        r#"{ soak_time = "1d", installation = "production" }"#,
    ),
    (
        r#"{ installation = ["a", "b"], soak_time = "1d" }"#,
        r#"`rules[0].match.installation` is not one installation's name: write one soak for each under `all`"#,
        r#"{ all = [{ installation = "a", soak_time = "1d" }, { installation = "b", soak_time = "1d" }] }"#,
    ),
    (
        r#"{ installation = "", soak_time = "1d" }"#,
        r#"`rules[0].match.installation` is not an installation's name: write one, such as `installation = "production"`"#,
        r#"{ installation = "production", soak_time = "1d" }"#,
    ),
    // A value.
    (
        r#"{ due = 2026-11-14 }"#,
        r#"`rules[0].match.due` is a TOML date: write it in quotes, `"2026-11-14"`"#,
        r#"{ due = "2026-11-14" }"#,
    ),
    (
        r#"{ level = ["patch", { contains = "min" }] }"#,
        r#"`rules[0].match.level[1]` is not a value: write a text, a number, or true or false"#,
        r#"{ level = ["patch", "min"] }"#,
    ),
    // The table itself.
    (
        r#"{}"#,
        r#"`rules[0].match` is empty: name a fact, or write `{ all = [] }` to match everything"#,
        r#"{ all = [] }"#,
    ),
    (
        r#""level""#,
        r#"`rules[0].match` is not a condition: write a table, such as `{ level = "patch" }`"#,
        r#"{ level = "patch" }"#,
    ),
    (
        r#"{ not = "patch" }"#,
        r#"`rules[0].match.not` is not a condition: write a table, such as `{ level = "patch" }`"#,
        r#"{ not = { level = "patch" } }"#,
    ),
    (
        r#"{ any = { level = "patch" } }"#,
        r#"`rules[0].match.any` is not a list: write a list of conditions, such as `any = [{ level = "patch" }]`"#,
        r#"{ any = [{ level = "patch" }] }"#,
    ),
    // The first wrong key in the order of the names, `fact` before each.
    (
        r#"{ not = "patch", Level = "patch" }"#,
        r#"`rules[0].match.Level` is not a fact's name: write `level`"#,
        r#"{ not = { level = "patch" }, level = "patch" }"#,
    ),
    (
        r#"{ Level = "patch", fact = "level", is = "patch" }"#,
        r#"`rules[0].match.fact` is not a word of a condition: the fact is the key and its test is the value. Write `level = "patch"`"#,
        r#"{ level = "patch" }"#,
    ),
];

#[test]
fn a_condition_out_of_its_form_in_a_rule() {
    for (written, refusal, instead) in IN_A_RULE {
        let error = read(written, "rules[0].match", Reads::FactsAgeAndSoaks).expect_err(written);
        assert_eq!(error.to_string(), *refusal, "{written}");
        read(instead, "rules[0].match", Reads::FactsAgeAndSoaks)
            .unwrap_or_else(|error| panic!("{instead}: {error}"));
    }
}

#[test]
fn an_age_and_a_soak_outside_an_inboxes_rule() {
    for (written, refusal) in [
        (
            r#"{ older = "1d" }"#,
            "`gates[0].match.older` tests an age, which only an inbox's rule reads: take it out",
        ),
        (
            r#"{ any = [{ older = "1d" }] }"#,
            "`gates[0].match.any[0].older` tests an age, which only an inbox's rule reads: take \
             it out",
        ),
        (
            r#"{ installation = "production", soak_time = "1d" }"#,
            "`gates[0].match.soak_time` tests a soak, which only an inbox's rule reads: take it \
             out",
        ),
        // A word that the condition may not read is given for no other.
        (
            r#"{ Older = "1d" }"#,
            "`gates[0].match.Older` is not a fact's name: write lowercase letters, digits, `_` \
             and `-` alone",
        ),
    ] {
        let error = read(written, "gates[0].match", Reads::Facts).expect_err(written);
        assert_eq!(error.to_string(), refusal, "{written}");
    }
}

#[test]
fn a_condition_under_when() {
    let old = r#"when = { fact = "level", in = ["patch", "minor"] }"#;
    for beside in ["", "match = { level = \"patch\" }\n"] {
        let settings = format!("[[rules]]\nname = \"r\"\n{old}\n{beside}drop = \"a reason\"\n");
        let error = Policy::read(&settings).expect_err(&settings);
        assert_eq!(
            error.to_string(),
            "`rules[0].when` is not a key of a rule: write the condition under `match`, such as \
             `match = { level = \"patch\" }`",
            "{settings}"
        );
    }
}

#[test]
fn a_word_of_a_condition_is_read_as_no_fact() {
    for word in [
        "all",
        "any",
        "not",
        "older",
        "soak_time",
        "contains",
        "exists",
        "fact",
        "is",
        "in",
    ] {
        for reads in [Reads::Facts, Reads::FactsAgeAndSoaks] {
            let error = read(&format!("{{ {word} = \"x\" }}"), "m", reads).expect_err(word);
            assert_eq!(error.field, Some(format!("m.{word}")), "{reads:?}");
        }
    }
}

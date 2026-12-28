//! A kind gives each key that the format does not name, with its table and
//! the key to write in its place, and is refused for none
//! (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).

use proptest::prelude::*;
use proptest::sample::select;
use toml::{Table, Value};

use super::common::read;
use crate::kinds::{KIND_FIELDS, STAGE_FIELDS};
use crate::statechart::{
    DECISION_FIELDS, EFFECT_FIELDS, KIND_FIELDS as STATECHART_KIND_FIELDS, REGION_FIELDS,
    STATE_FIELDS, TRANSITION_FIELDS,
};
use crate::unknown::of_a_table;
use crate::{read_kinds, read_package, ContentHash, Identity, Kind, StatechartKind, UnknownKey};

/// A key's suggestion in a table of `names`, by the function that each list
/// is made with.
fn suggested(key: &str, names: &[&'static str]) -> Option<&'static str> {
    let sections = Table::from_iter([(key.to_owned(), Value::Integer(1))]);
    match of_a_table(&sections, "t", names).as_slice() {
        [one] => one.suggestion,
        many => panic!("one key gives one entry, not {many:?}"),
    }
}

#[test]
fn a_suggestion_is_the_closest_name() {
    let kind = [&KIND_FIELDS[..], &["elaboration"]].concat();
    let cases: [(&str, &[&'static str], Option<&str>); 16] = [
        // Close to one of the format's names.
        ("max_sendbacks", &STAGE_FIELDS, Some("max_send_backs")),
        ("quite", &STAGE_FIELDS, Some("quiet")),
        ("polcy", &STAGE_FIELDS, Some("policy")),
        ("agent", &STAGE_FIELDS, Some("agents")),
        ("brnch", &kind, Some("branch")),
        ("elaboraton", &kind, Some("elaboration")),
        // Close to none.
        ("colour", &STAGE_FIELDS, None),
        ("owner", &kind, None),
        ("hibernate", &kind, None),
        // Words for a person, though `doc` is one edit from `do`.
        ("doc", &kind, None),
        ("note", &kind, None),
        ("doc", &["do", "args"], None),
        // A key that is a name of its table.
        ("title", &["title", "titles"], None),
        // Two as close: the first in the format's order.
        ("lat", &["let", "lot"], Some("let")),
        ("lat", &["lot", "let"], Some("lot")),
        // At least one edit for a short key, and no second.
        ("t", &["to", "when"], Some("to")),
    ];
    for (key, names, suggestion) in cases {
        assert_eq!(suggested(key, names), suggestion, "{key} among {names:?}");
    }
}

/// Each entry as `<table> <key>`, with ` table` where it is one and
/// ` -> <suggestion>` where it has one.
fn told(found: &[UnknownKey]) -> Vec<String> {
    found
        .iter()
        .map(|unknown| {
            let is_table = if unknown.is_table { " table" } else { "" };
            let suggestion = unknown
                .suggestion
                .map_or(String::new(), |name| format!(" -> {name}"));
            format!("{} {}{is_table}{suggestion}", unknown.table, unknown.key)
        })
        .collect()
}

/// The one simple kind that `text` declares.
fn simple(text: &str) -> Kind {
    let read = read_kinds(text).unwrap_or_else(|refusal| panic!("{text}\n{refusal}"));
    read.kinds.into_values().next().expect("a simple kind")
}

/// The one statechart kind that `text` declares.
fn statechart(text: &str) -> StatechartKind {
    let read = read_kinds(text).unwrap_or_else(|refusal| panic!("{text}\n{refusal}"));
    read.statecharts
        .into_values()
        .next()
        .expect("a statechart kind")
}

/// A stage of `bump` named `name`, with `more` lines.
fn stage(name: &str, more: &str) -> String {
    format!(
        "[[kinds.bump.stages]]\nname = \"{name}\"\nprompt = \"p.md\"\n\
         deliverables = [\"tasks\"]\n{more}\n"
    )
}

/// A stage that holds every key the format names for one.
const EVERY_STAGE_KEY: &str = r#"
[kinds.bump]
version = 2
branch = "bump"
starts_unready = false
lands = true
lands_as = "chore"
change_reader = "openspec"
agents = { model = "opus" }

[[kinds.bump.stages]]
name = "code"
prompt = "p.md"
standing = "s.md"
policy = "auto"
deliverables = ["tasks"]
agents = [{ model = "opus" }]
makes = ["a change"]
quiet = "45m"
on_fail = "code"
max_send_backs = 3
repeat = "per-task-group"
hibernate = true
repository_rules = true
"#;

/// A kind that holds the keys that only a kind with no stages may.
const EVERY_LANDING_KEY: &str = r#"
[kinds.train]
lands = true
stages = []
landing_fix = "acme/fix@1"
max_landing_fixes = 2
"#;

/// A statechart kind that holds every table of the format, and every key of
/// each.
const EVERY_TABLE: &str = r#"
[kinds.ship]
version = 1
title = "Ship"
label = "construction"
branch = "ship"
starts_unready = false
lands = true
lands_as = "feat"
landing_fix = "acme/fix@1"
max_landing_fixes = 2
change_reader = "openspec"

[kinds.ship.regions.main]
initial = "build"

[kinds.ship.regions.main.states.build]
final = false
machine = "stage"
params = { agents = [{ model = "opus" }], deliverables = ["commits"] }
enter = { inner = "start" }
decision = { kind = "stalled", answers = ["retry"], shows = ["log"] }
entry = [{ do = "light", args = { level = 3 } }]
exit = [{ do = "dim", args = { level = 0 } }]
transitions = [{ when = { always = true }, to = "build", effects = [{ do = "notify", args = { who = "owner" } }], bump = "builds", enter = { checks = "lint" } }]

[kinds.ship.regions.main.states.build.regions.checks]
initial = "lint"

[kinds.ship.regions.main.states.build.regions.checks.states.lint]
final = true
"#;

#[test]
fn a_simple_kind_gives_its_keys_and_then_each_stages() {
    let kind = simple(&format!(
        "[kinds.bump]\nbrnch = \"b\"\ndoc = \"Moves a pin.\"\n{}{}",
        stage("code", ""),
        stage("review", "polcy = \"manual\"")
    ));
    let found = kind.unknown_keys();
    assert_eq!(
        told(&found),
        [
            "kinds.bump brnch -> branch",
            "kinds.bump doc",
            "kinds.bump.stages[1] polcy -> policy",
        ]
    );
    assert_eq!(found[2].to_string(), "kinds.bump.stages[1].polcy");
    // Each value is returned as before.
    assert_eq!(kind.sections["brnch"].as_str(), Some("b"));
    assert_eq!(kind.sections["doc"].as_str(), Some("Moves a pin."));
    assert_eq!(kind.stages[1].sections["polcy"].as_str(), Some("manual"));
}

#[test]
fn a_simple_kind_of_the_formats_keys_alone_gives_none() {
    let (staged, landing) = (simple(EVERY_STAGE_KEY), simple(EVERY_LANDING_KEY));
    assert_eq!(staged.unknown_keys(), []);
    assert_eq!(landing.unknown_keys(), []);
    // The two texts hold every key that the format names, so a new one
    // fails here until they hold it.
    let written = |text: &str, name: &str| {
        let root: Table = text.parse().unwrap();
        root["kinds"][name].as_table().unwrap().clone()
    };
    let (bump, train) = (
        written(EVERY_STAGE_KEY, "bump"),
        written(EVERY_LANDING_KEY, "train"),
    );
    for name in KIND_FIELDS {
        assert!(
            bump.contains_key(name) || train.contains_key(name),
            "{name}"
        );
    }
    for name in STAGE_FIELDS {
        assert!(bump["stages"][0].get(name).is_some(), "{name}");
    }
}

#[test]
fn a_simple_kind_says_which_key_is_a_table() {
    let kind = simple(&format!(
        "[kinds.bump]\nowner = \"docs\"\nelaboration = {{ context = \"c\" }}\n{}\
         [[kinds.bump.stagse]]\nname = \"x\"\n",
        stage("code", "\"a b\" = 1")
    ));
    let found = kind.unknown_keys();
    assert_eq!(
        told(&found),
        [
            "kinds.bump elaboration table",
            "kinds.bump owner",
            "kinds.bump stagse -> stages",
            "kinds.bump.stages[0] a b",
        ]
    );
    assert_eq!(found[3].to_string(), "kinds.bump.stages[0].\"a b\"");
}

#[test]
fn a_simple_kind_suggests_the_new_name_of_a_renamed_key() {
    let train = &read("the-fields-old-spellings.toml").unwrap().kinds["train"];
    assert_eq!((&train.landing_fix, train.max_landing_fixes), (&None, None));
    assert_eq!(
        told(&train.unknown_keys()),
        [
            "kinds.train fix -> landing_fix",
            "kinds.train max_fixes -> max_landing_fixes",
        ]
    );
    // A stage's keys took no new name.
    let kind = simple(&stage("code", "fix = \"fix\""));
    assert_eq!(told(&kind.unknown_keys()), ["kinds.bump.stages[0] fix"]);
}

#[test]
fn a_simple_kind_is_refused_for_no_unknown_key() {
    let tidy = &read("unknown-field.toml").unwrap().kinds["tidy"];
    assert_eq!(
        told(&tidy.unknown_keys()),
        ["kinds.tidy owner", "kinds.tidy.stages[0] colour"]
    );
    assert_eq!(tidy.stages[0].sections["colour"].as_integer(), Some(3));
    // A tool's own table beside the kinds is on no kind's list.
    let beside = read("profiles.toml").unwrap();
    assert!(beside.sections.contains_key("profiles"));
    assert_eq!(beside.kinds["tidy"].unknown_keys(), []);
}

#[test]
fn settings_give_their_unknown_keys() {
    let settings = |more: &str| {
        let text = format!("[kinds.change.agents]\nmodle = \"opus\"\n{more}");
        let read = read_kinds(&text).unwrap_or_else(|refusal| panic!("{text}\n{refusal}"));
        assert!(read.kinds.is_empty() && read.statecharts.is_empty());
        told(&read.settings["change"].unknown_keys())
    };
    assert_eq!(settings(""), [] as [&str; 0]);
    assert_eq!(
        settings("[[kinds.change.stagse]]\nname = \"x\"\n"),
        ["kinds.change stagse -> stages"]
    );
    // A statechart kind's names are suggested too, a renamed key its new
    // name, and none for a key that either format names.
    assert_eq!(
        settings("[kinds.change]\nregons = 1\nfix = \"fix\"\ntitle = \"Change\"\nnote = \"n\"\n"),
        [
            "kinds.change fix -> landing_fix",
            "kinds.change note",
            "kinds.change regons -> regions",
            "kinds.change title",
        ]
    );
}

#[test]
fn a_statechart_kind_gives_the_keys_of_each_table_in_order() {
    let kind = statechart(
        r#"
[kinds.ship]
title = "Ship"
x = 1

[kinds.ship.regions.main]
initial = "build"
x = 2

[kinds.ship.regions.main.states.build]
x = 3
decision = { kind = "stalled", x = 4 }
entry = [{ do = "light", x = 5 }]
exit = [{ do = "dim", x = 6 }]
transitions = [{ when = { always = true }, to = "build", x = 8, effects = [{ do = "notify", x = 9 }] }]

[kinds.ship.regions.main.states.build.regions.checks]
initial = "lint"

[kinds.ship.regions.main.states.build.regions.checks.states.lint]
x = 7
"#,
    );
    let build = "kinds.ship.regions.main.states.build";
    assert_eq!(
        told(&kind.unknown_keys()),
        [
            "kinds.ship x".to_owned(),
            "kinds.ship.regions.main x".to_owned(),
            format!("{build} x"),
            format!("{build}.decision x"),
            format!("{build}.entry[0] x"),
            format!("{build}.exit[0] x"),
            format!("{build}.regions.checks.states.lint x"),
            format!("{build}.transitions[0] x"),
            format!("{build}.transitions[0].effects[0] x"),
        ]
    );
}

#[test]
fn a_statechart_kind_suggests_the_names_of_each_table() {
    let kind = statechart(
        r#"
[kinds.ship]
title = "Ship"
fix = "fix"
max_fixes = 2
elaboraton = {}
agents = {}

[kinds.ship.regions.main]
initial = "build"

[kinds.ship.regions.main.states.build]
transitons = []
transitions = [{ when = { always = true }, to = "build", efects = [] }]
entry = [{ do = "dim", note = "softly", doc = "Dims the light." }]
"#,
    );
    let build = "kinds.ship.regions.main.states.build";
    assert_eq!(
        told(&kind.unknown_keys()),
        [
            "kinds.ship agents table".to_owned(),
            "kinds.ship elaboraton table -> elaboration".to_owned(),
            "kinds.ship fix -> landing_fix".to_owned(),
            "kinds.ship max_fixes -> max_landing_fixes".to_owned(),
            format!("{build} transitons -> transitions"),
            format!("{build}.entry[0] doc"),
            format!("{build}.entry[0] note"),
            format!("{build}.transitions[0] efects -> effects"),
        ]
    );
}

/// A statechart kind whose state `build` holds `state` lines and goes to
/// itself by `transition`.
fn going(state: &str, transition: &str) -> String {
    format!(
        "[kinds.ship]\ntitle = \"Ship\"\n[kinds.ship.regions.main]\ninitial = \"build\"\n\
         [kinds.ship.regions.main.states.build]\n{state}\n\
         transitions = [{{ to = \"build\", {transition} }}]\n"
    )
}

#[test]
fn what_is_no_unknown_key() {
    let kind = statechart(&going(
        r#"params = { prompt = "prompts/build.md", timeout = "1h", deliverables = ["commits"], agents = [{ modle = "opus" }] }
entry = [{ do = "light", args = { level = 3 } }]"#,
        "when = { always = true }",
    ));
    assert_eq!(kind.unknown_keys(), []);
    let build = &kind.statechart.regions["main"].states["build"];
    let params = build.params.as_ref().unwrap();
    assert_eq!(params["prompt"].as_str(), Some("prompts/build.md"));
    assert_eq!(params["timeout"].as_str(), Some("1h"));
    assert_eq!(params["agents"][0]["modle"].as_str(), Some("opus"));
    assert_eq!(build.entry[0].args["level"].as_integer(), Some(3));

    // A guard holds the keys of its form alone, and the transition beside
    // it may hold another (a-guard-holds-the-keys-of-its-form-alone).
    let transition = "kinds.ship.regions.main.states.build.transitions[0]";
    let refusal =
        read_kinds(&going("", "when = { always = true, note = \"at once\" }")).unwrap_err();
    let fields: Vec<_> = refusal.problems.iter().map(|p| p.field.as_str()).collect();
    assert_eq!(fields, [format!("{transition}.when")]);
    let kind = statechart(&going("", "when = { always = true }, note = \"at once\""));
    assert_eq!(told(&kind.unknown_keys()), [format!("{transition} note")]);
}

#[test]
fn a_packages_kind_gives_its_unknown_keys() {
    let prompt = ("p.md", "Do it.\n");
    let simple = "[[kinds.bump.stages]]\nname = \"code\"\nprompt = \"p.md\"\n\
                  deliverables = [\"commits\"]\npolcy = \"manual\"\n";
    let statechart = going("", "when = { always = true }")
        .replace("title = \"Ship\"", "title = \"Ship\"\nlables = \"x\"");
    for (text, held, unknown) in [
        (
            simple,
            "acme/bump@1",
            "kinds.bump.stages[0] polcy -> policy",
        ),
        (&statechart, "acme/ship@1", "kinds.ship lables -> label"),
    ] {
        let files = [("kind.toml", text), prompt];
        let identity: Identity = held.parse().unwrap();
        let package = read_package(files, &identity).unwrap();
        assert_eq!(told(&package.kind.unknown_keys()), [unknown]);
        assert_eq!(package.identity, identity);
        assert_eq!(package.hash, ContentHash::of(files));
    }
}

/// The text of a kind, the path of one of its tables and the names that the
/// format has for that table.
type OneTable = (&'static str, &'static str, &'static [&'static str]);

/// Every table of the format, in a kind of each.
const TABLES: [OneTable; 12] = [
    (EVERY_STAGE_KEY, "kinds.bump", &KIND_FIELDS),
    (EVERY_LANDING_KEY, "kinds.train", &KIND_FIELDS),
    (EVERY_STAGE_KEY, "kinds.bump.stages[0]", &STAGE_FIELDS),
    (EVERY_TABLE, "kinds.ship", STATECHART_KIND_FIELDS),
    (EVERY_TABLE, "kinds.ship.regions.main", &REGION_FIELDS),
    (
        EVERY_TABLE,
        "kinds.ship.regions.main.states.build",
        &STATE_FIELDS,
    ),
    (
        EVERY_TABLE,
        "kinds.ship.regions.main.states.build.decision",
        &DECISION_FIELDS,
    ),
    (
        EVERY_TABLE,
        "kinds.ship.regions.main.states.build.entry[0]",
        &EFFECT_FIELDS,
    ),
    (
        EVERY_TABLE,
        "kinds.ship.regions.main.states.build.exit[0]",
        &EFFECT_FIELDS,
    ),
    (
        EVERY_TABLE,
        "kinds.ship.regions.main.states.build.regions.checks.states.lint",
        &STATE_FIELDS,
    ),
    (
        EVERY_TABLE,
        "kinds.ship.regions.main.states.build.transitions[0]",
        &TRANSITION_FIELDS,
    ),
    (
        EVERY_TABLE,
        "kinds.ship.regions.main.states.build.transitions[0].effects[0]",
        &EFFECT_FIELDS,
    ),
];

/// The keys that the read judges though the format does not name them: what
/// makes a kind's table of the other format, and a stage's retired keys.
const JUDGED: [&str; 6] = [
    "stages",
    "regions",
    "conversation",
    "proposes",
    "wait",
    "ending",
];

/// The table at `path` within `root`.
fn table_at<'a>(root: &'a mut Table, path: &str) -> &'a mut Table {
    let mut steps = path.split('.');
    let first = steps.next().unwrap();
    let mut here = &mut root[first];
    for step in steps {
        here = match step.strip_suffix("[0]") {
            Some(name) => &mut here[name][0],
            None => &mut here[step],
        };
    }
    here.as_table_mut().unwrap()
}

/// Every unknown key of the one kind that `text` declares.
fn unknown_keys(text: &str) -> Vec<UnknownKey> {
    let read = read_kinds(text).unwrap_or_else(|refusal| panic!("{text}\n{refusal}"));
    let simple = read.kinds.values().flat_map(Kind::unknown_keys);
    let statecharts = read.statecharts.values();
    simple
        .chain(statecharts.flat_map(StatechartKind::unknown_keys))
        .collect()
}

proptest! {
    // A key that the format does not name is found in whichever table holds
    // it (a-rule-over-every-input-is-one-property-test).
    #[test]
    fn any_key_in_any_table_is_found_there(
        (text, path, names) in select(&TABLES[..]),
        key in prop_oneof![
            "(?s).{0,12}",
            "[a-z_]{1,12}",
            select(TABLES.iter().flat_map(|(_, _, names)| *names).copied().collect::<Vec<_>>())
                .prop_map(str::to_owned),
        ],
        is_table in any::<bool>(),
    ) {
        prop_assume!(!names.contains(&key.as_str()) && !JUDGED.contains(&key.as_str()));
        prop_assert_eq!(unknown_keys(text), []);
        let mut root: Table = text.parse().unwrap();
        let value = if is_table { Value::Table(Table::new()) } else { Value::Integer(1) };
        table_at(&mut root, path).insert(key.clone(), value);
        let found = unknown_keys(&root.to_string());
        prop_assert_eq!(found.len(), 1, "{:?}", found);
        prop_assert_eq!(&found[0].table, path);
        prop_assert_eq!(&found[0].key, &key);
        prop_assert_eq!(found[0].is_table, is_table);
    }
}

//! `weir schema compare --starts-over`, the dry run, and `weir schema
//! publish --starts-over`, the write, over bare repositories reached at
//! `file://` addresses, and `weir schema compare --starts-over-file`, a
//! repository's check against its pinned set
//! (until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format).

use std::path::Path;

use super::common::{weir, Output};
use super::schema::{bare_remote, git_out, land, remote_tip, set_folder, text, NOTE, OTHER};

const LANDED: &str = "production speaks a build";
const PIN: &str = "f3135766a4453a7ad47ccefc1886a829d7e2704b";
const MOVED: &str = "0b93227dad511c7e5baedd25e83322cd25b60df0";

/// The published set: `stores/timber` versions 1 and 2, and another store.
const PUBLISHED: [(&str, &str); 6] = [
    ("LICENSE", "a licence\n"),
    ("stores/notes/marks.json", "[]\n"),
    ("stores/notes/v1/NoteWritten.schema.json", NOTE),
    ("stores/timber/marks.json", "[]\n"),
    ("stores/timber/v1/Declared.schema.json", NOTE),
    ("stores/timber/v2/Declared.schema.json", NOTE),
];

/// `stores/timber` begun again.
const BROUGHT: [(&str, &str); 1] = [("stores/timber/v1/Declared.schema.json", OTHER)];

/// The dry run.
fn say(address: &str, branch: &str, folder: &Path) -> Output {
    weir(&[
        "schema",
        "compare",
        "--stable",
        &format!("{address}@{branch}"),
        "--starts-over",
        "timber",
        folder.to_str().unwrap(),
    ])
}

/// The write.
fn publish(address: &str, branch: &str, folder: &Path) -> Output {
    weir(&[
        "schema",
        "publish",
        "--repository",
        address,
        "--branch",
        branch,
        "--starts-over",
        "timber",
        "--asked-by",
        "a test",
        folder.to_str().unwrap(),
    ])
}

#[test]
fn the_dry_run_says_what_the_write_says_and_writes_nothing() {
    let scratch = tempfile::tempdir().unwrap();
    let (remote, address) = bare_remote(scratch.path());
    let a = land(&remote, "main", &PUBLISHED, LANDED);
    let folder = scratch.path().join("set");
    set_folder(&folder, &BROUGHT);

    let dry = say(&address, "main", &folder);

    assert_eq!(text(&dry.stderr), "");
    assert_eq!(dry.status.code(), Some(0));
    assert_eq!(remote_tip(&remote, "main"), Some(a.clone()));
    let said = text(&dry.stdout);
    assert!(
        said.starts_with(&format!(
            "stores/timber starts over in {address}@main at {a}: files that go: 1, that \
             change: 2, that come: 0\n\
             goes: stores/timber/v2/Declared.schema.json\n\
             changes: stores/timber/marks.json\n\
             changes: stores/timber/v1/Declared.schema.json\n\
             marked beta: version 1\n\
             started-over.md gains: - "
        )),
        "{said}"
    );
    assert!(
        said.ends_with("\nevery other file stays byte for byte: 3\n"),
        "{said}"
    );

    let written = publish(&address, "main", &folder);

    assert_eq!(text(&written.stderr), "");
    assert_eq!(written.status.code(), Some(0));
    let commit = remote_tip(&remote, "main").unwrap();
    assert_ne!(commit, a);
    assert_eq!(
        text(&written.stdout),
        format!("{said}published onto main as {commit}\n")
    );
    assert_eq!(
        git_out(
            &remote,
            &["diff", "--name-status", "--no-renames", &a, &commit]
        ),
        "A\tstarted-over.md\n\
         M\tstores/timber/marks.json\n\
         M\tstores/timber/v1/Declared.schema.json\n\
         D\tstores/timber/v2/Declared.schema.json"
    );
    let marks = git_out(
        &remote,
        &["show", &format!("{commit}:stores/timber/marks.json")],
    );
    let marks: serde_json::Value = serde_json::from_str(&marks).unwrap();
    assert_eq!(marks, serde_json::json!([{"version": 1, "mark": "beta"}]));
    let kept = git_out(&remote, &["show", &format!("{commit}:started-over.md")]);
    assert!(
        kept.contains(&format!("last held at commit {a}.")),
        "{kept}"
    );
    assert_eq!(
        git_out(&remote, &["log", "-1", "--format=%s", &commit]),
        "start stores/timber over in the published set"
    );

    let again = publish(&address, "main", &folder);

    assert_eq!(
        text(&again.stdout),
        format!(
            "{address}@main at {commit} already holds stores/timber as the folder does, \
             marked beta, so nothing changes\n"
        )
    );
    assert_eq!(again.status.code(), Some(0));
    assert_eq!(remote_tip(&remote, "main"), Some(commit));
}

#[test]
fn a_store_not_named_that_would_change_is_refused_by_both() {
    let scratch = tempfile::tempdir().unwrap();
    let (remote, address) = bare_remote(scratch.path());
    let a = land(&remote, "main", &PUBLISHED, LANDED);
    let folder = scratch.path().join("set");
    set_folder(&folder, &BROUGHT);
    set_folder(
        &folder,
        &[("stores/notes/v1/NoteWritten.schema.json", OTHER)],
    );
    for (command, output) in [
        ("schema compare", say(&address, "main", &folder)),
        ("schema publish", publish(&address, "main", &folder)),
    ] {
        assert_eq!(
            text(&output.stderr),
            format!(
                "weir {command}: stores/notes/v1/NoteWritten.schema.json: would change, and \
                 only stores/timber starts over\n\
                 weir {command}: a folder that holds stores/timber alone leaves every other \
                 file as it is\n"
            )
        );
        assert_eq!(text(&output.stdout), "", "{command}");
        assert_eq!(output.status.code(), Some(1), "{command}");
        assert_eq!(remote_tip(&remote, "main"), Some(a.clone()), "{command}");
    }
}

/// The published set as `beta` and `stable` hold it: no file marks a
/// version.
const UNMARKED: [(&str, &str); 4] = [
    ("LICENSE", "a licence\n"),
    ("stores/notes/v1/NoteWritten.schema.json", NOTE),
    ("stores/timber/v1/Declared.schema.json", NOTE),
    ("stores/timber/v2/Declared.schema.json", NOTE),
];

#[test]
fn a_store_starts_over_on_beta_whose_set_holds_no_marks() {
    let scratch = tempfile::tempdir().unwrap();
    let (remote, address) = bare_remote(scratch.path());
    let main = land(&remote, "main", &PUBLISHED, LANDED);
    let a = land(&remote, "beta", &UNMARKED, LANDED);
    let folder = scratch.path().join("set");
    set_folder(&folder, &BROUGHT);

    let dry = say(&address, "beta", &folder);

    assert_eq!(text(&dry.stderr), "");
    assert_eq!(dry.status.code(), Some(0));
    assert_eq!(remote_tip(&remote, "beta"), Some(a.clone()));
    let said = text(&dry.stdout);
    assert!(
        said.contains("\nwith no mark, as the set holds none: version 1\n"),
        "{said}"
    );

    let written = publish(&address, "beta", &folder);

    assert_eq!(text(&written.stderr), "");
    assert_eq!(written.status.code(), Some(0));
    let commit = remote_tip(&remote, "beta").unwrap();
    assert_eq!(
        text(&written.stdout),
        format!("{said}published onto beta as {commit}\n")
    );
    assert_eq!(
        git_out(
            &remote,
            &["diff", "--name-status", "--no-renames", &a, &commit]
        ),
        "A\tstarted-over.md\n\
         M\tstores/timber/v1/Declared.schema.json\n\
         D\tstores/timber/v2/Declared.schema.json"
    );
    assert_eq!(remote_tip(&remote, "main"), Some(main));
}

#[test]
fn a_store_starts_over_on_stable_only_as_beta_held_it() {
    let scratch = tempfile::tempdir().unwrap();
    let (remote, address) = bare_remote(scratch.path());
    land(&remote, "beta", &UNMARKED, LANDED);
    let a = land(&remote, "stable", &UNMARKED, LANDED);
    let folder = scratch.path().join("set");
    set_folder(&folder, &BROUGHT);
    for (command, output) in [
        ("schema compare", say(&address, "stable", &folder)),
        ("schema publish", publish(&address, "stable", &folder)),
    ] {
        assert_eq!(
            text(&output.stderr),
            format!(
                "weir {command}: stores/timber: version 1: no set of the beta branch held it \
                 with these files\n"
            )
        );
        assert_eq!(text(&output.stdout), "", "{command}");
        assert_eq!(output.status.code(), Some(1), "{command}");
        assert_eq!(remote_tip(&remote, "stable"), Some(a.clone()), "{command}");
    }

    assert_eq!(
        publish(&address, "beta", &folder).status.code(),
        Some(0),
        "beta takes it first"
    );
    let written = publish(&address, "stable", &folder);

    assert_eq!(text(&written.stderr), "");
    assert_eq!(written.status.code(), Some(0));
    assert_ne!(remote_tip(&remote, "stable"), Some(a));
}

#[test]
fn a_branch_that_moved_after_it_was_said_is_not_written() {
    for (branch, published) in [("main", &PUBLISHED[..]), ("beta", &UNMARKED[..])] {
        let scratch = tempfile::tempdir().unwrap();
        let (remote, address) = bare_remote(scratch.path());
        land(&remote, branch, published, LANDED);
        let folder = scratch.path().join("set");
        set_folder(&folder, &BROUGHT);
        let brought = weir_schema::read_set(&folder).unwrap();
        let ask = weir_schema::StartOverAsk {
            store: "timber",
            branch,
            set: branch,
            who: "a test",
            stale_after: std::time::Duration::from_secs(60),
            clock: &time::OffsetDateTime::now_utc,
        };
        let copy = weir_branch::Remote::new(scratch.path().join("copy"), &address);
        let mut moved = None;

        let refused = weir_schema::publish_start_over(&copy, &brought, &ask, &mut |_| {
            moved = Some(land(
                &remote,
                branch,
                &[("stores/notes/v1/NoteWritten.schema.json", OTHER)],
                LANDED,
            ));
            Ok(())
        })
        .unwrap_err();

        assert!(
            refused.to_string().ends_with(&format!(
                "{branch} moved after what goes, changes and comes was said, so run it again"
            )),
            "{refused}"
        );
        assert_eq!(remote_tip(&remote, branch), moved, "{branch}");
    }
}

/// A repository's check of `candidate` against the set in `pinned`, which
/// it reads at the pin `pin`.
fn check(scratch: &Path, pin: &str) -> Output {
    weir(&[
        "schema",
        "compare",
        "--stable",
        scratch.join("pinned").to_str().unwrap(),
        "--starts-over-file",
        scratch.join("weir.toml").to_str().unwrap(),
        "--pin",
        pin,
        scratch.join("candidate").to_str().unwrap(),
    ])
}

#[test]
fn a_repositorys_file_passes_a_store_over_until_its_pin_moves() {
    let scratch = tempfile::tempdir().unwrap();
    let scratch = scratch.path();
    let pinned = scratch.join("pinned");
    let pinned = pinned.to_str().unwrap();
    set_folder(&scratch.join("pinned"), &PUBLISHED);
    set_folder(&scratch.join("candidate"), &BROUGHT);
    set_folder(
        &scratch.join("candidate"),
        &[("stores/notes/v1/NoteWritten.schema.json", NOTE)],
    );
    let file = scratch.join("weir.toml");
    std::fs::write(
        &file,
        format!("[[starts-over]]\nstore = \"timber\"\npin = \"{PIN}\"\n"),
    )
    .unwrap();

    let output = check(scratch, PIN);

    assert_eq!(text(&output.stderr), "");
    assert_eq!(
        text(&output.stdout),
        format!(
            "compared 1 version of the stable set {pinned}, and none changed other than by \
             growth\n\
             stores/timber starts over from the pin {PIN}, so the stable set's 2 versions of it \
             went uncompared\n"
        )
    );
    assert_eq!(output.status.code(), Some(0));

    let output = check(scratch, MOVED);

    assert_eq!(text(&output.stdout), "");
    assert_eq!(
        text(&output.stderr),
        format!(
            "weir schema compare: stores/timber: v1.Declared: changed since the stable set \
             {pinned}\n\
             weir schema compare: stores/timber: version 2: removed, though the stable set \
             {pinned} carries it\n\
             weir schema compare: stores/timber is held as any other: {} says it starts over \
             from the pin {PIN}, and the pin is {MOVED}, so that entry can go\n",
            file.display()
        )
    );
    assert_eq!(output.status.code(), Some(1));

    // A store that went did not start over, and any other store is held.
    std::fs::remove_dir_all(scratch.join("candidate/stores/timber")).unwrap();
    set_folder(
        &scratch.join("candidate"),
        &[("stores/notes/v1/NoteWritten.schema.json", OTHER)],
    );
    let output = check(scratch, PIN);
    let lines: Vec<&str> = text(&output.stderr).lines().collect();
    assert_eq!(lines.len(), 3, "{lines:?}");
    assert!(lines[0].contains("v1.NoteWritten: changed"), "{lines:?}");
    assert!(
        lines[1].contains("stores/timber: version 1: removed"),
        "{lines:?}"
    );
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn each_refusal_of_a_repositorys_file() {
    let exactly = "each [[starts-over]] is a table of exactly `store` and `pin`, both strings";
    let cases = [
        ("strict = false\n".to_string(), PIN, "`strict` is not taken"),
        ("starts-over = 1\n".to_string(), PIN, exactly),
        (
            "[[starts-over]]\nstore = \"timber\"\n".to_string(),
            PIN,
            exactly,
        ),
        (
            format!("[[starts-over]]\nstore = \"timber\"\npin = \"{PIN}\"\nwhy = \"\"\n"),
            PIN,
            exactly,
        ),
        (
            "[[starts-over]]\nstore = \"timber\"\npin = \"main\"\n".to_string(),
            PIN,
            "`main` is no commit's whole id",
        ),
        (
            format!("[[starts-over]]\nstore = \"stores/timber\"\npin = \"{PIN}\"\n"),
            PIN,
            "`stores/timber` is no store's name",
        ),
        (
            String::new(),
            "f3135766",
            "--pin: `f3135766` is no commit's whole id",
        ),
    ];
    let scratch = tempfile::tempdir().unwrap();
    let scratch = scratch.path();
    set_folder(&scratch.join("pinned"), &PUBLISHED);
    set_folder(&scratch.join("candidate"), &PUBLISHED);
    for (file, pin, words) in cases {
        std::fs::write(scratch.join("weir.toml"), &file).unwrap();
        let output = check(scratch, pin);
        let lines: Vec<&str> = text(&output.stderr).lines().collect();
        assert_eq!(lines.len(), 1, "{file}: {lines:?}");
        assert!(lines[0].contains(words), "{file}: {lines:?}");
        assert_eq!(output.status.code(), Some(2), "{file}");
    }
}

#[test]
fn usage() {
    let publish = [
        "schema",
        "publish",
        "--repository",
        "boomdrivedev/schemas",
        "--starts-over",
        "timber",
        "--asked-by",
        "a test",
        "set",
    ];
    let compare = ["schema", "compare", "--stable", "stable", "set"];
    let with = |args: &[&'static str], more: &[&'static str]| [args, more].concat();
    let cases = [
        ("onto no branch", publish.to_vec()),
        (
            "with a version",
            with(&publish, &["--branch", "main", "--version", "v1.9.0"]),
        ),
        (
            "two stores",
            with(&publish, &["--branch", "main", "--starts-over", "notes"]),
        ),
        (
            "a file and no pin",
            with(&compare, &["--starts-over-file", "f"]),
        ),
        ("a pin and no file", with(&compare, &["--pin", PIN])),
        (
            "a store and a pin",
            with(&compare, &["--starts-over", "timber", "--pin", PIN]),
        ),
    ];
    for (case, args) in cases {
        let output = weir(&args);
        assert_eq!(
            (output.status.code(), text(&output.stderr)),
            (Some(2), crate::usage().as_str()),
            "{case}"
        );
        assert_eq!(text(&output.stdout), "", "{case}");
    }
}

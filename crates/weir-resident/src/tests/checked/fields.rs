//! What a tool says of its events' fields: those that may hold a path, those
//! that hold an identifier or a name out of a repository, and that a store with
//! a path never syncs (checked-events).

use std::sync::Arc;

use tokio_util::sync::CancellationToken;
use weir_attach::{Origin, SyncToken};
use weir_instance::{Failure, Refused};

use super::*;
use crate::check::check;
use crate::children::Halt;
use crate::store::{open, OpenError, Opening, STORES};
use crate::sync::{Attached, Given, Tokens};
use crate::tests::{build, folders, Asked};

/// A tool that names its folder for a path and its root for an identifier.
fn named() -> Fields {
    Fields {
        paths: &[("v1.Kept", "/folder")],
        identifiers: &[("v1.Kept", "/root")],
        ..Fields::default()
    }
}

#[test]
fn a_named_field() {
    with(named(), |store| async move {
        let kept = Kept {
            folder: PATH.to_string(),
            ..Kept::default()
        };
        takes(&store, vec![kept]).await;
    });
}

#[test]
fn a_path_beside_a_named_field() {
    with(named(), |store| async move {
        let kept = Kept {
            folder: PATH.to_string(),
            ..text(PATH)
        };
        assert_eq!(refuses(&store, vec![kept]).await.1, path("/text"));
    });
}

#[test]
fn a_secret_in_a_named_field() {
    with(named(), |store| async move {
        let kept = Kept {
            folder: token(),
            ..Kept::default()
        };
        assert_eq!(refuses(&store, vec![kept]).await.1, secret("/folder"));
    });
}

#[test]
fn a_revision_an_id_and_a_fingerprint() {
    with(Fields::default(), |store| async move {
        let lines = [
            "0f3c9a7be1d24c5a8f6e7d8c9b0a1f2e3d4c5b6a",
            "7c9e6679-7425-40de-944b-e07fc1f90ae7",
            "SHA256:q1W2e3R4t5Y6u7I8o9P0a1S2d3F4g5H6j7K8l9Z0x1C",
        ];
        let kept = Kept {
            lines: lines.map(str::to_string).to_vec(),
            ..Kept::default()
        };
        takes(&store, vec![kept]).await;
    });
}

#[test]
fn a_digest_in_a_named_field() {
    let kept = || Kept {
        root: DIGEST.to_string(),
        ..Kept::default()
    };
    with(Fields::default(), |store| async move {
        assert_eq!(
            refuses(&store, vec![kept()]).await.1,
            secret_of(SecretForm::MixedRun, "/root")
        );
    });
    with(named(), |store| async move {
        takes(&store, vec![kept()]).await;
    });
}

/// Base64 has a slash, so one digest in 64 opens as a path does.
#[test]
fn a_digest_that_opens_with_a_slash() {
    let kept = |root: &str| Kept {
        root: root.to_string(),
        ..Kept::default()
    };
    let digest = format!("/a1/{}=", &DIGEST[4..43]);
    with(named(), |store| async move {
        takes(&store, vec![kept(&digest)]).await;
        let line = format!("a note\n{digest}");
        takes(&store, vec![kept(&line)]).await;
        let block = |line: &str| {
            format!(
                "-----BEGIN SSH SIGNATURE-----\n{digest}\n{line}\n-----END SSH SIGNATURE-----\n"
            )
        };
        takes(&store, vec![kept(&block("/o/Hhm0osg4BAAAACA=="))]).await;
        assert_eq!(
            refuses(&store, vec![kept(&block(PATH))]).await.1,
            path("/root")
        );
        let after = format!("{}/notes/today", block(""));
        assert_eq!(refuses(&store, vec![kept(&after)]).await.1, path("/root"));
        assert_eq!(refuses(&store, vec![kept(PATH)]).await.1, path("/root"));
        let beside = format!("{digest} {PATH}");
        assert_eq!(refuses(&store, vec![kept(&beside)]).await.1, path("/root"));
    });
}

#[test]
fn a_token_in_a_named_field() {
    with(named(), |store| async move {
        for root in [token(), format!("one-{}", token())] {
            let kept = Kept {
                root,
                ..Kept::default()
            };
            assert_eq!(refuses(&store, vec![kept]).await.1, secret("/root"));
        }
    });
}

/// The mixed run is no secret there, so the line is the token's.
#[test]
fn a_token_below_a_mixed_run_in_a_named_field() {
    with(named(), |store| async move {
        let kept = Kept {
            root: format!("{DIGEST}\n{}", token()),
            ..Kept::default()
        };
        assert_eq!(refuses(&store, vec![kept]).await.1, secret_on("/root", 2));
    });
}

/// Base64 of 64 characters can hold an issuer's prefix right behind a slash or
/// a plus, with a token's length of letters and digits behind it.
#[test]
fn a_prefix_inside_long_base64_in_a_named_field() {
    const LEAD: &str = "q1W2e3R4t5Y6u7I8o9P0a";
    // Joined here so that no scanner reads one as a real key.
    let key = |of: [&str; 2]| [of[0], of[1], "ABCDEFGHIJKLMNOP"].concat();
    let kept = |root: &str| Kept {
        root: root.to_string(),
        ..Kept::default()
    };
    let both = Fields {
        repository_names: &[("v1.Kept", "/root")],
        ..named()
    };
    let payload = format!("{LEAD}/{}/{LEAD}", key(["AK", "IA"]));
    let of_both = kept(&payload);
    with(both, |store| async move {
        assert_eq!(refuses(&store, vec![of_both]).await.1, secret("/root"));
    });
    with(named(), |store| async move {
        for of in [["AK", "IA"], ["AS", "IA"], ["AI", "za"]] {
            let key = key(of);
            for mark in ['/', '+'] {
                let payload = format!("{LEAD}{mark}{key}/{LEAD}");
                takes(&store, vec![kept(&payload)]).await;
                takes(&store, vec![kept(&format!("{payload}ab=="))]).await;
                assert_eq!(
                    refuses(&store, vec![text(&payload)]).await.1,
                    secret("/text")
                );
            }
            let short = format!("{LEAD}/{key}");
            assert_eq!(short.len(), 42);
            takes(&store, vec![kept(&format!("{short}1"))]).await;
            let beside = format!("{DIGEST} {key}");
            let within = format!("a {payload}");
            for root in [&key, &short, &beside, &within] {
                assert_eq!(refuses(&store, vec![kept(root)]).await.1, secret("/root"));
            }
        }
    });
}

/// A check out of a repository is written and read back as it is.
#[test]
fn a_name_out_of_a_repository() {
    let fields = || Fields {
        repository_names: &[("v1.Kept", "/text")],
        folders: vec!["/srv/someone".to_string(), "/root".to_string()],
        ..Fields::default()
    };
    let names = [
        "//home/web:test",
        "//opt/tools:test",
        "rootfs/{base}/etc/passwd",
        "fixtures/@/etc/hosts",
        "GET /api/users returns 200",
        "@my-repo//home/web:test",
        "//root/x:test",
        DIGEST,
    ];
    with(Fields::default(), move |store| async move {
        for name in &names[..7] {
            assert_eq!(refuses(&store, vec![text(name)]).await.1, path("/text"));
        }
    });
    with(fields(), move |store| async move {
        takes(&store, names.map(text).to_vec()).await;
        let rows = store.tables().unwrap();
        let rows = rows.rows(r#"select "text" from "kept""#, &[]).unwrap();
        let held: Vec<&Value> = rows.iter().map(|row| &row["text"]).collect();
        assert_eq!(held, names);
        // The list is of this one field.
        let beside = Kept {
            folder: names[0].to_string(),
            ..Kept::default()
        };
        assert_eq!(refuses(&store, vec![beside]).await.1, path("/folder"));
        for name in [token(), format!("test_login[ann-{}]", token())] {
            assert_eq!(refuses(&store, vec![text(&name)]).await.1, secret("/text"));
        }
        let known = [("/srv/someone", weir_words::Folder::Home)];
        let known = Known {
            folders: &known,
            secrets: &[],
        };
        for name in [format!("reads[{PATH}]"), "-I/srv/someone/inc".to_string()] {
            assert_eq!(refuses(&store, vec![text(&name)]).await.1, path("/text"));
            let cleaned = weir_words::clean_name(&name, &known).words;
            takes(&store, vec![text(&cleaned)]).await;
        }
    });
}

#[test]
fn an_item_and_a_value_under_a_star() {
    let fields = Fields {
        paths: &[("v1.Kept", "/lines/*")],
        identifiers: &[("v1.Kept", "/labels/*")],
        ..Fields::default()
    };
    with(fields, |store| async move {
        let kept = Kept {
            lines: vec![PATH.to_string(), PATH.to_string()],
            labels: BTreeMap::from([("root".to_string(), DIGEST.to_string())]),
            ..Kept::default()
        };
        takes(&store, vec![kept]).await;
        let kept = Kept {
            labels: BTreeMap::from([("root".to_string(), PATH.to_string())]),
            ..Kept::default()
        };
        assert_eq!(refuses(&store, vec![kept]).await.1, path("/labels/root"));
        // A star stands for a value, and a key counts as in its object.
        let kept = Kept {
            labels: BTreeMap::from([(DIGEST.to_string(), String::new())]),
            ..Kept::default()
        };
        assert_eq!(
            refuses(&store, vec![kept]).await.1,
            secret_of(SecretForm::MixedRun, "/labels")
        );
    });
}

/// A folder that the tool names is refused where no pattern finds a path.
#[test]
fn a_known_folder_behind_a_mark() {
    let words = "cc -I/srv/someone/inc";
    let root = || Kept {
        root: words.to_string(),
        ..Kept::default()
    };
    with(Fields::default(), |store| async move {
        takes(&store, vec![text(words)]).await;
    });
    let fields = Fields {
        folders: vec!["/srv/someone/".to_string()],
        ..named()
    };
    with(fields, |store| async move {
        assert_eq!(refuses(&store, vec![text(words)]).await.1, path("/text"));
        assert_eq!(refuses(&store, vec![root()]).await.1, path("/root"));
        let kept = Kept {
            folder: words.to_string(),
            ..Kept::default()
        };
        takes(&store, vec![kept]).await;
        let known = [("/srv/someone", weir_words::Folder::Home)];
        let known = Known {
            folders: &known,
            secrets: &[],
        };
        takes(&store, vec![text(&clean(words, &known).words)]).await;
    });
}

/// A folder right under the root is no part of a name that a tool can't clean.
#[test]
fn a_known_folder_of_one_name() {
    let fields = Fields {
        folders: vec!["/root".to_string(), "/work".to_string()],
        ..Fields::default()
    };
    with(fields, |store| async move {
        for name in [
            "fix/root-cause",
            "chroot/rootfs",
            "https://host/root/repo",
            "net/work",
        ] {
            takes(&store, vec![text(name)]).await;
        }
        let known = [
            ("/root", weir_words::Folder::Home),
            ("/work", weir_words::Folder::Place),
        ];
        let known = Known {
            folders: &known,
            secrets: &[],
        };
        for words in ["-/work", "**/work/a**", "a\\n/work/a", "@/root"] {
            assert_eq!(refuses(&store, vec![text(words)]).await.1, path("/text"));
            takes(&store, vec![text(&clean(words, &known).words)]).await;
        }
    });
}

/// By its characters alone it could be a digest.
#[test]
fn a_path_of_base64s_characters_in_a_named_field() {
    let long = "/Users/someone/Code/notes2/target/debug/notes1";
    assert!(long.len() >= 43);
    let block = format!("-----BEGIN SSH SIGNATURE-----\n{long}\n-----END SSH SIGNATURE-----\n");
    with(named(), |store| async move {
        for root in [long.to_string(), block] {
            let kept = Kept {
                root,
                ..Kept::default()
            };
            assert_eq!(refuses(&store, vec![kept]).await.1, path("/root"));
        }
    });
}

#[test]
fn an_openpgp_private_key_in_a_named_field() {
    let line = |of: &str| format!("-----{of} PGP PRIVATE KEY {}-----", "BLOCK");
    let root = format!("{}\n\nlQdGBF8xAb1C\n{}\n", line("BEGIN"), line("END"));
    with(named(), |store| async move {
        let kept = Kept {
            root,
            ..Kept::default()
        };
        assert_eq!(
            refuses(&store, vec![kept]).await.1,
            secret_of(SecretForm::PrivateKey, "/root")
        );
    });
}

/// A key may be a path where the tool names its map for one, and a refusal of
/// the value beside it does not repeat the key.
#[test]
fn a_secret_beside_a_key_that_is_a_path() {
    let fields = Fields {
        paths: &[("v1.Kept", "/labels")],
        ..Fields::default()
    };
    with(fields, |store| async move {
        let kept = Kept {
            labels: BTreeMap::from([(PATH.to_string(), token())]),
            ..Kept::default()
        };
        assert_eq!(refuses(&store, vec![kept]).await.1, secret("/labels"));
    });
}

/// No pattern finds the path in the key, and the tool knows its folder. The
/// store's own check gives a place by its keys too.
#[test]
fn a_refusal_beside_a_key_that_holds_a_known_folder() {
    let fields = || Fields {
        paths: &[("v1.Kept", "/labels")],
        folders: vec!["/srv/someone".to_string()],
        ..Fields::default()
    };
    let kept = |value: String| Kept {
        labels: BTreeMap::from([("-I/srv/someone/inc".to_string(), value)]),
        ..Kept::default()
    };
    with(fields(), |store| async move {
        assert_eq!(
            refuses(&store, vec![kept(token())]).await.1,
            secret("/labels")
        );
    });
    let failed = |at: &str| Refused::Failed {
        name: "v1.Kept".to_string(),
        failures: vec![Failure {
            at: at.to_string(),
            keyword: "maxLength".to_string(),
        }],
    };
    let spoken = Spoken {
        checker: |name| {
            let file = r#"{
              "properties": { "labels": { "additionalProperties": { "maxLength": 3 } } }
            }"#;
            checker_of("Kept", file, name)
        },
        ..spoken()
    };
    let args = serde_json::to_value(kept("milk".to_string())).unwrap();
    let refused = check(&spoken, &fields(), None, "client", None, "v1.Kept", &args);
    assert_eq!(refused, Err(Unfit::Schema(failed("/labels"))));
}

/// A source that no opening of these tests asks.
struct Never;

impl Tokens for Never {
    fn token<'a>(&'a self, _: &'a str, _: Option<SyncToken>, _: &'a Halt) -> Asked<'a> {
        unreachable!("the opening is refused before it asks for a token")
    }
}

#[test]
fn a_store_that_can_sync() {
    kit::run(Setup::default(), |kit| async move {
        let opening = || {
            let folders = folders(kit.state());
            let mut opening = Opening::new(&folders, "kept", "local", schema(), spoken(), build());
            opening.fields = named();
            opening
        };
        let mut attached = opening();
        attached.attached = Some(Attached {
            host_toml: kit.state().join("host.toml"),
            tokens: Arc::new(Never),
        });
        let mut given = opening();
        given.given = Some(Given {
            origin: Origin::of_address("https://cloud.example").unwrap(),
            principal: "principal-1".to_string(),
            tokens: Arc::new(Never),
        });
        for opening in [attached, given] {
            let folders = opening.folders.clone();
            let refused = open(opening, kit.tasks().tracker(), CancellationToken::new()).await;
            let refused = refused.expect_err("a store that can sync may hold a path");
            assert!(matches!(&refused, OpenError::PathsSync { store } if store == "kept_local"));
            assert!(refused.to_string().contains("kept_local"), "{refused}");
            for folder in [folders.data, folders.state] {
                assert!(!folder.join(STORES).exists(), "a folder was made");
            }
        }
    });
}

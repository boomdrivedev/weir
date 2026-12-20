//! The one read of a ledger copy, up to the last head that it took
//! (ledger-read), and the teams that it gives (ledger-teams, "weir reads
//! the teams from the copy's log"). Each copy but one syncs with the kit's
//! fake cloud, which writes the test's events of its own, and takes its
//! head; the copy with no backend is opened with no `host.toml`, and its
//! events committed with a spoken of its own that names no maker, as a
//! copy with no backend checks none.

use std::collections::BTreeSet;
use std::path::Path;

use livestore_schema::{
    Column, Event as Defined, EventInput, MaterializeError, Schema, SchemaBuilder, SqlStatement,
    SqlValue, Table,
};
use serde_json::{json, Value};
use weir_resident::check::Spoken;
use weir_resident::kit::cloud::{head_note, SEED};
use weir_resident::ledger_head::{HeadAt, HeadError, LEDGER_HEAD};
use weir_resident::store::{open, OpenStore, Opening};
use weir_resident::tasks::Tasks;
use weir_tree::TreeHash;

use super::{
    at, build, folders, head_error, made, member, of_member, runtime, taken_over, team, words,
    Scene, ACCOUNT, SIGNATURE,
};
use crate::events::{self, v1, v3, Event};
use crate::{schema, spoken, Ledger, Teams, Unread};

/// The ledger as a test commits to it: every version of the pinned copy,
/// with the generated check and no maker.
fn committing() -> Spoken {
    Spoken {
        versions: events::VERSIONS,
        check: events::check,
        makers: &[],
    }
}

/// Opens the copy of [`ACCOUNT`] in the folders of `root` with `schema`
/// and [`committing`], with no `host.toml`, on `tasks`.
async fn copy_with(root: &Path, schema: SchemaBuilder, tasks: &Tasks) -> OpenStore {
    let copy = open(
        Opening::ledger(&folders(root), ACCOUNT, schema, committing(), build()),
        tasks.tracker(),
        tasks.token().clone(),
    )
    .await
    .expect("the copy opens");
    assert_eq!(copy.id(), "ledger_acct-1");
    copy
}

/// LiveStore's input of the event `name` with `args`, once it passes its
/// check.
fn input(name: &str, args: Value) -> EventInput {
    Event::read(name, args)
        .expect("the event passes its check")
        .input()
        .expect("its input")
}

/// The make of `release` and the addition of `m1` to it, each `(name,
/// args)`.
fn release_with_m1() -> Vec<(&'static str, Value)> {
    vec![
        (
            <v3::TeamMade as Defined>::NAME,
            made(&team(1), "release", &at("09:00")),
        ),
        (
            <v3::TeamMemberAdded as Defined>::NAME,
            of_member(&team(1), &member(1), &at("10:00")),
        ),
    ]
}

/// A `v1.DriveStarted`, an event of no team and no key.
fn started() -> (&'static str, Value) {
    (
        <v1::DriveStarted as Defined>::NAME,
        json!({
            "drive": "0bc8f58a-dcdf-80a9-974d-71196d4a35ed",
            "member": member(1),
            "signature": SIGNATURE,
            "at": at("09:00"),
        }),
    )
}

/// The store id of the tests' copy.
const STORE: &str = "ledger_acct-1";

/// Asserts that `teams` holds one team, `release`, whose members are `m1`.
fn assert_release_with_m1(teams: &Teams) {
    let now = teams.now();
    let standing: Vec<(&str, &BTreeSet<String>)> = now
        .teams()
        .map(|team| (team.name.as_str(), &team.members))
        .collect();
    assert_eq!(standing, vec![("release", &BTreeSet::from([member(1)]))]);
}

/// `builder` with the event `E`, whose materializer writes the event's
/// number, name and arguments into the table `logged`.
fn logged<E: Defined>(builder: SchemaBuilder) -> SchemaBuilder {
    builder.materialize::<E, _>(|_, context| {
        Ok::<_, MaterializeError>(SqlStatement::new(
            r#"insert or replace into "logged" ("number", "name", "args") values (?, ?, ?)"#,
            vec![
                SqlValue::Integer(context.event.seq_num.global),
                SqlValue::Text(context.event.name.clone()),
                SqlValue::Text(context.event.args.to_string()),
            ],
        ))
    })
}

/// A schema of the tool's own, not yet built: the table `logged` of each
/// event's number, name and arguments, which each event's materializer
/// writes.
fn the_tools_own() -> SchemaBuilder {
    let builder = Schema::builder().table(
        Table::new("logged")
            .column(Column::integer("number").primary_key())
            .column(Column::text("name"))
            .column(Column::text("args")),
    );
    let builder = logged::<v3::TeamMade>(builder);
    logged::<v3::TeamMemberAdded>(builder)
}

/// Asserts that `unread` gives no team, no key and no head: that it is a
/// refusal of the whole read, whose words name `named`.
fn assert_nothing(unread: &Unread, named: &[&str]) {
    let words = unread.to_string();
    assert!(
        words.contains("answers no team, no key and no head"),
        "{words}"
    );
    for named in named {
        assert!(words.contains(named), "{words} names no {named}");
    }
}

#[test]
fn a_synced_copy_with_no_head() {
    runtime().block_on(async {
        let scene = Scene::new().await;
        let [make, add] = <[_; 2]>::try_from(release_with_m1()).unwrap();
        scene.write(vec![started(), make, add]);
        scene.holds(3).await;
        let unread = scene
            .read()
            .expect_err("a copy with no head answers behind");
        assert_eq!(
            unread,
            Unread::NoHead {
                store: STORE.to_string()
            }
        );
        assert_nothing(&unread, &[STORE, "behind", "taken no head"]);
        scene.end().await;
    });
}

#[test]
fn a_copy_opened_with_no_host_toml() {
    let state = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = Tasks::new();
        let copy = copy_with(state.path(), schema(), &tasks).await;
        let [(name, args), _] = <[_; 2]>::try_from(release_with_m1()).unwrap();
        copy.commit(vec![input(name, args)]).await.unwrap();
        let unread = Ledger::read(&copy, &words()).expect_err("a copy with no backend");
        assert_eq!(
            unread,
            Unread::NoBackend {
                store: STORE.to_string()
            }
        );
        assert_nothing(&unread, &[STORE, "no backend"]);
        copy.shut().await.unwrap();
    });
}

#[test]
fn a_kept_head_that_the_copys_events_do_not_give() {
    runtime().block_on(async {
        let scene = Scene::new().await;
        scene.write(release_with_m1());
        scene.holds(2).await;
        let signed = TreeHash([3; 32]);
        let origin = words().head().origin("Ledger", STORE);
        std::fs::write(
            scene.folder().join(LEDGER_HEAD),
            head_note(&origin, 2, signed, SEED),
        )
        .unwrap();
        let unread = scene
            .read()
            .expect_err("the copy's events do not give the head");
        assert_nothing(&unread, &["at size 2", &signed.to_string()]);
        let error = head_error(unread);
        assert!(
            matches!(
                &error,
                HeadError::Unproduced { store, head, root: Some(_) }
                    if store == STORE && *head == HeadAt { size: 2, root: signed }
            ),
            "{error:?}"
        );
        scene.end().await;
    });
}

#[test]
fn a_copy_that_is_shut() {
    runtime().block_on(async {
        let scene = taken_over(release_with_m1()).await;
        scene.copy.shut().await.unwrap();
        let unread = scene.read().expect_err("a shut copy answers nothing");
        assert_nothing(&unread, &[STORE]);
        let error = head_error(unread);
        assert!(
            matches!(&error, HeadError::Shut { store } if store == STORE),
            "{error:?}"
        );
        scene.end().await;
    });
}

#[test]
fn a_copy_opened_through_weirs_opening() {
    runtime().block_on(async {
        let scene = taken_over(release_with_m1()).await;
        assert_release_with_m1(scene.ledger().teams());
        scene.end().await;
    });
}

#[test]
fn a_copy_opened_with_a_schema_of_the_tools_own() {
    runtime().block_on(async {
        let scene = Scene::with(|folders, account| {
            Opening::ledger(folders, account, the_tools_own(), spoken(), build())
        })
        .await;
        scene.write(release_with_m1());
        assert_eq!(scene.take().await, 2);
        let rows = scene
            .copy
            .store()
            .unwrap()
            .query_raw(r#"select "name" from "logged" order by "number""#, &[])
            .expect("the tool's table reads");
        let names: Vec<&str> = rows
            .iter()
            .map(|row| row["name"].as_str().expect("a name"))
            .collect();
        assert_eq!(
            names,
            vec![
                <v3::TeamMade as Defined>::NAME,
                <v3::TeamMemberAdded as Defined>::NAME
            ]
        );
        assert_release_with_m1(scene.ledger().teams());
        scene.end().await;
    });
}

#[test]
fn a_copy_with_no_team_event() {
    runtime().block_on(async {
        let scene = taken_over(vec![started()]).await;
        let ledger = scene.ledger();
        assert_eq!(ledger.head().size, 1);
        assert_eq!(ledger.teams().now().teams().count(), 0);
        scene.end().await;
    });
}

#[test]
fn a_team_event_past_the_head() {
    runtime().block_on(async {
        let scene = Scene::new().await;
        let [make, add] = <[_; 2]>::try_from(release_with_m1()).unwrap();
        scene.write(vec![make]);
        assert_eq!(scene.take().await, 1);
        scene.write(vec![add]);
        scene.holds(2).await;
        let ledger = scene.ledger();
        assert_eq!(ledger.head().size, 1);
        let now = ledger.teams().now();
        let standing: Vec<(&str, usize)> = now
            .teams()
            .map(|team| (team.name.as_str(), team.members.len()))
            .collect();
        assert_eq!(standing, vec![("release", 0)]);
        scene.end().await;
    });
}

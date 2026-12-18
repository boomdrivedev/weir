//! weir reads the teams from the copy's log, in the log's order, whatever
//! schema the tool opened the copy with (ledger-teams, "weir reads the
//! teams from the copy's log"). Each test opens `ledger_acct-1` with no
//! backend through `Opening::ledger`, and commits its events with a spoken
//! of its own that takes version 3, as no host commits a team event.

use std::collections::BTreeSet;
use std::path::Path;

use livestore_schema::{
    Column, Event as Defined, EventInput, MaterializeError, Schema, SchemaBuilder, SqlStatement,
    SqlValue, Table,
};
use serde_json::{json, Value};
use weir_resident::check::Spoken;
use weir_resident::store::{open, OpenStore, Opening, ReadError};
use weir_resident::tasks::Tasks;

use super::{at, build, folders, made, member, of_member, runtime, team, ACCOUNT, SIGNATURE};
use crate::events::{self, v1, v3, Event};
use crate::{schema, Teams, Unread};

/// The ledger as a test commits to it: every version of the pinned copy,
/// version 3 among them, with the generated check and no maker.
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

/// The make of `release` and the addition of `m1` to it.
fn release_with_m1() -> Vec<EventInput> {
    vec![
        input(
            <v3::TeamMade as Defined>::NAME,
            made(&team(1), "release", &at("09:00")),
        ),
        input(
            <v3::TeamMemberAdded as Defined>::NAME,
            of_member(&team(1), &member(1), &at("10:00")),
        ),
    ]
}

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

#[test]
fn a_copy_opened_through_weirs_opening() {
    let state = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = Tasks::new();
        let copy = copy_with(state.path(), schema(), &tasks).await;
        copy.commit(release_with_m1()).await.unwrap();
        assert_release_with_m1(&Teams::read(&copy).unwrap());
        copy.shut().await.unwrap();
    });
}

#[test]
fn a_copy_opened_with_a_schema_of_the_tools_own() {
    let state = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = Tasks::new();
        let copy = copy_with(state.path(), the_tools_own(), &tasks).await;
        copy.commit(release_with_m1()).await.unwrap();
        let rows = copy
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
        assert_release_with_m1(&Teams::read(&copy).unwrap());
        copy.shut().await.unwrap();
    });
}

#[test]
fn a_copy_with_no_team_event() {
    let state = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = Tasks::new();
        let copy = copy_with(state.path(), schema(), &tasks).await;
        let started = json!({
            "drive": "0bc8f58a-dcdf-80a9-974d-71196d4a35ed",
            "member": member(1),
            "signature": SIGNATURE,
            "at": at("09:00"),
        });
        let name = <v1::DriveStarted as Defined>::NAME;
        copy.commit(vec![input(name, started)]).await.unwrap();
        assert_eq!(copy.events(&[name]).unwrap().len(), 1);
        assert_eq!(Teams::read(&copy).unwrap().now().teams().count(), 0);
        copy.shut().await.unwrap();
    });
}

#[test]
fn a_copy_that_is_shut() {
    let state = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = Tasks::new();
        let copy = copy_with(state.path(), schema(), &tasks).await;
        copy.commit(release_with_m1()).await.unwrap();
        copy.shut().await.unwrap();
        let refusal = Teams::read(&copy).expect_err("a shut copy answers no team");
        assert_eq!(
            refusal,
            Unread::Log(ReadError::Shut {
                store: "ledger_acct-1".to_string()
            })
        );
        let words = refusal.to_string();
        assert!(words.contains("`ledger_acct-1`"), "{words}");
    });
}

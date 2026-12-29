//! The one read of a ledger copy, up to the last head that it took
//! (ledger-read), and the teams that it gives (ledger-teams, "weir reads
//! the teams from the copy's log"). Each copy but one syncs with the kit's
//! fake cloud, which writes the test's events of its own, and takes its
//! head; the copy with no backend is opened with no `host.toml`, and its
//! events committed with a spoken of its own that names no maker, as a
//! copy with no backend checks none.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};

use livestore_schema::{
    Column, Event as Defined, EventInput, MaterializeError, Schema, SchemaBuilder, SqlStatement,
    SqlValue, Table,
};
use serde_json::{json, Value};
use weir_instance::{Checker, Refused};
use weir_resident::check::{HeldCheckers, Spoken};
use weir_resident::kit::cloud::{head_note, SEED};
use weir_resident::ledger_head::{HeadAt, HeadError, LEDGER_HEAD};
use weir_resident::store::{open, OpenStore, Opening};
use weir_resident::tasks::Tasks;
use weir_tree::TreeHash;

use super::log::{host, host_key_args, host_seed, person, plain, Log, NAMESPACE};
use super::{
    at, build, folders, head_error, made, member, of_member, runtime, taken_over, team, words,
    Scene, ACCOUNT, SIGNATURE,
};
use crate::events::{self, v1, Event};
use crate::{schema, spoken, At, Behind, Known, Ledger, Principal, Teams, Unread};
use weir_resident::kit::cloud::TOKEN;

/// The ledger as a test commits to it: every event of the pinned copy,
/// with the generated builder of checkers and no maker.
fn committing() -> Spoken {
    Spoken {
        names: events::NAMES,
        checker: events::checker,
        makers: &[],
    }
}

/// Opens the copy of [`ACCOUNT`] in the folders of `root` with `schema`
/// and [`committing`], with no `host.toml`, on `tasks`.
async fn copy_with(root: &Path, schema: SchemaBuilder, tasks: &Tasks) -> OpenStore {
    let mut opening = Opening::ledger(&folders(root), ACCOUNT, schema, committing(), build());
    opening.fields = crate::fields();
    let copy = open(opening, tasks.tracker(), tasks.token().clone())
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
            <v1::TeamMade as Defined>::NAME,
            made(&team(1), "release", &at("09:00")),
        ),
        (
            <v1::TeamMemberAdded as Defined>::NAME,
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
    let builder = logged::<v1::TeamMade>(builder);
    logged::<v1::TeamMemberAdded>(builder)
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
        let unread = Ledger::read_local(&scene.copy, &Known::Nothing, &words())
            .expect_err("a synced copy is no computer's own ledger");
        assert_nothing(&unread, &[STORE, "no computer's own ledger"]);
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
fn a_copy_of_many_entries_builds_two_checkers() {
    static BUILT: AtomicUsize = AtomicUsize::new(0);
    fn counted(name: &str) -> Result<Checker, Refused> {
        BUILT.fetch_add(1, Ordering::SeqCst);
        events::checker(name)
    }
    runtime().block_on(async {
        let mut entries = vec![(
            <v1::TeamMade as Defined>::NAME,
            made(&team(1), "release", &at("09:00")),
        )];
        entries.extend((1..40).map(|n| {
            (
                <v1::TeamMemberAdded as Defined>::NAME,
                of_member(&team(1), &member(n), &at("10:00")),
            )
        }));
        assert_eq!(entries.len(), 40);
        let scene = taken_over(entries).await;
        let ledger = Ledger::read_by(&scene.copy, &words(), &HeldCheckers::new(counted)).unwrap();
        assert_eq!(BUILT.load(Ordering::SeqCst), 2);
        assert_eq!(ledger.head().size, 40);
        let now = ledger.teams().now();
        let standing: Vec<(&str, BTreeSet<String>)> = now
            .teams()
            .map(|team| (team.name.as_str(), team.members.clone()))
            .collect();
        assert_eq!(standing, [("release", (1..40).map(member).collect())]);
        scene.end().await;
    });
}

#[test]
fn a_copy_opened_with_a_schema_of_the_tools_own() {
    runtime().block_on(async {
        let scene = Scene::with(|folders, account| {
            let mut opening = Opening::ledger(folders, account, the_tools_own(), spoken(), build());
            opening.fields = crate::fields();
            opening
        })
        .await;
        scene.write(release_with_m1());
        assert_eq!(scene.take().await, 2);
        scene.tables_hold(2).await;
        let rows = scene
            .copy
            .tables()
            .unwrap()
            .rows(r#"select "name" from "logged" order by "number""#, &[])
            .expect("the tool's table reads");
        let names: Vec<&str> = rows
            .iter()
            .map(|row| row["name"].as_str().expect("a name"))
            .collect();
        assert_eq!(
            names,
            vec![
                <v1::TeamMade as Defined>::NAME,
                <v1::TeamMemberAdded as Defined>::NAME
            ]
        );
        assert_release_with_m1(scene.ledger().teams());
        scene.end().await;
    });
}

#[test]
fn a_team_event_with_a_property_that_weirs_definition_lacks() {
    runtime().block_on(async {
        let [(make, mut made), add] = <[_; 2]>::try_from(release_with_m1()).unwrap();
        made["colour"] = json!("red");
        assert!(
            events::check(make, &made).is_err(),
            "weir's definition holds `colour`"
        );
        let scene = taken_over(vec![(make, made.clone()), add]).await;
        let logged = scene.copy.events(&[make]).unwrap();
        assert_eq!(logged[0].args, made);
        let ledger = scene.ledger();
        assert_eq!(ledger.head().size, 2);
        assert_eq!(ledger.stop(), None);
        assert_release_with_m1(ledger.teams());
        let keys = ledger
            .keys(&Principal::Member(member(1)), At::Head)
            .unwrap();
        assert_eq!(keys.stale, None);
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

/// A ledger of a member's first key A and three events of no key, and A.
fn four_entries() -> (Log, weir_sign::soft::SoftKey) {
    let a = person(1);
    let mut log = Log::new();
    log.first_key(&member(1), &a);
    log.nothing();
    log.nothing();
    log.nothing();
    (log, a)
}

#[test]
fn entries_pulled_past_the_head() {
    runtime().block_on(async {
        let (mut log, a) = four_entries();
        let scene = log.taken().await;
        let k = person(2);
        log.nothing();
        assert_eq!(log.member_key(&member(1), &k, &a), 6);
        scene.write(log.from(5));
        scene.holds(6).await;
        let ledger = scene.ledger();
        assert_eq!(ledger.head().size, 4);
        let held = ledger.holder(&k.public_key(), At::Head).unwrap();
        assert_eq!(held.value, None, "a key past the head stands");
        assert_eq!(held.head.size, 4);
        let keys = ledger
            .keys(&Principal::Member(member(1)), At::Head)
            .unwrap()
            .value;
        assert_eq!(keys.len(), 1, "{keys:?}");
        scene.end().await;
    });
}

#[test]
fn a_key_event_of_the_hosts_own() {
    runtime().block_on(async {
        let (log, _) = four_entries();
        let scene = taken_over(log.from(1)[..3].to_vec()).await;
        scene.cloud.hold_pushes_of(TOKEN);
        let registered = host_key_args(&host(1), &host_seed(7), &host_seed(7));
        scene
            .copy
            .commit(vec![input(
                <v1::HostKeyRegistered as Defined>::NAME,
                registered,
            )])
            .await
            .unwrap();
        let ledger = scene.ledger();
        assert_eq!(ledger.head().size, 3);
        assert_eq!(
            ledger
                .holder(&plain(7).public_key(), At::Head)
                .unwrap()
                .value,
            None
        );
        let hosts = ledger
            .keys(&Principal::Host(host(1)), At::Head)
            .unwrap()
            .value;
        assert!(hosts.is_empty(), "{hosts:?}");
        scene.end().await;
    });
}

#[test]
fn keys_asked_past_the_head() {
    runtime().block_on(async {
        let (log, _) = four_entries();
        let scene = log.taken().await;
        let ledger = scene.ledger();
        let behind = ledger
            .keys(&Principal::Member(member(1)), At::Entry(6))
            .expect_err("entry 6 is past the head");
        assert_eq!(
            behind,
            Behind {
                asked: 6,
                head: ledger.head()
            }
        );
        assert_eq!(behind.head.size, 4);
        let words = behind.to_string();
        assert!(
            words.contains("entry 6") && words.contains("size 4"),
            "{words}"
        );
        scene.end().await;
    });
}

#[test]
fn a_key_event_that_does_not_fold_refuses_the_teams() {
    runtime().block_on(async {
        let (a, b) = (person(1), person(2));
        let mut log = Log::new();
        log.first_key(&member(1), &a);
        for (name, args) in release_with_m1() {
            log.push(name, args);
        }
        log.member_key(&member(1), &b, &a);
        let mut args = log.revoke_member_key_args(&member(1), &b.public_key(), &member(1), &a);
        args["signature"] = Value::from(a.sign(NAMESPACE, b"another message\n"));
        assert_eq!(log.push_key(&member(1), "v1.MemberKeyRevoked", args), 5);
        let scene = log.taken().await;
        let unread = scene.read().expect_err("a key event that does not fold");
        assert!(
            matches!(&unread, Unread::Entry { number: 5, event, .. } if event == "v1.MemberKeyRevoked"),
            "{unread:?}"
        );
        assert_nothing(&unread, &["`5`", "`v1.MemberKeyRevoked`"]);
        scene.end().await;
    });
}

//! The one flow with no code: a person confirms the machine's sign-in, and
//! the flow attaches with the code that the confirm gives
//! (a-machine-attaches-once-through-weir-attach-for-every-tool).

use std::time::{Duration, Instant};

use super::attach_machine::{taken, Scene};
use super::sign_in_calls::{
    attach_code, attach_code_answer, refusal, sign_in_answer, SIGN_IN_CODE,
};
use super::worker::{Answer, Worker};
use crate::{read_attachment, AttachRefused, Attached, Login, Step};

/// A Worker that gives a sign-in code and then `answers`.
fn signing_in(answers: Vec<Answer>) -> Worker {
    Worker::given(|origin| {
        let mut every = vec![sign_in_answer(origin)];
        every.extend(answers);
        every
    })
}

/// Attaches the scene's machine at `worker` with no code, `tell` given each
/// step.
async fn sign_in(
    scene: &Scene,
    worker: &Worker,
    tell: impl FnMut(Step) + Send,
) -> Result<Attached, AttachRefused> {
    let login = Login {
        address: &worker.origin,
        code: None,
        new_key: false,
    };
    scene.run(&scene.keys, login, tell).await
}

/// The path of each request that `worker` received, in order.
fn paths(worker: &Worker) -> Vec<String> {
    worker.requests().into_iter().map(|r| r.path).collect()
}

/// The path of the ask for a sign-in code.
const SIGN_IN: &str = "/host/v7/sign-in-code";

/// The path of the ask for an attach code.
const ASK: &str = "/host/v7/attach-code";

/// The path of the attach.
const ATTACH: &str = "/host/v7/attach";

#[tokio::test]
async fn a_machine_attached_by_a_sign_in() {
    let scene = Scene::new();
    let code = attach_code("acct-1");
    let worker = signing_in(vec![attach_code_answer(Some(&code)), taken("acct-1")]);
    let mut steps = Vec::new();
    let attached = sign_in(&scene, &worker, |step| steps.push((step, paths(&worker))))
        .await
        .unwrap();
    let [(Step::Confirm(confirm), before)] = &steps[..] else {
        panic!("{steps:?}");
    };
    assert_eq!(before, &[SIGN_IN], "the step came after an ask");
    assert_eq!(confirm.code, SIGN_IN_CODE);
    assert_eq!(confirm.address, format!("{}/confirm", worker.origin));
    assert!(confirm.link.starts_with(&confirm.address));
    assert_eq!(confirm.lapses.unix_timestamp(), 1_797_588_600);
    assert_eq!(paths(&worker), [SIGN_IN, ASK, ATTACH]);
    assert_eq!(
        worker.requests()[2].header("authorization"),
        Some(format!("Bearer {code}").as_str())
    );
    let read = read_attachment(&scene.file("acct-1")).unwrap().unwrap();
    assert_eq!(read, attached.attachment);
    assert_eq!(read.host_id, scene.key("acct-1").await.unwrap().id());
}

#[tokio::test]
async fn a_sign_in_confirmed_at_the_third_ask() {
    let scene = Scene::new();
    let code = attach_code("acct-1");
    let worker = signing_in(vec![
        attach_code_answer(None),
        attach_code_answer(None),
        attach_code_answer(Some(&code)),
        taken("acct-1"),
    ]);
    sign_in(&scene, &worker, |_| {}).await.unwrap();
    assert_eq!(paths(&worker), [SIGN_IN, ASK, ASK, ASK, ATTACH]);
    let requests = worker.requests();
    let interval = scene.bounds.interval.unwrap();
    for pair in requests[..4].windows(2) {
        let between = pair[1].at - pair[0].at;
        assert!(between >= interval, "an ask came {between:?} after");
    }
}

#[tokio::test]
async fn a_cloud_away_for_one_ask() {
    let scene = Scene::new();
    let code = attach_code("acct-1");
    let busy = || Answer::Raw(503, Vec::new(), b"{}".to_vec());
    // The scene's policy makes two tries of an ask.
    let worker = signing_in(vec![
        busy(),
        busy(),
        attach_code_answer(Some(&code)),
        taken("acct-1"),
    ]);
    sign_in(&scene, &worker, |_| {}).await.unwrap();
    assert_eq!(paths(&worker), [SIGN_IN, ASK, ASK, ASK, ATTACH]);
}

#[tokio::test]
async fn a_sign_in_that_lapsed() {
    let scene = Scene::new();
    let worker = signing_in(vec![refusal("lapsed", "The sign-in code lapsed.")]);
    let refused = sign_in(&scene, &worker, |_| {}).await.unwrap_err();
    let words = refused.to_string();
    assert!(words.contains("The sign-in code lapsed."), "{words}");
    assert_eq!(paths(&worker), [SIGN_IN, ASK]);
    assert_eq!(scene.bytes("acct-1"), None);
    assert_eq!(scene.key("acct-1").await, None);
    assert_eq!(scene.id_keys.count(), 0);
}

#[tokio::test]
async fn a_halt_while_a_person_confirms() {
    let mut scene = Scene::new();
    scene.bounds.interval = Some(Duration::from_secs(10));
    let worker = signing_in(vec![attach_code_answer(None)]);
    let halt = scene.halt.clone();
    let mut set = None;
    let refused = sign_in(&scene, &worker, |_| {
        let halt = halt.clone();
        set = Some(Instant::now());
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(30)).await;
            halt.halt();
        });
    })
    .await
    .unwrap_err();
    assert!(matches!(refused, AttachRefused::Halted), "{refused:?}");
    let ended = set.unwrap().elapsed();
    assert!(ended < Duration::from_secs(1), "it ended after {ended:?}");
    assert_eq!(paths(&worker), [SIGN_IN]);
}

#[tokio::test]
async fn a_cloud_that_never_answers_again() {
    let mut scene = Scene::new();
    scene.bounds.sign_in_for = Duration::from_secs(1);
    let worker = signing_in(vec![Answer::Silent, Answer::Silent]);
    let refused = sign_in(&scene, &worker, |_| {}).await.unwrap_err();
    let words = refused.to_string();
    for part in [
        "the attach code call",
        &weir_bounded::span(Duration::from_secs(1)),
        &worker.origin,
    ] {
        assert!(words.contains(part), "{words} names no {part}");
    }
    assert_eq!(paths(&worker), [SIGN_IN]);
    assert_eq!(crate::SIGN_IN_FOR, Duration::from_secs(900));
}

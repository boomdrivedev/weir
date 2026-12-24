//! The one answer of an attach, and the words of each refusal of the flow,
//! which hold no secret
//! (a-machine-attaches-once-through-weir-attach-for-every-tool,
//! no-record-of-weirs-holds-a-secret).

use std::path::PathBuf;
use std::time::Duration;

use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use base64::Engine;

use super::attach_machine::{taken, Scene};
use super::key::{rfc_8032_key, RFC_8032_SECRET};
use super::sign_in_calls::{
    attach_code, attach_code_answer, refusal, sign_in_answer, ATTACH_SECRET, SIGN_IN_SECRET,
};
use super::worker::{Answer as Given, Worker};
use crate::{
    Answer, AttachRefused, Attached, Attachment, AttachmentError, Drive, FolderError, IdKeyError,
    KeyError, KeyName, KeyStore, Login, NotFinished, Origin, Step, Unfinished,
};

#[test]
fn the_answer_of_an_attached_machine() {
    let drive = |id: &str, name: Option<&str>| Drive {
        id: id.into(),
        name: name.map(Into::into),
        stores: vec!["notes".into()],
    };
    let answer = Answer::of(&Ok(Attached {
        attachment: Attachment {
            host_id: "hst-1".into(),
            account_id: "acct-1".into(),
            cloud_origin: Origin::read("https://cloud.example").unwrap(),
            drives: vec![drive("d-1", Some("atlas")), drive("d-2", None)],
            tools: toml::Table::new(),
        },
        file: "/x/weir/accounts/acct-1/host.toml".into(),
        joins: Vec::new(),
    }));
    assert_eq!(
        answer.to_string(),
        r#"{"attached":{"host":"hst-1","account":"acct-1","cloud":"https://cloud.example","drives":[{"id":"d-1","name":"atlas"},{"id":"d-2"}],"file":"/x/weir/accounts/acct-1/host.toml"}}"#
    );
    assert_eq!(answer.exit(), 0);
}

/// The refusal of the scene's machine at `worker`, signed in where there is
/// no `code`, and the debug form of the login and of each step it gave.
async fn refused(
    scene: &Scene,
    worker: &Worker,
    code: Option<&str>,
) -> (AttachRefused, Vec<String>) {
    let login = Login {
        address: &worker.origin,
        code,
        new_key: false,
    };
    let mut forms = vec![format!("{login:?}")];
    let refused = scene
        .run(&scene.keys, login, |step: Step| {
            forms.push(format!("{step:?}"));
        })
        .await
        .unwrap_err();
    (refused, forms)
}

#[tokio::test]
async fn the_answer_of_a_refused_attach() {
    let worker = Worker::start(vec![refusal("lapsed", "The attach code lapsed.")]);
    let (refused, _) = refused(&Scene::new(), &worker, Some(&attach_code("acct-1"))).await;
    let words = refused.to_string();
    let answer = Answer::of(&Err(refused));
    let json: serde_json::Value = serde_json::from_str(&answer.to_string()).unwrap();
    assert_eq!(json, serde_json::json!({"refused": {"words": words}}));
    assert!(words.contains("The attach code lapsed."), "{words}");
    assert_eq!(answer.exit(), 1);
}

/// Each refusal that a run of the flow gives, with the secrets at hand.
async fn refusals_of_runs() -> (Vec<AttachRefused>, Vec<String>) {
    let code = attach_code("acct-1");
    let other = attach_code("acct-2");
    let lapsed = || refusal("lapsed", "It lapsed.");
    // Each body holds a secret and is none that the call answers with.
    let odd = |body: &str| Given::Json(200, serde_json::json!({ "code": body }));
    let mut runs = Vec::new();
    for answers in [vec![lapsed()], vec![odd(&code)], vec![taken("acct-2")]] {
        runs.push((Worker::start(answers), Some(code.as_str())));
    }
    runs.push((Worker::start(Vec::new()), Some(&code[..code.len() - 1])));
    runs.push((Worker::start(vec![odd(SIGN_IN_SECRET)]), None));
    let waits = (0..3).map(|_| attach_code_answer(None)).collect();
    for answers in [vec![lapsed()], vec![odd(&code)], waits] {
        let worker = Worker::given(|origin| {
            let mut every = vec![sign_in_answer(origin)];
            every.extend(answers);
            every
        });
        runs.push((worker, None));
    }
    let worker = Worker::given(|origin| {
        vec![
            sign_in_answer(origin),
            attach_code_answer(Some(&other)),
            lapsed(),
        ]
    });
    runs.push((worker, None));
    let (mut every, mut forms) = (Vec::new(), Vec::new());
    for (worker, code) in runs {
        let mut scene = Scene::new();
        scene.bounds.sign_in_for = Duration::from_millis(150);
        let name = KeyName::of(&scene.file("acct-1")).unwrap();
        scene.keys.keep(&name, &rfc_8032_key()).unwrap();
        let (refused, given) = refused(&scene, &worker, code).await;
        every.push(refused);
        forms.extend(given);
    }
    (every, forms)
}

/// One of each refusal of the flow.
fn one_of_each() -> Vec<AttachRefused> {
    let file = PathBuf::from("/x/weir/accounts/acct-1/host.toml");
    let io = || AttachmentError::Io {
        path: file.clone(),
        error: std::io::Error::other("the disk is full"),
    };
    let unfinished = |why, not_put_back| {
        AttachRefused::NotFinished(Box::new(NotFinished {
            host: rfc_8032_key().id(),
            account: "acct-1".into(),
            file: file.clone(),
            why,
            not_put_back,
        }))
    };
    let not_kept = || KeyError::NotGivenBack(file.clone());
    vec![
        AttachRefused::Address(Origin::of_address("cloud").unwrap_err()),
        AttachRefused::Code,
        AttachRefused::MachineName(0),
        AttachRefused::Files(vec![io(), io()]),
        AttachRefused::Folder(FolderError::NoAccount("../a".into())),
        AttachRefused::IdKey(IdKeyError::Store(not_kept())),
        AttachRefused::StoreGivesAnother,
        AttachRefused::Key(not_kept()),
        AttachRefused::NotConfirmed {
            origin: "https://cloud.example".into(),
            within: Duration::from_secs(900),
        },
        AttachRefused::Halted,
        AttachRefused::AnotherAccount {
            asked: "acct-1".into(),
            named: "acct-2".into(),
        },
        unfinished(Unfinished::Key(not_kept()), None),
        unfinished(Unfinished::File(io()), Some(not_kept())),
    ]
}

#[tokio::test]
async fn the_words_of_each_refusal() {
    let (mut refusals, mut texts) = refusals_of_runs().await;
    let calls = refusals
        .iter()
        .filter(|refused| matches!(refused, AttachRefused::Call(_)))
        .count();
    assert_eq!(calls, 6, "{refusals:?}");
    refusals.extend(one_of_each());
    for refused in refusals {
        let words = refused.to_string();
        assert!(!words.is_empty());
        texts.extend([words, format!("{refused:?}")]);
        let answer = Answer::of(&Err(refused));
        texts.extend([answer.to_string(), format!("{answer:?}")]);
    }
    let hex: String = RFC_8032_SECRET.iter().map(|b| format!("{b:02x}")).collect();
    let secrets = [
        attach_code("acct-1"),
        attach_code("acct-2"),
        ATTACH_SECRET[..42].to_string(),
        SIGN_IN_SECRET.to_string(),
        hex.to_uppercase(),
        hex,
        STANDARD.encode(RFC_8032_SECRET),
        URL_SAFE_NO_PAD.encode(RFC_8032_SECRET),
        format!("{RFC_8032_SECRET:?}"),
    ];
    for text in texts {
        for secret in &secrets {
            assert!(!text.contains(secret), "{text} holds a secret");
        }
    }
}

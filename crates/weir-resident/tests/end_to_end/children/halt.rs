//! A call run to its end ends at its limit or its caller's halt, in a
//! resident, in a process with no runtime and in the kit's scripted fake,
//! and each halt is set only once its call has begun (resident-children,
//! a-test-halts-a-call-only-once-the-call-has-begun).

use std::future::{poll_fn, Future};
use std::path::Path;
use std::pin::pin;
use std::process::Command;
use std::task::Poll;
use std::time::Duration;

use weir_resident::children::{Call, Direct, Ended, Halt, Run, Stopped};
use weir_resident::kit::{self, Answer};

use crate::support::{appears, holder, one_child, pause, records, runs};

/// The call of `sleep 600` with a limit of 5 seconds.
fn sleeper() -> Call {
    let mut sleep = Command::new("sleep");
    sleep.arg("600");
    Call::new("sleeper", sleep, Duration::from_secs(5))
}

/// The call of `sh`, which prints `begun`, makes the file `begun` and
/// sleeps.
fn begins(begun: &Path) -> Call {
    let mut sh = Command::new("sh");
    sh.args(["-c", "echo begun; : > \"$0\"; exec sleep 600"])
        .arg(begun);
    Call::new("sh", sh, kit::LIMIT)
}

/// The call of `touch`, which makes the file `ran`.
fn touches(ran: &Path) -> Call {
    let mut touch = Command::new("touch");
    touch.arg(ran);
    Call::new("touch", touch, Duration::from_secs(5))
}

/// Whether `call` waits once it is polled.
async fn waits(call: std::pin::Pin<&mut impl Future>) -> bool {
    let mut call = call;
    poll_fn(|cx| Poll::Ready(call.as_mut().poll(cx).is_pending())).await
}

/// Asserts that no process ran for the call that `ended`, which `stopped`
/// stopped.
fn assert_unrun(ended: &Ended, stopped: Stopped) {
    assert_eq!(ended.stopped, Some(stopped), "{ended:?}");
    assert_eq!(ended.status, None, "{ended:?}");
}

#[test]
fn a_child_that_runs_past_its_limit() {
    kit::run(one_child(), |kit| async move {
        let children = kit.children().await;
        let mut count = children.count();
        let halt = Halt::default();
        let passes = async {
            count.wait_for(|count| *count == 1).await.unwrap();
            tokio::time::advance(Duration::from_secs(5)).await;
        };
        let (ended, ()) = tokio::join!(children.output(sleeper(), &halt), passes);
        let ended = ended.unwrap();
        assert_eq!(ended.stopped, Some(Stopped::AtLimit), "{ended:?}");
        assert!(ended.status.is_some(), "{ended:?}");
        assert!(records(children.folder()).is_empty());
    });
}

#[test]
fn a_call_that_finds_no_place_within_its_limit() {
    kit::run(one_child(), |kit| async move {
        let children = kit.children().await;
        let mut first = holder(&children).await;
        let (ran, halt) = (kit.state().join("ran"), Halt::default());
        let mut second = pin!(children.output(touches(&ran), &halt));
        assert!(
            waits(second.as_mut()).await,
            "the second call found a place"
        );
        tokio::time::advance(Duration::from_secs(5)).await;
        assert_unrun(&second.await.unwrap(), Stopped::AtLimit);
        assert!(!ran.exists(), "the second call's program ran");
        assert!(runs(first.pid()), "the first child was ended");
        first.end().await.unwrap();
    });
}

#[test]
fn a_halt_during_a_residents_call() {
    kit::run(one_child(), |kit| async move {
        let children = kit.children().await;
        let (begun, halt) = (kit.state().join("begun"), Halt::default());
        let call = {
            let (children, call, halt) = (children.clone(), begins(&begun), halt.clone());
            kit.tasks()
                .core(move |_| Run::output(&children, call, &halt).unwrap())
        };
        let halts = async {
            while !begun.exists() {
                pause().await;
            }
            halt.halt();
        };
        let (ended, ()) = tokio::join!(call, halts);
        assert_eq!(ended.stopped, Some(Stopped::Halted), "{ended:?}");
        assert!(ended.status.is_some(), "{ended:?}");
        assert_eq!(ended.stdout, b"begun\n");
        assert!(records(children.folder()).is_empty());
    });
}

#[test]
fn a_halt_during_a_call_of_a_process_with_no_runtime() {
    kit::run(one_child(), |kit| async move {
        let state = kit.state().to_path_buf();
        let (ended, left) = kit
            .tasks()
            .core(move |_| {
                let direct = Direct::new(&state).unwrap();
                let (begun, halt) = (state.join("begun"), Halt::default());
                let ended = std::thread::scope(|threads| {
                    threads.spawn(|| {
                        assert!(appears(&begun), "the call never began");
                        halt.halt();
                    });
                    direct.output(begins(&begun), &halt).unwrap()
                });
                (ended, records(direct.folder()))
            })
            .await;
        assert_eq!(ended.stopped, Some(Stopped::Halted), "{ended:?}");
        assert!(ended.status.is_some(), "{ended:?}");
        assert!(left.is_empty(), "{left:?}");
    });
}

#[test]
fn a_halt_during_the_wait_for_a_place() {
    kit::run(one_child(), |kit| async move {
        let children = kit.children().await;
        let mut first = holder(&children).await;
        let (ran, halt) = (kit.state().join("ran"), Halt::default());
        let mut second = pin!(children.output(touches(&ran), &halt));
        assert!(
            waits(second.as_mut()).await,
            "the second call found a place"
        );
        halt.halt();
        assert_unrun(&second.await.unwrap(), Stopped::Halted);
        assert!(!ran.exists(), "the second call's program ran");
        assert_eq!(kit.clock().elapsed(), Duration::ZERO);
        first.end().await.unwrap();
    });
}

#[test]
fn a_call_begun_with_its_halt_set() {
    kit::run(one_child(), |kit| async move {
        let children = kit.children().await;
        let scripted = kit.scripted();
        let ran = kit.state().join("ran");
        scripted.script("touch", &[&ran.display().to_string()], Answer::code(0));
        let (state, touched, fake) = (kit.state().to_path_buf(), ran.clone(), scripted.clone());
        let each = kit
            .tasks()
            .core(move |_| {
                let halt = Halt::default();
                halt.halt();
                let direct = Direct::new(&state).unwrap();
                let forms: [&dyn Run; 3] = [&children, &direct, &fake];
                forms.map(|form| form.output(touches(&touched), &halt).unwrap())
            })
            .await;
        for ended in &each {
            assert_unrun(ended, Stopped::Halted);
        }
        assert!(!ran.exists(), "a call's program ran");
        assert!(scripted.calls().is_empty(), "{:?}", scripted.calls());
    });
}

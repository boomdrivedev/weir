//! `weir conform`'s command line, run as a unit: a command that names no
//! host, and a pack that is not there
//! (weir-conform-holds-a-host-through-one-seam).

use super::common::weir;

#[test]
fn no_host_command() {
    for args in [
        &["conform"][..],
        &["conform", "--pack"],
        &["conform", "--pack", "pack"],
    ] {
        let output = weir(args);
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.contains("weir conform [--pack <dir>] <host command> [<arg>...]"),
            "{stderr}"
        );
        assert!(output.stdout.is_empty());
    }
}

#[test]
fn a_pack_that_is_not_there() {
    let output = weir(&["conform", "--pack", "/nonexistent/pack", "true"]);
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.starts_with("weir conform: the pack's"), "{stderr}");
}

/// The first step of the embedded pack's first host case, as conform
/// reads it.
fn a_step() -> weir_pack::Step {
    let case = weir_pack::Pack::embedded()
        .cases(weir_pack::Shape::Host)
        .into_iter()
        .next()
        .expect("a host case");
    let case = weir_pack::read_host_case(&case).expect("the case reads");
    case.steps.into_iter().next().expect("a step")
}

#[test]
fn a_steps_words_name_the_step() {
    let step = a_step();
    let no_report = Err("the host exited 1 and printed no report, saying nothing".to_string());
    assert_eq!(
        crate::conform::step_says(3, &step.expected, no_report),
        Err("step 3: the host exited 1 and printed no report, saying nothing".to_string())
    );
    let differences = crate::conform::step_says(2, &step.expected, Ok("not a report".into()))
        .expect("a report read");
    assert!(!differences.is_empty());
    for difference in &differences {
        assert!(difference.starts_with("step 2: "), "{difference}");
    }
}

#[test]
fn a_host_that_printed_no_report_is_named_by_how_it_ended() {
    let report = r#"{"format":"weir-report/1"}"#;
    let printed = format!("talk before the report\n{report}\n\n");
    assert_eq!(
        crate::conform::last_report(printed.as_bytes(), b"", Some(0)),
        Ok(report.to_string())
    );
    assert_eq!(
        crate::conform::last_report(b" \n", b"pack-host: no report\n\n", Some(1)),
        Err("the host exited 1 and printed no report, saying `pack-host: no report`".into())
    );
    assert_eq!(
        crate::conform::last_report(b"", b"", None),
        Err("the host was ended by a signal and printed no report, saying nothing".into())
    );
}

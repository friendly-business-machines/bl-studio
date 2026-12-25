use super::*;
fn answers(items: &[(&str, &str)]) -> Answers {
    let mut a = Answers::new();
    for (key, value) in items {
        let (node, port) = key.split_once('.').unwrap();
        a.entry(node.into())
            .or_default()
            .insert(port.into(), value.to_string());
    }
    a
}
#[test]
fn auto_route_and_manual_response_on_both_pins() {
    for rev in Revision::SUPPORTED {
        let mut p = Project::example();
        p.files[4].text = rev.pin(&p.files[4].text);
        let run = |a: &Answers| preview(&p, 0, "order_approval", a).unwrap();
        let mut a = answers(&[
            ("order_received.amount", "1500"),
            ("order_received.priority", "false"),
        ]);
        let form = run(&Answers::new()).request.unwrap();
        assert_eq!(form.fields[0].key, "amount");
        assert_eq!(form.fields[1].choices, ["false", "true"]);
        let paused = run(&a);
        assert_eq!(paused.request.unwrap().node, "manual_review");
        a.insert(
            "manual_review".into(),
            [("approved".into(), "false".into())].into(),
        );
        let done = run(&a);
        assert_eq!(done.outcome, "Completed");
        assert_eq!(done.steps.last().unwrap().inputs[0].1, "false");
        a.get_mut("order_received")
            .unwrap()
            .insert("priority".into(), "true".into());
        let other = run(&a);
        assert_eq!(other.steps[3].node, "auto_approve");
        assert_eq!(other.steps[4].inputs[0].1, "true");
    }
}
#[test]
fn records_enums_and_decision_tables() {
    let p = Project::example();
    let run = preview(
        &p,
        3,
        "approve",
        &answers(&[
            ("start.input.total", "2000"),
            ("start.input.blocked", "false"),
        ]),
    )
    .unwrap();
    assert_eq!(run.steps[2].inputs[0].1, "Decision.review");
    for (amount, price) in [("100", "2"), ("100.0001", "5")] {
        let run = preview(&p, 2, "quote", &answers(&[("start.amount", amount)])).unwrap();
        assert_eq!(run.steps[2].inputs[0].1, price);
    }
}
#[test]
fn validates_input_and_reads_unsaved_edits() {
    let mut p = Project::example();
    assert!(
        preview(&p, 2, "quote", &answers(&[("start.amount", "no")]))
            .unwrap_err()
            .contains("amount")
    );
    p.files[2].text = p.files[2].text.replace("default 2", "default 17");
    let run = preview(&p, 2, "quote", &answers(&[("start.amount", "0")])).unwrap();
    assert_eq!(run.steps[2].inputs[0].1, "17");
    p.files[2].text.push_str(" broken {");
    assert!(preview(&p, 2, "quote", &Answers::new()).is_err());
}
#[test]
fn no_start_fields_and_manual_prompt() {
    let p = Project::example();
    let a = Answers::from([("start".into(), Default::default())]);
    let trace = preview(&p, 1, "approval", &a).unwrap();
    assert_eq!(trace.request.unwrap().prompt, "Approve this order?");
}

#[test]
fn split_declarations_and_starting_without_ports() {
    let mut p = Project::example();
    let at = p.files[1].text.find("process approval").unwrap();
    let process = p.files[1].text.split_off(at);
    p.files.push(crate::model::File {
        path: "flow.bl".into(),
        text: format!("namespace manual;\nversion \"1.0\";\n{process}"),
    });
    let mut a = answers(&[("review.approved", "true")]);
    a.insert("start".into(), Default::default());
    let trace = preview(&p, 5, "approval", &a).unwrap();
    assert_eq!(trace.steps.last().unwrap().inputs[0].1, "true");
}

#[test]
fn timers_are_skipped_and_process_selection_is_respected() {
    let mut p = Project::example();
    p.files[0].text = r#"namespace timers;
version "1.0";
start_event begin {}
pause_for coffee { duration "5s"; }
end_event finish {}
process no_wait { flow begin -> finish; }
process with_wait {
   flow begin -> coffee;
   flow coffee -> finish;
}
"#
    .into();
    let a = Answers::from([("begin".into(), Default::default())]);
    let trace = preview(&p, 0, "with_wait", &a).unwrap();
    assert_eq!(trace.steps[1].node, "coffee");
    assert_eq!(trace.steps[1].notes, ["Skipped a 5s wait"]);
    assert_eq!(preview(&p, 0, "no_wait", &a).unwrap().steps.len(), 2);
}

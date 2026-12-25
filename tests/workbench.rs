//! Acceptance examples spanning several OpenSpec capabilities.
use bl_studio::{
    agent::Proposal,
    model::Project,
    protocol::Edit,
    revision::Revision,
    simulation::{Answers, preview},
};
use std::io::{Cursor, Read};

#[test]
fn accepted_policy_change_drives_simulation_and_zip_before_save() {
    let original = Project::example();
    let file = original
        .files
        .iter()
        .position(|f| f.path == "processes/order_approval.bl")
        .unwrap();
    let path = &original.files[file].path;
    let input = Answers::from([(
        "order_received".into(),
        [
            ("amount".into(), "5000".into()),
            ("priority".into(), "true".into()),
        ]
        .into(),
    )]);
    let run = |project: &Project| preview(project, file, "order_approval", &input).unwrap();
    let proposal = Proposal::new(
        original.clone(),
        vec![Edit {
            path: path.clone(),
            find: "amount > 1000 and not priority".into(),
            replace: "amount > 1000".into(),
        }],
    )
    .unwrap();

    assert!(proposal.errors.is_empty());
    assert!(
        run(&original)
            .steps
            .iter()
            .any(|s| s.node == "auto_approve")
    );
    let draft = proposal.apply(&original).unwrap();
    assert_eq!(run(&draft).request.unwrap().node, "manual_review");
    assert!(run(&original).request.is_none());

    let mut zip = zip::ZipArchive::new(Cursor::new(draft.archive().unwrap())).unwrap();
    let mut source = String::new();
    zip.by_name(path)
        .unwrap()
        .read_to_string(&mut source)
        .unwrap();
    assert_eq!(source, draft.files[file].text);
    assert!(source.contains("expression amount > 1000;"));
}

#[test]
fn revision_window_rejects_ambiguous_or_unsupported_manifests() {
    let mut project = Project::example();
    project.files.retain(|file| file.path != "blkit.toml");
    assert_eq!(project.revision().unwrap(), Revision::Current);
    assert!(project.problems().is_empty());

    let manifest = include_str!("../examples/blkit.toml");
    assert_eq!(Revision::resolve(manifest).unwrap(), Revision::Current);
    let previous = Revision::Previous.pin(manifest);
    assert_eq!(Revision::resolve(&previous).unwrap(), Revision::Previous);
    let switched = Revision::Current.pin(&previous);
    assert_eq!(Revision::resolve(&switched).unwrap(), Revision::Current);
    assert_eq!(switched.matches(Revision::PREFIX).count(), 1);
    for invalid in [
        manifest.replace("0.1.0", "9.9.9"),
        format!("{}unknown\n{manifest}", Revision::PREFIX),
        format!(
            "{}{}\n{previous}",
            Revision::PREFIX,
            Revision::Previous.short()
        ),
    ] {
        assert!(Revision::resolve(&invalid).is_err());
    }
}

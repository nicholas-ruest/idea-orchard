use automerge::{AutoCommit, ReadDoc, ROOT};
use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use bmssp_rust::SimpleBMSSP;
use ruvector_e_means::{fit, Config};

use crate::{
    analyze, mutate, restore, revision, seed_project, snapshot, validate, Ancestry, Command,
    OrchardError,
};

#[test]
fn seed_is_valid_and_deterministic() {
    let project = seed_project();
    let first = analyze(&project).expect("seed analysis");
    let second = analyze(&project).expect("repeat analysis");
    assert_eq!(first, second);
    assert!(first.effective_families > 0.0);
}

#[test]
fn snapshot_round_trip_and_corruption_rejection() {
    let project = seed_project();
    let encoded = snapshot(&project).expect("snapshot");
    let restored = restore(&encoded).expect("restore");
    assert_eq!(snapshot(&restored).expect("resnapshot"), encoded);
    let mut bytes = BASE64.decode(encoded).expect("decode");
    let index = bytes.len() / 2;
    bytes[index] ^= 0x55;
    assert!(restore(&BASE64.encode(bytes)).is_err());
}

#[test]
fn staged_invalid_mutation_preserves_prior_snapshot() {
    let original = snapshot(&seed_project()).expect("snapshot");
    let result = mutate(
        &original,
        Command::SelectIdea {
            idea_id: "missing-idea".to_owned(),
        },
    );
    assert!(result.is_err());
    assert_eq!(
        snapshot(&restore(&original).expect("restore")).expect("snapshot"),
        original
    );
}

#[test]
fn petgraph_rejects_ancestry_cycle() {
    let mut project = seed_project();
    project.ancestry.push(Ancestry {
        parent_idea_id: "idea-flavor-trail".to_owned(),
        child_idea_id: "idea-tasting-map".to_owned(),
    });
    assert!(
        matches!(validate(&project), Err(OrchardError::Invalid(message)) if message.contains("acyclic"))
    );
}

#[test]
fn ruvector_rejects_bad_dimensions() {
    let config = Config {
        clusters: 1,
        ..Config::default()
    };
    assert!(fit(&[0.0, 1.0, 2.0], 2, &config).is_err());
    assert!(fit(&[0.0, f32::NAN], 2, &config).is_err());
}

#[test]
fn bmssp_returns_reachable_and_unreachable_routes() {
    let mut solver = SimpleBMSSP::new(3);
    solver.add_edge(0, 1, 2.0);
    solver.compute(0);
    assert_eq!(solver.get_path(1), Some(vec![0, 1]));
    assert_eq!(solver.get_path(2), None);
    assert!(solver
        .compute(99)
        .iter()
        .all(|distance| distance.is_infinite()));
}

#[test]
fn automerge_rejects_garbage() {
    assert!(AutoCommit::load(b"not-an-automerge-document").is_err());
}

#[test]
fn product_history_is_structured_and_replay_is_deterministic() {
    let original = snapshot(&seed_project()).expect("snapshot");
    let original_revision = revision(&original).expect("original revision");
    let command = Command::SelectIdea {
        idea_id: "idea-chef-radio".to_owned(),
    };
    let first = mutate(&original, command.clone()).expect("first replay");
    let second = mutate(&original, command).expect("second replay");
    assert_eq!(first.snapshot, second.snapshot);
    assert!(first.revision.automerge_changes > original_revision.automerge_changes);
    assert_ne!(first.revision.heads, original_revision.heads);
    assert_eq!(restore(&original).expect("old snapshot").history.len(), 1);
    assert_eq!(first.project.history, second.project.history);
    assert_eq!(
        first.project.history.last().expect("history").action,
        "select-idea"
    );

    let bytes = BASE64.decode(&first.snapshot).expect("decode");
    let doc = AutoCommit::load(&bytes).expect("automerge document");
    let (_, history_id) = doc
        .get(ROOT, "history")
        .expect("history read")
        .expect("structured history");
    assert_eq!(doc.length(&history_id), first.project.history.len());

    let next = mutate(
        &first.snapshot,
        Command::SelectIdea {
            idea_id: "idea-tide-table".to_owned(),
        },
    )
    .expect("next mutation");
    assert!(next.revision.automerge_changes > first.revision.automerge_changes);
    assert_eq!(next.revision.decision_records, 3);
}

#[test]
fn command_hash_is_lowercase_hex_and_bound_to_canonical_command() {
    let mut project = seed_project();
    project.history[0].command_hash.make_ascii_uppercase();
    assert!(validate(&project).is_err());
    let mut project = seed_project();
    project.history[0].command_json.push(' ');
    assert!(validate(&project).is_err());
}

#[test]
fn derived_schema_binds_source_content_hash_name_and_type() {
    let schema = serde_json::to_value(schemars::schema_for!(crate::Source)).expect("schema");
    let properties = schema["properties"].as_object().expect("source properties");
    assert_eq!(properties["contentHash"]["type"], "string");
    assert!(!properties.contains_key("commandHash"));
}

#[test]
fn renewal_route_crosses_multiple_typed_topology_nodes() {
    let analysis = analyze(&seed_project()).expect("analysis");
    assert!(analysis.renewal_path.len() >= 4);
    assert!(analysis
        .renewal_path
        .iter()
        .any(|node| node.starts_with("category:")));
    assert!(analysis.renewal_cost.is_some());
}

#[test]
fn renewal_route_abstains_when_every_reservoir_is_used_then_recovers() {
    let mut project = seed_project();
    let every_source = project
        .sources
        .iter()
        .map(|source| source.id.clone())
        .collect::<Vec<_>>();
    let selected = project
        .ideas
        .iter_mut()
        .find(|idea| idea.id == project.selected_idea_id)
        .expect("selected idea");
    selected.source_ids = every_source;

    let abstained = analyze(&project).expect("all reservoirs used");
    assert!(abstained.renewal_path.is_empty());
    assert!(abstained.renewal_target.is_none());
    assert!(abstained.renewal_cost.is_none());

    project
        .ideas
        .iter_mut()
        .find(|idea| idea.id == project.selected_idea_id)
        .expect("selected idea")
        .source_ids = vec![project.sources[0].id.clone()];
    let recovered = analyze(&project).expect("route recovered");
    assert!(recovered.renewal_path.len() >= 4);
    assert!(recovered.renewal_target.is_some());
    assert!(recovered.renewal_cost.is_some());
}

#[test]
fn invalid_topology_and_tampered_source_hash_are_rejected_then_recoverable() {
    let mut project = seed_project();
    project.sources[0].category = "social".to_owned();
    project.sources[0].content_hash = crate::source_content_hash(&project.sources[0]);
    assert!(validate(&project).is_err());
    project.sources[0].category = "customer".to_owned();
    project.sources[0].content_hash = crate::source_content_hash(&project.sources[0]);
    assert!(validate(&project).is_ok());
    project.sources[0].label.push('!');
    assert!(validate(&project).is_err());
}

#[test]
fn valid_empty_orchard_is_intentionally_impossible() {
    let mut project = seed_project();
    project.ideas.clear();
    assert!(
        matches!(validate(&project), Err(OrchardError::Invalid(message)) if message.contains("ideas must contain"))
    );
}

#[test]
fn blake3_receipt_detects_payload_change() {
    assert_ne!(blake3::hash(b"orchard"), blake3::hash(b"orchards"));
}

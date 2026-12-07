use automerge::{transaction::Transactable, AutoCommit, ReadDoc, ROOT};
use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use bmssp_rust::SimpleBMSSP;
use ruvector_e_means::{fit, Config};

use crate::{
    analyze, mutate, restore, seed_project, snapshot, validate, Ancestry, Command, OrchardError,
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
fn automerge_merges_independent_fields_and_rejects_garbage() {
    let mut base = AutoCommit::new();
    base.put(ROOT, "name", "orchard").expect("base put");
    let mut left = base.fork();
    let mut right = base.fork();
    left.put(ROOT, "left", "customer").expect("left put");
    right.put(ROOT, "right", "craft").expect("right put");
    left.merge(&mut right).expect("merge");
    assert!(left.get(ROOT, "left").expect("get").is_some());
    assert!(left.get(ROOT, "right").expect("get").is_some());
    assert!(AutoCommit::load(b"not-an-automerge-document").is_err());
}

#[test]
fn blake3_receipt_detects_payload_change() {
    assert_ne!(blake3::hash(b"orchard"), blake3::hash(b"orchards"));
}

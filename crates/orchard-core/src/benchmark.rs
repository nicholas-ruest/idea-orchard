//! Preregistered calibration and disjoint held-out fixtures.

use crate::{analyze, seed_project, Ancestry, Project};
use serde::Serialize;

const CALIBRATION: [(&str, u64, bool, &str); 12] = [
    (
        "cal-broad-tide",
        1101,
        false,
        "tide light|chef oral history|vendor skill exchange",
    ),
    (
        "cal-broad-weather",
        1102,
        false,
        "weather instrument|bread archive|boat repair",
    ),
    (
        "cal-broad-sound",
        1103,
        false,
        "dock soundscape|seed library|night navigation",
    ),
    (
        "cal-broad-care",
        1104,
        false,
        "childcare table|net mending|salt garden",
    ),
    (
        "cal-copy-map",
        1201,
        true,
        "harbor map|dock trail|market route",
    ),
    (
        "cal-copy-pass",
        1202,
        true,
        "vendor pass|stall passport|maker stamp",
    ),
    (
        "cal-copy-taste",
        1203,
        true,
        "tasting walk|sample route|flavor trail",
    ),
    (
        "cal-copy-radio",
        1204,
        true,
        "chef radio|cook broadcast|food station",
    ),
    (
        "cal-lineage-map",
        1301,
        true,
        "map child one|map child two|map child three",
    ),
    (
        "cal-lineage-pass",
        1302,
        true,
        "pass child one|pass child two|pass child three",
    ),
    (
        "cal-lineage-story",
        1303,
        true,
        "story child one|story child two|story child three",
    ),
    (
        "cal-lineage-table",
        1304,
        true,
        "table child one|table child two|table child three",
    ),
];

const HELD_OUT: [(&str, u64, bool, &str); 24] = [
    (
        "eval-broad-lantern",
        2101,
        false,
        "lantern repair|tide choreography|recipe voicemail",
    ),
    (
        "eval-broad-ferry",
        2102,
        false,
        "ferry classroom|mussel nursery|weather letters",
    ),
    (
        "eval-broad-loom",
        2103,
        false,
        "rope loom|fog cinema|kitchen commons",
    ),
    (
        "eval-broad-bell",
        2104,
        false,
        "harbor bell|soil exchange|memory booth",
    ),
    (
        "eval-broad-sail",
        2105,
        false,
        "sail patch|fish census|night bakery",
    ),
    (
        "eval-broad-ink",
        2106,
        false,
        "squid ink|dock dance|tool lending",
    ),
    (
        "eval-broad-storm",
        2107,
        false,
        "storm archive|chef relay|floating garden",
    ),
    (
        "eval-broad-glass",
        2108,
        false,
        "sea glass|market lullaby|boat clinic",
    ),
    (
        "eval-copy-one",
        2201,
        true,
        "quay quest|dock journey|harbor trail",
    ),
    (
        "eval-copy-two",
        2202,
        true,
        "stamp card|maker passport|vendor pass",
    ),
    (
        "eval-copy-three",
        2203,
        true,
        "bite route|taste walk|sample trail",
    ),
    (
        "eval-copy-four",
        2204,
        true,
        "cook radio|chef broadcast|kitchen station",
    ),
    (
        "eval-copy-five",
        2205,
        true,
        "market map|stall route|vendor trail",
    ),
    (
        "eval-copy-six",
        2206,
        true,
        "token book|stamp booklet|reward passport",
    ),
    (
        "eval-copy-seven",
        2207,
        true,
        "flavor path|sample map|tasting route",
    ),
    (
        "eval-copy-eight",
        2208,
        true,
        "food signal|cook channel|chef radio",
    ),
    (
        "eval-lineage-one",
        2301,
        true,
        "route branch a|route branch b|route branch c",
    ),
    (
        "eval-lineage-two",
        2302,
        true,
        "pass branch a|pass branch b|pass branch c",
    ),
    (
        "eval-lineage-three",
        2303,
        true,
        "radio branch a|radio branch b|radio branch c",
    ),
    (
        "eval-lineage-four",
        2304,
        true,
        "table branch a|table branch b|table branch c",
    ),
    (
        "eval-lineage-five",
        2305,
        true,
        "walk branch a|walk branch b|walk branch c",
    ),
    (
        "eval-lineage-six",
        2306,
        true,
        "map branch a|map branch b|map branch c",
    ),
    (
        "eval-lineage-seven",
        2307,
        true,
        "story branch a|story branch b|story branch c",
    ),
    (
        "eval-lineage-eight",
        2308,
        true,
        "trail branch a|trail branch b|trail branch c",
    ),
];

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BenchmarkReport {
    pub fixture_set: &'static str,
    pub cases: usize,
    pub feature_dimensions: usize,
    pub cluster_cap: usize,
    pub model_seed: u64,
    pub renewal_trigger: f64,
    pub fixtures: Vec<FixtureEvidence>,
    pub baseline_f1: f64,
    pub candidate_f1: f64,
    pub f1_gain: f64,
    pub broad_false_positive_rate: f64,
    pub threshold_passed: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FixtureEvidence {
    pub id: &'static str,
    pub seed: u64,
    pub expected_collapse: bool,
    pub content_digest: String,
}

#[derive(Default)]
struct Counts {
    tp: usize,
    fp: usize,
    fn_: usize,
}
impl Counts {
    fn record(&mut self, expected: bool, predicted: bool) {
        match (expected, predicted) {
            (true, true) => self.tp += 1,
            (false, true) => self.fp += 1,
            (true, false) => self.fn_ += 1,
            (false, false) => {}
        }
    }
    fn f1(&self) -> f64 {
        let d = 2 * self.tp + self.fp + self.fn_;
        if d == 0 {
            1.0
        } else {
            2.0 * self.tp as f64 / d as f64
        }
    }
}

pub fn calibration_report() -> BenchmarkReport {
    evaluate("calibration-v1", &CALIBRATION)
}
pub fn held_out_report() -> BenchmarkReport {
    evaluate("held-out-v1", &HELD_OUT)
}

fn evaluate(
    name: &'static str,
    fixtures: &[(&'static str, u64, bool, &'static str)],
) -> BenchmarkReport {
    let mut baseline = Counts::default();
    let mut candidate = Counts::default();
    let mut broad = 0;
    let mut broad_fp = 0;
    let mut evidence = Vec::new();
    for &(id, seed, expected, content) in fixtures {
        let analysis = analyze(&fixture(id, seed, expected, content)).expect("benchmark fixture");
        baseline.record(expected, analysis.baseline_unique_titles < 2);
        candidate.record(expected, analysis.renewal_required);
        if !expected {
            broad += 1;
            broad_fp += usize::from(analysis.renewal_required);
        }
        evidence.push(FixtureEvidence {
            id,
            seed,
            expected_collapse: expected,
            content_digest: blake3::hash(content.as_bytes()).to_hex().to_string(),
        });
    }
    let baseline_f1 = baseline.f1();
    let candidate_f1 = candidate.f1();
    let false_positive_rate = broad_fp as f64 / broad as f64;
    let passed =
        candidate_f1 >= 0.85 && candidate_f1 - baseline_f1 >= 0.25 && false_positive_rate <= 0.10;
    BenchmarkReport {
        fixture_set: name,
        cases: fixtures.len(),
        feature_dimensions: crate::engine::FEATURE_DIMENSIONS,
        cluster_cap: crate::engine::CLUSTER_CAP,
        model_seed: crate::engine::MODEL_SEED,
        renewal_trigger: crate::engine::RENEWAL_TRIGGER,
        fixtures: evidence,
        baseline_f1,
        candidate_f1,
        f1_gain: candidate_f1 - baseline_f1,
        broad_false_positive_rate: false_positive_rate,
        threshold_passed: passed,
    }
}

fn fixture(id: &str, seed: u64, collapse: bool, content: &str) -> Project {
    let mut project = seed_project();
    project.name = id.to_owned();
    project.ideas.truncate(3);
    project.sources.truncate(3);
    project.ancestry.clear();
    project.selected_idea_id = project.ideas[0].id.clone();
    let labels: Vec<_> = content.split('|').collect();
    for (index, idea) in project.ideas.iter_mut().enumerate() {
        idea.title = format!("{} {seed}", labels[index]);
        idea.body = format!(
            "Explicit fixture {id} seed {seed} variant {index}: {}.",
            labels[index]
        );
        idea.source_ids = if collapse {
            vec![project.sources[0].id.clone()]
        } else {
            vec![project.sources[index].id.clone()]
        };
    }
    if id.contains("lineage") {
        project.ancestry = vec![
            Ancestry {
                parent_idea_id: project.ideas[0].id.clone(),
                child_idea_id: project.ideas[1].id.clone(),
            },
            Ancestry {
                parent_idea_id: project.ideas[1].id.clone(),
                child_idea_id: project.ideas[2].id.clone(),
            },
        ];
    }
    project
}

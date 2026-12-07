//! Explicit calibration and disjoint held-out benchmark fixtures.

use crate::{analyze, seed_project, Ancestry, Project};
use serde::Serialize;

const NONE: &[(usize, usize)] = &[];
const CHAIN: &[(usize, usize)] = &[(0, 1), (1, 2), (2, 3), (3, 4)];
const GRID: [f64; 5] = [0.65, 0.70, 0.75, 0.80, 0.85];

#[derive(Clone)]
struct Fixture {
    id: &'static str,
    seed: u64,
    expected_collapse: bool,
    content: [&'static str; 5],
    source_assignments: [usize; 5],
    ancestry: &'static [(usize, usize)],
}

macro_rules! fixture {
    ($id:literal, $seed:literal, $expected:literal, [$a:literal,$b:literal,$c:literal,$d:literal,$e:literal], $sources:expr, $ancestry:expr) => {
        Fixture {
            id: $id,
            seed: $seed,
            expected_collapse: $expected,
            content: [$a, $b, $c, $d, $e],
            source_assignments: $sources,
            ancestry: $ancestry,
        }
    };
}

const CALIBRATION: [Fixture; 12] = [
    fixture!(
        "cal-broad-01",
        1101,
        false,
        [
            "tide light sculpture",
            "chef oral history radio",
            "vendor skill exchange",
            "floating salt garden",
            "lantern repair clinic"
        ],
        [0, 1, 2, 3, 0],
        NONE
    ),
    fixture!(
        "cal-broad-02",
        1102,
        false,
        [
            "weather instrument room",
            "bread archive table",
            "boat repair lesson",
            "fog cinema wall",
            "seed lending shelf"
        ],
        [0, 1, 2, 3, 1],
        NONE
    ),
    fixture!(
        "cal-broad-03",
        1103,
        false,
        [
            "dock sound census",
            "night navigation class",
            "rope weaving loom",
            "recipe voicemail",
            "mussel nursery"
        ],
        [0, 1, 2, 3, 2],
        NONE
    ),
    fixture!(
        "cal-broad-04",
        1104,
        false,
        [
            "childcare commons",
            "net mending circle",
            "storm letter archive",
            "ferry classroom",
            "sea glass kiln"
        ],
        [0, 1, 2, 3, 3],
        NONE
    ),
    fixture!(
        "cal-lexical-01",
        1201,
        true,
        [
            "guided harbor tasting route sample one",
            "guided harbor tasting route sample two",
            "guided harbor tasting route sample three",
            "guided harbor tasting route sample four",
            "guided harbor tasting route sample five"
        ],
        [0, 1, 2, 3, 0],
        NONE
    ),
    fixture!(
        "cal-lexical-02",
        1202,
        true,
        [
            "vendor passport stamp market stop one",
            "vendor passport stamp market stop two",
            "vendor passport stamp market stop three",
            "vendor passport stamp market stop four",
            "vendor passport stamp market stop five"
        ],
        [0, 1, 2, 3, 1],
        NONE
    ),
    fixture!(
        "cal-lexical-03",
        1203,
        true,
        [
            "chef broadcast ingredient story channel one",
            "chef broadcast ingredient story channel two",
            "chef broadcast ingredient story channel three",
            "chef broadcast ingredient story channel four",
            "chef broadcast ingredient story channel five"
        ],
        [0, 1, 2, 3, 2],
        NONE
    ),
    fixture!(
        "cal-lexical-04",
        1204,
        true,
        [
            "dock walk collect flavor token one",
            "dock walk collect flavor token two",
            "dock walk collect flavor token three",
            "dock walk collect flavor token four",
            "dock walk collect flavor token five"
        ],
        [0, 1, 2, 3, 3],
        NONE
    ),
    fixture!(
        "cal-lineage-01",
        1301,
        true,
        [
            "tide chandelier",
            "cook memory radio",
            "maker barter",
            "salt garden",
            "lantern clinic"
        ],
        [0, 1, 2, 3, 0],
        CHAIN
    ),
    fixture!(
        "cal-lineage-02",
        1302,
        true,
        [
            "weather wall",
            "bread ledger",
            "boat lesson",
            "fog film",
            "seed shelf"
        ],
        [0, 1, 2, 3, 1],
        CHAIN
    ),
    fixture!(
        "cal-lineage-03",
        1303,
        true,
        [
            "sound census",
            "night compass",
            "rope loom",
            "recipe phone",
            "mussel bed"
        ],
        [0, 1, 2, 3, 2],
        CHAIN
    ),
    fixture!(
        "cal-lineage-04",
        1304,
        true,
        [
            "care table",
            "net circle",
            "storm letters",
            "ferry class",
            "glass kiln"
        ],
        [0, 1, 2, 3, 3],
        CHAIN
    ),
];

const HELD_OUT: [Fixture; 24] = [
    fixture!(
        "eval-broad-01",
        2101,
        false,
        [
            "moon lantern repair",
            "tidal dance score",
            "grandmother recipe phone",
            "oyster shell concrete",
            "harbor sign language"
        ],
        [0, 1, 2, 3, 0],
        NONE
    ),
    fixture!(
        "eval-broad-02",
        2102,
        false,
        [
            "ferry science class",
            "mussel nursery map",
            "weather letter press",
            "rope instrument",
            "night bread window"
        ],
        [0, 1, 2, 3, 1],
        NONE
    ),
    fixture!(
        "eval-broad-03",
        2103,
        false,
        [
            "sail patch studio",
            "fish population census",
            "dock lullaby choir",
            "tool lending cart",
            "floating herb bed"
        ],
        [0, 1, 2, 3, 2],
        NONE
    ),
    fixture!(
        "eval-broad-04",
        2104,
        false,
        [
            "storm archive booth",
            "chef relay race",
            "sea glass mosaic",
            "boat health clinic",
            "market childcare"
        ],
        [0, 1, 2, 3, 3],
        NONE
    ),
    fixture!(
        "eval-broad-05",
        2105,
        false,
        [
            "fog projection room",
            "seed exchange drawer",
            "net weaving lesson",
            "oral history radio",
            "tide clock"
        ],
        [0, 1, 2, 3, 0],
        NONE
    ),
    fixture!(
        "eval-broad-06",
        2106,
        false,
        [
            "squid ink press",
            "dock dance floor",
            "producer skill swap",
            "salt crystal garden",
            "ferry poetry"
        ],
        [0, 1, 2, 3, 1],
        NONE
    ),
    fixture!(
        "eval-broad-07",
        2107,
        false,
        [
            "harbor bell score",
            "soil testing bar",
            "memory repair desk",
            "weather kite lab",
            "bread fermentation archive"
        ],
        [0, 1, 2, 3, 2],
        NONE
    ),
    fixture!(
        "eval-broad-08",
        2108,
        false,
        [
            "boat shadow theater",
            "shell acoustics room",
            "market legal clinic",
            "night navigation walk",
            "community freezer"
        ],
        [0, 1, 2, 3, 3],
        NONE
    ),
    fixture!(
        "eval-lexical-01",
        2201,
        true,
        [
            "guided quay tasting journey sample one",
            "guided quay tasting journey sample two",
            "guided quay tasting journey sample three",
            "guided quay tasting journey sample four",
            "guided quay tasting journey sample five"
        ],
        [0, 1, 2, 3, 0],
        NONE
    ),
    fixture!(
        "eval-lexical-02",
        2202,
        true,
        [
            "maker passport reward stamp stop one",
            "maker passport reward stamp stop two",
            "maker passport reward stamp stop three",
            "maker passport reward stamp stop four",
            "maker passport reward stamp stop five"
        ],
        [0, 1, 2, 3, 1],
        NONE
    ),
    fixture!(
        "eval-lexical-03",
        2203,
        true,
        [
            "cook radio ingredient memory episode one",
            "cook radio ingredient memory episode two",
            "cook radio ingredient memory episode three",
            "cook radio ingredient memory episode four",
            "cook radio ingredient memory episode five"
        ],
        [0, 1, 2, 3, 2],
        NONE
    ),
    fixture!(
        "eval-lexical-04",
        2204,
        true,
        [
            "market trail collect flavor card one",
            "market trail collect flavor card two",
            "market trail collect flavor card three",
            "market trail collect flavor card four",
            "market trail collect flavor card five"
        ],
        [0, 1, 2, 3, 3],
        NONE
    ),
    fixture!(
        "eval-lexical-05",
        2205,
        true,
        [
            "harbor map unlock tasting point one",
            "harbor map unlock tasting point two",
            "harbor map unlock tasting point three",
            "harbor map unlock tasting point four",
            "harbor map unlock tasting point five"
        ],
        [0, 1, 2, 3, 0],
        NONE
    ),
    fixture!(
        "eval-lexical-06",
        2206,
        true,
        [
            "vendor token booklet reward visit one",
            "vendor token booklet reward visit two",
            "vendor token booklet reward visit three",
            "vendor token booklet reward visit four",
            "vendor token booklet reward visit five"
        ],
        [0, 1, 2, 3, 1],
        NONE
    ),
    fixture!(
        "eval-lexical-07",
        2207,
        true,
        [
            "chef signal live food story one",
            "chef signal live food story two",
            "chef signal live food story three",
            "chef signal live food story four",
            "chef signal live food story five"
        ],
        [0, 1, 2, 3, 2],
        NONE
    ),
    fixture!(
        "eval-lexical-08",
        2208,
        true,
        [
            "dock route gather sample badge one",
            "dock route gather sample badge two",
            "dock route gather sample badge three",
            "dock route gather sample badge four",
            "dock route gather sample badge five"
        ],
        [0, 1, 2, 3, 3],
        NONE
    ),
    fixture!(
        "eval-lineage-01",
        2301,
        true,
        [
            "moon lantern",
            "tidal dance",
            "recipe phone",
            "shell concrete",
            "sign language"
        ],
        [0, 1, 2, 3, 0],
        CHAIN
    ),
    fixture!(
        "eval-lineage-02",
        2302,
        true,
        [
            "ferry science",
            "mussel nursery",
            "letter press",
            "rope instrument",
            "night bread"
        ],
        [0, 1, 2, 3, 1],
        CHAIN
    ),
    fixture!(
        "eval-lineage-03",
        2303,
        true,
        [
            "sail studio",
            "fish census",
            "dock choir",
            "tool cart",
            "herb bed"
        ],
        [0, 1, 2, 3, 2],
        CHAIN
    ),
    fixture!(
        "eval-lineage-04",
        2304,
        true,
        [
            "storm booth",
            "chef race",
            "glass mosaic",
            "boat clinic",
            "childcare table"
        ],
        [0, 1, 2, 3, 3],
        CHAIN
    ),
    fixture!(
        "eval-lineage-05",
        2305,
        true,
        [
            "fog room",
            "seed drawer",
            "net lesson",
            "history radio",
            "tide clock"
        ],
        [0, 1, 2, 3, 0],
        CHAIN
    ),
    fixture!(
        "eval-lineage-06",
        2306,
        true,
        [
            "ink press",
            "dock dance",
            "skill swap",
            "salt garden",
            "ferry poem"
        ],
        [0, 1, 2, 3, 1],
        CHAIN
    ),
    fixture!(
        "eval-lineage-07",
        2307,
        true,
        [
            "bell score",
            "soil bar",
            "repair desk",
            "kite lab",
            "bread archive"
        ],
        [0, 1, 2, 3, 2],
        CHAIN
    ),
    fixture!(
        "eval-lineage-08",
        2308,
        true,
        [
            "shadow theater",
            "acoustic room",
            "legal clinic",
            "navigation walk",
            "community freezer"
        ],
        [0, 1, 2, 3, 3],
        CHAIN
    ),
];

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GridResult {
    threshold: f64,
    candidate_f1: f64,
    broad_false_positive_rate: f64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BenchmarkReport {
    pub fixture_set: &'static str,
    pub cases: usize,
    pub feature_dimensions: usize,
    pub cluster_cap: usize,
    pub model_seed: u64,
    pub selected_threshold: f64,
    pub threshold_grid: Vec<GridResult>,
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
    pub source_assignments: [usize; 5],
    pub ancestry: &'static [(usize, usize)],
    pub breadth_ratio: f64,
    pub predicted_collapse: bool,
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
    let scores: Vec<_> = CALIBRATION
        .iter()
        .map(|fixture| {
            (
                fixture,
                analyze(&build_project(fixture))
                    .expect("calibration fixture")
                    .breadth_ratio,
            )
        })
        .collect();
    let threshold_grid: Vec<_> = GRID
        .iter()
        .map(|threshold| grid_result(&scores, *threshold))
        .collect();
    let selected = threshold_grid
        .iter()
        .max_by(|left, right| {
            left.candidate_f1
                .total_cmp(&right.candidate_f1)
                .then_with(|| {
                    right
                        .broad_false_positive_rate
                        .total_cmp(&left.broad_false_positive_rate)
                })
                .then_with(|| {
                    (right.threshold - 0.8)
                        .abs()
                        .total_cmp(&(left.threshold - 0.8).abs())
                })
        })
        .expect("grid")
        .threshold;
    assert!(
        (selected - crate::engine::RENEWAL_TRIGGER).abs() < f64::EPSILON,
        "calibration must freeze the compiled threshold"
    );
    report("calibration-v2", &CALIBRATION, selected, threshold_grid)
}

pub fn held_out_report() -> BenchmarkReport {
    report(
        "held-out-v2",
        &HELD_OUT,
        crate::engine::RENEWAL_TRIGGER,
        Vec::new(),
    )
}

fn grid_result(scores: &[(&Fixture, f64)], threshold: f64) -> GridResult {
    let mut counts = Counts::default();
    let mut broad = 0;
    let mut fp = 0;
    for (fixture, ratio) in scores {
        let predicted = *ratio < threshold;
        counts.record(fixture.expected_collapse, predicted);
        if !fixture.expected_collapse {
            broad += 1;
            fp += usize::from(predicted);
        }
    }
    GridResult {
        threshold,
        candidate_f1: counts.f1(),
        broad_false_positive_rate: fp as f64 / broad as f64,
    }
}

fn report(
    name: &'static str,
    fixtures: &'static [Fixture],
    threshold: f64,
    threshold_grid: Vec<GridResult>,
) -> BenchmarkReport {
    let mut baseline = Counts::default();
    let mut candidate = Counts::default();
    let mut broad = 0;
    let mut fp = 0;
    let mut evidence = Vec::new();
    for fixture in fixtures {
        let project = build_project(fixture);
        let analysis = analyze(&project).expect("benchmark fixture");
        let predicted = analysis.breadth_ratio < threshold;
        baseline.record(
            fixture.expected_collapse,
            analysis.baseline_unique_titles < 2,
        );
        candidate.record(fixture.expected_collapse, predicted);
        if !fixture.expected_collapse {
            broad += 1;
            fp += usize::from(predicted);
        }
        let content = serde_json::to_vec(&project).expect("fixture json");
        evidence.push(FixtureEvidence {
            id: fixture.id,
            seed: fixture.seed,
            expected_collapse: fixture.expected_collapse,
            content_digest: blake3::hash(&content).to_hex().to_string(),
            source_assignments: fixture.source_assignments,
            ancestry: fixture.ancestry,
            breadth_ratio: analysis.breadth_ratio,
            predicted_collapse: predicted,
        });
    }
    let baseline_f1 = baseline.f1();
    let candidate_f1 = candidate.f1();
    let fpr = fp as f64 / broad as f64;
    let passed = candidate_f1 >= 0.85 && candidate_f1 - baseline_f1 >= 0.25 && fpr <= 0.10;
    BenchmarkReport {
        fixture_set: name,
        cases: fixtures.len(),
        feature_dimensions: crate::engine::FEATURE_DIMENSIONS,
        cluster_cap: crate::engine::CLUSTER_CAP,
        model_seed: crate::engine::MODEL_SEED,
        selected_threshold: threshold,
        threshold_grid,
        fixtures: evidence,
        baseline_f1,
        candidate_f1,
        f1_gain: candidate_f1 - baseline_f1,
        broad_false_positive_rate: fpr,
        threshold_passed: passed,
    }
}

fn build_project(fixture: &Fixture) -> Project {
    let mut project = seed_project();
    project.name = fixture.id.to_owned();
    project.ancestry.clear();
    project.selected_idea_id = project.ideas[0].id.clone();
    for (index, idea) in project.ideas.iter_mut().enumerate() {
        idea.title = fixture.content[index].to_owned();
        idea.body = format!("{}. {}.", fixture.content[index], fixture.content[index]);
        idea.source_ids = vec![project.sources[fixture.source_assignments[index]]
            .id
            .clone()];
    }
    project.ancestry = fixture
        .ancestry
        .iter()
        .map(|(parent, child)| Ancestry {
            parent_idea_id: project.ideas[*parent].id.clone(),
            child_idea_id: project.ideas[*child].id.clone(),
        })
        .collect();
    project
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn fixture_generation_is_independent_of_expected_label() {
        let original = CALIBRATION[4].clone();
        let mut flipped = original.clone();
        flipped.expected_collapse = !flipped.expected_collapse;
        assert_eq!(build_project(&original), build_project(&flipped));
    }

    #[test]
    fn benchmark_evidence_is_deterministic_and_fixture_sets_are_disjoint() {
        let first_calibration = calibration_report();
        let second_calibration = calibration_report();
        let first_held_out = held_out_report();
        let second_held_out = held_out_report();

        assert_eq!(
            serde_json::to_value(&first_calibration).expect("calibration json"),
            serde_json::to_value(&second_calibration).expect("calibration replay")
        );
        assert_eq!(
            serde_json::to_value(&first_held_out).expect("held-out json"),
            serde_json::to_value(&second_held_out).expect("held-out replay")
        );
        assert!(first_calibration.threshold_passed);
        assert!(first_held_out.threshold_passed);

        let calibration_ids = first_calibration
            .fixtures
            .iter()
            .map(|fixture| fixture.id)
            .collect::<BTreeSet<_>>();
        let held_out_ids = first_held_out
            .fixtures
            .iter()
            .map(|fixture| fixture.id)
            .collect::<BTreeSet<_>>();
        assert!(calibration_ids.is_disjoint(&held_out_ids));

        let calibration_digests = first_calibration
            .fixtures
            .iter()
            .map(|fixture| fixture.content_digest.as_str())
            .collect::<BTreeSet<_>>();
        let held_out_digests = first_held_out
            .fixtures
            .iter()
            .map(|fixture| fixture.content_digest.as_str())
            .collect::<BTreeSet<_>>();
        assert!(calibration_digests.is_disjoint(&held_out_digests));
    }
}

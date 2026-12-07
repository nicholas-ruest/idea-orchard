use orchard_core::{analyze, seed_project, Ancestry, Project};
use serde::Serialize;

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
        let denominator = 2 * self.tp + self.fp + self.fn_;
        if denominator == 0 {
            1.0
        } else {
            2.0 * self.tp as f64 / denominator as f64
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Report {
    fixture_set: &'static str,
    cases: usize,
    baseline_f1: f64,
    candidate_f1: f64,
    f1_gain: f64,
    broad_false_positive_rate: f64,
    threshold_passed: bool,
}

fn main() {
    let mut baseline = Counts::default();
    let mut candidate = Counts::default();
    let mut broad_false_positives = 0;
    for case in 0..24 {
        let expected_collapse = case >= 8;
        let project = held_out(case);
        let analysis = analyze(&project).expect("held-out fixture must analyze");
        let baseline_prediction = analysis.baseline_unique_titles < 2;
        baseline.record(expected_collapse, baseline_prediction);
        candidate.record(expected_collapse, analysis.renewal_required);
        if !expected_collapse && analysis.renewal_required {
            broad_false_positives += 1;
        }
    }
    let baseline_f1 = baseline.f1();
    let candidate_f1 = candidate.f1();
    let false_positive_rate = broad_false_positives as f64 / 8.0;
    let passed =
        candidate_f1 >= 0.85 && candidate_f1 - baseline_f1 >= 0.25 && false_positive_rate <= 0.10;
    let report = Report {
        fixture_set: "held-out-v1 (disjoint from 12-case calibration set)",
        cases: 24,
        baseline_f1,
        candidate_f1,
        f1_gain: candidate_f1 - baseline_f1,
        broad_false_positive_rate: false_positive_rate,
        threshold_passed: passed,
    };
    println!(
        "{}",
        serde_json::to_string_pretty(&report).expect("serialize report")
    );
    if !passed {
        std::process::exit(1);
    }
}

fn held_out(case: usize) -> Project {
    let mut project = seed_project();
    project.name = format!("held-out-{case:02}");
    project.ideas.truncate(3);
    project.sources.truncate(3);
    project.ancestry.clear();
    project.selected_idea_id = project.ideas[0].id.clone();
    let copy = case >= 8;
    for (index, idea) in project.ideas.iter_mut().enumerate() {
        idea.title = format!(
            "{} expression {case}-{index}",
            if copy {
                "Harbor trail"
            } else {
                ["Tidal light", "Chef radio", "Vendor story"][index]
            }
        );
        idea.body = if copy {
            format!(
                "Follow the same market route to collect a different named sample number {index}."
            )
        } else {
            [
                "Translate real tide height into a changing room-sized light sculpture.",
                "Broadcast oral histories from cooks while one ingredient is prepared.",
                "Pair visitors with a producer to trade one skill and one story.",
            ][index]
                .to_owned()
        };
        idea.source_ids = if copy {
            vec![project.sources[0].id.clone()]
        } else {
            vec![project.sources[index].id.clone()]
        };
    }
    if case >= 16 {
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

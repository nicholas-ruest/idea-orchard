use orchard_core::{analyze, seed_project, CONTRACT_VERSION};
use serde_json::{json, Value};

fn fields(value: &Value) -> Vec<String> {
    let mut keys: Vec<_> = value
        .as_object()
        .expect("contract object")
        .keys()
        .cloned()
        .collect();
    keys.sort();
    keys
}

fn main() {
    let project = serde_json::to_value(seed_project()).expect("project value");
    let analysis =
        serde_json::to_value(analyze(&seed_project()).expect("analysis")).expect("analysis value");
    let output = json!({
        "contractVersion": CONTRACT_VERSION,
        "projectFields": fields(&project),
        "ideaFields": fields(&project["ideas"][0]),
        "sourceFields": fields(&project["sources"][0]),
        "historyFields": fields(&project["history"][0]),
        "analysisFields": fields(&analysis),
        "nodeFields": fields(&analysis["nodes"][0]),
        "edgeFields": fields(&analysis["edges"][0]),
    });
    println!(
        "{}",
        serde_json::to_string_pretty(&output).expect("contract json")
    );
}

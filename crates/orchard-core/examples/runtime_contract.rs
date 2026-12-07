use orchard_core::CONTRACT_VERSION;
use serde_json::json;

fn main() {
    let output = json!({
        "contractVersion": CONTRACT_VERSION,
        "interfaces": {
            "Idea": {"id":"string","title":"string","body":"string","evidenceKind":"\"authored\" | \"observed\" | \"synthetic\" | \"inferred\"","sourceIds":"string[]","createdAt":"string","assumptions":"string[]"},
            "Source": {"id":"string","label":"string","category":"string","url":"string","observedAt":"string","renewalCost":"number","contentHash":"string"},
            "DecisionRecord": {"sequence":"number","action":"string","occurredAt":"string","commandHash":"string","commandJson":"string"},
            "RevisionInfo": {"automergeChanges":"number","decisionRecords":"number","heads":"string[]"},
            "Ancestry": {"parentIdeaId":"string","childIdeaId":"string"},
            "Project": {"schema":"string","name":"string","updatedAt":"string","ideas":"Idea[]","sources":"Source[]","ancestry":"Ancestry[]","selectedIdeaId":"string","history":"DecisionRecord[]"},
            "Family": {"id":"number","label":"string","ideaIds":"string[]","weightedShare":"number"},
            "VisualNode": {"id":"string","label":"string","nodeType":"\"idea\" | \"source\" | \"category\"","family":"number | null","x":"number","y":"number","selected":"boolean"},
            "VisualEdge": {"from":"string","to":"string","edgeType":"\"root\" | \"ancestry\" | \"renewal\"","highlighted":"boolean"},
            "Analysis": {"contractVersion":"string","projectName":"string","baselineUniqueTitles":"number","semanticFamilies":"number","effectiveFamilies":"number","breadthRatio":"number","renewalRequired":"boolean","summary":"string","families":"Family[]","nodes":"VisualNode[]","edges":"VisualEdge[]","renewalPath":"string[]","renewalTarget":"string | null","renewalCost":"number | null","modelMse":"number","receipt":"string"},
            "Bundle": {"project":"Project","analysis":"Analysis","snapshot":"string","revision":"RevisionInfo"}
        }
    });
    println!(
        "{}",
        serde_json::to_string_pretty(&output).expect("contract json")
    );
}

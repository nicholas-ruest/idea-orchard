use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum OrchardError {
    #[error("invalid project: {0}")]
    Invalid(String),
    #[error("snapshot is corrupt: {0}")]
    Snapshot(String),
    #[error("analysis failed: {0}")]
    Analysis(String),
    #[error("command failed: {0}")]
    Command(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    pub schema: String,
    pub name: String,
    pub updated_at: String,
    pub ideas: Vec<Idea>,
    pub sources: Vec<Source>,
    pub ancestry: Vec<Ancestry>,
    pub selected_idea_id: String,
    pub history: Vec<DecisionRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DecisionRecord {
    pub sequence: u32,
    pub action: String,
    pub occurred_at: String,
    pub command_hash: String,
    pub command_json: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RevisionInfo {
    pub automerge_changes: usize,
    pub decision_records: usize,
    pub heads: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Idea {
    pub id: String,
    pub title: String,
    pub body: String,
    pub evidence_kind: EvidenceKind,
    pub source_ids: Vec<String>,
    pub created_at: String,
    pub assumptions: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Source {
    pub id: String,
    pub label: String,
    pub category: String,
    pub url: String,
    pub observed_at: String,
    pub renewal_cost: u16,
    pub content_hash: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Ancestry {
    pub parent_idea_id: String,
    pub child_idea_id: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceKind {
    Authored,
    Observed,
    Synthetic,
    Inferred,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Analysis {
    pub contract_version: String,
    pub project_name: String,
    pub baseline_unique_titles: usize,
    pub semantic_families: usize,
    pub effective_families: f64,
    pub breadth_ratio: f64,
    pub renewal_required: bool,
    pub summary: String,
    pub families: Vec<Family>,
    pub nodes: Vec<VisualNode>,
    pub edges: Vec<VisualEdge>,
    pub renewal_path: Vec<String>,
    pub renewal_target: Option<String>,
    pub renewal_cost: Option<u32>,
    pub model_mse: f64,
    pub receipt: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Family {
    pub id: usize,
    pub label: String,
    pub idea_ids: Vec<String>,
    pub weighted_share: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct VisualNode {
    pub id: String,
    pub label: String,
    pub node_type: String,
    pub family: Option<usize>,
    pub x: f64,
    pub y: f64,
    pub selected: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct VisualEdge {
    pub from: String,
    pub to: String,
    pub edge_type: String,
    pub highlighted: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum Command {
    PlantIdea {
        title: String,
        body: String,
        source_ids: Vec<String>,
        created_at: String,
    },
    AddSource {
        source: Source,
    },
    ConnectAncestry {
        parent_idea_id: String,
        child_idea_id: String,
    },
    SelectIdea {
        idea_id: String,
    },
    DeleteIdea {
        idea_id: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MutationResult {
    pub project: Project,
    pub analysis: Analysis,
    pub snapshot: String,
    pub revision: RevisionInfo,
}

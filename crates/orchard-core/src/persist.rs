use automerge::{transaction::Transactable, ActorId, AutoCommit, ObjType, ReadDoc, ROOT};
use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};

use crate::{
    analyze, engine::canonical_json, validate, Ancestry, Command, DecisionRecord, EvidenceKind,
    Idea, MutationResult, OrchardError, Project, MAX_IMPORT_BYTES,
};

pub fn snapshot(project: &Project) -> Result<String, OrchardError> {
    validate(project)?;
    let json = canonical_json(project)?;
    let receipt = blake3::hash(json.as_bytes()).to_hex().to_string();
    let mut document = AutoCommit::new().with_actor(ActorId::from(b"idea-orchard-v1"));
    document
        .put(ROOT, "project", json)
        .map_err(|error| OrchardError::Snapshot(error.to_string()))?;
    document
        .put(ROOT, "receipt", receipt)
        .map_err(|error| OrchardError::Snapshot(error.to_string()))?;
    let history = document
        .put_object(ROOT, "history", ObjType::List)
        .map_err(|error| OrchardError::Snapshot(error.to_string()))?;
    for (index, record) in project.history.iter().enumerate() {
        let entry = document
            .insert_object(&history, index, ObjType::Map)
            .map_err(|error| OrchardError::Snapshot(error.to_string()))?;
        document
            .put(&entry, "sequence", u64::from(record.sequence))
            .and_then(|_| document.put(&entry, "action", record.action.as_str()))
            .and_then(|_| document.put(&entry, "occurredAt", record.occurred_at.as_str()))
            .and_then(|_| document.put(&entry, "commandHash", record.command_hash.as_str()))
            .map_err(|error| OrchardError::Snapshot(error.to_string()))?;
    }
    Ok(BASE64.encode(document.save()))
}

pub fn restore(encoded: &str) -> Result<Project, OrchardError> {
    if encoded.len() > MAX_IMPORT_BYTES * 2 {
        return Err(OrchardError::Snapshot(
            "snapshot exceeds byte limit".to_owned(),
        ));
    }
    let bytes = BASE64
        .decode(encoded)
        .map_err(|error| OrchardError::Snapshot(error.to_string()))?;
    if bytes.len() > MAX_IMPORT_BYTES {
        return Err(OrchardError::Snapshot(
            "snapshot exceeds byte limit".to_owned(),
        ));
    }
    let document =
        AutoCommit::load(&bytes).map_err(|error| OrchardError::Snapshot(error.to_string()))?;
    let json = document
        .get(ROOT, "project")
        .map_err(|error| OrchardError::Snapshot(error.to_string()))?
        .and_then(|(value, _)| value.as_str().map(str::to_owned))
        .ok_or_else(|| OrchardError::Snapshot("project payload is missing".to_owned()))?;
    let expected = document
        .get(ROOT, "receipt")
        .map_err(|error| OrchardError::Snapshot(error.to_string()))?
        .and_then(|(value, _)| value.as_str().map(str::to_owned))
        .ok_or_else(|| OrchardError::Snapshot("receipt is missing".to_owned()))?;
    let actual = blake3::hash(json.as_bytes()).to_hex().to_string();
    if actual != expected {
        return Err(OrchardError::Snapshot("receipt mismatch".to_owned()));
    }
    let project: Project =
        serde_json::from_str(&json).map_err(|error| OrchardError::Snapshot(error.to_string()))?;
    validate(&project)?;
    Ok(project)
}

pub fn mutate(encoded: &str, command: Command) -> Result<MutationResult, OrchardError> {
    let current = restore(encoded)?;
    let mut staged = current.clone();
    let command_json = serde_json::to_string(&command)
        .map_err(|error| OrchardError::Command(error.to_string()))?;
    let (action, occurred_at) = command_identity(&command, &current.updated_at);
    match command {
        Command::PlantIdea {
            title,
            body,
            source_ids,
            created_at,
        } => {
            let digest = blake3::hash(format!("{title}\0{body}\0{created_at}").as_bytes());
            let id = format!("idea-{}", &digest.to_hex()[..12]);
            staged.ideas.push(Idea {
                id: id.clone(),
                title,
                body,
                evidence_kind: EvidenceKind::Authored,
                source_ids,
                created_at,
                assumptions: vec!["Authored in Idea Orchard; not customer-validated".to_owned()],
            });
            staged.selected_idea_id = id;
        }
        Command::AddSource { source } => staged.sources.push(source),
        Command::ConnectAncestry {
            parent_idea_id,
            child_idea_id,
        } => staged.ancestry.push(Ancestry {
            parent_idea_id,
            child_idea_id,
        }),
        Command::SelectIdea { idea_id } => staged.selected_idea_id = idea_id,
        Command::DeleteIdea { idea_id } => {
            if staged.ideas.len() == 1 {
                return Err(OrchardError::Command(
                    "the last idea cannot be deleted".to_owned(),
                ));
            }
            staged.ideas.retain(|item| item.id != idea_id);
            staged
                .ancestry
                .retain(|link| link.parent_idea_id != idea_id && link.child_idea_id != idea_id);
            if staged.selected_idea_id == idea_id {
                staged.selected_idea_id = staged.ideas[0].id.clone();
            }
        }
    }
    staged.updated_at = occurred_at.clone();
    staged.history.push(DecisionRecord {
        sequence: staged.history.len() as u32,
        action,
        occurred_at,
        command_hash: blake3::hash(command_json.as_bytes()).to_hex().to_string(),
    });
    validate(&staged)?;
    let analysis = analyze(&staged)?;
    let encoded = snapshot(&staged)?;
    Ok(MutationResult {
        project: staged,
        analysis,
        snapshot: encoded,
    })
}

fn command_identity(command: &Command, fallback: &str) -> (String, String) {
    match command {
        Command::PlantIdea { created_at, .. } => ("plant-idea".to_owned(), created_at.clone()),
        Command::AddSource { source } => ("add-source".to_owned(), source.observed_at.clone()),
        Command::ConnectAncestry { .. } => ("connect-ancestry".to_owned(), fallback.to_owned()),
        Command::SelectIdea { .. } => ("select-idea".to_owned(), fallback.to_owned()),
        Command::DeleteIdea { .. } => ("delete-idea".to_owned(), fallback.to_owned()),
    }
}

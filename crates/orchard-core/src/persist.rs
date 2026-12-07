use automerge::{transaction::Transactable, ActorId, AutoCommit, ObjId, ObjType, ReadDoc, ROOT};
use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};

use crate::{
    analyze, engine::canonical_json, validate, Ancestry, Command, DecisionRecord, EvidenceKind,
    Idea, MutationResult, OrchardError, Project, RevisionInfo, MAX_IMPORT_BYTES,
};

pub fn snapshot(project: &Project) -> Result<String, OrchardError> {
    validate(project)?;
    let mut document = AutoCommit::new().with_actor(ActorId::from(b"idea-orchard-v2"));
    write_project(&mut document, project)?;
    let history = document
        .put_object(ROOT, "history", ObjType::List)
        .map_err(snapshot_error)?;
    for (index, record) in project.history.iter().enumerate() {
        insert_history(&mut document, &history, index, record)?;
    }
    Ok(BASE64.encode(document.save()))
}

pub fn restore(encoded: &str) -> Result<Project, OrchardError> {
    let document = load_document(encoded)?;
    project_from_document(&document)
}

pub fn revision(encoded: &str) -> Result<RevisionInfo, OrchardError> {
    let mut document = load_document(encoded)?;
    let project = project_from_document(&document)?;
    revision_from_document(&mut document, project.history.len())
}

pub fn mutate(encoded: &str, command: Command) -> Result<MutationResult, OrchardError> {
    let mut document = load_document(encoded)?;
    let current = project_from_document(&document)?;
    let mut staged = current.clone();
    let command_json = serde_json::to_string(&command)
        .map_err(|error| OrchardError::Command(error.to_string()))?;
    let actor = blake3::hash(format!("{encoded}\0{command_json}").as_bytes());
    document.set_actor(ActorId::from(actor.as_bytes().as_slice()));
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
        } => {
            staged.ancestry.push(Ancestry {
                parent_idea_id,
                child_idea_id,
            });
        }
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
        command_json,
    });
    validate(&staged)?;
    let analysis = analyze(&staged)?;

    write_project(&mut document, &staged)?;
    let history = document
        .get(ROOT, "history")
        .map_err(snapshot_error)?
        .map(|(_, id)| id)
        .ok_or_else(|| OrchardError::Snapshot("structured history is missing".to_owned()))?;
    let history_index = document.length(&history);
    insert_history(
        &mut document,
        &history,
        history_index,
        staged.history.last().expect("history appended"),
    )?;
    let revision = revision_from_document(&mut document, staged.history.len())?;
    let encoded = BASE64.encode(document.save());
    Ok(MutationResult {
        project: staged,
        analysis,
        snapshot: encoded,
        revision,
    })
}

fn load_document(encoded: &str) -> Result<AutoCommit, OrchardError> {
    if encoded.len() > MAX_IMPORT_BYTES * 2 {
        return Err(OrchardError::Snapshot(
            "snapshot exceeds byte limit".to_owned(),
        ));
    }
    let bytes = BASE64.decode(encoded).map_err(snapshot_error)?;
    if bytes.len() > MAX_IMPORT_BYTES {
        return Err(OrchardError::Snapshot(
            "snapshot exceeds byte limit".to_owned(),
        ));
    }
    AutoCommit::load(&bytes).map_err(snapshot_error)
}

fn project_from_document(document: &AutoCommit) -> Result<Project, OrchardError> {
    let json = document
        .get(ROOT, "project")
        .map_err(snapshot_error)?
        .and_then(|(value, _)| value.as_str().map(str::to_owned))
        .ok_or_else(|| OrchardError::Snapshot("project payload is missing".to_owned()))?;
    let expected = document
        .get(ROOT, "receipt")
        .map_err(snapshot_error)?
        .and_then(|(value, _)| value.as_str().map(str::to_owned))
        .ok_or_else(|| OrchardError::Snapshot("receipt is missing".to_owned()))?;
    let actual = blake3::hash(json.as_bytes()).to_hex().to_string();
    if actual != expected {
        return Err(OrchardError::Snapshot("receipt mismatch".to_owned()));
    }
    let project: Project = serde_json::from_str(&json).map_err(snapshot_error)?;
    validate(&project)?;
    Ok(project)
}

fn write_project(document: &mut AutoCommit, project: &Project) -> Result<(), OrchardError> {
    let json = canonical_json(project)?;
    let receipt = blake3::hash(json.as_bytes()).to_hex().to_string();
    document
        .put(ROOT, "project", json)
        .and_then(|_| document.put(ROOT, "receipt", receipt))
        .map_err(snapshot_error)
}

fn insert_history(
    document: &mut AutoCommit,
    history: &ObjId,
    index: usize,
    record: &DecisionRecord,
) -> Result<(), OrchardError> {
    let entry = document
        .insert_object(history, index, ObjType::Map)
        .map_err(snapshot_error)?;
    document
        .put(&entry, "sequence", u64::from(record.sequence))
        .and_then(|_| document.put(&entry, "action", record.action.as_str()))
        .and_then(|_| document.put(&entry, "occurredAt", record.occurred_at.as_str()))
        .and_then(|_| document.put(&entry, "commandHash", record.command_hash.as_str()))
        .and_then(|_| document.put(&entry, "commandJson", record.command_json.as_str()))
        .map_err(snapshot_error)
}

fn revision_from_document(
    document: &mut AutoCommit,
    decisions: usize,
) -> Result<RevisionInfo, OrchardError> {
    let heads = document
        .get_heads()
        .into_iter()
        .map(|head| head.to_string())
        .collect();
    let automerge_changes = document.get_changes(&[]).len();
    Ok(RevisionInfo {
        automerge_changes,
        decision_records: decisions,
        heads,
    })
}

fn snapshot_error(error: impl std::fmt::Display) -> OrchardError {
    OrchardError::Snapshot(error.to_string())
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

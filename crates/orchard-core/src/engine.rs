use std::collections::{BTreeMap, BTreeSet, HashMap};

use bmssp_rust::SimpleBMSSP;
use petgraph::{algo::is_cyclic_directed, graph::DiGraph};
use ruvector_e_means::{fit, Config, Finalization};

use crate::{
    Analysis, Ancestry, Command, DecisionRecord, EvidenceKind, Family, Idea, OrchardError, Project,
    Source, VisualEdge, VisualNode, CONTRACT_VERSION,
};

pub const FEATURE_DIMENSIONS: usize = 32;
pub const CLUSTER_CAP: usize = 4;
pub const MODEL_SEED: u64 = 42;
pub const RENEWAL_TRIGGER: f64 = 0.8;
const MAX_IDEAS: usize = 64;
const MAX_SOURCES: usize = 48;
const MAX_LINKS: usize = 128;

pub fn seed_project() -> Project {
    let seed_command = "{\"type\":\"seededWorkshop\",\"version\":1}";
    Project {
        schema: CONTRACT_VERSION.to_owned(),
        name: "Harbor Market launch".to_owned(),
        updated_at: "2026-12-06T18:00:00Z".to_owned(),
        sources: vec![
            source("source-interviews", "Customer interviews", "customer", 2),
            source(
                "source-competitors",
                "Competitor launch archive",
                "market",
                3,
            ),
            source("source-field-notes", "Harbor field notes", "place", 1),
            source("source-chef", "Local chef workshop", "craft", 2),
        ],
        ideas: vec![
            idea(
                "idea-tasting-map",
                "A tasting map of the harbor",
                "Guests unlock small dishes by following a walkable map through the market.",
                &["source-interviews", "source-field-notes"],
            ),
            idea(
                "idea-flavor-trail",
                "A flavor trail through the docks",
                "Visitors follow a route and collect samples at each market stop.",
                &["source-interviews", "source-field-notes"],
            ),
            idea(
                "idea-vendor-passport",
                "A vendor passport",
                "A printed passport rewards conversations with fishers, bakers, and growers.",
                &["source-competitors"],
            ),
            idea(
                "idea-tide-table",
                "A living tide table",
                "The menu and lighting transform with the actual harbor tide cycle.",
                &["source-field-notes"],
            ),
            idea(
                "idea-chef-radio",
                "Chef radio from the quay",
                "A tiny live station lets local cooks narrate one ingredient and one memory.",
                &["source-chef"],
            ),
        ],
        ancestry: vec![Ancestry {
            parent_idea_id: "idea-tasting-map".to_owned(),
            child_idea_id: "idea-flavor-trail".to_owned(),
        }],
        selected_idea_id: "idea-flavor-trail".to_owned(),
        history: vec![DecisionRecord {
            sequence: 0,
            action: "seeded-workshop".to_owned(),
            occurred_at: "2026-12-06T18:00:00Z".to_owned(),
            command_hash: blake3::hash(seed_command.as_bytes()).to_hex().to_string(),
            command_json: seed_command.to_owned(),
        }],
    }
}

fn source(id: &str, label: &str, category: &str, renewal_cost: u16) -> Source {
    let mut value = Source {
        id: id.to_owned(),
        label: label.to_owned(),
        category: category.to_owned(),
        url: format!("https://example.com/research/{id}"),
        observed_at: "2026-12-04T17:00:00Z".to_owned(),
        renewal_cost,
        content_hash: String::new(),
    };
    value.content_hash = source_content_hash(&value);
    value
}

pub fn source_content_hash(source: &Source) -> String {
    blake3::hash(
        format!(
            "{}\0{}\0{}\0{}\0{}\0{}",
            source.id,
            source.label,
            source.category,
            source.url,
            source.observed_at,
            source.renewal_cost
        )
        .as_bytes(),
    )
    .to_hex()
    .to_string()
}

fn idea(id: &str, title: &str, body: &str, source_ids: &[&str]) -> Idea {
    Idea {
        id: id.to_owned(),
        title: title.to_owned(),
        body: body.to_owned(),
        evidence_kind: EvidenceKind::Authored,
        source_ids: source_ids.iter().map(|value| (*value).to_owned()).collect(),
        created_at: "2026-12-06T18:00:00Z".to_owned(),
        assumptions: vec!["Authored workshop proposal; not customer-validated".to_owned()],
    }
}

pub fn validate(project: &Project) -> Result<(), OrchardError> {
    if project.schema != CONTRACT_VERSION {
        return Err(OrchardError::Invalid("unsupported schema".to_owned()));
    }
    bounded("project name", &project.name, 1, 80)?;
    if project.ideas.is_empty() || project.ideas.len() > MAX_IDEAS {
        return Err(OrchardError::Invalid(format!(
            "ideas must contain 1..={MAX_IDEAS} entries"
        )));
    }
    if project.sources.is_empty() || project.sources.len() > MAX_SOURCES {
        return Err(OrchardError::Invalid(format!(
            "sources must contain 1..={MAX_SOURCES} entries"
        )));
    }
    if project.ancestry.len() > MAX_LINKS {
        return Err(OrchardError::Invalid(format!(
            "ancestry must contain at most {MAX_LINKS} entries"
        )));
    }
    if project.history.is_empty() || project.history.len() > 256 {
        return Err(OrchardError::Invalid(
            "history must contain 1..=256 entries".to_owned(),
        ));
    }
    for (index, record) in project.history.iter().enumerate() {
        let valid_hash = record.command_hash.len() == 64
            && record
                .command_hash
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte));
        let computed_hash = blake3::hash(record.command_json.as_bytes())
            .to_hex()
            .to_string();
        let canonical_action = canonical_history_action(&record.command_json)?;
        if record.sequence as usize != index
            || !valid_hash
            || record.command_hash != computed_hash
            || record.action != canonical_action
        {
            return Err(OrchardError::Invalid(
                "history sequence or canonical command hash is invalid".to_owned(),
            ));
        }
        bounded("history action", &record.action, 1, 80)?;
    }
    let source_ids: BTreeSet<&str> = project
        .sources
        .iter()
        .map(|source| source.id.as_str())
        .collect();
    let mut all_ids = BTreeSet::new();
    for source in &project.sources {
        valid_id(&source.id)?;
        if !all_ids.insert(source.id.as_str()) {
            return Err(OrchardError::Invalid("duplicate identity".to_owned()));
        }
        bounded("source label", &source.label, 1, 96)?;
        bounded("source category", &source.category, 1, 32)?;
        bounded("source url", &source.url, 0, 300)?;
        if source.renewal_cost > 100 {
            return Err(OrchardError::Invalid(
                "renewal cost must be at most 100".to_owned(),
            ));
        }
        if source.content_hash != source_content_hash(source) {
            return Err(OrchardError::Invalid(
                "source content hash mismatch".to_owned(),
            ));
        }
        if !matches!(
            source.category.as_str(),
            "customer" | "market" | "place" | "craft"
        ) {
            return Err(OrchardError::Invalid(
                "source category is outside the typed reservoir topology".to_owned(),
            ));
        }
    }
    let mut idea_index = HashMap::new();
    for (index, item) in project.ideas.iter().enumerate() {
        valid_id(&item.id)?;
        if !all_ids.insert(item.id.as_str()) {
            return Err(OrchardError::Invalid("duplicate identity".to_owned()));
        }
        idea_index.insert(item.id.as_str(), index);
        bounded("idea title", &item.title, 1, 96)?;
        bounded("idea body", &item.body, 1, 800)?;
        if item.source_ids.is_empty() || item.source_ids.len() > 8 {
            return Err(OrchardError::Invalid(
                "each idea needs 1..=8 sources".to_owned(),
            ));
        }
        if item
            .source_ids
            .iter()
            .any(|id| !source_ids.contains(id.as_str()))
        {
            return Err(OrchardError::Invalid(
                "idea references an unknown source".to_owned(),
            ));
        }
    }
    if !idea_index.contains_key(project.selected_idea_id.as_str()) {
        return Err(OrchardError::Invalid(
            "selected idea does not exist".to_owned(),
        ));
    }
    let mut graph = DiGraph::<(), ()>::new();
    let nodes: Vec<_> = project.ideas.iter().map(|_| graph.add_node(())).collect();
    let mut seen = BTreeSet::new();
    for link in &project.ancestry {
        let parent = *idea_index
            .get(link.parent_idea_id.as_str())
            .ok_or_else(|| OrchardError::Invalid("ancestry parent is unknown".to_owned()))?;
        let child = *idea_index
            .get(link.child_idea_id.as_str())
            .ok_or_else(|| OrchardError::Invalid("ancestry child is unknown".to_owned()))?;
        if parent == child || !seen.insert((&link.parent_idea_id, &link.child_idea_id)) {
            return Err(OrchardError::Invalid(
                "ancestry must be unique and non-reflexive".to_owned(),
            ));
        }
        graph.add_edge(nodes[parent], nodes[child], ());
    }
    if is_cyclic_directed(&graph) {
        return Err(OrchardError::Invalid(
            "ancestry must remain acyclic".to_owned(),
        ));
    }
    Ok(())
}

fn canonical_history_action(command_json: &str) -> Result<&'static str, OrchardError> {
    if command_json == "{\"type\":\"seededWorkshop\",\"version\":1}" {
        return Ok("seeded-workshop");
    }
    let command: Command = serde_json::from_str(command_json)
        .map_err(|_| OrchardError::Invalid("history command JSON is invalid".to_owned()))?;
    let canonical = serde_json::to_string(&command)
        .map_err(|_| OrchardError::Invalid("history command JSON is invalid".to_owned()))?;
    if canonical != command_json {
        return Err(OrchardError::Invalid(
            "history command JSON is not canonical".to_owned(),
        ));
    }
    Ok(match command {
        Command::PlantIdea { .. } => "plant-idea",
        Command::AddSource { .. } => "add-source",
        Command::ConnectAncestry { .. } => "connect-ancestry",
        Command::SelectIdea { .. } => "select-idea",
        Command::DeleteIdea { .. } => "delete-idea",
    })
}

fn bounded(label: &str, value: &str, min: usize, max: usize) -> Result<(), OrchardError> {
    let length = value.len();
    if !(min..=max).contains(&length) || value.chars().any(char::is_control) {
        return Err(OrchardError::Invalid(format!(
            "{label} is outside its safe bounds"
        )));
    }
    Ok(())
}

fn valid_id(value: &str) -> Result<(), OrchardError> {
    if value.len() < 3
        || value.len() > 64
        || !value
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
    {
        return Err(OrchardError::Invalid(format!("invalid identity `{value}`")));
    }
    Ok(())
}

pub fn analyze(project: &Project) -> Result<Analysis, OrchardError> {
    validate(project)?;
    let idea_vectors: Vec<Vec<f32>> = project
        .ideas
        .iter()
        .map(|item| feature_vector(&format!("{} {}", item.title, item.body)))
        .collect();
    let vectors: Vec<f32> = idea_vectors.iter().flatten().copied().collect();
    let cluster_count = project.ideas.len().min(CLUSTER_CAP);
    let model = fit(
        &vectors,
        FEATURE_DIMENSIONS,
        &Config {
            clusters: cluster_count,
            epochs: 5,
            batch_size: Some(project.ideas.len().min(8)),
            peak_step: None,
            seed: MODEL_SEED,
            finalization: Finalization::LastEpochMean,
        },
    )
    .map_err(|error| OrchardError::Analysis(error.to_string()))?;

    let descendant_counts = descendant_counts(project);
    let mut signature_counts = BTreeMap::<String, usize>::new();
    for item in &project.ideas {
        *signature_counts.entry(source_signature(item)).or_default() += 1;
    }
    let mut weights = vec![0.0_f64; cluster_count];
    let mut family_ideas = vec![Vec::new(); cluster_count];
    for (index, item) in project.ideas.iter().enumerate() {
        let family = model.assignments[index];
        let copies = signature_counts[&source_signature(item)] as f64;
        let descendants = descendant_counts.get(&item.id).copied().unwrap_or(0) as f64;
        weights[family] += 1.0 / (copies * (1.0 + descendants * 0.5));
        family_ideas[family].push(item.id.clone());
    }
    let total: f64 = weights.iter().sum();
    let entropy = weights
        .iter()
        .filter(|weight| **weight > 0.0)
        .map(|weight| {
            let share = *weight / total;
            -share * share.ln()
        })
        .sum::<f64>();
    // A semantic cluster cannot count as independent breadth when every member
    // descends from the same declared evidence reservoir.
    let lexical_components = semantic_component_count(&idea_vectors) as f64;
    let ancestry_roots = ancestry_root_count(project) as f64;
    let effective_families = entropy
        .exp()
        .min(signature_counts.len() as f64)
        .min(lexical_components)
        .min(ancestry_roots);
    let semantic_families = weights.iter().filter(|weight| **weight > 0.0).count();
    let breadth_ratio = effective_families / semantic_families as f64;
    let renewal_required = breadth_ratio < RENEWAL_TRIGGER;
    let families = family_ideas
        .iter()
        .enumerate()
        .filter(|(_, ids)| !ids.is_empty())
        .map(|(id, ids)| Family {
            id,
            label: project
                .ideas
                .iter()
                .find(|item| item.id == ids[0])
                .map_or_else(|| "Unlabeled family".to_owned(), |item| item.title.clone()),
            idea_ids: ids.clone(),
            weighted_share: weights[id] / total,
        })
        .collect();
    let renewal = renewal_route(project)?;
    let renewal_path = renewal.path;
    let renewal_target = renewal.target;
    let renewal_cost = renewal.cost;
    let (nodes, edges) = visualization(project, &model.assignments, &renewal_path);
    let baseline_unique_titles = project
        .ideas
        .iter()
        .map(|item| item.title.to_lowercase())
        .collect::<BTreeSet<_>>()
        .len();
    let summary = if renewal_required {
        format!("{baseline_unique_titles} titles compress to {effective_families:.1} effective families. Follow the glowing root to renew the canopy.")
    } else {
        format!("The canopy holds {effective_families:.1} effective families across {semantic_families} semantic clusters.")
    };
    let mut result = Analysis {
        contract_version: CONTRACT_VERSION.to_owned(),
        project_name: project.name.clone(),
        baseline_unique_titles,
        semantic_families,
        effective_families,
        breadth_ratio,
        renewal_required,
        summary,
        families,
        nodes,
        edges,
        renewal_path,
        renewal_target,
        renewal_cost,
        model_mse: model.mse,
        receipt: String::new(),
    };
    result.receipt = receipt(project, &result)?;
    Ok(result)
}

fn feature_vector(text: &str) -> Vec<f32> {
    let mut vector = vec![0.0_f32; FEATURE_DIMENSIONS];
    let normalized = text
        .chars()
        .map(|character| {
            if character.is_alphanumeric() {
                character.to_ascii_lowercase()
            } else {
                ' '
            }
        })
        .collect::<String>();
    let tokens: Vec<_> = normalized.split_whitespace().collect();
    for token in &tokens {
        add_feature(&mut vector, token, 1.0);
    }
    for pair in tokens.windows(2) {
        add_feature(&mut vector, &format!("{}:{}", pair[0], pair[1]), 0.65);
    }
    let norm = vector.iter().map(|value| value * value).sum::<f32>().sqrt();
    if norm > 0.0 {
        vector.iter_mut().for_each(|value| *value /= norm);
    }
    vector
}

fn add_feature(vector: &mut [f32], token: &str, weight: f32) {
    let digest = blake3::hash(token.as_bytes());
    let bytes = digest.as_bytes();
    let index = usize::from(bytes[0]) % vector.len();
    let sign = if bytes[1] & 1 == 0 { 1.0 } else { -1.0 };
    vector[index] += sign * weight;
}

fn semantic_component_count(vectors: &[Vec<f32>]) -> usize {
    let mut parent: Vec<usize> = (0..vectors.len()).collect();
    for left in 0..vectors.len() {
        for right in (left + 1)..vectors.len() {
            let similarity: f32 = vectors[left]
                .iter()
                .zip(&vectors[right])
                .map(|(a, b)| a * b)
                .sum();
            if similarity >= 0.55 {
                let left_root = find_root(&mut parent, left);
                let right_root = find_root(&mut parent, right);
                parent[right_root] = left_root;
            }
        }
    }
    (0..vectors.len())
        .map(|index| find_root(&mut parent, index))
        .collect::<BTreeSet<_>>()
        .len()
}

fn find_root(parent: &mut [usize], index: usize) -> usize {
    if parent[index] != index {
        parent[index] = find_root(parent, parent[index]);
    }
    parent[index]
}

fn ancestry_root_count(project: &Project) -> usize {
    let parents: HashMap<&str, &str> = project
        .ancestry
        .iter()
        .map(|link| (link.child_idea_id.as_str(), link.parent_idea_id.as_str()))
        .collect();
    project
        .ideas
        .iter()
        .map(|idea| {
            let mut current = idea.id.as_str();
            while let Some(parent) = parents.get(current) {
                current = parent;
            }
            current
        })
        .collect::<BTreeSet<_>>()
        .len()
}

fn source_signature(item: &Idea) -> String {
    let mut values = item.source_ids.clone();
    values.sort();
    values.join("|")
}

fn descendant_counts(project: &Project) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for link in &project.ancestry {
        *counts.entry(link.parent_idea_id.clone()).or_default() += 1;
    }
    counts
}

struct RenewalRoute {
    path: Vec<String>,
    target: Option<String>,
    cost: Option<u32>,
}

fn renewal_route(project: &Project) -> Result<RenewalRoute, OrchardError> {
    let selected = project
        .ideas
        .iter()
        .find(|item| item.id == project.selected_idea_id)
        .ok_or_else(|| OrchardError::Analysis("selected idea vanished".to_owned()))?;
    let used_categories: BTreeSet<&str> = project
        .sources
        .iter()
        .filter(|source| selected.source_ids.contains(&source.id))
        .map(|source| source.category.as_str())
        .collect();
    let candidates: Vec<usize> = project
        .sources
        .iter()
        .enumerate()
        .filter(|(_, source)| !used_categories.contains(source.category.as_str()))
        .map(|(index, _)| index)
        .collect();
    if candidates.is_empty() {
        return Ok(RenewalRoute {
            path: Vec::new(),
            target: None,
            cost: None,
        });
    }
    let start = project
        .sources
        .iter()
        .position(|source| selected.source_ids.contains(&source.id))
        .unwrap_or(0);
    let categories = ["customer", "market", "place", "craft"];
    let category_base = project.sources.len();
    let mut solver = SimpleBMSSP::new(project.sources.len() + categories.len());
    for (source_index, source) in project.sources.iter().enumerate() {
        let category_index = categories
            .iter()
            .position(|category| *category == source.category)
            .ok_or_else(|| OrchardError::Analysis("unknown reservoir category".to_owned()))?;
        solver.add_edge(source_index, category_base + category_index, 0.25);
        solver.add_edge(
            category_base + category_index,
            source_index,
            f64::from(source.renewal_cost),
        );
    }
    for index in 0..categories.len() {
        let next = (index + 1) % categories.len();
        solver.add_edge(category_base + index, category_base + next, 1.0);
        solver.add_edge(category_base + next, category_base + index, 1.75);
    }
    solver.compute(start);
    let target = candidates
        .into_iter()
        .min_by(|left, right| {
            solver
                .get_distance(*left)
                .total_cmp(&solver.get_distance(*right))
        })
        .ok_or_else(|| OrchardError::Analysis("no renewal target".to_owned()))?;
    let raw_path = solver
        .get_path(target)
        .ok_or_else(|| OrchardError::Analysis("renewal topology is disconnected".to_owned()))?;
    let path = raw_path
        .into_iter()
        .map(|index| {
            if index < project.sources.len() {
                project.sources[index].id.clone()
            } else {
                format!("category:{}", categories[index - category_base])
            }
        })
        .collect();
    let cost = solver.get_distance(target).ceil() as u32;
    Ok(RenewalRoute {
        path,
        target: Some(project.sources[target].id.clone()),
        cost: Some(cost),
    })
}

fn visualization(
    project: &Project,
    assignments: &[usize],
    renewal_path: &[String],
) -> (Vec<VisualNode>, Vec<VisualEdge>) {
    let mut nodes = Vec::new();
    for (index, item) in project.ideas.iter().enumerate() {
        nodes.push(VisualNode {
            id: item.id.clone(),
            label: item.title.clone(),
            node_type: "idea".to_owned(),
            family: Some(assignments[index]),
            x: 12.0 + (index as f64 + 0.5) * 76.0 / project.ideas.len() as f64,
            y: 22.0 + (assignments[index] as f64 % 3.0) * 10.0,
            selected: item.id == project.selected_idea_id,
        });
    }
    for (index, source) in project.sources.iter().enumerate() {
        nodes.push(VisualNode {
            id: source.id.clone(),
            label: source.label.clone(),
            node_type: "source".to_owned(),
            family: None,
            x: 12.0 + (index as f64 + 0.5) * 76.0 / project.sources.len() as f64,
            y: 78.0,
            selected: false,
        });
    }
    for (index, category) in ["customer", "market", "place", "craft"].iter().enumerate() {
        nodes.push(VisualNode {
            id: format!("category:{category}"),
            label: format!("{category} reservoir"),
            node_type: "category".to_owned(),
            family: None,
            x: 18.0 + index as f64 * 21.0,
            y: 91.0,
            selected: false,
        });
    }
    let mut edges = Vec::new();
    for item in &project.ideas {
        for source_id in &item.source_ids {
            edges.push(VisualEdge {
                from: source_id.clone(),
                to: item.id.clone(),
                edge_type: "root".to_owned(),
                highlighted: renewal_path.contains(source_id),
            });
        }
    }
    for link in &project.ancestry {
        edges.push(VisualEdge {
            from: link.parent_idea_id.clone(),
            to: link.child_idea_id.clone(),
            edge_type: "ancestry".to_owned(),
            highlighted: false,
        });
    }
    for pair in renewal_path.windows(2) {
        edges.push(VisualEdge {
            from: pair[0].clone(),
            to: pair[1].clone(),
            edge_type: "renewal".to_owned(),
            highlighted: true,
        });
    }
    (nodes, edges)
}

fn canonical_project(project: &Project) -> Result<Vec<u8>, OrchardError> {
    let mut canonical = project.clone();
    canonical
        .ideas
        .sort_by(|left, right| left.id.cmp(&right.id));
    canonical
        .sources
        .sort_by(|left, right| left.id.cmp(&right.id));
    canonical.ancestry.sort_by(|left, right| {
        (&left.parent_idea_id, &left.child_idea_id)
            .cmp(&(&right.parent_idea_id, &right.child_idea_id))
    });
    serde_json::to_vec(&canonical).map_err(|error| OrchardError::Invalid(error.to_string()))
}

pub(crate) fn receipt(project: &Project, analysis: &Analysis) -> Result<String, OrchardError> {
    let mut hasher = blake3::Hasher::new();
    hasher.update(&canonical_project(project)?);
    hasher.update(&analysis.effective_families.to_le_bytes());
    hasher.update(&(analysis.semantic_families as u64).to_le_bytes());
    hasher.update(&[u8::from(analysis.renewal_required)]);
    Ok(hasher.finalize().to_hex().to_string())
}

pub(crate) fn canonical_json(project: &Project) -> Result<String, OrchardError> {
    String::from_utf8(canonical_project(project)?)
        .map_err(|error| OrchardError::Invalid(error.to_string()))
}

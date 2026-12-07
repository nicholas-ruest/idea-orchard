use std::collections::BTreeMap;

use orchard_core::{
    Analysis, Ancestry, DecisionRecord, Family, Idea, MutationResult, Project, RevisionInfo,
    Source, VisualEdge, VisualNode, CONTRACT_VERSION,
};
use schemars::JsonSchema;
use serde_json::{json, Map, Value};

fn main() {
    let interfaces = BTreeMap::from([
        ("Analysis", fields::<Analysis>()),
        ("Ancestry", fields::<Ancestry>()),
        ("DecisionRecord", fields::<DecisionRecord>()),
        ("Family", fields::<Family>()),
        ("Idea", fields::<Idea>()),
        ("MutationResult", fields::<MutationResult>()),
        ("Project", fields::<Project>()),
        ("RevisionInfo", fields::<RevisionInfo>()),
        ("Source", fields::<Source>()),
        ("VisualEdge", fields::<VisualEdge>()),
        ("VisualNode", fields::<VisualNode>()),
    ]);
    let output = json!({
        "contractVersion": CONTRACT_VERSION,
        "generator": "schemars-1.2.3",
        "interfaces": interfaces,
    });
    println!(
        "{}",
        serde_json::to_string_pretty(&output).expect("contract json")
    );
}

fn fields<T: JsonSchema>() -> BTreeMap<String, String> {
    let schema = serde_json::to_value(schemars::schema_for!(T)).expect("JSON schema");
    let definitions = schema
        .get("$defs")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    schema
        .get("properties")
        .and_then(Value::as_object)
        .expect("object schema properties")
        .iter()
        .map(|(name, property)| (name.clone(), type_name(property, &definitions)))
        .collect()
}

fn type_name(schema: &Value, definitions: &Map<String, Value>) -> String {
    if let Some(reference) = schema.get("$ref").and_then(Value::as_str) {
        let name = reference.rsplit('/').next().expect("reference name");
        let definition = definitions.get(name).expect("referenced definition");
        return if definition.get("enum").is_some() {
            type_name(definition, definitions)
        } else {
            name.to_owned()
        };
    }
    if let Some(values) = schema.get("enum").and_then(Value::as_array) {
        return values
            .iter()
            .map(|value| serde_json::to_string(value).expect("enum value"))
            .collect::<Vec<_>>()
            .join(" | ");
    }
    for union_key in ["anyOf", "oneOf"] {
        if let Some(variants) = schema.get(union_key).and_then(Value::as_array) {
            let mut types: Vec<_> = variants
                .iter()
                .map(|variant| type_name(variant, definitions))
                .collect();
            types.sort_by_key(|value| value == "null");
            return types.join(" | ");
        }
    }
    if let Some(types) = schema.get("type").and_then(Value::as_array) {
        let mut names: Vec<_> = types
            .iter()
            .map(|value| match value.as_str().expect("type name") {
                "integer" | "number" => "number",
                other => other,
            })
            .collect();
        names.sort_by_key(|value| *value == "null");
        return names.join(" | ");
    }
    match schema
        .get("type")
        .and_then(Value::as_str)
        .expect("schema type")
    {
        "integer" | "number" => "number".to_owned(),
        "array" => format!(
            "{}[]",
            type_name(schema.get("items").expect("array items"), definitions)
        ),
        other => other.to_owned(),
    }
}

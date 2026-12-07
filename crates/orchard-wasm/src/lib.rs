#![forbid(unsafe_code)]

//! Thin JSON WebAssembly transport. Domain semantics remain in `orchard-core`.

use orchard_core::{analyze, mutate, restore, revision, seed_project, snapshot, Command};
use serde_json::json;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn contract_version() -> String {
    orchard_core::CONTRACT_VERSION.to_owned()
}

#[wasm_bindgen]
pub fn seed_bundle() -> Result<String, JsError> {
    let project = seed_project();
    let analysis = analyze(&project).map_err(js_error)?;
    let encoded = snapshot(&project).map_err(js_error)?;
    let revision = revision(&encoded).map_err(js_error)?;
    serde_json::to_string(&json!({
        "project": project,
        "analysis": analysis,
        "snapshot": encoded,
        "revision": revision,
    }))
    .map_err(js_error)
}

#[wasm_bindgen]
pub fn analyze_project(project_json: &str) -> Result<String, JsError> {
    let project = serde_json::from_str(project_json).map_err(js_error)?;
    let analysis = analyze(&project).map_err(js_error)?;
    serde_json::to_string(&analysis).map_err(js_error)
}

#[wasm_bindgen]
pub fn restore_bundle(encoded: &str) -> Result<String, JsError> {
    let project = restore(encoded).map_err(js_error)?;
    let analysis = analyze(&project).map_err(js_error)?;
    let revision = revision(encoded).map_err(js_error)?;
    serde_json::to_string(&json!({
        "project": project,
        "analysis": analysis,
        "snapshot": encoded,
        "revision": revision,
    }))
    .map_err(js_error)
}

#[wasm_bindgen]
pub fn mutate_snapshot(encoded: &str, command_json: &str) -> Result<String, JsError> {
    let command: Command = serde_json::from_str(command_json).map_err(js_error)?;
    let result = mutate(encoded, command).map_err(js_error)?;
    serde_json::to_string(&result).map_err(js_error)
}

fn js_error(error: impl std::fmt::Display) -> JsError {
    JsError::new(&error.to_string())
}

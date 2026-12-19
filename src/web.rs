//! WebAssembly entry points for the browser version.

use std::collections::BTreeMap;
use wasm_bindgen::prelude::*;

fn files(files_json: &str) -> Result<BTreeMap<String, String>, JsValue> {
    serde_json::from_str(files_json).map_err(|e| JsValue::from_str(&format!("bad file list: {e}")))
}

/// Checks a project and returns the report as JSON.
/// `files_json` is an object mapping relative paths to file contents.
#[wasm_bindgen]
pub fn check(files_json: &str, all_targets: bool) -> Result<String, JsValue> {
    let r = crate::check_files(files(files_json)?, all_targets).map_err(|e| JsValue::from_str(&e))?;
    serde_json::to_string(&r).map_err(|e| JsValue::from_str(&e.to_string()))
}

/// Checks a project and returns the Markdown report.
#[wasm_bindgen]
pub fn check_markdown(files_json: &str, all_targets: bool) -> Result<String, JsValue> {
    let r = crate::check_files(files(files_json)?, all_targets).map_err(|e| JsValue::from_str(&e))?;
    let opts = crate::Options { all_targets, all_locations: true, color: false };
    Ok(crate::report::markdown(&r, &opts))
}

#[wasm_bindgen]
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

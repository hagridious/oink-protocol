//! Pure `oink.ext/1` model shared by server and wasm; validation stays in `oink-core/src/ext/manifest.rs`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::limits::{
    DEFAULT_BUDGET_MS, DEFAULT_CARD_H, DEFAULT_CARD_W, DEFAULT_INPUT, DEFAULT_MAX_H, DEFAULT_MIN_H, DEFAULT_MIN_W,
    DEFAULT_POSTER_TIMEOUT_MS,
};

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Size {
    pub w: u32,
    pub h: u32,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Renderer {
    #[serde(default)]
    pub entry: Option<String>,
    pub view: String,
    #[serde(default)]
    pub styles: Vec<String>,
    #[serde(default)]
    pub locales: Vec<String>,
    #[serde(default = "default_poster")]
    pub poster: String,
    #[serde(default)]
    pub keep_alive: bool,
    #[serde(default)]
    pub tick: bool,
    #[serde(default = "default_budget_ms")]
    pub budget_ms: u32,
    #[serde(default = "default_poster_timeout_ms")]
    pub poster_timeout_ms: u64,
    #[serde(default)]
    pub default_size: Option<Size>,
    #[serde(default)]
    pub min_size: Option<Size>,
    #[serde(default)]
    pub max_height: Option<u64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Group {
    pub title: String,
    pub fields: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Template {
    pub label: String,
    pub field: String,
    pub value: Value,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Help {
    pub label: String,
    pub url: String,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Ui {
    #[serde(default)]
    pub order: Vec<String>,
    #[serde(default)]
    pub widgets: BTreeMap<String, String>,
    #[serde(default)]
    pub hidden: Vec<String>,
    #[serde(default)]
    pub groups: Vec<Group>,
    #[serde(default)]
    pub templates: Vec<Template>,
    #[serde(default)]
    pub help: Vec<Help>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Action {
    pub id: String,
    #[serde(default = "default_action_group")]
    pub group: String,
    pub label: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default = "default_action_params")]
    pub params: Value,
    #[serde(default = "default_true")]
    pub idempotent: bool,
    #[serde(default)]
    pub sensitive: bool,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CardType {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub summary: Option<String>,
    pub title: Option<String>,
    #[serde(default)]
    pub search: Vec<String>,
    #[serde(default = "default_input")]
    pub input: String,
    pub schema: Value,
    #[serde(default)]
    pub ui: Option<Ui>,
    #[serde(default)]
    pub state: BTreeMap<String, String>,
    #[serde(default)]
    pub actions: Vec<Action>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Settings {
    pub schema: Value,
    #[serde(default)]
    pub ui: Option<Ui>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Manifest {
    pub format: u32,
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub summary: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    pub icon: Option<String>,
    pub version: String,
    pub api_version: u32,
    pub min_host: String,
    pub author: String,
    pub homepage: Option<String>,
    pub license: String,
    pub permissions: Vec<String>,
    #[serde(default)]
    pub outbound_hosts: Vec<String>,
    pub renderer: Renderer,
    #[serde(default)]
    pub settings: Option<Settings>,
    pub card_types: Vec<CardType>,
}

/// `/api/extensions` projection: the manifest plus the loaded `locales` files.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeManifest {
    pub id: String,
    pub version: String,
    pub icon: Option<String>,
    #[serde(default)]
    pub locales: BTreeMap<String, Value>,
    #[serde(default)]
    pub settings: Option<Settings>,
    #[serde(default)]
    pub permissions: Vec<String>,
    #[serde(default)]
    pub outbound_hosts: Vec<String>,
    pub renderer: Renderer,
    pub card_types: Vec<CardType>,
}

impl RuntimeManifest {
    pub fn from_manifest(manifest: &Manifest, locales: BTreeMap<String, Value>) -> Self {
        Self {
            id: manifest.id.clone(),
            version: manifest.version.clone(),
            icon: manifest.icon.clone(),
            locales,
            settings: manifest.settings.clone(),
            permissions: manifest.permissions.clone(),
            outbound_hosts: manifest.outbound_hosts.clone(),
            renderer: manifest.renderer.clone(),
            card_types: manifest.card_types.clone(),
        }
    }
}

fn default_poster() -> String {
    "auto".to_string()
}

fn default_budget_ms() -> u32 {
    DEFAULT_BUDGET_MS
}

fn default_poster_timeout_ms() -> u64 {
    DEFAULT_POSTER_TIMEOUT_MS
}

fn default_input() -> String {
    DEFAULT_INPUT.to_string()
}

fn default_action_group() -> String {
    "general".to_string()
}

fn default_action_params() -> Value {
    serde_json::json!({ "type": "object", "additionalProperties": false, "properties": {} })
}

fn default_true() -> bool {
    true
}

pub const MIN_W: u32 = DEFAULT_MIN_W as u32;
pub const MIN_H: u32 = DEFAULT_MIN_H as u32;
pub const DEFAULT_W: u32 = DEFAULT_CARD_W as u32;
pub const DEFAULT_H: u32 = DEFAULT_CARD_H as u32;
pub const MAX_HEIGHT: u64 = DEFAULT_MAX_H;

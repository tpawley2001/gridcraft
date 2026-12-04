//! A worksheet's What-If scenarios (XLSX `<scenarios>`, ECMA-376 Part 1 §18.3.1.76; `<scenario>`
//! §18.3.1.75; `<inputCells>` §18.3.1.52). Values are kept as read; file limits apply on save.

use serde::{Deserialize, Serialize};

/// The scenarios of one sheet.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Scenarios {
    /// 0-based index of the scenario last selected.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current: Option<u32>,
    /// 0-based index of the scenario last shown.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show: Option<u32>,
    /// The result cells of the last scenario summary, as A1 text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sqref: Option<String>,
    pub list: Vec<ScenarioDef>,
}

/// One named set of input values.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ScenarioDef {
    pub name: String,
    /// Changes are prevented while the sheet is protected.
    pub locked: bool,
    /// Hidden while the sheet is protected.
    pub hidden: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
    pub cells: Vec<ScenarioInputCell>,
}

/// One changing cell of a scenario and the value the scenario gives it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ScenarioInputCell {
    /// The cell, as A1 text.
    pub r: String,
    /// The cell was deleted from the sheet.
    pub deleted: bool,
    /// The value was undone.
    pub undone: bool,
    pub val: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub num_fmt_id: Option<u32>,
}

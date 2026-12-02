use gridcraft_model::{ScenarioDef, ScenarioInputCell, Scenarios};

use crate::cmd::stash;

use super::{
    Cell, CellRef, Deserialize, EngineError, HashMap, Json, Result, Serialize, Session, Sheet, StyleId, Trial, Value, Workbook, bad, bool_param,
    cell_list, edit, json, json_value, str_param, value_json,
};

// ---------------------------------------------------------------- scenarios

/// Stash key ([`crate::cmd::stash`]) of the scenario list older versions kept as JSON in hidden
/// workbook names. It is still read, and moved into the sheets' own lists on the next write.
const SCENARIO_KEY: &str = "scenarios";

const MAX_SCENARIO_CELLS: usize = 32;

const MAX_SCENARIOS: usize = 1000;

/// Excel's limit on a scenario's name and comment.
const MAX_SCENARIO_TEXT: usize = 255;

/// The engine's view of one scenario; the sheet's own list ([`gridcraft_model::Scenarios`], what
/// .xlsx `<scenarios>` reads and writes) is where it is stored.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Scenario {
    pub name: String,
    pub sheet: String,
    pub changing: String,
    pub values: Vec<Json>,
    #[serde(default)]
    pub comment: String,
}

/// A stored input value as JSON: a finite number is a number (a whole one as an integer, so `7`
/// reads back as `7`), anything else text.
fn val_json(v: &str) -> Json {
    match v.parse::<f64>() {
        Ok(n) if n.is_finite() => {
            if n.fract() == 0.0 && n.abs() < 9_007_199_254_740_992.0 {
                json!(n as i64)
            } else {
                json!(n)
            }
        }
        _ => Json::String(v.to_string()),
    }
}

/// A scenario value as the text an input cell stores.
fn json_val(v: &Json) -> String {
    match v {
        Json::Number(n) => n.as_f64().map(|f| f.to_string()).unwrap_or_else(|| n.to_string()),
        Json::String(t) => t.clone(),
        Json::Bool(b) => if *b { "TRUE" } else { "FALSE" }.to_string(),
        Json::Null => String::new(),
        other => other.to_string(),
    }
}

fn from_def(def: &ScenarioDef, sheet: &str) -> Scenario {
    Scenario {
        name: def.name.clone(),
        sheet: sheet.to_string(),
        changing: def.cells.iter().map(|c| c.r.as_str()).collect::<Vec<_>>().join(","),
        values: def.cells.iter().map(|c| val_json(&c.val)).collect(),
        comment: def.comment.clone().unwrap_or_default(),
    }
}

fn legacy_scenarios(wb: &Workbook) -> Vec<Scenario> {
    stash::get_json(wb, SCENARIO_KEY).and_then(|v| serde_json::from_value(v).ok()).unwrap_or_default()
}

/// Every sheet's scenarios, sheet by sheet; then, per sheet, those of the legacy hidden-name list
/// that sheet doesn't already have.
pub(crate) fn load_scenarios(wb: &Workbook) -> Vec<Scenario> {
    let legacy = legacy_scenarios(wb);
    let mut out = Vec::new();
    for sh in &wb.sheets {
        let start = out.len();
        if let Some(sc) = &sh.scenarios {
            out.extend(sc.list.iter().map(|d| from_def(d, &sh.name)));
        }
        for l in legacy.iter().filter(|l| l.sheet.eq_ignore_ascii_case(&sh.name)) {
            if out.get(start..).is_some_and(|own| own.iter().all(|x: &Scenario| !x.name.eq_ignore_ascii_case(&l.name))) {
                out.push(Scenario { sheet: sh.name.clone(), ..l.clone() });
            }
        }
    }
    out
}

/// Writes the scenario list into each sheet's own list and drops the legacy hidden names. Flags
/// the file gave a scenario (and its cells, while they are the same cells) are kept, and the
/// sheet's current and shown scenario stay on the same scenario.
fn store_scenarios(wb: &mut Workbook, list: &[Scenario]) -> Result<()> {
    stash::remove(wb, SCENARIO_KEY);
    let user = Some(wb.props.last_modified_by.clone()).filter(|u| !u.is_empty());
    for sh in wb.sheets.iter_mut() {
        let old = sh.scenarios.as_ref();
        let old_list: &[ScenarioDef] = old.map(|o| o.list.as_slice()).unwrap_or_default();
        let mut defs = Vec::new();
        // For each old scenario, where it is now.
        let mut moved: Vec<Option<u32>> = vec![None; old_list.len()];
        for sc in list.iter().filter(|x| x.sheet.eq_ignore_ascii_case(&sh.name)) {
            let refs: Vec<&str> = sc.changing.split(',').map(str::trim).filter(|r| !r.is_empty()).collect();
            let prior = old_list.iter().position(|d| d.name.eq_ignore_ascii_case(&sc.name));
            let prior_def = prior.and_then(|i| old_list.get(i));
            let same_cells = prior_def.is_some_and(|d| d.cells.len() == refs.len() && d.cells.iter().zip(&refs).all(|(c, r)| c.r == *r));
            let cells = refs
                .iter()
                .enumerate()
                .map(|(k, r)| {
                    let val = sc.values.get(k).map(json_val).unwrap_or_default();
                    match prior_def.and_then(|d| d.cells.get(k)).filter(|_| same_cells) {
                        Some(c) => ScenarioInputCell { r: (*r).to_string(), val, ..c.clone() },
                        None => ScenarioInputCell { r: (*r).to_string(), val, ..Default::default() },
                    }
                })
                .collect();
            if let Some(slot) = prior.and_then(|i| moved.get_mut(i)) {
                *slot = u32::try_from(defs.len()).ok();
            }
            defs.push(ScenarioDef {
                name: sc.name.clone(),
                locked: prior_def.is_none_or(|d| d.locked),
                hidden: prior_def.is_some_and(|d| d.hidden),
                user: match prior_def {
                    Some(d) => d.user.clone(),
                    None => user.clone(),
                },
                comment: Some(sc.comment.clone()).filter(|c| !c.is_empty()),
                cells,
            });
        }
        let remap = |i: Option<u32>| i.and_then(|i| moved.get(i as usize).copied().flatten());
        let new = (!defs.is_empty()).then(|| Scenarios {
            current: remap(old.and_then(|o| o.current)),
            show: remap(old.and_then(|o| o.show)),
            sqref: old.and_then(|o| o.sqref.clone()),
            list: defs,
        });
        if sh.scenarios != new {
            std::sync::Arc::make_mut(sh).scenarios = new;
        }
    }
    Ok(())
}

/// Moves scenarios an older version kept in hidden workbook names into the sheets' own lists, so
/// a save writes them where Excel reads them. Those of a sheet that no longer exists are dropped.
pub(crate) fn migrate_legacy_scenarios(wb: &mut Workbook) {
    if stash::get(wb, SCENARIO_KEY).is_none() {
        return;
    }
    let list = load_scenarios(wb);
    let _ = store_scenarios(wb, &list);
}

fn scenario_json(sc: &Scenario) -> Json {
    json!({"name": sc.name, "sheet": sc.sheet, "changing": sc.changing, "values": sc.values, "comment": sc.comment})
}

pub(super) fn scenario_list(s: &mut Session, p: &Json) -> Result<Json> {
    let d = s.doc()?;
    let sheet = str_param(p, "sheet").map(str::to_string).unwrap_or_else(|| d.wb.active().map(|s| s.name.clone()).unwrap_or_default());
    let list: Vec<Json> =
        load_scenarios(&d.wb).iter().filter(|sc| sheet == "*" || sc.sheet.eq_ignore_ascii_case(&sheet)).map(scenario_json).collect();
    Ok(json!({"scenarios": list}))
}

pub(super) fn scenario_add(s: &mut Session, p: &Json) -> Result<Json> {
    const CMD: &str = "data.scenarioAdd";
    let name = str_param(p, "name").map(str::trim).filter(|n| !n.is_empty()).ok_or_else(|| bad(CMD, "missing `name`"))?.to_string();
    if name.chars().count() > MAX_SCENARIO_TEXT {
        return Err(bad(CMD, "the name is too long (255 characters max)"));
    }
    let comment = str_param(p, "comment").unwrap_or("").to_string();
    if comment.chars().count() > MAX_SCENARIO_TEXT {
        return Err(bad(CMD, "the comment is too long (255 characters max)"));
    }
    let changing = str_param(p, "changing").ok_or_else(|| bad(CMD, "missing `changing`"))?.to_string();
    let d = s.doc()?;
    let (si, cells) = cell_list(&d.wb, &changing, CMD, MAX_SCENARIO_CELLS)?;
    if cells.is_empty() {
        return Err(bad(CMD, "no changing cells"));
    }
    let sh = d.wb.sheet(si).ok_or(EngineError::NoDocument)?;
    let values: Vec<Json> = match p.get("values").and_then(Json::as_array) {
        Some(a) => {
            if a.len() != cells.len() {
                return Err(bad(CMD, format!("{} values for {} changing cells", a.len(), cells.len())));
            }
            a.clone()
        }
        None => cells.iter().map(|c| value_json(&sh.value(*c))).collect(),
    };
    let changing = cells.iter().map(|c| c.a1()).collect::<Vec<_>>().join(",");
    let sc = Scenario { name: name.clone(), sheet: sh.name.clone(), changing, values, comment };
    let replace = bool_param(p, "replace").unwrap_or(false);
    let mut list = load_scenarios(&d.wb);
    match list.iter().position(|x| x.name.eq_ignore_ascii_case(&name) && x.sheet.eq_ignore_ascii_case(&sc.sheet)) {
        Some(i) if replace => {
            check_scenario_unprotected(&d.wb, &sc)?;
            if let Some(slot) = list.get_mut(i) {
                *slot = sc.clone();
            }
        }
        Some(_) => return Err(EngineError::Other(format!("A scenario named '{name}' already exists on this sheet."))),
        None => {
            if list.len() >= MAX_SCENARIOS {
                return Err(bad(CMD, "too many scenarios"));
            }
            list.push(sc.clone());
        }
    }
    edit(s, |cx| store_scenarios(&mut cx.wb, &list))?;
    Ok(scenario_json(&sc))
}

/// Excel won't replace or delete the scenarios of a protected sheet.
fn check_scenario_unprotected(wb: &Workbook, sc: &Scenario) -> Result<()> {
    if wb.sheet_index(&sc.sheet).and_then(|si| wb.sheet(si)).is_some_and(Sheet::is_protected) {
        return Err(EngineError::Other(crate::cmd::PROTECTED.into()));
    }
    Ok(())
}

fn find_scenario(wb: &Workbook, p: &Json, cmd: &str) -> Result<(Vec<Scenario>, usize)> {
    let name = str_param(p, "name").ok_or_else(|| bad(cmd, "missing `name`"))?;
    let list = load_scenarios(wb);
    let active = wb.active().map(|s| s.name.clone()).unwrap_or_default();
    let i = list
        .iter()
        .position(|x| x.name.eq_ignore_ascii_case(name) && x.sheet.eq_ignore_ascii_case(&active))
        .or_else(|| list.iter().position(|x| x.name.eq_ignore_ascii_case(name)))
        .ok_or_else(|| bad(cmd, format!("no scenario named `{name}`")))?;
    Ok((list, i))
}

pub(super) fn scenario_show(s: &mut Session, p: &Json) -> Result<Json> {
    const CMD: &str = "data.scenarioShow";
    let d = s.doc()?;
    let (list, i) = find_scenario(&d.wb, p, CMD)?;
    let sc = list.get(i).cloned().ok_or_else(|| bad(CMD, "no such scenario"))?;
    let si = d.wb.sheet_index(&sc.sheet).ok_or_else(|| bad(CMD, format!("the scenario's sheet `{}` no longer exists", sc.sheet)))?;
    let (_, cells) = cell_list(&d.wb, &sc.changing, CMD, MAX_SCENARIO_CELLS)?;
    // A changing cell merged after the scenario was captured: Excel won't write part of a merge.
    if let Some(sh) = d.wb.sheet(si)
        && cells.iter().any(|c| sh.merge_at(*c).is_some_and(|m| !m.is_single()))
    {
        return Err(EngineError::Other("Cannot show this scenario: a changing cell is in a merged range.".into()));
    }
    edit(s, |cx| {
        for (c, v) in cells.iter().zip(sc.values.iter()) {
            // Stored numbers are values, not typed text: entering them through the parser would
            // apply percent entry (9 -> 9%) to a Percentage-formatted cell.
            // Captured text stays text: "=1+1" must not become a formula, nor "TRUE" a Boolean.
            let style = cx.wb.sheet(si).map(|sh| sh.style_id(*c)).unwrap_or_default();
            let cell = match v.as_f64() {
                Some(n) => Some(Cell { value: Value::Number(n), formula: None, style, py: None }),
                None => {
                    let typed = crate::cmd::edit::input_to_cell(&crate::cmd::edit::json_to_input(v), si, *c, &mut cx.wb)?;
                    match (v.as_str(), &typed) {
                        (Some(t), Some(cell)) if cell.formula.is_some() || matches!(cell.value, Value::Bool(_)) => {
                            Some(Cell { value: Value::text(t), formula: None, style, py: None })
                        }
                        _ => typed,
                    }
                }
            };
            let sh = cx.sheet_mut(si)?;
            match cell {
                Some(cell) => sh.set_cell(*c, cell),
                None => {
                    sh.remove_cell(*c);
                }
            }
            cx.touch(si, *c);
        }
        // Moves legacy scenarios too, so the index below is the stored one.
        store_scenarios(&mut cx.wb, &list)?;
        let shown = list.iter().filter(|x| x.sheet.eq_ignore_ascii_case(&sc.sheet)).position(|x| x.name.eq_ignore_ascii_case(&sc.name));
        if let Some(scs) = cx.sheet_mut(si)?.scenarios.as_mut() {
            let shown = shown.and_then(|k| u32::try_from(k).ok());
            scs.show = shown;
            scs.current = shown;
        }
        Ok(())
    })?;
    Ok(scenario_json(&sc))
}

pub(super) fn scenario_delete(s: &mut Session, p: &Json) -> Result<Json> {
    let d = s.doc()?;
    let (mut list, i) = find_scenario(&d.wb, p, "data.scenarioDelete")?;
    if let Some(sc) = list.get(i) {
        check_scenario_unprotected(&d.wb, sc)?;
    }
    let removed = list.remove(i);
    edit(s, |cx| store_scenarios(&mut cx.wb, &list))?;
    Ok(json!({"deleted": removed.name}))
}

/// Most changing-cell-by-scenario cells one Scenario Summary writes.
const MAX_SUMMARY_CELLS: usize = 1_000_000;

pub(super) fn scenario_summary(s: &mut Session, p: &Json) -> Result<Json> {
    const CMD: &str = "data.scenarioSummary";
    let d = s.doc()?;
    let si = d.wb.active_sheet();
    let sh = d.wb.sheet(si).ok_or(EngineError::NoDocument)?;
    let scenarios: Vec<Scenario> = load_scenarios(&d.wb).into_iter().filter(|x| x.sheet.eq_ignore_ascii_case(&sh.name)).collect();
    if scenarios.is_empty() {
        return Err(EngineError::Other("There are no scenarios on this sheet.".into()));
    }
    let results: Vec<CellRef> = match str_param(p, "resultCells").map(str::trim).filter(|t| !t.is_empty()) {
        Some(t) => {
            let (rsi, cells) = cell_list(&d.wb, t, CMD, 255)?;
            if rsi != si {
                return Err(bad(CMD, "result cells must be on the scenarios' sheet"));
            }
            cells
        }
        None => vec![],
    };
    // Changing cells of every scenario, first-seen order; per scenario its values.
    let mut changing: Vec<CellRef> = Vec::new();
    let mut per: Vec<HashMap<CellRef, Value>> = Vec::new();
    let mut seen: std::collections::HashSet<CellRef> = Default::default();
    for sc in &scenarios {
        let (_, cells) = cell_list(&d.wb, &sc.changing, CMD, MAX_SCENARIO_CELLS)?;
        let mut m = HashMap::new();
        for (c, v) in cells.iter().zip(sc.values.iter()) {
            if seen.insert(*c) {
                changing.push(*c);
            }
            m.insert(*c, json_value(v, &d.wb));
        }
        per.push(m);
    }
    // The summary has a cell for every changing cell in every scenario, filled from the current
    // value where a scenario doesn't set it, so small disjoint scenarios multiply.
    // Each result cell is a row of the summary too, with a cell per scenario.
    if changing.len().saturating_add(results.len()).saturating_mul(per.len()) > MAX_SUMMARY_CELLS {
        return Err(bad(CMD, "the scenarios together change too many cells for a summary"));
    }
    let current: Vec<Value> = changing.iter().map(|c| sh.value(*c)).collect();
    let current_results: Vec<Value> = results.iter().map(|c| sh.value(*c)).collect();
    let mut trial = Trial::new(d);
    let reads: Vec<(usize, CellRef)> = results.iter().map(|c| (si, *c)).collect();
    let scenario_results: Vec<Vec<Value>> = per
        .iter()
        .map(|m| {
            let sets: Vec<(usize, CellRef, Value)> = m.iter().map(|(c, v)| (si, *c, v.clone())).collect();
            trial.run(&sets, &reads)
        })
        .collect();
    let fmt_of = |c: CellRef| d.wb.styles.get(sh.style_id(c)).num_fmt.clone();
    let changing_fmts: Vec<_> = changing.iter().map(|c| fmt_of(*c)).collect();
    let result_fmts: Vec<_> = results.iter().map(|c| fmt_of(*c)).collect();
    let name = (1..)
        .map(|n| if n == 1 { "Scenario Summary".to_string() } else { format!("Scenario Summary {n}") })
        .find(|n| d.wb.sheet_index(n).is_none())
        .unwrap_or_else(|| "Scenario Summary".into());
    let names: Vec<String> = scenarios.iter().map(|x| x.name.clone()).collect();
    let new_index = edit(s, |cx| {
        let bold = cx.wb.styles.derive(StyleId::DEFAULT, |st| st.font.bold = true);
        let mut sheet = Sheet::new(name.clone());
        let put = |sheet: &mut Sheet, row: u32, col: u32, v: Value, style: StyleId| {
            sheet.set_cell(CellRef::new(row, col), Cell { value: v, formula: None, style, py: None });
        };
        put(&mut sheet, 1, 1, Value::text("Scenario Summary"), bold);
        put(&mut sheet, 2, 2, Value::text("Current Values:"), bold);
        for (k, n) in names.iter().enumerate() {
            put(&mut sheet, 2, 3 + k as u32, Value::text(n.as_str()), bold);
        }
        put(&mut sheet, 3, 1, Value::text("Changing Cells:"), bold);
        let mut row = 4u32;
        for (i, c) in changing.iter().enumerate() {
            let fmt = changing_fmts.get(i).cloned().unwrap_or_default();
            let st = cx.wb.styles.derive(StyleId::DEFAULT, |st| st.num_fmt = fmt);
            put(&mut sheet, row, 1, Value::text(format!("${}${}", gridcraft_core::col_to_letters(c.col), c.row + 1)), StyleId::DEFAULT);
            let cur = current.get(i).cloned().unwrap_or_default();
            put(&mut sheet, row, 2, cur.clone(), st);
            for (k, m) in per.iter().enumerate() {
                put(&mut sheet, row, 3 + k as u32, m.get(c).cloned().unwrap_or_else(|| cur.clone()), st);
            }
            row += 1;
        }
        if !results.is_empty() {
            put(&mut sheet, row, 1, Value::text("Result Cells:"), bold);
            row += 1;
            for (i, c) in results.iter().enumerate() {
                let fmt = result_fmts.get(i).cloned().unwrap_or_default();
                let st = cx.wb.styles.derive(StyleId::DEFAULT, |st| st.num_fmt = fmt);
                put(&mut sheet, row, 1, Value::text(format!("${}${}", gridcraft_core::col_to_letters(c.col), c.row + 1)), StyleId::DEFAULT);
                put(&mut sheet, row, 2, current_results.get(i).cloned().unwrap_or_default(), st);
                for (k, r) in scenario_results.iter().enumerate() {
                    put(&mut sheet, row, 3 + k as u32, r.get(i).cloned().unwrap_or_default(), st);
                }
                row += 1;
            }
        }
        put(
            &mut sheet,
            row + 1,
            1,
            Value::text("Notes: Current Values column represents values of changing cells at time Scenario Summary Report was created."),
            StyleId::DEFAULT,
        );
        sheet.cols.insert(1, gridcraft_model::LineInfo { size: Some(110.0), ..Default::default() });
        sheet.cols.insert(2, gridcraft_model::LineInfo { size: Some(100.0), ..Default::default() });
        cx.wb.sheets.push(std::sync::Arc::new(sheet));
        cx.structural = true;
        Ok(cx.wb.sheets.len() - 1)
    })?;
    s.doc_mut()?.wb_switch_sheet(new_index);
    Ok(json!({"sheet": name, "scenarios": names.len(), "changingCells": changing.len(), "resultCells": results.len()}))
}

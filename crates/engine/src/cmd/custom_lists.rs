//! Custom Lists (File › Options › Advanced › Edit Custom Lists): lists kept with the
//! application's options ([`crate::Prefs::custom_lists`]), not in the workbook. AutoFill
//! continues them and the Sort dialog offers them as a key's order.

use serde_json::{Value as Json, json};

use super::{CommandSpec, Result, Session, always, bad, cmd, has_doc, target_range, target_sheet};

/// The most lists kept.
pub const MAX_LISTS: usize = 1_000;
/// The most items in one list.
pub const MAX_ITEMS: usize = 4_096;
/// The most characters in one item.
pub const MAX_ITEM_CHARS: usize = 255;

pub fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(query "options.customLists", "Custom Lists", [], None, "{} → {lists: [[item, …], …]}: the custom lists saved with the application's options (not the built-in day and month lists)", always, list),
        cmd!(noundo "options.addCustomList", "Add Custom List", [], None, "{items: [string]} → {index}: items are trimmed and empty ones dropped; at least one must be left", always, add),
        cmd!(noundo "options.replaceCustomList", "Edit Custom List", [], None, "{index, items: [string]}: replaces a saved list's items (cleaned as for options.addCustomList)", always, replace),
        cmd!(noundo "options.deleteCustomList", "Delete Custom List", [], None, "{index}", always, delete),
        cmd!(noundo "options.importCustomList", "Import Custom List", [], None, "{range} → {index}: a new list from the displayed text of a one-row or one-column range, skipping blank cells", has_doc, import),
    ]
}

fn list(s: &mut Session, _: &Json) -> Result<Json> {
    Ok(json!({"lists": s.prefs.custom_lists}))
}

/// Trimmed, non-empty items within the bounds.
fn clean<'a>(cmd: &str, items: impl Iterator<Item = &'a str>) -> Result<Vec<String>> {
    let mut out = Vec::new();
    for item in items {
        let t = item.trim();
        if t.is_empty() {
            continue;
        }
        if t.chars().count() > MAX_ITEM_CHARS {
            return Err(bad(cmd, format!("an item is longer than {MAX_ITEM_CHARS} characters")));
        }
        if out.len() >= MAX_ITEMS {
            return Err(bad(cmd, format!("a list holds at most {MAX_ITEMS} items")));
        }
        out.push(t.to_string());
    }
    if out.is_empty() {
        return Err(bad(cmd, "the list has no items"));
    }
    Ok(out)
}

fn items_param(cmd: &str, p: &Json) -> Result<Vec<String>> {
    let Some(arr) = p.get("items").and_then(Json::as_array) else { return Err(bad(cmd, "missing `items`")) };
    if arr.iter().any(|v| !v.is_string()) {
        return Err(bad(cmd, "`items` must be strings"));
    }
    clean(cmd, arr.iter().filter_map(Json::as_str))
}

fn index_param(s: &Session, cmd: &str, p: &Json) -> Result<usize> {
    p.get("index")
        .and_then(Json::as_u64)
        .and_then(|i| usize::try_from(i).ok())
        .filter(|&i| i < s.prefs.custom_lists.len())
        .ok_or_else(|| bad(cmd, "no custom list at `index`"))
}

fn push(s: &mut Session, cmd: &str, items: Vec<String>) -> Result<Json> {
    if s.prefs.custom_lists.len() >= MAX_LISTS {
        return Err(bad(cmd, format!("at most {MAX_LISTS} custom lists can be kept")));
    }
    s.prefs.custom_lists.push(items);
    Ok(json!({"index": s.prefs.custom_lists.len() - 1}))
}

fn add(s: &mut Session, p: &Json) -> Result<Json> {
    let items = items_param("options.addCustomList", p)?;
    push(s, "options.addCustomList", items)
}

fn replace(s: &mut Session, p: &Json) -> Result<Json> {
    let i = index_param(s, "options.replaceCustomList", p)?;
    let items = items_param("options.replaceCustomList", p)?;
    if let Some(slot) = s.prefs.custom_lists.get_mut(i) {
        *slot = items;
    }
    Ok(json!({"index": i}))
}

fn delete(s: &mut Session, p: &Json) -> Result<Json> {
    let i = index_param(s, "options.deleteCustomList", p)?;
    s.prefs.custom_lists.remove(i);
    Ok(Json::Null)
}

fn import(s: &mut Session, p: &Json) -> Result<Json> {
    const CMD: &str = "options.importCustomList";
    let sheet = target_sheet(s, p)?;
    let r = target_range(s, p)?;
    if r.width() != 1 && r.height() != 1 {
        return Err(bad(CMD, "import from a single row or a single column"));
    }
    let d = s.doc()?;
    let Some(sh) = d.wb.sheet(sheet) else { return Err(bad(CMD, "no such sheet")) };
    // Only the used part of a whole row or column holds anything.
    let r = match sh.used_range().and_then(|u| r.intersection(&u)) {
        Some(r) => r,
        None => return Err(bad(CMD, "the range has no items")),
    };
    if r.count() > (MAX_ITEMS as u64).saturating_mul(16) {
        return Err(bad(CMD, format!("a list holds at most {MAX_ITEMS} items")));
    }
    let texts: Vec<String> = (r.start.row..=r.end.row)
        .flat_map(|row| (r.start.col..=r.end.col).map(move |col| gridcraft_core::CellRef::new(row, col)))
        .map(|c| crate::display::value_text(&d.wb, sh, c))
        .collect();
    let items = clean(CMD, texts.iter().map(String::as_str))?;
    push(s, CMD, items)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inputs_beyond_the_bounds_are_refused() {
        let mut s = Session::new();
        let long = "x".repeat(MAX_ITEM_CHARS + 1);
        assert!(s.execute("options.addCustomList", json!({"items": [long]})).is_err());
        let many: Vec<String> = (0..=MAX_ITEMS).map(|i| i.to_string()).collect();
        assert!(s.execute("options.addCustomList", json!({"items": many})).is_err());
        for _ in 0..MAX_LISTS {
            s.execute("options.addCustomList", json!({"items": ["a"]})).unwrap();
        }
        assert!(s.execute("options.addCustomList", json!({"items": ["b"]})).is_err());
        assert_eq!(s.prefs.custom_lists.len(), MAX_LISTS);
    }

    #[test]
    fn editing_lists_leaves_the_workbook_clean() {
        let mut s = Session::new();
        s.new_workbook();
        s.execute("options.addCustomList", json!({"items": ["a", "b"]})).unwrap();
        s.execute("options.deleteCustomList", json!({"index": 0})).unwrap();
        assert!(!s.doc().unwrap().is_dirty());
    }
}

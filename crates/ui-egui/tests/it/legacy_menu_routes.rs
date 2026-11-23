//! Excel 2003 menu access keys that Excel still accepts after Alt ("Office 2003 access key: continue typing the menu
//! key"): each legacy route finishes on the command or dialog Excel opens. Menu items that open a dialog in Excel
//! open it here too, instead of running the command with empty params. From storytold/gridcraft#3454 by REYBORN.

use gridcraft_ui_egui::keytips::Action;
use gridcraft_ui_egui::keytips::keytip_table::{Entry, lookup};

#[test]
fn legacy_menu_routes_finish_on_excels_command_or_dialog() {
    let routes: &[(&str, Action)] = &[
        ("AD", Action::Dialog("consolidate")),               // Consolidate
        ("OE", Action::Dialog("formatCells")),               // Format Cells
        ("OD", Action::Dialog("manageRules")),               // Conditional Formatting
        ("DL", Action::Dialog("dataValidation")),            // Validation
        ("DB", Action::Dialog("subtotal")),                  // Subtotal
        ("DE", Action::Dialog("textToColumns")),             // Text to Columns
        ("DFA", Action::Dialog("advancedFilter")),           // Advanced Filter
        ("DFS", Action::Command("data.clearFilter")),        // Show All
        ("DGE", Action::Dialog("outlineSettings")),          // Outline Settings
        ("DIC", Action::Command("insert.table")),            // Create List
        ("DIR", Action::Dialog("tableResize")),              // Resize List
        ("DIT", Action::Command("table.totalRow")),          // Total Row
        ("DIV", Action::Command("table.convertToRange")),    // Convert to Range
        ("DN", Action::Dialog("consolidate")),               // Consolidate
        ("DP", Action::Command("insert.pivotTable")),        // PivotTable and PivotChart Report
        ("DR", Action::Command("pivot.refresh")),            // Refresh Data
        ("EAF", Action::Command("edit.clearFormats")),       // Clear Formats
        ("EC", Action::Command("edit.copy")),                // Copy
        ("EID", Action::Command("edit.fillDown")),           // Fill Down
        ("EIJ", Action::Command("home.justify")),            // Fill Justify
        ("EIL", Action::Command("edit.fillLeft")),           // Fill Left
        ("EIR", Action::Command("edit.fillRight")),          // Fill Right
        ("EIS", Action::Dialog("series")),                   // Fill Series
        ("EIU", Action::Command("edit.fillUp")),             // Fill Up
        ("EP", Action::Command("edit.paste")),               // Paste
        ("ET", Action::Command("edit.cut")),                 // Cut
        ("EU", Action::Command("edit.undo")),                // Undo
        ("FS", Action::Command("file.save")),                // Save
        ("FV", Action::Command("file.print")),               // Print Preview
        ("IH", Action::Command("insert.recommendedCharts")), // Insert Chart
        ("II", Action::Dialog("insertLink")),                // Insert Hyperlink
        ("INP", Action::Dialog("pasteName")),                // Paste Name
        ("OCS", Action::Dialog("defaultWidth")),             // Standard Column Width
        ("TG", Action::Dialog("goalSeek")),                  // Goal Seek
        ("TK", Action::Dialog("errorChecking")),             // Error Checking
        ("TMM", Action::Dialog("macros")),                   // Macros
        ("TMR", Action::Dialog("recordMacro")),              // Record Macro
        ("TPA", Action::Dialog("allowEditRanges")),          // Allow Users to Edit Ranges
        ("TPP", Action::Dialog("protectSheet")),             // Protect Sheet
        ("TPW", Action::Dialog("protectWorkbook")),          // Protect Workbook
        ("TS", Action::Dialog("spelling")),                  // Spelling
        ("TUE", Action::Command("formulas.traceError")),     // Trace Error
        ("TUF", Action::Dialog("evaluateFormula")),          // Evaluate Formula
        ("TUW", Action::Command("formulas.watchWindow")),    // Watch Window
        ("TV", Action::Dialog("solver")),                    // Solver
        ("VC", Action::Command("review.showAllNotes")),      // Show All Notes
        ("VF", Action::Command("view.formulaBar")),          // Toggle Formula Bar
        ("VH", Action::Dialog("headerFooter")),              // Header and Footer
    ];
    let wrong: Vec<String> = routes
        .iter()
        .filter(|(seq, want)| lookup(seq) != Some(Entry::Finish(*want)))
        .map(|(seq, want)| format!("Alt,{}: want {want:?}, have {:?}", seq.chars().map(String::from).collect::<Vec<_>>().join(","), lookup(seq)))
        .collect();
    assert!(wrong.is_empty(), "{} of {} legacy routes wrong:\n{}", wrong.len(), routes.len(), wrong.join("\n"));
}

#[test]
fn legacy_menu_routes_with_fixed_params_open_the_right_form() {
    // Edit > Replace opens Find and Replace on its Replace tab; Insert > Page Break inserts one; Insert > Comment is a
    // plain note (Excel 2003 had no threaded comments); Insert > Picture > From File places the picture over cells.
    let has = |seq: &str, param: &str| match lookup(seq) {
        Some(Entry::Finish(Action::DialogWith(_, p) | Action::CommandWith(_, p))) => p.replace(' ', "").contains(param),
        _ => false,
    };
    assert!(matches!(lookup("EE"), Some(Entry::Finish(Action::DialogWith("find", _)))) && has("EE", "\"replace\":true"), "{:?}", lookup("EE"));
    assert!(
        matches!(lookup("IB"), Some(Entry::Finish(Action::CommandWith("pageLayout.breaks", _)))) && has("IB", "\"insert\":true"),
        "{:?}",
        lookup("IB")
    );
    assert!(matches!(lookup("IM"), Some(Entry::Finish(Action::DialogWith("comment", _)))) && has("IM", "\"threaded\":false"), "{:?}", lookup("IM"));
    assert!(matches!(lookup("IPF"), Some(Entry::Finish(Action::DialogWith("insertPicture", _)))) && has("IPF", "overCells"), "{:?}", lookup("IPF"));
}

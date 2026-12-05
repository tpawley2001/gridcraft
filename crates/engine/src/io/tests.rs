use super::*;

fn book(rtl: bool, cells: &[(&str, gridcraft_core::Value, gridcraft_model::HAlign)]) -> Workbook {
    let mut wb = Workbook::new();
    let ids: Vec<_> = cells.iter().map(|(_, _, h)| wb.styles.derive(gridcraft_model::StyleId::DEFAULT, |st| st.align.h = *h)).collect();
    let sh = wb.sheet_mut(0).unwrap();
    sh.right_to_left = rtl;
    for ((at, value, _), id) in cells.iter().zip(ids) {
        let c = CellRef::parse(at).unwrap();
        sh.set_value(c, value.clone());
        sh.set_style(c, id);
    }
    wb
}

fn copied(wb: &Workbook, range: &str) -> String {
    let r = RangeRef::parse(range).unwrap();
    range_html(wb, 0, r, &crate::display::range_text(wb, 0, r).unwrap()).unwrap()
}

/// Isolate each native save fixture and clean it on normal return or unwinding. Set
/// `GRIDCRAFT_RETAIN_TEST_FIXTURES` to retain diagnostics on workstations that forbid cleanup.
#[cfg(not(target_arch = "wasm32"))]
fn save_fixture(label: &str) -> tempfile::TempDir {
    tempfile::Builder::new()
        .prefix(&format!("gridcraft-save-{label}-"))
        .disable_cleanup(std::env::var_os("GRIDCRAFT_RETAIN_TEST_FIXTURES").is_some())
        .tempdir()
        .unwrap()
}

/// New saves inherit the process umask just like an ordinary newly created file.
#[cfg(all(not(target_arch = "wasm32"), unix))]
#[test]
fn new_workbook_save_keeps_default_creation_permissions() {
    use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};

    let fixture = save_fixture("new-permissions");
    let reference = fixture.path().join("ordinary.txt");
    // The save asks for 0644; the reference asks for the same, so both meet the same umask.
    std::fs::OpenOptions::new().write(true).create_new(true).mode(0o644).open(&reference).unwrap();
    let saved = fixture.path().join("synthetic.xlsx");
    write_file(saved.to_str().unwrap(), b"synthetic workbook bytes").unwrap();
    let expected = std::fs::metadata(&reference).unwrap().permissions().mode() & 0o777;
    let actual = std::fs::metadata(&saved).unwrap().permissions().mode() & 0o777;
    assert_eq!(actual, expected, "a new save must use the save creation mode (0644) after umask");
    assert_eq!(std::fs::read(saved).unwrap(), b"synthetic workbook bytes");
}

#[cfg(not(target_arch = "wasm32"))]
#[cfg(unix)]
#[test]
fn stale_temporary_file_does_not_block_save_or_get_removed() {
    let fixture = save_fixture("stale");
    let dir = fixture.path();
    let stale = dir.join("book.xlsx.sctmp");
    std::fs::write(&stale, b"stale contents").unwrap();
    let dest = dir.join("book.xlsx");
    write_file(dest.to_str().unwrap(), b"new").unwrap();
    assert_eq!(std::fs::read(dest).unwrap(), b"new");
    assert_eq!(std::fs::read(stale).unwrap(), b"stale contents");
    assert_eq!(std::fs::read_dir(dir).unwrap().count(), 2);
}

#[cfg(all(not(target_arch = "wasm32"), unix))]
#[test]
fn planted_temporary_symlink_does_not_block_save_or_modify_its_target() {
    let fixture = save_fixture("planted");
    let dir = fixture.path();
    let victim = dir.join("victim.txt");
    std::fs::write(&victim, b"original").unwrap();
    let dest = dir.join("book.xlsx");
    let planted = dir.join("book.xlsx.sctmp");
    std::os::unix::fs::symlink(&victim, &planted).unwrap();
    write_file(dest.to_str().unwrap(), b"new").unwrap();
    assert_eq!(std::fs::read(victim).unwrap(), b"original");
    assert_eq!(std::fs::read(dest).unwrap(), b"new");
    assert!(std::fs::symlink_metadata(planted).unwrap().file_type().is_symlink());
}

#[cfg(all(not(target_arch = "wasm32"), unix))]
#[test]
fn atomic_save_uses_the_pinned_parent_after_a_directory_swap() {
    let fixture = save_fixture("parent-swap");
    let dir = fixture.path();
    for sub in ["allowed/sub", "outside"] {
        std::fs::create_dir_all(dir.join(sub)).unwrap();
    }
    std::fs::write(dir.join("outside/book.xlsx"), b"outside sentinel").unwrap();
    let roots = crate::file_access::AutomationRoots::new(None, Some(&dir.join("allowed"))).unwrap();
    let dest = dir.join("allowed/sub/book.xlsx");
    let (parent, name) = crate::file_access::write_parent(dest.to_str().unwrap(), roots.as_deref()).unwrap();
    std::fs::rename(dir.join("allowed/sub"), dir.join("allowed/retained-sub")).unwrap();
    std::os::unix::fs::symlink(dir.join("outside"), dir.join("allowed/sub")).unwrap();
    atomic_write(&parent, &name, b"inside saved", parent.metadata(&name)).unwrap();
    assert_eq!(std::fs::read(dir.join("outside/book.xlsx")).unwrap(), b"outside sentinel");
    assert_eq!(std::fs::read(dir.join("allowed/retained-sub/book.xlsx")).unwrap(), b"inside saved");
    assert_eq!(std::fs::read_dir(dir.join("outside")).unwrap().count(), 1);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn simultaneous_atomic_saves_do_not_share_temporary_names() {
    let fixture = save_fixture("parallel");
    let dir = fixture.path();
    let destination = dir.join("book.xlsx");
    let barrier = std::sync::Barrier::new(8);
    std::thread::scope(|scope| {
        for n in 0..8u8 {
            let destination = &destination;
            let barrier = &barrier;
            scope.spawn(move || {
                barrier.wait();
                write_file(destination.to_str().unwrap(), &[n; 64]).unwrap();
            });
        }
    });
    let saved = std::fs::read(destination).unwrap();
    assert_eq!(saved.len(), 64);
    assert!(saved.iter().all(|v| *v == saved[0]));
    assert_eq!(std::fs::read_dir(dir).unwrap().count(), 1);
}

#[cfg(not(target_arch = "wasm32"))]
#[cfg(unix)]
#[test]
fn save_keeps_the_destination_access_restrictions() {
    use std::os::unix::fs::PermissionsExt;
    let dir = std::env::temp_dir().join(format!("gridcraft-fs-safety-permissions-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let dest = dir.join("private.xlsx");
    std::fs::write(&dest, b"v1").unwrap();
    std::fs::set_permissions(&dest, std::fs::Permissions::from_mode(0o600)).unwrap();
    write_file(dest.to_str().unwrap(), b"v2").unwrap();
    let mode = std::fs::metadata(&dest).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o600);
    // The mode is set outright from the old file's, not through the umask: group and other access
    // it had stay as they were.
    for old in [0o640, 0o664] {
        std::fs::set_permissions(&dest, std::fs::Permissions::from_mode(old)).unwrap();
        write_file(dest.to_str().unwrap(), b"v3").unwrap();
        assert_eq!(std::fs::metadata(&dest).unwrap().permissions().mode() & 0o777, old);
    }
    assert!(!dir.join("private.xlsx.sctmp").exists());
    // And a brand-new file is created with the restrictive, not permissive, default.
    let fresh = dir.join("new.xlsx");
    write_file(fresh.to_str().unwrap(), b"v").unwrap();
    let mode = std::fs::metadata(&fresh).unwrap().permissions().mode() & 0o777;
    assert!(mode & 0o022 == 0, "mode {mode:o}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Without the old group, a saved file keeps the restrictive temporary mode.
#[cfg(not(target_arch = "wasm32"))]
#[cfg(unix)]
#[test]
fn restored_mode_keeps_restrictive_permissions_when_the_group_is_lost() {
    assert_eq!(super::restored_mode(0o100_664, true), Some(0o664));
    assert_eq!(super::restored_mode(0o100_664, false), None);
    assert_eq!(super::restored_mode(0o102_444, false), None, "leave the restrictive temporary mode; do not copy setgid");
    assert_eq!(super::restored_mode(0o104_755, false), None, "do not copy setuid or other-class access");
    assert_eq!(super::restored_mode(0o100_604, false), None, "members of a lost group must not gain the old other-class read access");
    assert_eq!(super::restored_mode(0o100_604, true), Some(0o604));
}

#[cfg(not(target_arch = "wasm32"))]
#[cfg(unix)]
#[test]
fn fresh_save_drops_group_and_other_write_under_a_permissive_umask() {
    use std::os::unix::fs::PermissionsExt;
    if std::env::var_os("GRIDCRAFT_UMASK_CHILD").is_none() {
        // Re-run this test in a child shell whose umask is 0002.
        let exe = std::env::current_exe().unwrap();
        let status = std::process::Command::new("sh")
            .arg("-c")
            .arg("umask 0002 && exec \"$0\" --exact io::tests::fresh_save_drops_group_and_other_write_under_a_permissive_umask")
            .arg(exe)
            .env("GRIDCRAFT_UMASK_CHILD", "1")
            .status()
            .unwrap();
        assert!(status.success());
        return;
    }
    let dir = std::env::temp_dir().join(format!("gridcraft-fs-safety-umask-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let fresh = dir.join("new.xlsx");
    write_file(fresh.to_str().unwrap(), b"v").unwrap();
    let mode = std::fs::metadata(&fresh).unwrap().permissions().mode() & 0o777;
    let _ = std::fs::remove_dir_all(&dir);
    assert!(mode & 0o022 == 0, "mode {mode:o}");
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn open_refuses_directories_and_unknowable_lengths() {
    let dir = std::env::temp_dir().join(format!("gridcraft-fs-safety-open-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    assert!(read_file(dir.to_str().unwrap()).is_err(), "a directory is not a regular file");
    assert!(read_file(dir.join("missing").to_str().unwrap()).is_err());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn html_export_refuses_an_outsized_grid_instead_of_growing_forever() {
    // #2387: the used rectangle alone bounds the output (every row writes the whole
    // column span), so a sparse sheet with one cell at A1 and another far right
    // 300 rows down is 4.9M cells → refused before a byte of `<td>` is written.
    let mut wb = Workbook::new();
    let sh = wb.sheet_mut(0).unwrap();
    sh.set_value(CellRef::new(0, 0), gridcraft_core::Value::Text("start".into()));
    sh.set_value(CellRef::new(300, 16383), gridcraft_core::Value::Text("corner".into()));
    let err = to_html(&wb, 0).unwrap_err();
    assert!(err.to_string().contains("too tall × wide"), "{err}");
    // A normal sheet is fine.
    let mut ok = Workbook::new();
    ok.sheet_mut(0).unwrap().set_value(CellRef::new(5, 2), gridcraft_core::Value::Text("t".into()));
    assert!(to_html(&ok, 0).is_ok());
}

#[test]
fn html_export_keeps_cell_hyperlinks() {
    // #4323: Excel's Web Page export writes a web link and a same-sheet link with its anchor.
    let mut wb = Workbook::new();
    let sh = wb.sheet_mut(0).unwrap();
    let text = |s: &str| gridcraft_core::Value::Text(s.into());
    for (at, label) in
        [("A1", "Visit"), ("B1", "Jump"), ("A2", "Visit"), ("B2", "Jump"), ("A5", "Target"), ("C1", "Other"), ("D1", "Bad"), ("E1", "Up")]
    {
        sh.set_value(CellRef::parse(at).unwrap(), text(label));
    }
    let link = |target: &str, tooltip: Option<&str>| gridcraft_model::Hyperlink {
        target: target.into(),
        tooltip: tooltip.map(Into::into),
        external: false,
        display: None,
    };
    sh.hyperlinks.insert(CellRef::parse("A1").unwrap(), link("https://example.com/?a=1&b=2", Some("Say \"hi\"")));
    sh.hyperlinks.insert(CellRef::parse("B1").unwrap(), link("A5", None));
    sh.hyperlinks.insert(CellRef::parse("C1").unwrap(), link("Sheet2!A1", None));
    sh.hyperlinks.insert(CellRef::parse("D1").unwrap(), link("javascript:alert(1)", None));
    sh.hyperlinks.insert(CellRef::parse("E1").unwrap(), link("#Sheet1!B2:B3", None));
    // A file outside the workbook whose name reads like a cell is no place on this sheet.
    sh.set_value(CellRef::parse("F1").unwrap(), text("File"));
    sh.hyperlinks
        .insert(CellRef::parse("F1").unwrap(), gridcraft_model::Hyperlink { target: "A5".into(), tooltip: None, external: true, display: None });
    let html = to_html(&wb, 0).unwrap();
    assert!(html.contains(">Visit</td>"), "the unlinked control stays plain: {html}");
    assert!(html.contains("<a href=\"https://example.com/?a=1&amp;b=2\" title=\"Say &quot;hi&quot;\">Visit</a>"), "{html}");
    assert!(html.contains("<a href=\"#RANGE!A5\">Jump</a>"), "{html}");
    assert!(html.contains(" id=\"RANGE!A5\">Target</td>"), "the link's anchor: {html}");
    assert!(html.contains("<a href=\"#RANGE!B2\">Up</a>") && html.contains(" id=\"RANGE!B2\">Jump</td>"), "{html}");
    // Another sheet isn't on the page, and a script link isn't written.
    assert!(html.contains(">Other</td>") && html.contains(">Bad</td>") && html.contains(">File</td>"), "{html}");
    assert!(!html.contains("javascript") && !html.contains("Sheet2"), "{html}");
    assert_eq!(html.matches("<a href").count(), 3, "{html}");
}

#[test]
fn html_export_links_only_to_cells_the_page_draws() {
    // A same-sheet link whose cell isn't drawn (past the used range, on a hidden row, inside a
    // merge) would point at nothing: it stays text. A merge's first cell is drawn.
    let mut wb = Workbook::new();
    let sh = wb.sheet_mut(0).unwrap();
    for (at, label) in [("A1", "Far"), ("B1", "Hidden"), ("C1", "Inside"), ("D1", "Merged"), ("A3", "x"), ("C4", "m"), ("D5", "y")] {
        sh.set_value(CellRef::parse(at).unwrap(), gridcraft_core::Value::Text(label.into()));
    }
    let link = |target: &str| gridcraft_model::Hyperlink { target: target.into(), tooltip: None, external: false, display: None };
    sh.hyperlinks.insert(CellRef::parse("A1").unwrap(), link("Z99"));
    sh.hyperlinks.insert(CellRef::parse("B1").unwrap(), link("A3"));
    sh.hyperlinks.insert(CellRef::parse("C1").unwrap(), link("D5"));
    sh.hyperlinks.insert(CellRef::parse("D1").unwrap(), link("C4"));
    sh.rows.insert(2, gridcraft_model::LineInfo { hidden: true, ..Default::default() });
    sh.merges.push(RangeRef::parse("C4:D5").unwrap());
    let html = to_html(&wb, 0).unwrap();
    for label in ["Far", "Hidden", "Inside"] {
        assert!(html.contains(&format!(">{label}</td>")), "{label}: {html}");
    }
    assert!(html.contains("<a href=\"#RANGE!C4\">Merged</a>") && html.contains(" id=\"RANGE!C4\">m</td>"), "{html}");
    assert_eq!(html.matches("<a href").count(), 1, "{html}");
    assert_eq!(html.matches(" id=\"RANGE!").count(), 1, "{html}");
}

#[test]
fn html_export_keeps_a_link_tooltip_within_the_page_budget() {
    // A tooltip escapes to six bytes per quote; one past the page's room fails the export instead
    // of being built in full first.
    let mut wb = Workbook::new();
    let sh = wb.sheet_mut(0).unwrap();
    sh.set_value(CellRef::new(0, 0), gridcraft_core::Value::Text("Visit".into()));
    let tooltip = "\"".repeat(45_000_000);
    sh.hyperlinks.insert(
        CellRef::new(0, 0),
        gridcraft_model::Hyperlink { target: "https://example.com".into(), tooltip: Some(tooltip), external: true, display: None },
    );
    let err = to_html(&wb, 0).unwrap_err();
    assert!(err.to_string().contains("MiB"), "{err}");
}

#[test]
fn html_export_keeps_line_breaks_inside_cells() {
    // #4357: a cell's line feed is a break in the cell, as Excel writes it, not a space.
    let mut wb = Workbook::new();
    let sh = wb.sheet_mut(0).unwrap();
    let text = |s: &str| gridcraft_core::Value::Text(s.into());
    sh.set_value(CellRef::parse("A1").unwrap(), text("alpha\nbeta"));
    sh.set_value(CellRef::parse("A2").unwrap(), text("alpha beta"));
    sh.set_value(CellRef::parse("A3").unwrap(), text("a&b\n<c>\n\nd"));
    let html = to_html(&wb, 0).unwrap();
    let br = "<br style=\"mso-data-placement:same-cell\">";
    assert!(html.contains(&format!(">alpha{br}beta</td>")), "{html}");
    assert!(html.contains(">alpha beta</td>"), "the single-line control: {html}");
    assert!(html.contains(&format!(">a&amp;b{br}&lt;c&gt;{br}{br}d</td>")), "{html}");
    // An image's alt text is an attribute: a line feed there stays a character.
    assert_eq!(esc_within("a\nb", 10).as_deref(), Some("a\nb"));
    // The break counts against the page's room like any other text.
    assert_eq!(esc_cell_within("\n", br.len() - 1), None);
    assert_eq!(esc_cell_within("\n", br.len()).as_deref(), Some(br));
}

#[test]
fn html_export_embeds_images_as_data_uris() {
    let mut wb = Workbook::new();
    wb.sheet_mut(0).unwrap().images.push(gridcraft_model::Image {
        macro_name: None,
        crop: [0.0; 4],
        camera: None,
        locks: None,
        hidden: false,
        no_print: false,
        hyperlink: None,
        name: None,
        id: 1,
        anchor: gridcraft_model::Anchor {
            cell: CellRef::new(0, 0),
            dx: 0.0,
            dy: 0.0,
            width: 72.0,
            height: 36.0,
            mode: Default::default(),
            hidden_end: None,
        },
        data: vec![1, 2, 3].into(),
        mime: "image/png".into(),
        alt: "a \"logo\"".into(),
        blip_ext: Vec::new(),
        border: None,
        link: None,
    });
    let html = to_html(&wb, 0).unwrap();
    assert!(
        html.contains("<img src=\"data:image/png;base64,AQID\" alt=\"a &quot;logo&quot;\" style=\"position:absolute;left:0px;top:0px;width:72px;height:36px\"></div></body>"),
        "{html}"
    );
    assert!(html.contains("<div style=\"position:relative\"><table"), "{html}");
    assert!(!to_html(&Workbook::new(), 0).unwrap().contains("<img"), "no images, no <img>");
}

#[test]
fn html_export_places_images_at_their_anchor_using_sheet_geometry() {
    let mut wb = Workbook::new();
    let sh = wb.sheet_mut(0).unwrap();
    sh.cols.insert(1, gridcraft_model::LineInfo { size: Some(100.0), ..Default::default() });
    sh.rows.insert(1, gridcraft_model::LineInfo { size: Some(30.0), ..Default::default() });
    sh.images.push(gridcraft_model::Image {
        macro_name: None,
        crop: [0.0; 4],
        camera: None,
        locks: None,
        hidden: false,
        no_print: false,
        hyperlink: None,
        name: None,
        id: 1,
        anchor: gridcraft_model::Anchor {
            cell: CellRef::new(3, 2),
            dx: 5.0,
            dy: 7.0,
            width: 10.0,
            height: 20.0,
            mode: Default::default(),
            hidden_end: None,
        },
        data: vec![1].into(),
        mime: "image/png".into(),
        alt: String::new(),
        blip_ext: Vec::new(),
        border: None,
        link: None,
    });
    sh.set_value(CellRef::new(1, 1), gridcraft_core::Value::Number(1.0));
    let html = to_html(&wb, 0).unwrap();
    // The table starts at B2; the picture is at C4: one 100 px column and two rows (30 + 20) further on.
    assert!(html.contains("<col style=\"width:100px\">"), "{html}");
    assert!(html.contains("<tr style=\"height:30px\">"), "{html}");
    assert!(html.contains("left:105px;top:57px;width:10px;height:20px"), "{html}");
}

fn book_with_picture(anchor: &str, cell_at: (u32, u32)) -> Workbook {
    let mut wb = Workbook::new();
    let sh = wb.sheet_mut(0).unwrap();
    sh.set_value(CellRef::new(cell_at.0, cell_at.1), gridcraft_core::Value::Number(1.0));
    sh.images.push(gridcraft_model::Image {
        macro_name: None,
        crop: [0.0; 4],
        camera: None,
        locks: None,
        hidden: false,
        no_print: false,
        hyperlink: None,
        name: None,
        id: 1,
        anchor: gridcraft_model::Anchor {
            cell: CellRef::parse(anchor).unwrap(),
            dx: 0.0,
            dy: 0.0,
            width: 10.0,
            height: 10.0,
            mode: Default::default(),
            hidden_end: None,
        },
        data: vec![1].into(),
        mime: "image/png".into(),
        alt: String::new(),
        blip_ext: Vec::new(),
        border: None,
        link: None,
    });
    wb
}

#[test]
fn html_export_places_images_past_hidden_columns_and_rows() {
    let mut wb = book_with_picture("C3", (0, 0));
    let sh = wb.sheet_mut(0).unwrap();
    sh.set_value(CellRef::new(2, 2), gridcraft_core::Value::Number(2.0));
    sh.cols.insert(1, gridcraft_model::LineInfo { hidden: true, ..Default::default() });
    sh.rows.insert(1, gridcraft_model::LineInfo { hidden: true, ..Default::default() });
    let html = to_html(&wb, 0).unwrap();
    // Column B and row 2 take no room: C3 is one default column and row from A1.
    assert_eq!(html.matches("<col ").count(), 2, "{html}");
    assert_eq!(html.matches("<tr ").count(), 2, "{html}");
    assert!(html.contains("left:64px;top:20px"), "{html}");
}

#[test]
fn html_export_places_images_above_and_left_of_the_table() {
    let html = to_html(&book_with_picture("A1", (2, 2)), 0).unwrap();
    // The table starts at C3, so a picture at A1 sits before it instead of failing.
    assert!(html.contains("left:-128px;top:-40px"), "{html}");
}

#[test]
fn html_export_marks_right_to_left_sheets() {
    use gridcraft_core::Value;
    use gridcraft_model::HAlign;
    let wb = book(true, &[("A1", Value::text("Hello!"), HAlign::General), ("B1", Value::Number(-5.0), HAlign::General)]);
    let html = to_html(&wb, 0).unwrap();
    assert!(html.contains("<body><table dir=\"rtl\">"), "{html}");
    assert!(html.contains("<td style=\"\" dir=\"auto\">Hello!</td>"), "Latin text keeps its own direction: {html}");
    assert!(html.contains("<td style=\"text-align:left;\" dir=\"ltr\">-5</td>"), "numbers mirror to the left and keep their sign in front: {html}");
    let clip = copied(&wb, "A1:B1");
    assert!(clip.starts_with("<table dir=\"rtl\" style="), "{clip}");
    assert_eq!(clip.matches("dir=\"auto\"").count(), 1, "{clip}");
    assert!(clip.contains("text-align:left;\" dir=\"ltr\">-5</td>"), "{clip}");

    let ltr = book(false, &[("A1", Value::text("Hello!"), HAlign::General)]);
    assert!(to_html(&ltr, 0).unwrap().contains("<body><table><tr>"));
    assert!(copied(&ltr, "A1").starts_with("<table style="));
}

#[test]
fn html_export_lets_arabic_general_text_align_by_direction() {
    use gridcraft_core::Value;
    use gridcraft_model::HAlign;
    let wb = book(
        false,
        &[
            ("A1", Value::text("مرحبا!"), HAlign::General),
            ("B1", Value::text("שלום"), HAlign::Left),
            ("C1", Value::text("مرحبا"), HAlign::Center),
            ("D1", Value::text("Hello"), HAlign::General),
        ],
    );
    let html = to_html(&wb, 0).unwrap();
    assert!(html.contains("<td style=\"\" dir=\"auto\">مرحبا!</td>"), "General Arabic text aligns by its direction: {html}");
    assert!(html.contains("<td style=\"text-align:left;\" dir=\"auto\">שלום</td>"), "explicit alignment stays: {html}");
    assert!(html.contains("<td style=\"text-align:center;\" dir=\"auto\">مرحبا</td>"), "{html}");
    assert!(html.contains("<td style=\"text-align:left;\">Hello</td>"), "{html}");
    assert!(html.contains("<body><table><tr>"), "a left-to-right sheet has no table direction: {html}");

    let clip = copied(&wb, "A1:D1");
    let cells: Vec<&str> = clip.split("<td ").skip(1).collect();
    assert_eq!(cells.len(), 4, "{clip}");
    assert!(cells[0].contains("dir=\"auto\"") && !cells[0].contains("text-align"), "{clip}");
    assert!(cells[1].contains("text-align:left;") && cells[1].contains("dir=\"auto\""), "{clip}");
    assert!(cells[3].contains("text-align:left;") && !cells[3].contains("dir="), "{clip}");
}

#[test]
fn html_export_of_latin_ltr_sheet_is_unchanged() {
    use gridcraft_core::Value;
    use gridcraft_model::HAlign;
    let mut wb = book(
        false,
        &[
            ("A1", Value::text("Name"), HAlign::General),
            ("B1", Value::text("Qty"), HAlign::Center),
            ("A2", Value::text("Apples & <pears>"), HAlign::General),
            ("B2", Value::Number(3.0), HAlign::General),
            ("A3", Value::text("Total"), HAlign::Right),
        ],
    );
    wb.sheet_mut(0).unwrap().merges.push(RangeRef::parse("A3:B3").unwrap());
    assert_eq!(
        to_html(&wb, 0).unwrap(),
        "<!doctype html><html><head><meta charset=\"utf-8\"><title>Sheet1</title><style>table{border-collapse:collapse;font-family:Calibri,Carlito,Arial,sans-serif;font-size:11pt}td{border:1px solid #d4d4d4;padding:2px 4px;white-space:nowrap}</style></head><body><table>\
             <tr><td style=\"text-align:left;\">Name</td><td style=\"text-align:center;\">Qty</td></tr>\
             <tr><td style=\"text-align:left;\">Apples &amp; &lt;pears&gt;</td><td style=\"text-align:right;\">3</td></tr>\
             <tr><td style=\"text-align:right;\" rowspan=\"1\" colspan=\"2\">Total</td></tr>\
             </table></body></html>"
    );
    let cell = "border:1px solid #d4d4d4;padding:2px 4px;white-space:pre-wrap;";
    assert_eq!(
        copied(&wb, "A1:B2"),
        format!(
            "<table style=\"border-collapse:collapse;font-family:Calibri,Carlito,Arial,sans-serif;font-size:11pt\">\
                 <tr><td style=\"{cell}text-align:left;\">Name</td><td style=\"{cell}text-align:center;\">Qty</td></tr>\
                 <tr><td style=\"{cell}text-align:left;\">Apples &amp; &lt;pears&gt;</td><td style=\"{cell}text-align:right;\">3</td></tr></table>"
        )
    );
}

#[test]
fn html_export_fails_instead_of_dropping_cells_past_the_row_limit() {
    let mut wb = Workbook::new();
    let sh = wb.sheet_mut(0).unwrap();
    sh.set_value(CellRef::new(0, 0), gridcraft_core::Value::text("near"));
    sh.set_value(CellRef::new(149_999, 0), gridcraft_core::Value::text("far"));
    assert!(save_bytes(&wb, "book.html").is_err());
    let sh = wb.sheet_mut(0).unwrap();
    sh.remove_cell(CellRef::new(149_999, 0));
    sh.set_value(CellRef::new(100_000, 0), gridcraft_core::Value::text("far"));
    let html = String::from_utf8(save_bytes(&wb, "book.html").unwrap()).unwrap();
    assert!(html.contains(">near</td>") && html.contains(">far</td>"));
}

#[test]
fn macros_are_saved_only_into_xlsm() {
    let mut wb = Workbook::new();
    wb.vba_project = Some(b"vba".to_vec().into());
    let has_macros = |path: &str| {
        let bytes = save_bytes(&wb, path).unwrap();
        gridcraft_xlsx::read_xlsx(&bytes).unwrap().0.vba_project.is_some()
    };
    assert!(has_macros("book.xlsm"));
    assert!(has_macros("BOOK.XLSM"));
    assert!(!has_macros("book.xlsx"), "an .xlsx never carries a VBA project");
    assert!(has_macros("book.xltm"), "a macro-enabled template keeps the VBA project");
    assert!(!has_macros("book.xltx"), "a macro-free template never carries a VBA project");
    assert!(wb.vba_project.is_some(), "the open workbook keeps its macros");
}

#[test]
fn csv_named_history_does_not_get_the_reserved_sheet_name() {
    for file in ["History.csv", "hIsToRy.csv", "history.tsv"] {
        let (wb, _) = open_bytes(file, b"1\n").unwrap();
        let name = wb.sheets[0].name.clone();
        assert!(wb.check_sheet_name(&name, Some(0)).is_ok(), "{file} opened as {name:?}");
    }
    let (wb, _) = open_bytes("Sales.csv", b"1\n").unwrap();
    assert_eq!(wb.sheets[0].name, "Sales");
}

/// A sheet named after its file is cut to 31 UTF-16 units, so 16 emoji keep 15 and the workbook
/// still saves as XLSX (#4454).
#[test]
fn csv_named_with_emoji_gets_a_sheet_name_xlsx_can_hold() {
    let (wb, _) = open_bytes(&format!("{}.csv", "😀".repeat(16)), b"1\n").unwrap();
    assert_eq!(wb.sheets[0].name, "😀".repeat(15));
    assert!(save_bytes(&wb, "book.xlsx").is_ok());
}

#[test]
fn csv_and_text_open_read_day_first_dates_and_report_a_guessed_order() {
    let may = gridcraft_core::date::serial_from_ymd(gridcraft_core::DateSystem::D1900, 2026, 5, 31).unwrap();
    let april = gridcraft_core::date::serial_from_ymd(gridcraft_core::DateSystem::D1900, 2026, 4, 3).unwrap();
    for file in ["dates.csv", "dates.txt"] {
        let (wb, warnings) = open_bytes(file, b"When\n31/05/2026\n03/04/2026\n").unwrap();
        assert_eq!(wb.sheet(0).unwrap().value(CellRef::new(1, 0)), gridcraft_core::Value::Number(may), "{file}");
        assert_eq!(wb.sheet(0).unwrap().value(CellRef::new(2, 0)), gridcraft_core::Value::Number(april), "{file}");
        assert!(warnings.is_empty(), "{file}: {warnings:?}");
    }
    let (_, warnings) = open_bytes("ambiguous.csv", b"When\n03/04/2026\n12/01/2026\n").unwrap();
    assert!(warnings.iter().any(|w| w.contains("column A") && w.contains("ambiguous")), "{warnings:?}");
}

/// A save that can't be put in place (here a folder already has the workbook's name, as
/// with a file another app holds locked) fails without leaving `<name>.sctmp` behind.
#[cfg(not(target_arch = "wasm32"))]
#[test]
fn failed_save_leaves_no_temporary_file() {
    let dir = std::env::temp_dir().join(format!("gridcraft-write-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let blocked = dir.join("Book1.xlsx");
    std::fs::create_dir(&blocked).unwrap();
    assert!(write_file(blocked.to_str().unwrap(), b"workbook").is_err());
    assert!(!dir.join("Book1.xlsx.sctmp").exists(), "the temporary file is removed");
    // An ordinary save still works and leaves only the workbook.
    let ok = dir.join("Book2.xlsx");
    write_file(ok.to_str().unwrap(), b"workbook").unwrap();
    assert_eq!(std::fs::read(&ok).unwrap(), b"workbook");
    assert!(!dir.join("Book2.xlsx.sctmp").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

/// A save replaces an existing workbook with exactly the new bytes, and a save into a folder
/// that doesn't exist fails without creating anything. The flush to disk before the rename is
/// not covered: a power loss can't be simulated in a unit test.
#[cfg(not(target_arch = "wasm32"))]
#[test]
fn save_writes_exact_bytes_and_fails_cleanly_without_a_folder() {
    let dir = std::env::temp_dir().join(format!("gridcraft-write-exact-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let dest = dir.join("Book.xlsx");
    std::fs::write(&dest, b"old workbook that is longer than the new one").unwrap();
    let bytes: Vec<u8> = (0..=255u8).cycle().take(100_000).collect();
    write_file(dest.to_str().unwrap(), &bytes).unwrap();
    assert_eq!(std::fs::read(&dest).unwrap(), bytes);
    assert!(!dir.join("Book.xlsx.sctmp").exists());
    let missing = dir.join("no-such-folder").join("Book.xlsx");
    assert!(write_file(missing.to_str().unwrap(), b"x").is_err());
    assert!(!dir.join("no-such-folder").exists());
    assert_eq!(std::fs::read(&dest).unwrap(), bytes, "the existing workbook is untouched");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Only "this file system cannot flush" errors are tolerated when syncing a saved file.
/// The fallback on a real network mount is not tested.
#[cfg(not(target_arch = "wasm32"))]
#[test]
fn full_sync_tolerates_only_unsupported_errors() {
    use std::io::{Error, ErrorKind};
    assert_eq!(full_sync_unsupported(&Error::from_raw_os_error(25)), cfg!(unix));
    assert!(full_sync_unsupported(&Error::from(ErrorKind::Unsupported)));
    assert!(!full_sync_unsupported(&Error::from(ErrorKind::PermissionDenied)));
    assert!(!full_sync_unsupported(&Error::from(ErrorKind::StorageFull)));
    assert!(!full_sync_unsupported(&Error::from_raw_os_error(28)), "ENOSPC on Linux");
    assert!(!full_sync_unsupported(&Error::from_raw_os_error(5)), "EIO");
}

/// Apple's ENOTSUP is 45 (EOPNOTSUPP is 102), and std maps only the latter to
/// `ErrorKind::Unsupported`: F_FULLFSYNC refused with ENOTSUP must still save. On Linux, 45 is
/// EL2NSYNC and stays a failed save. On FreeBSD and other BSDs, 45 is ENOTSUP (the same value as
/// EOPNOTSUPP), so this host's std reports `ErrorKind::Unsupported` and the flush is tolerated
/// even when the `apple` flag is false — which is the real helper's behaviour on those systems.
#[cfg(not(target_arch = "wasm32"))]
#[test]
fn full_sync_tolerates_apple_enotsup() {
    use std::io::{Error, ErrorKind};
    let enotsup = Error::from_raw_os_error(45);
    assert!(flush_unsupported_on(&enotsup, true, true), "ENOTSUP on Apple");
    let host_maps_45_unsupported = enotsup.kind() == ErrorKind::Unsupported;
    assert_eq!(flush_unsupported_on(&enotsup, true, false), host_maps_45_unsupported, "45 on other Unix");
    assert_eq!(flush_unsupported_on(&enotsup, false, false), host_maps_45_unsupported, "45 on Windows");
    assert!(flush_unsupported_on(&Error::from_raw_os_error(25), true, true), "ENOTTY on Apple");
    assert!(!flush_unsupported_on(&Error::from_raw_os_error(5), true, true), "EIO on Apple");
    assert!(!flush_unsupported_on(&Error::from_raw_os_error(28), true, true), "ENOSPC on Apple");
}

/// The real helper on an Apple host: a raw ENOTSUP from F_FULLFSYNC is tolerated.
#[cfg(target_vendor = "apple")]
#[test]
fn full_sync_tolerates_raw_enotsup_on_apple() {
    assert!(full_sync_unsupported(&std::io::Error::from_raw_os_error(45)));
}

/// While a script runs (#2178), file reads and writes are refused whatever command or
/// parameter asked for them; nesting and dropping the sandbox restore access.
#[cfg(not(target_arch = "wasm32"))]
#[test]
fn script_sandbox_refuses_file_access_until_dropped() {
    let dir = std::env::temp_dir().join(format!("gridcraft-sandbox-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let existing = dir.join("in.csv");
    std::fs::write(&existing, b"a,b\n").unwrap();
    let (existing, out) = (existing.to_string_lossy().to_string(), dir.join("out.xlsx").to_string_lossy().to_string());
    {
        let _outer = ScriptSandbox::enter();
        {
            let _inner = ScriptSandbox::enter();
            assert!(read_file(&existing).is_err());
        }
        assert!(read_file(&existing).is_err(), "the outer sandbox still holds");
        assert!(write_file(&out, b"leak").is_err());
        assert!(!std::path::Path::new(&out).exists());
    }
    assert_eq!(read_file(&existing).unwrap(), b"a,b\n");
    write_file(&out, b"ok").unwrap();
    let _ = std::fs::remove_dir_all(&dir);
}

/// The guard's drop lowers the counter of the thread it runs on, so it must not move between threads:
/// naming the trait's method is ambiguous (a compile error) if `ScriptSandbox` is `Send`.
#[test]
fn script_sandbox_is_not_send() {
    trait AmbiguousIfSend<A> {
        fn check() {}
    }
    impl<T: ?Sized> AmbiguousIfSend<()> for T {}
    struct IsSend;
    impl<T: ?Sized + Send> AmbiguousIfSend<IsSend> for T {}
    <ScriptSandbox as AmbiguousIfSend<_>>::check();
}

/// A minimal compound (CFB/OLE2) file — FAT in sector 0, directory in sector 1 — holding a
/// root entry and the given stream names.
fn cfb(streams: &[&str]) -> Vec<u8> {
    let mut b = vec![0u8; 512 * 3];
    let mut put = |at: usize, v: &[u8]| b[at..at + v.len()].copy_from_slice(v);
    put(0, &[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1]);
    put(30, &9u16.to_le_bytes());
    put(44, &1u32.to_le_bytes());
    put(48, &1u32.to_le_bytes());
    put(68, &0xFFFF_FFFEu32.to_le_bytes());
    for i in 1..109 {
        put(76 + i * 4, &0xFFFF_FFFFu32.to_le_bytes());
    }
    put(512, &0xFFFF_FFFDu32.to_le_bytes());
    put(516, &0xFFFF_FFFEu32.to_le_bytes());
    for (k, name) in std::iter::once("Root Entry").chain(streams.iter().copied()).enumerate() {
        let units: Vec<u8> = name.encode_utf16().flat_map(u16::to_le_bytes).collect();
        put(1024 + k * 128, &units);
        put(1024 + k * 128 + 64, &(units.len() as u16 + 2).to_le_bytes());
    }
    b
}

/// Cut-list rows as a CAD/CAM program exports them: `;`-separated, CRLF, part codes in the last
/// two columns, a part name containing a comma.
const CUT_LIST: &str = "1;511;184;P3_L1_led;2162PE;16;1MM_2162PE;1MM_2162PE;;;1244121406FB;\r\n\
                            1;562.5;510;Komoda, lijevo;2162PE;19;1MM_2162PE;;;;12441214071A;124412140710\r\n";

#[test]
fn csv_save_keeps_the_separator_it_was_opened_with() {
    let (wb, _) = open_bytes("cut list.csv", CUT_LIST.as_bytes()).unwrap();
    assert_eq!(wb.csv_delimiter, Some(b';'));
    assert_eq!(String::from_utf8(save_bytes(&wb, "cut list.csv").unwrap()).unwrap(), CUT_LIST);
    // Save As another .csv name keeps it too; a comma file stays a comma file (quoting only
    // fields that contain the separator in use).
    assert_eq!(String::from_utf8(save_bytes(&wb, "copy.CSV").unwrap()).unwrap(), CUT_LIST);
    let commas = "\"Komoda, lijevo\",b\r\n1,x;y\r\n";
    let (wb, _) = open_bytes("plain.csv", commas.as_bytes()).unwrap();
    assert_eq!(String::from_utf8(save_bytes(&wb, "plain.csv").unwrap()).unwrap(), commas);
    // A tab-separated file named .csv round-trips with tabs.
    let tabs = "a\tb\r\n1\t2\r\n";
    let (wb, _) = open_bytes("tabs.csv", tabs.as_bytes()).unwrap();
    assert_eq!(String::from_utf8(save_bytes(&wb, "tabs.csv").unwrap()).unwrap(), tabs);
}

/// #1446: File › Open honours Excel's `sep=` first line; saved again, the file opens in the same
/// columns. A `.txt` file is read with tabs, so its `sep=` line stays data.
#[test]
fn csv_open_honours_a_sep_line_and_saves_a_file_that_reopens_in_columns() {
    let (wb, _) = open_bytes("parts.csv", b"sep=|\r\nPart|Note\r\n1|a,b\r\n").unwrap();
    let sh = wb.sheet(0).unwrap();
    let text = |a: &str| sh.value(CellRef::parse(a).unwrap()).as_text().map(str::to_string);
    assert_eq!((text("A1"), text("B1"), text("B2")), (Some("Part".into()), Some("Note".into()), Some("a,b".into())));
    let saved = save_bytes(&wb, "parts.csv").unwrap();
    assert_eq!(String::from_utf8(saved.clone()).unwrap(), "Part,Note\r\n1,\"a,b\"\r\n");
    let (again, _) = open_bytes("parts.csv", &saved).unwrap();
    assert_eq!(again.sheet(0).unwrap().value(CellRef::parse("B2").unwrap()).as_text(), Some("a,b"));
    // `sep=;` keeps its semicolons, as a semicolon file does.
    let (semi, _) = open_bytes("semi.csv", b"sep=;\r\na;b\r\n").unwrap();
    assert_eq!(save_bytes(&semi, "semi.csv").unwrap(), b"a;b\r\n");
    let (txt, _) = open_bytes("list.txt", b"sep=|\r\na\tb\r\n").unwrap();
    assert_eq!(txt.sheet(0).unwrap().value(CellRef::new(0, 0)).as_text(), Some("sep=|"));
}

/// A first cell that reads like a `sep=` line needs one of its own only in a CSV. A `.tsv` is read
/// with tabs given, so a `sep=` line there would come back as an extra row above the data.
#[test]
fn csv_save_names_its_delimiter_when_reopening_would_pick_another() {
    let cells = |wb: &Workbook| {
        let sh = wb.sheet(0).unwrap();
        (0..2).map(|c| sh.value(CellRef::new(0, c)).as_text().map(str::to_string)).collect::<Vec<_>>()
    };
    // Read with `;`; saved, `a,b` loses its quotes and the line has one comma and one semicolon,
    // which detection alone would read as comma-separated.
    let (wb, _) = open_bytes("tie.csv", b"sep=;\r\n\"a,b\";x\r\n").unwrap();
    let saved = save_bytes(&wb, "tie.csv").unwrap();
    assert_eq!(saved, b"sep=;\r\na,b;x\r\n");
    assert_eq!(cells(&open_bytes("tie.csv", &saved).unwrap().0), [Some("a,b".into()), Some("x".into())]);
    // `|` is saved as commas; semicolons in the values would make detection pick `;`.
    let (wb, _) = open_bytes("pipe.csv", b"sep=|\r\na;b;c|d;e;f\r\n").unwrap();
    let saved = save_bytes(&wb, "pipe.csv").unwrap();
    assert_eq!(saved, b"sep=,\r\na;b;c,d;e;f\r\n");
    assert_eq!(cells(&open_bytes("pipe.csv", &saved).unwrap().0), [Some("a;b;c".into()), Some("d;e;f".into())]);
}

#[test]
fn tsv_save_writes_no_sep_line_and_reopens_in_place() {
    let mut wb = Workbook::new();
    let sh = wb.sheet_mut(0).unwrap();
    sh.set_value(CellRef::new(0, 0), gridcraft_core::Value::text("sep=;"));
    sh.set_value(CellRef::new(1, 0), gridcraft_core::Value::text("x"));
    let saved = save_bytes(&wb, "list.tsv").unwrap();
    assert_eq!(saved, b"sep=;\r\nx\r\n");
    let (again, _) = open_bytes("list.tsv", &saved).unwrap();
    let text = |r: u32| again.sheet(0).unwrap().value(CellRef::new(r, 0)).as_text().map(str::to_string);
    assert_eq!((text(0), text(1)), (Some("sep=;".into()), Some("x".into())));
    // Saved as CSV, the same sheet keeps its protective line, which reading drops again.
    let csv = save_bytes(&wb, "list.csv").unwrap();
    assert_eq!(csv, b"sep=,\r\nsep=;\r\nx\r\n");
    let (again, _) = open_bytes("list.csv", &csv).unwrap();
    assert_eq!(again.sheet(0).unwrap().value(CellRef::new(0, 0)).as_text(), Some("sep=;"));
}

#[test]
fn csv_save_of_a_workbook_not_read_from_csv_uses_commas() {
    let mut wb = Workbook::new();
    if let Some(sh) = wb.sheet_mut(0) {
        sh.set_value(CellRef::new(0, 0), gridcraft_core::Value::text("a"));
        sh.set_value(CellRef::new(0, 1), gridcraft_core::Value::Number(1.0));
    }
    assert_eq!(save_bytes(&wb, "new.csv").unwrap(), b"a,1\r\n");
    // Through .xlsx the CSV origin is gone, as in Excel.
    let (from_csv, _) = open_bytes("cut list.csv", CUT_LIST.as_bytes()).unwrap();
    let (reopened, _) = open_bytes("book.xlsx", &save_bytes(&from_csv, "book.xlsx").unwrap()).unwrap();
    assert_eq!(reopened.csv_delimiter, None);
    assert!(String::from_utf8(save_bytes(&reopened, "again.csv").unwrap()).unwrap().starts_with("1,511,184,"));
    // A .tsv/.txt saved as .csv gets commas; as .tsv it keeps tabs.
    let (tsv, _) = open_bytes("list.txt", b"a\tb\r\n").unwrap();
    assert_eq!(save_bytes(&tsv, "list.csv").unwrap(), b"a,b\r\n");
    assert_eq!(save_bytes(&tsv, "list.tsv").unwrap(), b"a\tb\r\n");
}

#[test]
fn encrypted_workbook_is_reported_not_misread() {
    let file = gridcraft_xlsx::testing::encrypt_workbook(b"package", "pw");
    let msg = open_bytes("secret.xlsx", &file).unwrap_err().to_string();
    assert!(msg.contains(PASSWORD_REQUIRED), "got: {msg}");
    assert!(!msg.contains("zip"), "must not surface the zip error: {msg}");
    // A compound file naming the streams but unreadable is damage: no password is asked for,
    // and none helps.
    let file = cfb(&["EncryptionInfo", "EncryptedPackage"]);
    for password in [None, Some("pw")] {
        let msg = open_bytes_with_password("secret.xlsx", &file, password).unwrap_err().to_string();
        assert!(msg.contains("damaged") && !msg.contains(PASSWORD_REQUIRED), "got: {msg}");
    }
}

#[test]
fn encryption_no_password_opens_is_reported_without_asking_for_one() {
    let info: &[u8] = &[3, 0, 2, 0, 4, 0, 0, 0]; // Standard header flags: RC4, not AES
    let file = gridcraft_xlsx::testing::compound_file(&[("EncryptionInfo", info), ("EncryptedPackage", &[0; 8])]);
    let msg = open_bytes("rc4.xlsx", &file).unwrap_err().to_string();
    assert!(msg.contains("RC4") && !msg.contains(PASSWORD_REQUIRED), "got: {msg}");
    let irm = gridcraft_xlsx::testing::compound_file(&[("EncryptedPackage", &[0; 8])]);
    let msg = open_bytes("irm.xlsx", &irm).unwrap_err().to_string();
    assert!(msg.contains("rights-management") && !msg.contains("damaged"), "got: {msg}");
}

#[test]
fn other_compound_files_are_not_called_encrypted() {
    let err = open_bytes("old.doc", &cfb(&["WordDocument", "\u{5}SummaryInformation"])).unwrap_err();
    let msg = err.to_string();
    assert!(msg.contains("not an Excel workbook"), "got: {msg}");
    assert!(!msg.contains("password"), "got: {msg}");
}

/// Save As CSV/TSV writes cells as displayed: number formats applied, formula results,
/// whole values in narrow columns (never `#####`), quoting unchanged.
#[test]
fn csv_writes_displayed_text() {
    use gridcraft_core::{CellError, Value};
    use gridcraft_model::{Cell, Formula, LineInfo, NumFmt, StyleId};
    let mut wb = Workbook::new();
    let mut styled = |code: &str| wb.styles.derive(StyleId::DEFAULT, |s| s.num_fmt = NumFmt::new(code));
    let (date, money, pct, frac, text, fixed, thousands) =
        (styled("yyyy-mm-dd"), styled("$#,##0.00"), styled("0.0%"), styled("# ?/?"), styled("@"), styled("0.00"), styled("#,##0"));
    let sh = wb.sheet_mut(0).unwrap();
    let cells = [
        ("A1", Cell { value: Value::Number(46023.0), formula: None, style: date, py: None }),
        ("B1", Cell { value: Value::Number(1234.5), formula: None, style: money, py: None }),
        ("C1", Cell { value: Value::Number(0.125), formula: None, style: pct, py: None }),
        ("D1", Cell { value: Value::Number(1.5), formula: None, style: frac, py: None }),
        ("E1", Cell { value: Value::text("007"), formula: None, style: text, py: None }),
        ("F1", Cell { value: Value::Error(CellError::NA), formula: None, style: money, py: None }),
        ("G1", Cell { value: Value::Bool(true), formula: None, style: StyleId::DEFAULT, py: None }),
        ("A2", Cell { value: Value::Number(46024.0), style: date, ..Cell::formula(Formula::new("A1+1")) }),
        ("B2", Cell { value: Value::Number(12345678.9), formula: None, style: fixed, py: None }),
        ("C2", Cell { value: Value::Number(-0.25), formula: None, style: StyleId::DEFAULT, py: None }),
        ("D2", Cell { value: Value::Number(1234567.0), formula: None, style: thousands, py: None }),
    ];
    for (a, c) in cells {
        sh.set_cell(CellRef::parse(a).unwrap(), c);
    }
    // Column B is far too narrow for its numbers: the grid shows #####, the file must not.
    sh.cols.insert(1, LineInfo { size: Some(1.0), ..Default::default() });
    sh.show_formulas = true;
    let csv = String::from_utf8(save_bytes(&wb, "out.csv").unwrap()).unwrap();
    assert_eq!(csv, "2026-01-01,\"$1,234.50\",12.5%,1 1/2,007,#N/A,TRUE\r\n2026-01-02,12345678.90,-0.25,\"1,234,567\",,,\r\n");
    let tsv = String::from_utf8(save_bytes(&wb, "out.tsv").unwrap()).unwrap();
    assert!(tsv.starts_with("2026-01-01\t$1,234.50\t12.5%\t"), "{tsv}");
}

#[test]
fn delimited_exports_preserve_general_precision_and_explicit_number_formats() {
    use gridcraft_core::Value;
    use gridcraft_model::{Cell, NumFmt, StyleId};
    let mut workbook = Workbook::new();
    let scientific = workbook.styles.derive(StyleId::DEFAULT, |style| style.num_fmt = NumFmt::new("0.00E+00"));
    let sheet = workbook.sheet_mut(0).unwrap();
    sheet.set_cell(CellRef::new(0, 0), Cell { value: Value::Number(124412140710.0), ..Default::default() });
    sheet.set_cell(CellRef::new(0, 1), Cell { value: Value::Number(1.23456789012345), ..Default::default() });
    sheet.set_cell(CellRef::new(0, 2), Cell { value: Value::Number(124412140710.0), style: scientific, ..Default::default() });
    // Every integer below 1e16 that f64 holds (also 2^53 and the even integers above it) keeps
    // every digit; larger numbers keep the shortest digits that read back as the same value,
    // and a number `&` would write with an exponent is written out in full, so reopening the
    // file can't give it a scientific format that then rounds it on the next save.
    let cells = [
        (1234567890123456.0, "1234567890123456"),
        (-9007199254740991.0, "-9007199254740991"),
        (9007199254740992.0, "9007199254740992"),
        (9007199254740994.0, "9007199254740994"),
        (9123456789012346.0, "9123456789012346"),
        (-9999999999999998.0, "-9999999999999998"),
        (12345678901234567.0, "12345678901234568"),
        (1e20, "100000000000000000000"),
        (1e15 - 0.5, "999999999999999.5"),
        (1.0 / 3.0 * 1e-6, "0.000000333333333333333"),
        (1.23456789012346e-10, "0.000000000123456789012346"),
    ];
    for (col, (n, _)) in cells.iter().enumerate() {
        sheet.set_cell(CellRef::new(0, col as u32 + 3), Cell { value: Value::Number(*n), ..Default::default() });
    }
    for (path, separator) in [("data.csv", ","), ("data.tsv", "\t")] {
        let output = String::from_utf8(save_bytes(&workbook, path).unwrap()).unwrap();
        let tail: Vec<&str> = cells.iter().map(|(_, text)| *text).collect();
        assert_eq!(output, format!("124412140710{s}1.23456789012345{s}1.24E+11{s}{}\r\n", tail.join(separator), s = separator));
        // Reopening the file and saving it again changes nothing.
        let (reopened, _) = open_bytes(path, output.as_bytes()).unwrap();
        assert_eq!(String::from_utf8(save_bytes(&reopened, path).unwrap()).unwrap(), output);
    }
}

/// A number shown as General is written as `&` converts it (15 significant digits), whatever
/// colour, sections or literals the format adds, and in a Text cell. Excel writes the cell
/// display (`1.24412E+11`, `0.333333333`); GridCraft keeps the digits so part codes survive
/// (integers below 1e16 keep all their digits, and nothing gets an exponent; see the test above).
#[test]
fn delimited_exports_write_general_numbers_as_text_converts_them() {
    use gridcraft_core::Value;
    use gridcraft_model::{Cell, NumFmt, StyleId};
    let mut wb = Workbook::new();
    let mut styled = |code: &str| wb.styles.derive(StyleId::DEFAULT, |s| s.num_fmt = NumFmt::new(code));
    let (blue, signed, red, text, unit) =
        (styled("[Blue]General"), styled("General;-General"), styled("General;[Red]-General"), styled("@"), styled("General\" mm\""));
    let code = 124412140710.0;
    let sh = wb.sheet_mut(0).unwrap();
    let cells = [
        (Value::Number(1.0 / 3.0), StyleId::DEFAULT),
        (Value::Number(0.1 + 0.2), StyleId::DEFAULT),
        (Value::Number(1e20), StyleId::DEFAULT),
        (Value::Number(code), blue),
        (Value::Number(9007199254740994.0), blue),
        (Value::Number(-1.0 / 3.0), blue),
        (Value::Number(-code), signed),
        (Value::Number(-code), red),
        (Value::Number(code), text),
        (Value::Number(code), unit),
    ];
    for (col, (value, style)) in cells.into_iter().enumerate() {
        sh.set_cell(CellRef::new(0, col as u32), Cell { value, formula: None, py: None, style });
    }
    for (path, sep) in [("out.csv", ","), ("out.txt", "\t")] {
        let output = String::from_utf8(save_bytes(&wb, path).unwrap()).unwrap();
        let expected = [
            "0.333333333333333",
            "0.3",
            "100000000000000000000",
            "124412140710",
            "9007199254740994",
            "-0.333333333333333",
            "-124412140710",
            "-124412140710",
            "124412140710",
            "124412140710 mm",
        ];
        assert_eq!(output, format!("{}\r\n", expected.join(sep)));
    }
}

#[test]
fn template_extension_saves_template_content_type() {
    let bytes = save_bytes(&Workbook::new(), "Budget.xltx").unwrap();
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut types = String::new();
    std::io::Read::read_to_string(&mut zip.by_name("[Content_Types].xml").unwrap(), &mut types).unwrap();
    assert!(
        types.contains(r#"PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.template.main+xml""#),
        "{types}"
    );
}

/// Where `part`'s entry starts in the central directory of `package`.
fn central_entry(package: &[u8], part: &str) -> usize {
    let mut at = 0;
    while let Some(i) = package.get(at..).and_then(|rest| rest.windows(4).position(|w| w == b"PK\x01\x02")) {
        let entry = at + i;
        let len = u16::from_le_bytes([package[entry + 28], package[entry + 29]]) as usize;
        if &package[entry + 46..entry + 46 + len] == part.as_bytes() {
            return entry;
        }
        at = entry + 46;
    }
    panic!("{part} is not in the package");
}

/// `package` with `part` declaring `size` unpacked bytes: the reader refuses the part on the
/// declared size, so no real 512 MB part has to be built.
fn declaring(mut package: Vec<u8>, part: &str, size: u32) -> Vec<u8> {
    let at = central_entry(&package, part);
    package[at + 24..at + 28].copy_from_slice(&size.to_le_bytes());
    package
}

#[test]
fn a_part_over_the_size_limit_says_how_to_get_the_data_in() {
    let mut wb = Workbook::new();
    wb.sheet_mut(0).unwrap().set_value(CellRef::new(0, 0), gridcraft_core::Value::text("big"));
    let package = save_bytes(&wb, "big.xlsx").unwrap();
    // The size reported in storytold/gridcraft#1242.
    let msg = open_bytes("big.xlsx", &declaring(package.clone(), "xl/worksheets/sheet1.xml", 540_278_731)).unwrap_err().to_string();
    assert!(msg.starts_with("We can't open 'big.xlsx': "), "{msg}");
    assert!(msg.contains("xl/worksheets/sheet1.xml") && msg.contains("515 MB") && msg.contains("512 MB"), "{msg}");
    assert!(msg.contains("several sheets") && msg.contains("CSV"), "{msg}");
    assert!(!msg.contains("bytes"), "{msg}");
    // Splitting sheets doesn't shrink the shared strings, which every sheet uses: only CSV helps.
    let msg = open_bytes("big.xlsx", &declaring(package.clone(), "xl/sharedStrings.xml", 540_278_731)).unwrap_err().to_string();
    assert!(msg.contains("xl/sharedStrings.xml") && msg.contains("515 MB") && msg.contains("CSV"), "{msg}");
    assert!(!msg.contains("several sheets"), "{msg}");
    // Just over the limit never reads as a size equal to it.
    let msg = open_bytes("big.xlsx", &declaring(package, "xl/worksheets/sheet1.xml", 512 * 1024 * 1024 + 1)).unwrap_err().to_string();
    assert!(msg.contains("more than 512 MB"), "{msg}");
    // A package that fails for another reason keeps its own error, oversized part or not.
    let mut broken = declaring(save_bytes(&wb, "big.xlsx").unwrap(), "xl/worksheets/sheet1.xml", 540_278_731);
    let at = central_entry(&broken, "xl/workbook.xml");
    broken[at + 46 + "xl/workbook.xml".len() - 1] = b'x';
    let msg = open_bytes("big.xlsx", &broken).unwrap_err().to_string();
    assert!(msg.starts_with("We can't open 'big.xlsx': ") && !msg.contains("unpacks"), "{msg}");
}

#[test]
fn content_wins_over_a_mismatched_extension() {
    let mut wb = Workbook::new();
    wb.sheet_mut(0).unwrap().set_value(CellRef::new(0, 0), gridcraft_core::Value::Number(7.0));
    let package = save_bytes(&wb, "book.xlsx").unwrap();
    for name in ["book.xlsx", "book.ods", "book.xlsb", "book.csv"] {
        let (opened, _) = open_bytes(name, &package).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(opened.sheet(0).unwrap().value(CellRef::new(0, 0)), gridcraft_core::Value::Number(7.0), "{name}");
    }
    for name in ["data.xlsx", "data.csv"] {
        let (opened, _) = open_bytes(name, b"a,b\n1,2\n").unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(opened.sheet(0).unwrap().value(CellRef::new(0, 1)), gridcraft_core::Value::text("b"), "{name}");
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[cfg(unix)]
#[test]
fn save_through_a_symlink_updates_the_target_and_keeps_the_link() {
    let dir = std::env::temp_dir().join(format!("gridcraft-fs-safety-symlink-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("real")).unwrap();
    let real = dir.join("real").join("book.xlsx");
    std::fs::write(&real, b"v1").unwrap();
    let link = dir.join("book.xlsx");
    std::os::unix::fs::symlink(&real, &link).unwrap();
    write_file(link.to_str().unwrap(), b"v2").unwrap();
    assert!(std::fs::symlink_metadata(&link).unwrap().file_type().is_symlink(), "the link must stay a link");
    assert_eq!(std::fs::read(&real).unwrap(), b"v2");
    assert_eq!(std::fs::read(&link).unwrap(), b"v2");
    assert!(!dir.join("real").join("book.xlsx.sctmp").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(not(target_arch = "wasm32"))]
#[cfg(unix)]
#[test]
fn save_refuses_a_symlink_retargeted_since_open() {
    let dir = std::env::temp_dir().join(format!("gridcraft-fs-safety-retarget-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let (real, other) = (dir.join("real.xlsx"), dir.join("other.xlsx"));
    std::fs::write(&real, b"mine").unwrap();
    std::fs::write(&other, b"theirs").unwrap();
    let link = dir.join("book.xlsx");
    std::os::unix::fs::symlink(&real, &link).unwrap();
    let opened = resolve_path(link.to_str().unwrap()).unwrap();
    write_file_expecting(link.to_str().unwrap(), b"v2", Some(&opened)).unwrap();
    assert_eq!(std::fs::read(&real).unwrap(), b"v2");
    std::fs::remove_file(&link).unwrap();
    std::os::unix::fs::symlink(&other, &link).unwrap();
    assert!(write_file_expecting(link.to_str().unwrap(), b"v3", Some(&opened)).is_err());
    assert_eq!(std::fs::read(&other).unwrap(), b"theirs");
    // The link's folder is not where a retargeted save would have landed: links rebase
    // against the folder of the file that is really written.
    std::fs::create_dir_all(dir.join("sub")).unwrap();
    let deep = dir.join("sub").join("deep.xlsx");
    std::fs::write(&deep, b"d").unwrap();
    let deep_link = dir.join("deep-link.xlsx");
    std::os::unix::fs::symlink(&deep, &deep_link).unwrap();
    assert_eq!(source_dir(deep_link.to_str().unwrap()).unwrap(), std::fs::canonicalize(dir.join("sub")).unwrap());
    // A new file below a symlinked folder rebases against the folder it lands in.
    let dir_link = dir.join("folder-link");
    std::os::unix::fs::symlink(dir.join("sub"), &dir_link).unwrap();
    let fresh = dir_link.join("new.xlsx");
    assert_eq!(source_dir(fresh.to_str().unwrap()).unwrap(), std::fs::canonicalize(dir.join("sub")).unwrap());
    let written = write_file_expecting(fresh.to_str().unwrap(), b"n", None).unwrap();
    assert_eq!(written, std::fs::canonicalize(dir.join("sub")).unwrap().join("new.xlsx"));
    assert_eq!(std::fs::read(dir.join("sub").join("new.xlsx")).unwrap(), b"n");
    // A link left dangling since open is refused, not replaced by a regular file; a
    // regular file deleted since open is simply written again.
    std::fs::remove_file(&other).unwrap();
    let expected = std::fs::canonicalize(&deep).unwrap();
    std::fs::remove_file(&deep_link).unwrap();
    std::os::unix::fs::symlink(dir.join("gone.xlsx"), &deep_link).unwrap();
    assert!(write_file_expecting(deep_link.to_str().unwrap(), b"x", Some(&expected)).is_err());
    assert!(std::fs::symlink_metadata(&deep_link).unwrap().file_type().is_symlink());
    // A target whose name isn't UTF-8 is still written through the link. (APFS and HFS+ refuse
    // such names, so the case can't be created on macOS.)
    #[cfg(not(target_os = "macos"))]
    {
        use std::os::unix::ffi::OsStrExt;
        let odd = dir.join("sub").join(std::ffi::OsStr::from_bytes(b"odd-\xff.xlsx"));
        std::fs::write(&odd, b"o1").unwrap();
        let odd_link = dir.join("odd-link.xlsx");
        std::os::unix::fs::symlink(&odd, &odd_link).unwrap();
        write_file(odd_link.to_str().unwrap(), b"o2").unwrap();
        assert!(std::fs::symlink_metadata(&odd_link).unwrap().file_type().is_symlink());
        assert_eq!(std::fs::read(&odd).unwrap(), b"o2");
    }
    let plain = dir.join("sub").join("plain.xlsx");
    std::fs::write(&plain, b"p").unwrap();
    let expected = std::fs::canonicalize(&plain).unwrap();
    std::fs::remove_file(&plain).unwrap();
    write_file_expecting(plain.to_str().unwrap(), b"again", Some(&expected)).unwrap();
    assert_eq!(std::fs::read(&plain).unwrap(), b"again");
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(not(target_arch = "wasm32"))]
#[cfg(unix)]
#[test]
fn save_follows_a_chain_of_relative_links_to_the_real_file() {
    let dir = std::env::temp_dir().join(format!("gridcraft-fs-safety-chain-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("real")).unwrap();
    std::fs::create_dir_all(dir.join("links")).unwrap();
    let real = dir.join("real").join("book.xlsx");
    std::fs::write(&real, b"v1").unwrap();
    // links/a -> b -> c -> ../real/book.xlsx, every target relative to the folder of its link.
    std::os::unix::fs::symlink("../real/book.xlsx", dir.join("links").join("c")).unwrap();
    std::os::unix::fs::symlink("c", dir.join("links").join("b")).unwrap();
    std::os::unix::fs::symlink("b", dir.join("links").join("a")).unwrap();
    let a = dir.join("links").join("a");
    let opened = resolve_path(&a).unwrap();
    assert_eq!(opened, std::fs::canonicalize(&real).unwrap());
    let written = write_file_expecting(a.to_str().unwrap(), b"v2", Some(&opened)).unwrap();
    assert_eq!(written, opened);
    assert_eq!(std::fs::read(&real).unwrap(), b"v2");
    for link in ["a", "b", "c"] {
        let link = dir.join("links").join(link);
        assert!(std::fs::symlink_metadata(&link).unwrap().file_type().is_symlink(), "{link:?} must stay a link");
    }
    assert!(!dir.join("real").join("book.xlsx.sctmp").exists());
    // A folder that is a link, with a relative target, takes the temporary file too.
    std::os::unix::fs::symlink("real", dir.join("folder")).unwrap();
    write_file(dir.join("folder").join("book.xlsx").to_str().unwrap(), b"v3").unwrap();
    assert_eq!(std::fs::read(&real).unwrap(), b"v3");
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(not(target_arch = "wasm32"))]
#[cfg(unix)]
#[test]
fn a_link_loop_is_refused_for_a_document_and_replaced_for_save_as() {
    let dir = std::env::temp_dir().join(format!("gridcraft-fs-safety-loop-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let (a, b) = (dir.join("a.xlsx"), dir.join("b.xlsx"));
    std::os::unix::fs::symlink("b.xlsx", &a).unwrap();
    std::os::unix::fs::symlink("a.xlsx", &b).unwrap();
    assert!(resolve_path(&a).is_none(), "a loop resolves to nothing");
    // A document that was opened from somewhere else and now finds a loop keeps it untouched.
    let expected = dir.join("elsewhere.xlsx");
    assert!(write_file_expecting(a.to_str().unwrap(), b"x", Some(&expected)).is_err());
    assert!(std::fs::symlink_metadata(&a).unwrap().file_type().is_symlink());
    // With nothing expected (Save As) the path is written as it is, replacing the link.
    write_file(a.to_str().unwrap(), b"y").unwrap();
    assert!(!std::fs::symlink_metadata(&a).unwrap().file_type().is_symlink());
    assert_eq!(std::fs::read(&a).unwrap(), b"y");
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn verbatim_windows_paths_lose_their_prefix_only_when_the_plain_form_is_the_same_file() {
    assert_eq!(strip_verbatim(r"\\?\C:\Users\me\book.xlsx").as_deref(), Some(r"C:\Users\me\book.xlsx"));
    assert_eq!(strip_verbatim(r"\\?\d:\book.xlsx").as_deref(), Some(r"d:\book.xlsx"));
    assert_eq!(strip_verbatim(r"\\?\UNC\server\share\book.xlsx").as_deref(), Some(r"\\server\share\book.xlsx"));
    // Not verbatim, or no plain form: left alone.
    assert_eq!(strip_verbatim(r"C:\Users\me\book.xlsx"), None);
    assert_eq!(strip_verbatim("/home/me/book.xlsx"), None);
    assert_eq!(strip_verbatim(r"\\?\GLOBALROOT\Device\x"), None);
    assert_eq!(strip_verbatim(r"\\?\C:"), None);
    assert_eq!(strip_verbatim(r"\\?\C:\a\..\b.xlsx"), None, "`..` is taken literally after the prefix");
    assert_eq!(strip_verbatim(r"\\?\C:\a/b.xlsx"), None, "`/` is taken literally after the prefix");
    let long = format!(r"\\?\C:\{}\book.xlsx", "d".repeat(300));
    assert_eq!(strip_verbatim(&long), None, "too long for the plain form");
    // `simplified` only ever changes a path that is verbatim.
    assert_eq!(simplified(std::path::PathBuf::from("/tmp/x")), std::path::PathBuf::from("/tmp/x"));
}

/// #2871: opening an XLSX reads Google Sheets' `IFERROR(__xludf.DUMMYFUNCTION("…"),cached)`
/// wrapper as the formula inside when GridCraft calculates every function it calls (including
/// the evaluator's own, such as ROW), and keeps the wrapper, and so the cached value, for a
/// Google-only function.
#[test]
fn opening_google_sheets_export_unwraps_only_formulas_gridcraft_calculates() {
    use gridcraft_core::{CellRef, Value};
    let mut wb = Workbook::new();
    let sh = std::sync::Arc::make_mut(&mut wb.sheets[0]);
    let wrapped = [
        ("A1", "IFERROR(__xludf.DUMMYFUNCTION(\"SUM(ROW(B1:B3))\"),6)", Value::Number(6.0)),
        ("A2", "IFERROR(__xludf.DUMMYFUNCTION(\"GOOGLETRANSLATE(\"\"hi\"\",\"\"en\"\",\"\"fr\"\")\"),\"salut\")", Value::text("salut")),
    ];
    for (at, text, value) in &wrapped {
        let cell = gridcraft_model::Cell {
            value: value.clone(),
            formula: Some(std::sync::Arc::new(gridcraft_model::Formula::new(text))),
            ..Default::default()
        };
        sh.cells.set(CellRef::parse(at).unwrap(), cell);
    }
    let bytes = gridcraft_xlsx::write_xlsx(&wb).unwrap();
    let (opened, _) = open_bytes("google.xlsx", &bytes).unwrap();
    let text = |at: &str| opened.sheets[0].cells.get(CellRef::parse(at).unwrap()).and_then(|c| c.formula.as_ref()).map(|f| f.text.clone());
    assert_eq!(text("A1").as_deref(), Some("SUM(ROW(B1:B3))"));
    assert_eq!(text("A2").as_deref(), Some("IFERROR(__XLUDF.DUMMYFUNCTION(\"GOOGLETRANSLATE(\"\"hi\"\",\"\"en\"\",\"\"fr\"\")\"),\"salut\")"));
    assert_eq!(opened.sheets[0].cells.get(CellRef::parse("A2").unwrap()).map(|c| c.value.clone()), Some(Value::text("salut")));
}

#[test]
fn sylk_import_uses_content_and_exports_active_sheet() {
    let bytes = b"ID;P\nC;Y1;X1;K7;ERC\nE\n";
    for name in ["report.slk", "report.csv", "report.xlsx", "report"] {
        let (wb, warnings) = open_bytes(name, bytes).unwrap();
        assert!(warnings.is_empty());
        assert_eq!(wb.sheets[0].value(CellRef::new(0, 0)), gridcraft_core::Value::Number(7.0));
        assert_eq!(wb.sheets[0].cell(CellRef::new(0, 0)).unwrap().formula.as_ref().unwrap().text, "A1");
        let saved = save_bytes(&wb, "report.slk").unwrap();
        assert!(saved.starts_with(b"ID;"));
        let (back, report) = gridcraft_xlsx::read_sylk(&saved).unwrap();
        assert!(report.warnings.is_empty());
        assert_eq!(back.sheet(0).unwrap().value(CellRef::new(0, 0)), wb.sheet(0).unwrap().value(CellRef::new(0, 0)));
    }
    assert_eq!(FileKind::from_path("REPORT.SLK"), Some(FileKind::Sylk));
    assert!(open_bytes("broken.slk", b"not a SYLK file").unwrap_err().to_string().contains("We can't open 'broken.slk':"));
}

#[test]
fn dif_opens_named_sheet_and_saves_active_sheet_values() {
    assert_eq!(FileKind::from_path("values.DIF"), Some(FileKind::Dif));
    let bytes = b"DATA\n0,0\n\"\"\n-1,0\nBOT\n1,0\n\"=1+2\"\n0,12.5\nV\n-1,0\nEOD\n";
    let (mut wb, warnings) = open_bytes("values.dif", bytes).unwrap();
    assert!(warnings.is_empty());
    assert_eq!(wb.sheet(0).unwrap().name, "values");
    assert_eq!(wb.sheet(0).unwrap().value(CellRef::new(0, 0)), gridcraft_core::Value::from("=1+2"));
    wb.sheets.push(std::sync::Arc::new(Sheet::new("Active")));
    wb.set_active_sheet(1);
    wb.sheet_mut(1).unwrap().set_value(CellRef::new(2, 2), gridcraft_core::Value::Bool(false));
    let out = save_bytes(&wb, "active.dif").unwrap();
    let (again, _) = open_bytes("active.dif", &out).unwrap();
    assert_eq!(again.sheets.len(), 1);
    assert_eq!(again.sheet(0).unwrap().value(CellRef::new(2, 2)), gridcraft_core::Value::Bool(false));
    assert_eq!(again.sheet(0).unwrap().value(CellRef::new(0, 0)), gridcraft_core::Value::Empty);
}

#[test]
fn save_sylk_uses_active_sheet() {
    let mut wb = Workbook::new();
    wb.sheet_mut(0).unwrap().set_value(CellRef::new(0, 0), gridcraft_core::Value::from("first"));
    let second = wb.sheets.len();
    wb.sheets.push(std::sync::Arc::new(gridcraft_model::Sheet::new("Second")));
    wb.sheet_mut(second).unwrap().set_value(CellRef::new(0, 0), gridcraft_core::Value::from("active"));
    wb.set_active_sheet(second);
    let bytes = save_bytes_as(&wb, "book.slk", FileKind::Sylk).unwrap();
    assert!(bytes.starts_with(b"ID;"));
    let (back, _) = gridcraft_xlsx::read_sylk(&bytes).unwrap();
    assert_eq!(back.sheet(0).unwrap().value(CellRef::new(0, 0)), gridcraft_core::Value::from("active"));
    assert_eq!(save_bytes(&wb, "book.slk").unwrap(), bytes);
}

#[test]
fn xml_spreadsheet_2003_opens_whatever_its_extension() {
    let xml = r#"<?xml version="1.0"?>
<?mso-application progid="Excel.Sheet"?>
<Workbook xmlns="urn:schemas-microsoft-com:office:spreadsheet" xmlns:ss="urn:schemas-microsoft-com:office:spreadsheet">
 <Worksheet ss:Name="Report"><Table><Row><Cell><Data ss:Type="Number">21</Data></Cell><Cell ss:Formula="=RC[-1]*2"><Data ss:Type="Number">42</Data></Cell></Row></Table></Worksheet>
</Workbook>"#;
    for name in ["report.xls", "report.xml", "report"] {
        let (wb, _) = open_bytes(name, xml.as_bytes()).unwrap();
        assert_eq!(wb.sheets[0].name, "Report");
        assert_eq!(wb.sheets[0].cell(CellRef::new(0, 1)).and_then(|c| c.formula.as_ref()).map(|f| f.text.as_str()), Some("A1*2"));
    }
    // Other XML is not taken for SpreadsheetML.
    assert!(!gridcraft_xlsx::is_spreadsheetml(br#"<root xmlns="urn:x"/>"#));
}

#[test]
fn a_web_page_saved_as_xls_opens_its_table() {
    // #3166: a web app's "Export to Excel" is an HTML table saved as .xls; it opened as lines of
    // markup. Excel opens the table: values read as typed, <th> bold and centred, <x:Name> names
    // the sheet.
    let page = "\u{feff}<html xmlns:x=\"urn:schemas-microsoft-com:office:excel\"><head><meta charset=\"UTF-8\">\
        <!--[if gte mso 9]><xml><x:ExcelWorksheets><x:ExcelWorksheet><x:Name>Orders</x:Name></x:ExcelWorksheet></x:ExcelWorksheets></xml><![endif]-->\
        </head><body><table><thead><tr><th>Item</th><th>Qty</th><th>Code</th></tr></thead><tbody>\
        <tr><td>Kiwi &amp;\n Lime</td><td>12</td><td>007</td></tr><tr><td>Plum</td><td x:num=\"4.5\">4,50</td><td>042</td></tr>\
        </tbody></table></body></html>";
    let (wb, warnings) = open_bytes("orders.xls", page.as_bytes()).unwrap();
    assert!(warnings.first().is_some_and(|w| w.contains("is a web page (HTML)")), "{warnings:?}");
    let sh = wb.sheet(0).unwrap();
    assert_eq!(sh.name, "Orders");
    let v = |a: &str| sh.value(CellRef::parse(a).unwrap());
    assert_eq!(v("A1"), gridcraft_core::Value::text("Item"));
    assert_eq!(v("A2"), gridcraft_core::Value::text("Kiwi & Lime"));
    assert_eq!(v("B2"), gridcraft_core::Value::number(12.0));
    assert_eq!(v("C2"), gridcraft_core::Value::number(7.0), "read like typed input, as Excel does");
    assert_eq!(v("B3"), gridcraft_core::Value::number(4.5), "the number the page recorded");
    let style = |a: &str| wb.styles.get(sh.style_id(CellRef::parse(a).unwrap())).clone();
    assert!(style("A1").font.bold && style("A1").align.h == gridcraft_model::HAlign::Center);
    assert!(!style("A2").font.bold);
    // Opened as text, codes keep their zeros; a page named .html gets no warning.
    let (wb, warnings) = open_bytes_with("orders.html", page.as_bytes(), None, true).unwrap();
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(wb.sheet(0).unwrap().value(CellRef::parse("C2").unwrap()), gridcraft_core::Value::text("007"));
    // Plain text that merely starts with a tag-like word is still read as CSV.
    let (wb, _) = open_bytes("notes.csv", b"<b>,1\nx,2\n").unwrap();
    assert_eq!(wb.sheet(0).unwrap().value(CellRef::parse("B2").unwrap()), gridcraft_core::Value::number(2.0));
}

#[test]
fn a_web_page_keeps_its_cell_links() {
    // #4325: Excel reads back an external link and a same-sheet link (`#RANGE!A5`) from its own Web
    // Page export; the plain labels stay plain.
    let page = "<html xmlns:x=\"urn:schemas-microsoft-com:office:excel\"><head><!--[if gte mso 9]><xml><x:ExcelWorksheets><x:ExcelWorksheet>\
        <x:Name>Data</x:Name></x:ExcelWorksheet></x:ExcelWorksheets></xml><![endif]--></head><body><table>\
        <tr><td><a href=\"https://example.com/?a=1&amp;b=2\" title=\"Say &quot;hi&quot;\">Visit</a></td><td><a href=\"#RANGE!A5\">Jump</a></td>\
        <td><a href=\"mailto:someone@example.com\">Mail</a></td><td><a href=\"#'Other  sheet'!B2\">Far</a></td>\
        <td><a href=\"#'Caf&eacute;'!C3\" title=\"Caf&eacute;\">Menu</a></td></tr>\
        <tr><td>Visit</td><td>Jump</td><td><a href=\"javascript:alert(1)\">Bad</a></td><td><a href=\"page2.htm\">File</a></td></tr>\
        <tr><td></td></tr><tr><td></td></tr><tr><td><a name=\"RANGE!A5\">Target</a></td></tr></table></body></html>";
    let (wb, _) = open_bytes("links.htm", page.as_bytes()).unwrap();
    let sh = wb.sheet(0).unwrap();
    let link = |a: &str| sh.hyperlinks.get(&CellRef::parse(a).unwrap()).map(|h| (h.target.as_str(), h.tooltip.as_deref(), h.external));
    assert_eq!(link("A1"), Some(("https://example.com/?a=1&b=2", Some("Say \"hi\""), true)));
    assert_eq!(link("B1"), Some(("Data!A5", None, false)));
    assert_eq!(link("C1"), Some(("mailto:someone@example.com", None, true)));
    // The sheet name keeps its two spaces, and named references are decoded.
    assert_eq!(link("D1"), Some(("'Other  sheet'!B2", None, false)));
    assert_eq!(link("E1"), Some(("'Café'!C3", Some("Café"), false)));
    // The plain controls, a script, a page file and a named anchor (no href) bring no link.
    for a in ["A2", "B2", "C2", "D2", "A5"] {
        assert_eq!(link(a), None, "{a}");
    }
    assert_eq!(sh.hyperlinks.len(), 5);
    assert_eq!(sh.value(CellRef::parse("A1").unwrap()), gridcraft_core::Value::text("Visit"));
    assert_eq!(sh.value(CellRef::parse("A5").unwrap()), gridcraft_core::Value::text("Target"));
    // A sheet whose name needs quotes is quoted in the target.
    let page = page.replace("<x:Name>Data</x:Name>", "<x:Name>My Data</x:Name>");
    let (wb, _) = open_bytes("links.htm", page.as_bytes()).unwrap();
    let b1 = wb.sheet(0).unwrap().hyperlinks.get(&CellRef::parse("B1").unwrap()).map(|h| h.target.clone());
    assert_eq!(b1.as_deref(), Some("'My Data'!A5"));
}

#[test]
fn a_web_page_table_keeps_its_characters_text_and_header_formats() {
    // A page saved in Windows-1252 keeps its accented letters (it read as replacement characters).
    let mut page = b"<html><body><table><tr><th>Caf".to_vec();
    page.push(0xE9);
    page.extend_from_slice(b"</th><th>2024-01-15</th></tr><tr><td>Plum</td><td x:num=\"4.5\">4,50</td></tr></table></body></html>");
    let (wb, _) = open_bytes("menu.xls", &page).unwrap();
    let sh = wb.sheet(0).unwrap();
    assert_eq!(sh.value(CellRef::parse("A1").unwrap()), gridcraft_core::Value::text("Café"));
    // A date in a header cell stays a date, bold and centred (its format was replaced).
    let b1 = wb.styles.get(sh.style_id(CellRef::parse("B1").unwrap()));
    assert!(matches!(sh.value(CellRef::parse("B1").unwrap()), gridcraft_core::Value::Number(_)));
    assert!(b1.font.bold && b1.align.h == gridcraft_model::HAlign::Center);
    assert_ne!(b1.num_fmt.as_str(), "General", "the date keeps its date format");
    assert_eq!(sh.value(CellRef::parse("B2").unwrap()), gridcraft_core::Value::number(4.5));
    // Opened as text, a cell keeps the text it shows, not the number the page recorded for it.
    let (wb, _) = open_bytes_with("menu.xls", &page, None, true).unwrap();
    assert_eq!(wb.sheet(0).unwrap().value(CellRef::parse("B2").unwrap()), gridcraft_core::Value::text("4,50"));
}

#[test]
fn a_web_page_table_opens_after_a_leading_comment_and_keeps_nonbreaking_spaces() {
    // An exporter's comment before <html> still makes a web page; `&nbsp;` stays a non-breaking
    // space, as Excel keeps it, while ordinary whitespace collapses.
    let page = "<!-- exported by a web app -->\n<html><body><table><tr><td>New&nbsp;&nbsp;York</td><td>a \n b</td></tr></table></body></html>";
    let (wb, warnings) = open_bytes("cities.xls", page.as_bytes()).unwrap();
    assert!(warnings.first().is_some_and(|w| w.contains("is a web page (HTML)")), "{warnings:?}");
    let sh = wb.sheet(0).unwrap();
    assert_eq!(sh.value(CellRef::parse("A1").unwrap()), gridcraft_core::Value::text("New\u{a0}\u{a0}York"));
    assert_eq!(sh.value(CellRef::parse("B1").unwrap()), gridcraft_core::Value::text("a b"));
}

/// A two-row page with a leading comment sized so that its `<html` tag starts at byte `at` of the
/// UTF-8 file (#4675), or at byte `at` of the UTF-16 LE file, byte-order mark included.
fn page_with_tag_at(at: usize, utf16: bool) -> Vec<u8> {
    let page = "<html><body><table><tr><td>Caf\u{e9}</td><td>ASCII_SENTINEL</td></tr><tr><td>SECOND_ROW</td></tr></table></body></html>";
    let unit = if utf16 { 2 } else { 1 };
    let fixed = if utf16 { 2 + "<!--\n\n-->\n".len() * 2 } else { "<!--\n\n-->\n".len() };
    let filler = "x".repeat((at - fixed) / unit);
    let text = format!("<!--\n{filler}\n-->\n{page}");
    let bytes = if utf16 { [0xFF, 0xFE].into_iter().chain(text.encode_utf16().flat_map(u16::to_le_bytes)).collect() } else { text.into_bytes() };
    assert_eq!(bytes.get(at..at + 5 * unit).map(|b| b.iter().filter(|&&c| c != 0).copied().collect::<Vec<u8>>()), Some(b"<html".to_vec()));
    bytes
}

#[test]
fn a_web_page_opens_wherever_its_tag_falls_against_the_first_64_kib() {
    // The page is told from the start of the file, read 64 KiB at a time: a tag that window cuts in
    // two, or one that starts past it after a long comment, was read as text (#4675).
    for utf16 in [false, true] {
        let offsets = if utf16 { (65_526..=65_540).step_by(2).collect::<Vec<_>>() } else { (65_528..=65_540).collect() };
        for at in offsets {
            let (wb, _) = open_bytes("source.htm", &page_with_tag_at(at, utf16)).unwrap();
            let sh = wb.sheet(0).unwrap();
            let v = |a: &str| sh.value(CellRef::parse(a).unwrap());
            let case = format!("tag at byte {at}, utf16 {utf16}");
            assert_eq!(v("A1"), gridcraft_core::Value::text("Caf\u{e9}"), "{case}");
            assert_eq!(v("B1"), gridcraft_core::Value::text("ASCII_SENTINEL"), "{case}");
            assert_eq!(v("A2"), gridcraft_core::Value::text("SECOND_ROW"), "{case}");
        }
    }
}

#[test]
fn html_import_preserves_outer_cells_and_rows_after_nested_table() {
    let page = "<!doctype html>\n<table>\n  <tr><td>Start</td><td>11</td></tr>\n  <tr><td>Container<table><tr><td>Inner</td></tr></table></td><td>22</td></tr>\n  <tr><td>After inner table</td><td>33</td></tr>\n</table>";
    let (wb, warnings) = open_bytes("nested.html", page.as_bytes()).unwrap();
    assert!(warnings.is_empty(), "{warnings:?}");
    let sh = wb.sheet(0).unwrap();
    let v = |a: &str| sh.value(CellRef::parse(a).unwrap());
    assert_eq!(v("A1"), gridcraft_core::Value::text("Start"));
    assert_eq!(v("B1"), gridcraft_core::Value::number(11.0));
    assert_eq!(v("A2"), gridcraft_core::Value::text("Container"));
    assert_eq!(v("B2"), gridcraft_core::Value::number(22.0));
    assert_eq!(v("A3"), gridcraft_core::Value::text("Inner"));
    assert_eq!(v("A4"), gridcraft_core::Value::text("After inner table"));
    assert_eq!(v("B4"), gridcraft_core::Value::number(33.0));
}

/// A small SYLK file written the way spreadsheets export one: a header, number formats, column
/// widths, cells that carry on from the last row or column, formulas in R1C1 and a shared formula.
const SYLK: &str = "ID;PTEST;N;E\r\nP;PGeneral\r\nP;P0.00\r\nP;Pyyyy\\-mm\\-dd\r\nF;W1 1 18\r\nF;W2 3 9\r\nB;Y5;X7\r\n\
C;Y1;X1;K\"Item\"\r\nC;X2;K\"Qty\"\r\nC;X4;K\"Total\"\r\n\
C;Y2;X1;K\"Bolts;; small\"\r\nC;X2;K12\r\nF;P1;F$2G;X3\r\nC;X3;K0.35\r\nC;X4;K4.2;ERC[-2]*RC[-1]\r\n\
C;X5;K52;ER2C2+R[1]C[-3]\r\nC;X6;KTRUE\r\nC;X7;K8.4;ERC[-3]*2\r\n\
C;Y3;X1;K\"Nuts \"\"hex\"\"\"\r\nC;X2;K40\r\nC;X3;K0.12\r\nC;X4;K4.8;ERC[-2]*RC[-1]\r\nC;X5;K\"big\";EIF(R4C4>5,\"big\",\"small\")\r\nC;X7;K9.6;S;R2;C7\r\n\
C;Y4;X1;K\"Sum\"\r\nC;X4;K9;ESUM(R[-2]C:R[-1]C)\r\nC;X5;K#DIV/0!;E1/0\r\nC;X7;K18;ESUM(C4)\r\n\
F;P2;FG0G;Y5;X2\r\nC;Y5;X2;K45000\r\nC;X3;K\"R2C3\";E\"R2C3\"\r\nE\r\n";

#[test]
fn sylk_files_open_with_values_formulas_formats_and_widths() {
    let (wb, warnings) = open_bytes("Parts list.slk", SYLK.as_bytes()).unwrap();
    assert!(warnings.is_empty(), "{warnings:?}");
    let sh = wb.sheet(0).unwrap();
    assert_eq!(sh.name, "Parts list", "the sheet is named after the file");
    let at = |a: &str| CellRef::parse(a).unwrap();
    let formula = |a: &str| sh.cell(at(a)).and_then(|c| c.formula.as_ref()).map(|f| f.text.clone());
    let text = |s: &str| gridcraft_core::Value::Text(s.into());
    assert_eq!(sh.value(at("A1")), text("Item"));
    assert_eq!(sh.value(at("A2")), text("Bolts; small"), ";; is a semicolon");
    assert_eq!(sh.value(at("A3")), text("Nuts \"\"hex\"\""), "text is kept between the outer quotes as written");
    assert_eq!(sh.value(at("B2")), gridcraft_core::Value::Number(12.0));
    assert_eq!(sh.value(at("F2")), gridcraft_core::Value::Bool(true));
    assert_eq!(sh.value(at("E4")), gridcraft_core::Value::Error(gridcraft_core::CellError::Div0));
    assert_eq!(sh.value(at("D4")), gridcraft_core::Value::Number(9.0), "a formula keeps the value the file cached");
    assert_eq!(formula("D2").as_deref(), Some("B2*C2"));
    assert_eq!(formula("E2").as_deref(), Some("$B$2+B3"));
    assert_eq!(formula("E3").as_deref(), Some("IF($D$4>5,\"big\",\"small\")"));
    assert_eq!(formula("D4").as_deref(), Some("SUM(D2:D3)"));
    assert_eq!(formula("G3").as_deref(), Some("D3*2"), "a shared formula is the other cell's, moved");
    assert_eq!(formula("G4").as_deref(), Some("SUM($D:$D)"), "C4 alone is the whole column");
    assert_eq!(formula("C5").as_deref(), Some("\"R2C3\""), "text in quotes isn't a reference");
    // `F;P1;X3` formats the cell on the current row only.
    let fmt = |a: &str| wb.styles.get(sh.style_id(at(a))).num_fmt.0.to_string();
    assert_eq!(fmt("C2"), "0.00");
    assert_eq!(fmt("C3"), "General");
    assert_eq!(fmt("B5"), "yyyy\\-mm\\-dd");
    // Widths are in characters, like the Column Width dialog's.
    let chars = |c: u32| gridcraft_model::points_to_chars(f64::from(sh.col_width(c)), 7.0);
    assert_eq!((chars(0), chars(1), chars(2)), (18.0, 9.0, 9.0));
    assert_eq!(sh.cols.get(&3).and_then(|i| i.size), None, "column D keeps the default width");
}

#[test]
fn sylk_r1c1_formulas_become_a1() {
    let b2 = CellRef::parse("B2").unwrap();
    for (r1c1, a1) in [
        ("RC", "B2"),
        ("R[1]C[-1]", "A3"),
        ("R1C1:R2C2", "$A$1:$B$2"),
        ("R3", "$3:$3"),
        ("R1:R[2]", "$1:4"),
        ("C[1]", "C:C"),
        ("SUM(C3:C4)", "SUM($C:$D)"),
        ("ROUND(RC[1],2)+RATE(1,2,3)", "ROUND(C2,2)+RATE(1,2,3)"),
        ("'R1C1 sheet'!R1C1", "'R1C1 sheet'!$A$1"),
        ("Sheet2!RC", "Sheet2!B2"),
        ("R2D2+rc", "R2D2+B2"),
        ("R[-5]C", "#REF!"),
        ("\"RC\"&R1C1", "\"RC\"&$A$1"),
    ] {
        assert_eq!(craft_csv::sylk::r1c1_formula_to_a1(r1c1, (b2.row, b2.col)), a1, "{r1c1}");
    }
}

#[test]
fn sylk_rejects_other_files_and_survives_damage() {
    assert!(open_bytes("not.slk", b"A,B\n1,2\n").is_err(), "a SYLK file starts with ID");
    // Positions off the sheet, broken numbers, a missing end and a format past the list.
    let (wb, warnings) =
        open_bytes("damaged.slk", b"ID;P\nC;Y0;X1;K1\nC;Y2;X99999;K2\nC;Y3;X1;K1e999\nF;P7;Y3;X1\nF;W5 2 9\nC;Y4;X1;K5;E(((\n").unwrap();
    let sh = wb.sheet(0).unwrap();
    assert_eq!(sh.cells.iter().count(), 2, "{:?}", sh.cells.iter().collect::<Vec<_>>());
    assert_eq!(sh.value(CellRef::parse("A3").unwrap()), gridcraft_core::Value::Text("1e999".into()));
    assert_eq!(warnings.len(), 1, "skipped records are reported: {warnings:?}");
}

/// #4360: Excel marks a SYLK file written with the 1904 date system in the options record's `V`
/// field (`V4`; `V0` is the 1900 system). Reading that field keeps the dates the file shows, and
/// saving as XLSX keeps the calendar, instead of moving every date back 1,462 days.
#[test]
fn sylk_options_record_keeps_the_1904_calendar() {
    // A1 is 2020-02-29 12:00 in the 1904 system; B1 is a plain number beside it.
    let text = b"ID;P\r\nO;L;D;V4;K47;G100 0.001\r\nB;Y1;X5\r\nP;Pyyyy\\-mm\\-dd hh:mm\r\nF;P0;Y1;X1\r\n\
C;Y1;X1;K42428.5\r\nC;X2;K17.5\r\nC;X3;EYEAR(RC[-2])\r\nC;X4;EMONTH(RC[-3])\r\nC;X5;EDAY(RC[-4])\r\nE\r\n";
    let (mut wb, warnings) = open_bytes("1904.slk", text).unwrap();
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(wb.date_system, gridcraft_core::DateSystem::D1904);
    gridcraft_calc::Calc::new().recalc_all(&mut wb);
    let sh = wb.sheet(0).unwrap();
    let at = |a: &str| CellRef::parse(a).unwrap();
    assert_eq!(sh.value(at("A1")), gridcraft_core::Value::Number(42428.5), "the serial is kept");
    let fmt = wb.styles.get(sh.style_id(at("A1"))).num_fmt.0.to_string();
    assert_eq!(crate::display::format(&sh.value(at("A1")), &fmt, &wb).text, "2020-02-29 12:00");
    assert_eq!(sh.value(at("C1")), gridcraft_core::Value::Number(2020.0));
    assert_eq!(sh.value(at("D1")), gridcraft_core::Value::Number(2.0));
    assert_eq!(sh.value(at("E1")), gridcraft_core::Value::Number(29.0));
    // Saving as XLSX keeps the calendar, so Excel reopens the represented date.
    let bytes = gridcraft_xlsx::write_xlsx(&wb).unwrap();
    let (back, _) = gridcraft_xlsx::read_xlsx(&bytes).unwrap();
    assert_eq!(back.date_system, gridcraft_core::DateSystem::D1904);

    // A UTF-8 BOM before the ID record doesn't hide the option.
    let mut bom = b"\xEF\xBB\xBF".to_vec();
    bom.extend_from_slice(text);
    let (wb, _) = open_bytes("bom.slk", &bom).unwrap();
    assert_eq!(wb.date_system, gridcraft_core::DateSystem::D1904);

    // The 1900 control record (`V0`) keeps the default calendar.
    let text_1900 = String::from_utf8_lossy(text).replace("V4", "V0");
    let (wb, _) = open_bytes("1900.slk", text_1900.as_bytes()).unwrap();
    assert_eq!(wb.date_system, gridcraft_core::DateSystem::D1900);
}

#[test]
fn sylk_survives_huge_relative_offsets_and_width_floods() {
    // Relative offsets at the edge of i64 fall off the sheet instead of overflowing.
    let text = b"ID;P\nC;Y1;X1;K0;ER[9223372036854775807]C\nC;Y2;X1;K0;ER[-9223372036854775808]C[-9223372036854775808]\nE\n";
    assert!(open_bytes("offsets.slk", text).is_ok());
    // Width records over every column, many times over: the import keeps a bounded number.
    let mut flood = b"ID;P\n".to_vec();
    for _ in 0..5000 {
        flood.extend_from_slice(b"F;W1 16384 12\n");
    }
    flood.extend_from_slice(b"C;Y1;X1;K1\nE\n");
    let (wb, _) = open_bytes("widths.slk", &flood).unwrap();
    assert_eq!(wb.sheet(0).unwrap().value(CellRef::parse("A1").unwrap()), gridcraft_core::Value::Number(1.0));
}

/// A BIFF8 ROW record ([MS-XLS] 2.4.221) with fUnsynced clear stores an automatic height; Excel
/// shows and prints it as stored, so opening and recalculating keep it, even with wrapped cells
/// in the row and one of them in a hidden column.
#[test]
fn xls_automatic_row_height_survives_open_and_recalc() {
    let rec = |id: u16, payload: &[u8]| [&id.to_le_bytes()[..], &(payload.len() as u16).to_le_bytes(), payload].concat();
    let u16s = |v: &[u16]| v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>();
    let bof = |dt: u16| rec(0x0809, &[u16s(&[0x0600, dt, 0x0DBB, 0x07CC]), vec![0; 8]].concat());
    let eof = rec(0x000A, &[]);
    // XF 0 plain, XF 1 with fWrap set in its alignment byte.
    let xf = |align: u8| rec(0x00E0, &[u16s(&[0, 0, 0]), vec![align], vec![0; 13]].concat());
    let number = |r: u16, c: u16, x: f64| rec(0x0203, &[u16s(&[r, c, 1]), x.to_le_bytes().to_vec()].concat());
    let globals =
        |pos: u32| [bof(0x0005), xf(0), xf(0x08), rec(0x0085, &[&pos.to_le_bytes()[..], &[0, 0, 6, 0], b"Sheet1"].concat()), eof.clone()].concat();
    let sheet = [
        bof(0x0010),
        // ColInfo: column B 36 characters wide, column G hidden.
        rec(0x007D, &u16s(&[1, 1, 36 * 256, 0, 0, 0])),
        rec(0x007D, &u16s(&[6, 6, 12 * 256, 0, 0x0001, 0])),
        // Row 2: miyRw = 675 twips (33.75 pt), flags 0 (automatic height).
        rec(0x0208, &[u16s(&[1, 0, 7, 675, 0, 0]), 0u32.to_le_bytes().to_vec()].concat()),
        number(1, 1, 1.0),
        number(1, 6, 1234567890.0),
        eof.clone(),
    ]
    .concat();
    let stream = [globals(globals(0).len() as u32), sheet].concat();
    let file = gridcraft_xlsx::testing::compound_file(&[("Workbook", &stream)]);
    let mut s = crate::Session::new();
    s.execute("file.open", serde_json::json!({"name": "rows.xls", "base64": base64_encode(&file)})).unwrap();
    let pt = |s: &crate::Session| s.doc().unwrap().wb.active().unwrap().row_height(1) * 72.0 / 96.0;
    assert!((pt(&s) - 33.75).abs() < 0.5, "after open: {} pt", pt(&s));
    s.execute("formulas.calculateNow", serde_json::json!({})).unwrap();
    assert!((pt(&s) - 33.75).abs() < 0.5, "after recalc: {} pt", pt(&s));
}

/// A BIFF8 `.xls` whose Workbook stream is XOR-obfuscated ([MS-OFFCRYPTO] 2.3.7) under the
/// password "hunter2": Sheet1 A1 = 42, A2 = "hello", B1 = A1*2. Made by the xlsx crate's test
/// helpers (`xls_user_xor_password_tests.rs`).
fn xls_with_user_password() -> Vec<u8> {
    const STREAM: &str = "0908100000060500bb0dcc0700000000000000002f0006000000a58158c285000e004800000060f90b1d47322393a33afc00100040f9cb1d\
                          0d3f8f3f8d1c92cd4af768170a0000000908100000061000bb0dcc07000000000000000003020e0092c0e67ae5fa60f9cb1d2d3f2737fd00\
                          0a000d1c92c0e67ae5fa60f906001f00c0e65ae5fa60f9cb1d2d3f8f95251c92c0e67ae5db607dcb1d2d274c7f2dbc0a000000";
    let stream: Vec<u8> = (0..STREAM.len()).step_by(2).map(|i| u8::from_str_radix(&STREAM[i..i + 2], 16).unwrap()).collect();
    gridcraft_xlsx::testing::compound_file(&[("Workbook", &stream)])
}

#[test]
fn xls_with_user_password_asks_for_it_and_opens_with_it() {
    let file = xls_with_user_password();
    for name in ["a.xls", "a.xlt", "a"] {
        let msg = open_bytes_with_password(name, &file, None).unwrap_err().to_string();
        assert!(msg.contains(PASSWORD_REQUIRED), "{name}: {msg}");
    }
    let msg = open_bytes_with_password("a.xls", &file, Some("Hunter2")).unwrap_err().to_string();
    assert!(msg.contains(WRONG_PASSWORD) && !msg.contains(PASSWORD_REQUIRED) && !msg.contains("Hunter2"), "{msg}");

    let (wb, warnings) = open_bytes_with_password("a.xls", &file, Some("hunter2")).unwrap();
    assert_eq!(warnings.first().map(String::as_str), Some(DECRYPTED_NOTICE), "{warnings:?}");
    assert!(!warnings.iter().any(|w| w.contains("hunter2")), "{warnings:?}");
    let a1 = |wb: &Workbook| wb.sheets[0].cell(CellRef::parse("A1").unwrap()).map(|c| c.value.clone());
    assert_eq!(a1(&wb), Some(gridcraft_core::Value::Number(42.0)));
    // Saved As .xlsx encrypted with the same password: it needs it to open again.
    let saved = save_bytes(&wb, "a.xlsx").unwrap();
    assert_eq!(gridcraft_xlsx::sniff(&saved), gridcraft_xlsx::Format::Encrypted);
    let msg = open_bytes("a.xlsx", &saved).unwrap_err().to_string();
    assert!(msg.contains(PASSWORD_REQUIRED), "{msg}");
    let (again, warnings) = open_bytes_with_password("a.xlsx", &saved, Some("hunter2")).unwrap();
    assert_eq!(a1(&again), Some(gridcraft_core::Value::Number(42.0)));
    assert_eq!(warnings.first().map(String::as_str), Some(DECRYPTED_NOTICE), "{warnings:?}");
}

#[test]
fn unencrypted_xls_gets_no_decrypted_notice_from_a_password() {
    // A password given for a file that needs none (or only Excel's default) changes nothing.
    let file = gridcraft_xlsx::testing::compound_file(&[("Workbook", b"")]);
    let plain = open_bytes_with_password("a.xls", &file, None).map(|(_, w)| w).map_err(|e| e.to_string());
    let with = open_bytes_with_password("a.xls", &file, Some("pw")).map(|(_, w)| w).map_err(|e| e.to_string());
    assert_eq!(plain, with);
}

#[test]
fn sylk_decodes_escape_n_accented_text() {
    let slk = b"ID;PWXL;N;E\r\n\
        P;P0\x1bN\"\r\n\
        P;P\"tail\x1bN\"0.00\r\n\
        C;Y1;X1;K\"Gr\x1bNHo\x1bN{e f\x1bNHur K\x1bNHoln\"\r\n\
        C;Y2;X1;K\"Plain ASCII 123\"\r\n\
        C;Y3;X1;K\"caf\x1bNBe \x1bNAa \x1bNKc \x1bNDn \x1bN!\x1bN? \x1bNq\x1bNy\x1bNJa \x1bNx \x1bNMo \x1bNFg\"\r\n\
        C;Y4;X1;K\"K\x1bNHoln\";E\"K\x1bNHoln\"\r\n\
        C;Y5;X1;K\"tail\x1bN\"\r\n\
        C;Y6;X1;K\"tail\x1bN\";E\"tail\x1bN\"\r\n\
        C;Y7;X1;K\"\x1bN\"\";E\"\x1bN\"\"\r\n\
        F;P0;Y8;X1\r\n\
        F;P1;Y9;X1\r\n\
        C;Y8;X1;K1\r\n\
        C;Y9;X1;K1\r\n\
        C;Y10;X1;K0;E\"a\x1bN\"b\"\r\n\
        E\r\n";
    let (wb, warnings) = open_bytes("sample.slk", slk).unwrap();
    assert!(warnings.is_empty(), "{warnings:?}");
    let sh = wb.sheet(0).unwrap();
    assert_eq!(sh.value(CellRef::parse("A1").unwrap()), gridcraft_core::Value::Text("Größe für Köln".into()));
    assert_eq!(sh.value(CellRef::parse("A2").unwrap()), gridcraft_core::Value::Text("Plain ASCII 123".into()));
    assert_eq!(sh.value(CellRef::parse("A3").unwrap()), gridcraft_core::Value::Text("café à ç ñ ¡¿ æøå ł ő ğ".into()));
    assert_eq!(sh.value(CellRef::parse("A4").unwrap()), gridcraft_core::Value::Text("Köln".into()));
    assert_eq!(sh.cell(CellRef::parse("A4").unwrap()).and_then(|c| c.formula.as_ref()).map(|f| f.text.as_str()), Some("\"Köln\""));
    assert_eq!(sh.value(CellRef::parse("A5").unwrap()), gridcraft_core::Value::Text("tail\x1bN".into()));
    // An incomplete escape before a formula's closing quote keeps the escape instead of eating
    // the quote: the formula is read, not dropped.
    assert_eq!(sh.value(CellRef::parse("A6").unwrap()), gridcraft_core::Value::Text("tail\x1bN".into()));
    assert_eq!(
        sh.cell(CellRef::parse("A6").unwrap()).and_then(|c| c.formula.as_ref()).map(|f| f.text.as_str()),
        Some("\"tail\x1bN\""),
        "the quote closes the literal, so the escape has no payload"
    );
    // A cent sign escape has its own closing quote, so it still decodes in text and formulas.
    assert_eq!(sh.value(CellRef::parse("A7").unwrap()), gridcraft_core::Value::Text("¢".into()));
    assert_eq!(sh.cell(CellRef::parse("A7").unwrap()).and_then(|c| c.formula.as_ref()).map(|f| f.text.as_str()), Some("\"¢\""));
    let fmt = |a: &str| wb.styles.get(sh.style_id(CellRef::parse(a).unwrap())).num_fmt.0.to_string();
    // No literal is open, so the quote is the escape's payload: the format is `0¢`.
    assert_eq!(fmt("A8"), "0¢");
    // The quote closes the literal that `"tail` opened, so the escape has no payload and `0.00`
    // is still a number placeholder rather than more literal text.
    assert_eq!(fmt("A9"), "\"tail\x1bN\"0.00");
    // A quote that is the escape's payload keeps a formula's literal open and balanced.
    assert_eq!(sh.cell(CellRef::parse("A10").unwrap()).and_then(|c| c.formula.as_ref()).map(|f| f.text.as_str()), Some("\"a¢b\""));
}

/// A FIFO with no writer would block an open forever: it is refused before it is opened.
#[cfg(unix)]
#[test]
fn reading_a_fifo_is_refused_without_blocking() {
    let dir = std::env::temp_dir().join(format!("gridcraft-fifo-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let fifo = dir.join("pipe.xlsx");
    if !std::process::Command::new("mkfifo").arg(&fifo).status().is_ok_and(|s| s.success()) {
        let _ = std::fs::remove_dir_all(&dir);
        return; // no mkfifo here
    }
    let err = read_file(fifo.to_str().unwrap()).unwrap_err().to_string();
    assert!(err.contains("only regular files"), "{err}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Merges far from what is copied or exported, in a hostile number, are indexed once instead of
/// being scanned for every cell; a merge running past the table is clipped to it.
#[test]
fn html_merge_lookups_and_spans_stay_bounded() {
    let mut wb = book_with_picture("A1", (0, 0));
    let sh = wb.sheet_mut(0).unwrap();
    for i in 0..200_000u32 {
        sh.merges.push(RangeRef::new(CellRef::new(500_000 + i * 2, 5), CellRef::new(500_000 + i * 2, 6)));
    }
    sh.merges.push(RangeRef::new(CellRef::new(0, 0), CellRef::new(gridcraft_core::MAX_ROWS - 1, 1)));
    sh.set_value(CellRef::new(2, 1), gridcraft_core::Value::Number(2.0));
    let html = copied(&wb, "A1:C50");
    assert!(html.contains("rowspan=\"50\" colspan=\"2\""), "{html}");
    let page = to_html(&wb, 0).unwrap();
    // The table is A1:B3 (the used range): the whole-height merge spans its three rows only.
    assert!(page.contains("rowspan=\"3\" colspan=\"2\""), "{page}");
    // Merges stacked over one another past a few per cell are refused, not walked.
    let sh = wb.sheet_mut(0).unwrap();
    sh.merges = vec![RangeRef::new(CellRef::new(0, 0), CellRef::new(2, 1)); 100];
    assert!(to_html(&wb, 0).is_err());
    assert!(range_html(&wb, 0, RangeRef::parse("A1:B3").unwrap(), "").is_none());
}

/// Thousands of pictures over thousands of custom rows: each is placed through a row index.
#[test]
fn html_export_places_many_pictures_over_many_custom_rows() {
    let mut wb = book_with_picture("A1", (0, 0));
    let sh = wb.sheet_mut(0).unwrap();
    for row in 0..50_000 {
        sh.rows.insert(row, gridcraft_model::LineInfo { size: Some(30.0), ..Default::default() });
    }
    let image = sh.images[0].clone();
    for i in 0..5_000u32 {
        let mut im = image.clone();
        im.anchor.cell = CellRef::new(40_000 + i, 0);
        sh.images.push(im);
    }
    let page = to_html(&wb, 0).unwrap();
    assert!(page.contains(&format!("top:{}px", 30 * 44_999)), "last picture placed by the index");
}

/// One long text shown by many cells: the page fails at its byte limit instead of growing on.
#[test]
fn html_export_refuses_a_page_past_its_byte_limit() {
    let mut wb = Workbook::new();
    let sh = wb.sheet_mut(0).unwrap();
    let text = gridcraft_core::Value::text("x".repeat(32_000));
    for row in 0..10_000 {
        sh.set_value(CellRef::new(row, 0), text.clone());
    }
    let err = to_html(&wb, 0).unwrap_err();
    assert!(err.to_string().contains("MiB"), "{err}");
}

#[test]
fn escaping_stops_at_the_room_left() {
    assert_eq!(esc_within("a&b<c>\"d", 100).as_deref(), Some(esc("a&b<c>\"d").as_str()));
    assert_eq!(esc_within("&&&", 14), None, "three `&amp;` are 15 bytes");
    assert_eq!(esc_within("&&&", 15).as_deref(), Some("&amp;&amp;&amp;"));
}

#[test]
fn the_merge_index_holds_a_bounded_number_of_cells() {
    let mut sh = Sheet::new("S");
    let rect = RangeRef::new(CellRef::new(0, 0), CellRef::new(1_100_000, 0));
    sh.merges.push(RangeRef::new(CellRef::new(0, 0), CellRef::new(999_999, 0)));
    assert_eq!(merge_index(&sh, rect).map(|m| m.len()), Some(1_000_000));
    sh.merges = vec![RangeRef::new(CellRef::new(0, 0), CellRef::new(1_000_000, 0))];
    assert!(merge_index(&sh, rect).is_none());
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn desktop_save_rejects_file_names_spelled_as_directories() {
    let fixture = save_fixture("trailing-separator");
    let file = fixture.path().join("book.xlsx");
    std::fs::write(&file, b"original").unwrap();
    for suffix in ["", ".", ".."] {
        let spelling = format!("{}{}{suffix}", file.display(), std::path::MAIN_SEPARATOR);
        assert!(crate::file_access::unconfined(|| write_file(&spelling, b"new")).is_err());
    }
    assert_eq!(std::fs::read(file).unwrap(), b"original");
}

#[cfg(all(not(target_arch = "wasm32"), unix))]
#[test]
fn desktop_save_replaces_a_valid_relative_symlink_and_keeps_the_target_mode() {
    use std::os::unix::fs::PermissionsExt;
    let fixture = save_fixture("desktop-alias");
    let parent = fixture.path().join("sub");
    std::fs::create_dir(&parent).unwrap();
    let target = fixture.path().join("original.xlsx");
    std::fs::write(&target, b"original").unwrap();
    std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o600)).unwrap();
    let alias = parent.join("book.xlsx");
    std::os::unix::fs::symlink("../original.xlsx", &alias).unwrap();
    crate::file_access::unconfined(|| write_file(alias.to_str().unwrap(), b"new")).unwrap();
    assert!(std::fs::symlink_metadata(&alias).unwrap().is_file());
    assert_eq!(std::fs::read(&alias).unwrap(), b"new");
    assert_eq!(std::fs::metadata(alias).unwrap().permissions().mode() & 0o777, 0o600);
    assert_eq!(std::fs::read(target).unwrap(), b"original");
}

/// A target inside the write root can still be outside a narrower retained parent handle.
/// Metadata refusal must not replace its symlink with a more widely readable saved copy.
#[cfg(all(not(target_arch = "wasm32"), unix))]
#[test]
fn failed_destination_metadata_does_not_widen_a_saved_copy() {
    use std::os::unix::fs::PermissionsExt;
    let fixture = save_fixture("metadata-refused");
    let selected = fixture.path().join("selected");
    std::fs::create_dir_all(selected.join("sub")).unwrap();
    let private = selected.join("private.xlsx");
    std::fs::write(&private, b"private sentinel").unwrap();
    std::fs::set_permissions(&private, std::fs::Permissions::from_mode(0o600)).unwrap();
    let alias = selected.join("sub/book.xlsx");
    std::os::unix::fs::symlink("../private.xlsx", &alias).unwrap();
    let roots = crate::file_access::AutomationRoots::new(None, Some(&selected)).unwrap();
    let result = crate::file_access::confine(roots.as_ref(), || write_file(alias.to_str().unwrap(), b"new saved copy"));
    assert!(result.is_err(), "a refused metadata lookup cannot be treated as a new file");
    assert!(std::fs::symlink_metadata(&alias).unwrap().file_type().is_symlink());
    assert_eq!(std::fs::read(&private).unwrap(), b"private sentinel");
    assert_eq!(std::fs::metadata(&private).unwrap().permissions().mode() & 0o777, 0o600);
    // Also refuse a leaf whose target disappeared after an earlier path check.
    let dangling = selected.join("sub/lost.xlsx");
    std::os::unix::fs::symlink("missing.xlsx", &dangling).unwrap();
    let dir = cap_std::fs::Dir::open_ambient_dir(selected.join("sub"), cap_std::ambient_authority()).unwrap();
    assert!(atomic_write(&dir, std::ffi::OsStr::new("lost.xlsx"), b"new saved copy", dir.metadata("lost.xlsx")).is_err());
    assert!(std::fs::symlink_metadata(dangling).unwrap().file_type().is_symlink());
}

#[test]
fn pivots_that_ask_for_a_refresh_on_open_are_rebuilt() {
    // #2113: a file saved without its report cells (`saveData="0"`, `refreshOnLoad="1"`) opened
    // with an empty report; Excel rebuilds it from the source.
    let mut s = crate::Session::new();
    s.new_workbook();
    let rows = serde_json::json!([["Region", "Sales"], ["East", 10], ["West", 20], ["East", 5]]);
    s.execute("range.setValues", serde_json::json!({"range": "A1", "values": rows})).unwrap();
    let p = serde_json::json!({"source": "Sheet1!$A$1:$B$4", "destination": "Sheet1!D3", "rows": ["Region"], "values": ["Sales"]});
    s.execute("insert.pivotTable", p).unwrap();
    let mut wb = (*s.doc().unwrap().wb).clone();
    let sh = wb.sheet_mut(0).unwrap();
    let report = sh.pivots.first().and_then(|pt| pt.last_range).unwrap();
    sh.take_cells(report);
    assert_eq!(sh.value(CellRef::parse("E6").unwrap()), gridcraft_core::Value::Empty);
    let bytes = from_another_app(&gridcraft_xlsx::write_xlsx(&wb).unwrap());
    let (back, warnings) = open_bytes("report.xlsx", &bytes).unwrap();
    assert!(warnings.iter().all(|w| !w.contains("PivotTable")), "{warnings:?}");
    let sh = back.sheet(0).unwrap();
    assert!(sh.pivots.first().is_some_and(|pt| pt.refresh_on_load));
    let text = |a: &str| sh.value(CellRef::parse(a).unwrap()).display();
    assert_eq!([text("D4"), text("E4"), text("D5"), text("E5"), text("D6"), text("E6")], ["East", "15", "West", "20", "Grand Total", "35"]);
}

/// `bytes` with every PivotTable definition part passed through `edit`.
fn edit_pivot_tables(bytes: &[u8], edit: impl Fn(&str) -> String) -> Vec<u8> {
    edit_parts(bytes, "xl/pivotTables/pivotTable", edit)
}

/// `bytes` as another app would have saved them: GridCraft doesn't rebuild the PivotTables of a
/// file it refreshed itself (its report cells are current), so these tests mark the caches as
/// refreshed elsewhere.
fn from_another_app(bytes: &[u8]) -> Vec<u8> {
    edit_parts(bytes, "xl/pivotCache/pivotCacheDefinition", |xml| xml.replace(r#"refreshedBy="GridCraft""#, r#"refreshedBy="Another app""#))
}

/// `bytes` with every part whose name starts with `prefix` passed through `edit`.
fn edit_parts(bytes: &[u8], prefix: &str, edit: impl Fn(&str) -> String) -> Vec<u8> {
    use std::io::{Read, Write};
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut out = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for i in 0..zip.len() {
        let mut f = zip.by_index(i).unwrap();
        let name = f.name().unwrap().to_string();
        let mut data = Vec::new();
        f.read_to_end(&mut data).unwrap();
        if name.starts_with(prefix) {
            data = edit(&String::from_utf8(data).unwrap()).into_bytes();
        }
        out.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
        out.write_all(&data).unwrap();
    }
    out.finish().unwrap().into_inner()
}

/// A workbook with a PivotTable at F8 over A1:C4 (rows Region, Sum of Sales, report filters
/// Channel and Year), saved as xlsx, and the top-left cell of its report as GridCraft laid it out.
fn pivot_with_two_filters() -> (Vec<u8>, CellRef) {
    let mut s = crate::Session::new();
    s.new_workbook();
    let rows =
        serde_json::json!([["Region", "Channel", "Year", "Sales"], ["East", "Web", 2024, 10], ["West", "Shop", 2025, 20], ["East", "Shop", 2025, 5]]);
    s.execute("range.setValues", serde_json::json!({"range": "A1", "values": rows})).unwrap();
    let p = serde_json::json!({"source": "Sheet1!$A$1:$D$4", "destination": "Sheet1!F8", "rows": ["Region"], "values": ["Sales"], "filters": ["Channel", "Year"]});
    s.execute("insert.pivotTable", p).unwrap();
    let wb = (*s.doc().unwrap().wb).clone();
    let top = wb.sheet(0).and_then(|sh| sh.pivots.first()).and_then(|pt| pt.last_range).unwrap().start;
    (gridcraft_xlsx::write_xlsx(&wb).unwrap(), top)
}

#[test]
fn refresh_on_open_keeps_cells_above_wrapped_report_filters() {
    // Excel can lay report filters out across a row (`pageOverThenDown`) or wrap them after
    // `pageWrap` fields, so two filters can take one row above the report, not two. The row
    // above that is the user's: a refresh on open must not take it for old report cells.
    let (bytes, top) = pivot_with_two_filters();
    for attr in [r#" pageOverThenDown="1""#, r#" pageWrap="1""#] {
        let mut wb = open_bytes("report.xlsx", &bytes).unwrap().0;
        wb.sheet_mut(0).unwrap().set_value(top, gridcraft_core::Value::text("Keep"));
        let saved = from_another_app(&edit_pivot_tables(&gridcraft_xlsx::write_xlsx(&wb).unwrap(), |xml| {
            xml.replacen("<pivotTableDefinition ", &format!("<pivotTableDefinition{attr} "), 1)
        }));
        let (back, warnings) = open_bytes("report.xlsx", &saved).unwrap();
        assert_eq!(back.sheet(0).unwrap().value(top).display(), "Keep", "{attr}");
        assert!(warnings.iter().any(|w| w.contains("couldn't be refreshed on open")), "{attr}: {warnings:?}");
    }
}

#[test]
fn refresh_on_open_skips_pivots_with_filters_it_cannot_read() {
    // A label or value filter (or a calculated item) is dropped when the file is read, so a
    // rebuild would replace the report Excel saved with different totals: it keeps the saved cells.
    let (bytes, _) = pivot_with_two_filters();
    let mut wb = open_bytes("report.xlsx", &bytes).unwrap().0;
    let sales = wb.sheet(0).unwrap().pivots.first().and_then(|pt| pt.last_range).unwrap().end;
    wb.sheet_mut(0).unwrap().set_value(sales, gridcraft_core::Value::Number(99.0));
    let filter = r#"<filters count="1"><filter fld="0" type="captionEqual" evalOrder="-1" id="1"><autoFilter ref="A1"><filterColumn colId="0"><customFilters><customFilter val="East"/></customFilters></filterColumn></autoFilter></filter></filters>"#;
    let saved = from_another_app(&edit_pivot_tables(&gridcraft_xlsx::write_xlsx(&wb).unwrap(), |xml| {
        xml.replacen("</pivotTableDefinition>", &format!("{filter}</pivotTableDefinition>"), 1)
    }));
    let (back, warnings) = open_bytes("report.xlsx", &saved).unwrap();
    let sh = back.sheet(0).unwrap();
    assert_eq!(sh.value(sales), gridcraft_core::Value::Number(99.0), "the saved report stays");
    assert!(sh.pivots.first().is_some_and(|pt| !pt.refresh_on_load));
    assert!(warnings.iter().any(|w| w.contains("isn't refreshed on open")), "{warnings:?}");
}

#[test]
fn refresh_on_open_keeps_cells_beside_a_report_filter() {
    // The saved report range spans the report's width on the filter rows too, but only the
    // filter's two cells are the report's: data beside a filter stays, and the report keeps the
    // cells the file stored.
    let mut s = crate::Session::new();
    s.new_workbook();
    let rows = serde_json::json!([["Region", "Channel", "Sales", "Units"], ["East", "Web", 10, 1], ["West", "Shop", 20, 2]]);
    s.execute("range.setValues", serde_json::json!({"range": "A1", "values": rows})).unwrap();
    let p = serde_json::json!({"source": "Sheet1!$A$1:$D$3", "destination": "Sheet1!F8", "rows": ["Region"], "values": ["Sales", "Units"], "filters": ["Channel"]});
    s.execute("insert.pivotTable", p).unwrap();
    let mut wb = (*s.doc().unwrap().wb).clone();
    let top = wb.sheet(0).and_then(|sh| sh.pivots.first()).and_then(|pt| pt.last_range).unwrap().start;
    let beside = CellRef::new(top.row, top.col + 2);
    wb.sheet_mut(0).unwrap().set_value(beside, gridcraft_core::Value::text("Keep"));
    let (back, warnings) = open_bytes("report.xlsx", &from_another_app(&gridcraft_xlsx::write_xlsx(&wb).unwrap())).unwrap();
    assert_eq!(back.sheet(0).unwrap().value(beside).display(), "Keep");
    assert!(warnings.iter().any(|w| w.contains("couldn't be refreshed on open")), "{warnings:?}");
}

#[test]
fn pivots_gridcraft_refreshed_are_not_rebuilt_on_open() {
    // GridCraft writes `refreshOnLoad="1"` for other readers, with the report cells it has just
    // computed: reading its own file, it keeps them instead of rebuilding every PivotTable.
    let mut s = crate::Session::new();
    s.new_workbook();
    let rows = serde_json::json!([["Region", "Sales"], ["East", 10], ["West", 20]]);
    s.execute("range.setValues", serde_json::json!({"range": "A1", "values": rows})).unwrap();
    let p = serde_json::json!({"source": "Sheet1!$A$1:$B$3", "destination": "Sheet1!D3", "rows": ["Region"], "values": ["Sales"]});
    s.execute("insert.pivotTable", p).unwrap();
    let mut wb = (*s.doc().unwrap().wb).clone();
    let report = wb.sheet(0).and_then(|sh| sh.pivots.first()).and_then(|pt| pt.last_range).unwrap();
    // Cells that differ from what a rebuild would write show whether it ran.
    wb.sheet_mut(0).unwrap().set_value(report.end, gridcraft_core::Value::Number(99.0));
    let bytes = gridcraft_xlsx::write_xlsx(&wb).unwrap();
    let (back, warnings) = open_bytes("report.xlsx", &bytes).unwrap();
    assert!(warnings.is_empty(), "{warnings:?}");
    let sh = back.sheet(0).unwrap();
    assert_eq!(sh.value(report.end), gridcraft_core::Value::Number(99.0), "not rebuilt");
    assert!(sh.pivots.first().is_some_and(|pt| !pt.refresh_on_load));
    // The same file from another app is rebuilt.
    let (back, _) = open_bytes("report.xlsx", &from_another_app(&bytes)).unwrap();
    assert_eq!(back.sheet(0).unwrap().value(report.end), gridcraft_core::Value::Number(30.0), "rebuilt");
}

#[test]
fn refresh_on_open_stops_after_the_cap() {
    // Each rebuild recomputes over its whole source: past the cap the rest keep their stored cells,
    // with one warning for all of them.
    let mut s = crate::Session::new();
    s.new_workbook();
    let rows = serde_json::json!([["Region", "Sales"], ["East", 10], ["West", 20]]);
    s.execute("range.setValues", serde_json::json!({"range": "A1", "values": rows})).unwrap();
    let n = MAX_PIVOT_REFRESHES_ON_OPEN + 2;
    for i in 0..n {
        let p = serde_json::json!({"source": "Sheet1!$A$1:$B$3", "destination": format!("Sheet1!D{}", 3 + i * 6), "rows": ["Region"], "values": ["Sales"]});
        s.execute("insert.pivotTable", p).unwrap();
    }
    let mut wb = (*s.doc().unwrap().wb).clone();
    let sh = wb.sheet_mut(0).unwrap();
    let reports: Vec<RangeRef> = sh.pivots.iter().filter_map(|pt| pt.last_range).collect();
    assert_eq!(reports.len(), n);
    for pt in &mut sh.pivots {
        pt.refresh_on_load = true;
    }
    for r in &reports {
        sh.take_cells(*r);
    }
    let warnings = refresh_pivots_on_load(&mut wb);
    let sh = wb.sheet(0).unwrap();
    let rebuilt = reports.iter().filter(|r| sh.cells.iter_range(**r).next().is_some()).count();
    assert_eq!(rebuilt, MAX_PIVOT_REFRESHES_ON_OPEN);
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(warnings[0].starts_with("2 more PivotTables"), "{warnings:?}");
}

#[test]
fn json_without_sheets_keeps_its_text_defaults() -> std::result::Result<(), Box<dyn std::error::Error>> {
    // Saved and opened as GridCraft JSON, with the sheet list emptied in between: the reset to a
    // new workbook carries the text defaults across with the macros.
    let mut saved = Workbook::new();
    saved.text_defaults.asian = gridcraft_model::ScriptDefault {
        language: Some("ja".into()),
        country: Some("JP".into()),
        font: Some("Noto Sans CJK JP".into()),
        ..Default::default()
    };
    saved.macros.push(gridcraft_model::Macro { name: "Totals".into(), ..Default::default() });
    let mut v: serde_json::Value = serde_json::from_slice(&save_bytes(&saved, "book.json")?)?;
    v["sheets"] = serde_json::json!([]);
    let (wb, warnings) = open_bytes("book.json", v.to_string().as_bytes())?;
    assert!(warnings.is_empty(), "{warnings:?}");
    assert!(!wb.sheets.is_empty(), "a workbook without sheets opens as a new one");
    assert_eq!(wb.text_defaults, saved.text_defaults);
    assert_eq!(wb.macros, saved.macros);
    Ok(())
}

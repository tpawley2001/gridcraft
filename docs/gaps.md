# Gaps

> **Last reviewed:** 2026-10-11 · **Last updated:** 2026-11-29 · **Change:** minor (§14: page breaks in Normal view; earlier: G0792: gap 15, shape functions keep referenced empty cells blank to INDEX, SORT puts blanks last, DROP of a reference stays a reference. Earlier: G0787: gap 7, a workbook's password can be added, changed and removed (`file.encryptWithPassword`). Earlier: G0785: a workbook opened with its password saves encrypted with it. Earlier: G0782: `.xls` DIB, TIFF and CMYK JPEG pictures open and save to `.xlsx`. Earlier: G0549: references to another workbook typed by file name or path go through a link and show the file. Earlier: G0507: §4: chart error bars kept on open and save, and drawn. Earlier: G0477: `.xls` Office Art shapes without a DrawingML preset open as freeforms when their FOPT carries geometry. Earlier: G0473: `.xls` and `.xlsb` formulas keep sheet qualifiers for names local to another sheet. Earlier: G0467: EMF and WMF masked bitmaps (SRCAND/SRCPAINT/SRCINVERT pairs) draw as one image with transparency instead of being skipped. Earlier: G0466: gap 19, `.xls` cells keep their named cell style through open and Save As `.xlsx`. Earlier: G0463: gap 19, cells keep their named cell style through `.xlsx` and `.xlsb` open and `.xlsx` save. Earlier: G0460: WMF and EMF ANSI text in non-Western font charsets prints, decoded by the font's CharSet. Earlier: G0457: WMF pictures and WMF previews of embedded objects print through the metafile renderer. Earlier: G0456: EMF text runs print, and EMF previews of embedded objects print through the same renderer. Earlier: G0453: EMF pictures print and export to PDF as their vector shapes and bitmaps instead of a blank box. Earlier: G0445: formulas into linked workbooks (`.xlsx`, `.xls`, `.xlsb`) calculate from the values saved with the link (from #464). Earlier: G0436: XLSX tables on a query keep their query table on save (from #2507). Earlier: G0430: XLSX PivotTables on a connection, the Data Model or another workbook survive save (from #2499). Earlier: G0426: elbow connectors (`bentConnector2/3/4`) draw and print as open strokes, including elbows outside the shape box. Earlier: G0421: XLSX keeps `cp:revision` (1–10 ASCII digits) without incrementing it; `gridcraft-cli check` ignores core properties without non-whitespace text and dangling relationships, while unreadable parts still count as content. Earlier: G0418: gap 7, `.xls` notes, hyperlinks and frozen panes are read. Earlier: G0414: a SmartArt graphic, not drawn, now takes room in the automatic print range like a chart or picture; hidden or do-not-print graphics take none. Earlier: G0412: on a printed `.xlsx` row with a stored height and no `customHeight`, a medium top or bottom border adds 1 px like a thick one (ECMA-376 18.3.1.73). Earlier: G0407: Greek and Cyrillic overflow uses the stand-in lowercase `o` advance with Latin font scaling for pagination; CJK widths and PDF drawing are unchanged. Earlier: G0404: centred text whose left neighbour is filled no longer widens the automatic print range, as Excel. Earlier: G0403: Liberation Sans, generic Sans names, Helvetica variants, Geneva, Clear Sans and Droid Sans Fallback use Arial's printed digit width; Cambria uses the same measured width. Earlier: G0401: ODS import keeps column widths, row heights and hidden rows/columns, rounded to whole pixels as Excel does. Earlier: G0396: printing a whole workbook, a Fit To print area with nothing on paper gives one blank page instead of the fitted page count, as Excel does. Earlier: G0392: printed `.xlsx` rows without `customHeight` fit subscript text (+4 px) and a script run's own font size like Excel; a thick border adds nothing on a row with no stored height. Earlier: G0391: a thick top border makes a printed `.xlsx` row without `customHeight` 1 px taller, adding to a thick bottom border. Earlier: G0390: printed `.xlsx` rows without `customHeight` fit superscript/subscript text and thick bottom borders like Excel. Earlier: G0388: rows fitted to their content take each line's height from the font's measured default row height (Arial 10 = 12.75 pt); unlisted fonts keep the estimate. Earlier: G0387: `.xls` shapes whose drawing follows a text box’s TxO in CONTINUE records retain their anchors and text. Earlier: G0384: BIFF5/BIFF8 `.xls` worksheets without DefaultRowHeight use the measured Normal-font default height; unknown fonts and explicit records keep their existing behavior. Earlier: G0372: a long workbook prints all its pages, not only the first 2,000; earlier: G0300: §17: snip-and-round rectangle, left-right ribbon and multidocument flowchart presets draw and print their own outline; earlier: G0271: printing with Fit To an automatic page count on one axis (such as 1 page wide by automatic tall) still splits pages at that axis' manual page breaks, like Excel)

XLSX pivot caches unused by any PivotTable survive save with their original cache ids, relationships and records. Connection and Data Model caches require their source parts to be kept; worksheet-source caches are kept too (`xlsx_orphan_pivot_cache.rs`, `passthrough_tests.rs`).


Every known shortfall against Excel, one entry each, ranked by user impact (what blocks someone
using GridCraft for real work first). This is the work list: pick from the top, check the open
PRs first (50 open on 2026-10-10; several already address entries here), and update the entry
when you land work. Estimates are Opus 5.5 agent-hours. Area detail lives in the linked parity
docs; the summary is in [target-app-parity.md](target-app-parity.md).

Kinds: **F** feature · **U** UI/UX · **FF** file format · **H** hardware · **L** localization ·
**P** performance · **S** stability.

## Beta blockers

No alpha blockers: every core workflow passes the [alpha gate](roadmap.md#alpha-gate).


### 1. XLSX output not proven in Excel or on real files (FF)
- **Missing:** a run over a real-world XLSX corpus, and confirmation that Excel opens what we save
  with no repair prompt (PivotTables, charts, CF, validation, dynamic arrays, tables).
- **Evidence:** round-trip tests cover our own files only (`crates/xlsx/src/tests/`); PivotTable
  round-trip noted as "unverified in real Excel" since 10-07; #64 (dynamic-array flag) shows the
  class of bug.
- **Progress (2026-11-05):** macro-free XLSX saves omit names calling Excel 4.0 macro functions and their dependents, so Excel opens the `.xlsx` without repairs; macro-enabled saves retain them.
- **Progress (2026-11-04):** theme gradients, effects, picture fills and theme relationships survive XLSX saves while colours and fonts remain editable.
- **Progress (2026-11-01):** saved table ids never collide with kept single mapped XML cell ids (Excel repair prompt).
  Worksheet defaults, inactive protection permissions/passwords and validation container prompt settings now survive XLSX saves (G0107); corpus verification remains open.
- **Check:** `packaging/windows/excel-open-check/check.ps1` saves workbooks with `gridcraft-cli` and opens each result in real Excel through COM with `CorruptLoad` = normal load, so a repair is a failure. The 0.12.1 run (18 public synthetic fixtures + 7 feature scenarios: charts, pivots with pivot chart and slicer, CF, validation, tables and names, shapes and pictures, sheets and protection) gave 24 of 25 saved files opening cleanly; the 25th (`gc_legacy_to_array`) is not a repair but Excel taking over 200 s on legacy formulas saved as whole-column array formulas (#410, open PRs #417, #1367, #1660). Still open: a run over a large real-world corpus.
- **Impact:** the main format; a repair prompt or silent loss destroys trust.
- **Estimate:** 15–25 h, plus owner time in Excel. [file-format-parity.md](file-format-parity.md)

### 2. Large workbooks don't open; recalc is single-threaded (P, H)
- **Missing:** streaming read for ~100 MB XLSX; multi-threaded recalc; faster whole-column
  SUMIFS and lookups (100 of either over 100k rows take 0.16–0.59 s per edit); whole-sheet
  operations bounded. A 100k-dependent edit measures 90–106 ms, around the 100 ms target
  (`cargo xtask bench`).
- **Evidence:** #175; `cargo xtask bench`; no threading in `crates/calc`; PR #152 (whole-sheet Fill/Remove Duplicates
  out of memory), PR #151 (current region past 10,000 rows).
- **Impact:** finance and data users routinely have big workbooks.
- **Estimate:** 25–40 h. [target-app-parity.md](target-app-parity.md#performance), [hardware-parity.md](hardware-parity.md)

### 3. Some unmodelled XLSX content is dropped on save (FF)
- **Progress (2026-11-16):** PivotTables and Consolidate sources using Excel's missing-path, startup, alternate-startup, library and long-path workbook links survive save with the original relationship types (G0464).
- **Progress (2026-11-15):** XLSX tables keep their Alt Text title and description on save (G0449).
- XLSX tables on a query keep their query table on save (from #2507).
- XLSX PivotTables on a connection, the Data Model or another workbook survive save (from #2499).
- **Progress (2026-11-15):** XLSX core revision text survives save; empty core properties and missing relationship targets no longer produce round-trip loss reports (G0421).
- **Missing:** slicers and their caches, timelines, the data model, unmodelled `extLst` entries
  (among them x14 data bar settings beyond a solid fill, icon sets, colour scales and the text
  rules containsText, notContainsText, beginsWith and endsWith), chart details. Pass-through (#330)
  keeps custom XML, external links, connections, sheet query tables, query tables attached to
  tables, printer settings, worksheet custom properties, workbook web publishing preferences
  (`webPublishing`, encoding and image/layout attributes), the volatile dependencies part (RTD and
  CUBE topics), form and ActiveX controls (including legacy VML controls without worksheet
  `<controls>`), Camera picture metadata and VML shapes with their images, OLE objects, sheet
  backgrounds, SmartArt graphics (diagram parts), grouped drawing objects (`grpSp`) and Office
  add-ins (web extensions: the content add-in's drawing anchor, its `webextension` part and its
  fallback picture, and the workbook's task panes part); x14-only colour-scale, data-bar and
  icon-set rules with cross-sheet `cfvo` are still dropped on read with a warning, while the other
  Excel 2010 conditional format rules (including cross-sheet cell-value and expression rules) are
  read and written. In tested synthetic files, Excel for Mac 16.114 stored cross-sheet expression
  and `cfvo` rules in x14; GridCraft-written main-section cfvo files opened without a repair prompt.
- XLSX right block arrows keep their preset, adjust guides, fill, outline and text through Save; they render as rectangles.
- Workbook image, link-update, display and compatibility options now survive XLSX saves, including explicit false/default values and the saved theme version (G0108). Links are not refreshed.
- VML captions accept HTML-style `br` line breaks, so buttons, macro assignments and shown notes survive open + save (G0205).
- **Evidence:** `crates/xlsx/src/passthrough.rs` (what is kept, and why the rest isn't).
- **Impact:** open-edit-save still simplifies workbooks with slicers, timelines or Power Pivot.
- **Estimate:** 6–10 h. [file-format-parity.md](file-format-parity.md)

### 4. Charts lose options on round trip; shallow chart model (F, FF)
- **Missing:** axis scaling, label options, per-point gradient/pattern fills and effects (solid point fills, lines, markers, explosion, Invert if Negative and vary colors landed).
- Chart theme override parts now survive XLSX open + save unchanged, without rendering their colours or fonts.
- **Added:** data tables beneath column, bar, line, area and compatible combo charts, with legend keys, border controls, live source values, native XLSX round-trip and print/PDF.
- **Added:** 3-D column, bar, line, area and pie charts keep their 3-D settings (`Chart::view_3d`: view angles, gap depth, shape, series axis) through XLSX open and save and draw in 3-D; 3-D types are not yet offered by Insert ▸ Chart.
- **Added:** a 3-D column or bar series keeps its own bar shape (`Series::bar_shape`, `c:ser/c:shape`) through XLSX open and save; the renderer still draws boxes.
- **Evidence:** `Chart` holds only title, legend position, two flags and axis titles
  (`crates/model/src/features.rs`); all 2-D kinds survive XLSX round trip (#158, #161); charts
  resize from eight handles (#190). Smooth lines (#62), Switch Row/Column (#116), trendlines
  and error bars (read, written, drawn) landed. Multi-level category axes (year beside month) are read, drawn
  and written back.
- **Plunder Ledger fork (2026-10-31):** value-axis scaling (Format Axis bounds, major/minor
  units, log base, reverse order) is now modelled (`Chart::scale`), read, written back in schema
  order, and bounds + major unit are drawn (bars clip at the bounds). Reverse order (value and
  category axes) is drawn mirrored on 2-D charts; log scale is kept but not yet drawn.
- **Impact:** charts are in most business workbooks.
- **Estimate:** 25–35 h for beta (40–60 h full). [chart-parity.md](chart-parity.md)

### 5. Text in non-Latin scripts doesn't render or export (L)
- **Missing:** cross-platform script coverage, Devanagari/Thai shaping verification, non-Latin PDF outside Arabic and Arabic UI layout.
- **Evidence:** system-font fallback for CJK, Thai and Hebrew landed in #38 (closed #32); #142
  (Chinese text) awaits confirmation; #54 (symbols as boxes on Fedora). Arabic shared shaping/bidi,
  editing and cell Context/LTR/RTL now have focused regressions and full gates. Arabic font
  delivery and PDF output are separate PRs; other script shaping still needs verification.
- **Missing:** CJK font fallback, complex shaping (Arabic, Devanagari, Thai), bidi, non-Latin PDF outside Arabic.
- **Evidence:** system-font fallback for CJK, Thai and Hebrew landed in #38 (closed #32), and for
  Arabic (system, fontconfig and craft-fonts faces); a UI font with Arabic of its own (DejaVu Sans
  in the Flatpak) still draws interface Arabic ahead of fontconfig's choice (#229); #142
  (Chinese text) awaits confirmation; #54 (symbols as boxes on Fedora); no shaping for Arabic or
  Devanagari in the UI. PDF now shapes Arabic with licensed glyph outlines, preserves cell reading direction, and mirrors RTL sheets.
- **Impact:** blocks most of the world's users even with an English UI.
- **Estimate:** 12–20 h. [localization-parity.md](localization-parity.md)

### 6. Calculation correctness bugs (F)
- **Progress (2026-12-06):** legacy formulas again read FORMULATEXT/ISFORMULA of a multi-cell reference at its top-left cell (`FORMULATEXT(L1:L3)`, also through a LET name), take a one-item array constant as OFFSET's/INDEX's/INDIRECT's position or text as its element so the call still gives a reference (`ISREF(OFFSET(U1,{2},0))` is TRUE), and keep a spill reference whole in TYPE (`TYPE(D1#)` is 64); typed without `@` these save with dynamic-array metadata (G0992, 15 measured rows). In a formula with an argument evaluated as an array (ARRAYTOTEXT's), a reference function is lifted over the one-item constant wherever its result is not read as one value (`ARRAYTOTEXT(ISREF(OFFSET(U1,{2},0)))` is `{FALSE}`), and FORMULATEXT/ISFORMULA of an array of references there lift (G1013, 13 measured rows). No frozen-score change.
- **Progress (2026-12-05):** legacy formulas pass SWITCH's and IFS's results through like IF's and CHOOSE's: `SUM(SWITCH(1,1,P2:P5))`, `AREAS(IFS(TRUE,(P2,P5)))`, `SUMIF`/`OFFSET`/`SUBTOTAL` of them see the whole reference, and so does `SUM(SWITCH(1,1,P2:P5)*1)` (G0968, 28 measured rows). No frozen-score change.
- **Progress (2026-12-01):** legacy formulas keep only the first element of an array constant given as IFERROR's/IFNA's value in a value list (`SUM(IFNA({1,#N/A,3},10))` is 1) or returned by an IF with a one-value condition as an arithmetic operand there (`SUM(IF(TRUE,{1,2,3},0)*1)` is 1); the reader puts `@` there and the writer saves such formulas with dynamic-array metadata. An operation on a range in IFERROR/IFNA there intersects the range (`SUM(IFERROR(1/(E1:E10-5),0))` below the range is 0) and is saved with dynamic-array metadata when typed (G0888); so does a bare range (`SUM(IFNA(H40:H42,10))` is #VALUE! outside rows 40:42), and an operation on an array constant gives its first element (`SUM(IFERROR(1/{1,0,2},10))` is 1) (G0897, 121 measured rows). No frozen-score change.
- **Progress (2026-11-28):** DSUM returns the first selected field error and rejects header-only criteria with `#VALUE!` (G0758). Other database functions are unchanged.
- **Progress (2026-12-01):** `.xlsx` export saves TEXTSPLIT's text and SWITCH's expression given several values under ROWS/COLUMNS/ARRAYTOTEXT (`ROWS(TEXTSPLIT({"a,b";"c,d"},","))`, `ROWS(SWITCH(G1:G3,4,{1,2,3},0))`) with dynamic-array metadata, where legacy Excel split only the first text or intersected the range; the reader intersects them the same way in legacy formulas (G0874, 5 measured rows). No frozen-score change.
- **Progress (2026-11-28):** `.xlsx` export saves `SUM(TRANSPOSE(E1:E3))`, an array computed in IFERROR's/IFNA's value under SUM/TEXTJOIN/CONCAT (`IFERROR(ADDRESS({1;2},{1,2}),"E")`), and `CELL("width",…)` outside array evaluation with dynamic-array metadata, where legacy Excel showed #VALUE! or one value; the reader intersects them the same way in legacy formulas (G0778, 4 measured rows). No frozen-score change.
- **Progress (2026-11-28):** `.xlsx` export saves a formula with dynamic-array metadata when INDEX's row/column/area number, OFFSET's rows/cols/height/width or INDIRECT's text gets several values (`SUM(INDEX(H1:H3,{1,3}))` is 4, not legacy Excel's 1); the reader intersects them in legacy formulas (G0772, 9 measured rows). No frozen-score change.
- **Progress (2026-11-28):** legacy formulas (from a file, no dynamic-array metadata) intersect by parameter class: ROWS/COLUMNS take an expression as a whole array, N and T read a reference at its top-left cell but intersect an expression, and MATCH intersects an expression lookup_array, whose single value is `#N/A`; same on the `.xlsx` reader path (G0764, 18 measured rows). No frozen-score change.
- **Progress (2026-11-27):** capped scalar concatenation retains its measured overflow signal through TRIM for ERROR.TYPE and TEXT while LEN/LEFT/RIGHT consume the capped text (G0723; no frozen-score change).
- Odd-coupon bond pricing and yields share February quasi-period schedules and their individual day-count denominators; the measured off-schedule and regular first coupons return `#NUM!` (`day_odd_coupon_schedules.rs`, G0704). ODDFYIELD returns the exact root of the price equation; Excel's iteration stops up to about 1E-10 from it (February: 0.04367432769601587 versus Excel's 0.04367432759646277; two probe-1130r rows in `odd_first_quasi_periods_measured.rs` miss its 1E-9 relative tolerance), and no tried Newton or secant variant reproduces where it stops.
- **Progress (2026-11-27):** BYROW/BYCOL retain the row/column shape of arithmetic errors, and REDUCE returns a final array or reference whole, read by implicit intersection only under a scalar parameter (G0720, synthetic probes P02-153, P02-154). No frozen-score improvement claimed.
- ANCHORARRAY over a multi-cell range returns `#REF!`; scalar formula anchors remain 1×1 and blank anchors return `#REF!` (G0722; calculation depth only, no frozen-score change).
- **Progress (2026-11-27):** EDATE rejects a logical start date with `#VALUE!`, preserving numeric serial/month truncation and day clamping (G0721; measured calculation depth, no frozen-score improvement claimed).
- ACCRINT TRUE Actual/Actual uses the scheduled first-coupon period denominator when settlement crosses the first coupon; Actual/360 and Actual/365 retain their measured results.
- **Progress (2026-11-27):** WORKDAY rounds negative fractional offsets down; WORKDAY.INTL accepts zero days with an all-weekend mask (G0716).
- IF omitted scalar result arguments join as empty text in CONCATENATE; a cell showing the result still stores 0.
- **Missing:** nothing known. The four this entry tracked have landed: 15-significant-digit
  equality (#57, so `=0.1+0.2=0.3` is TRUE and MATCH and COUNTIF agree), spill updates after
  structural edits and cleared blockers (#133, #139; PRs #148, #157), 3-D span deletion (#140),
  and qualified names after a sheet rename (#134). Iterative calculation for circular references
  landed too, with its settings in File › Options › Formulas. With iteration off a loop keeps
  the values it shows, as in Excel, instead of the GridCraft-only `#CIRC!`. A near-cancelling
  `+`/`-` at a formula's root, as SUM's last addition and at a name's or LAMBDA's body root is
  exactly 0 (`=0.1+0.2-0.3`), as Excel's snap to zero (#249).
- **Impact:** wrong numbers are worse than missing features, so this entry is kept until the
  oracle suite of §15 can say the category is clear rather than only these five reports being so.
- **Estimate:** — [function-parity.md](function-parity.md#formula-language)

### 7. Legacy `.xls` only partly read (FF)
- `.xls` Office Art shapes without a DrawingML preset open as freeforms when their FOPT carries geometry. (`xls_freeform_wordart_tests.rs`).
- BIFF8 shapes retain their own horizontal/vertical flips, including grouped children; BIFF5 lines retain their start quadrant (`xls_shape_flips_tests.rs`).
- BIFF8 `.xls` PtgNameX through the self SupBook with no ExternName records resolves the workbook's defined names like PtgName; formulas survive Save As `.xlsx` (`xls_internal_namex_tests.rs`).
- `.xls` EMF and WMF pictures (stored or zlib-compressed) open as pictures and save as `.xlsx` `image/x-emf`/`image/x-wmf` parts; DIB pictures (1/4/8/16/24/32-bit, bit fields) open as PNG and TIFF and CMYK JPEG pictures with their bytes, all saved to `.xlsx`; PICT pictures still keep a placeholder with one warning (`xls_metafile_picture_tests.rs`, `xls_dib_picture_tests.rs`). Embedded-object/ActiveX metafile previews are kept as the object's preview without a warning (`xls_metafile_ole_preview_tests.rs`); print draws PNG/JPEG and EMF/WMF previews.
- `.xls` property sets whose declared size overruns the stream keep properties within the available bytes, including custom properties on Save As `.xlsx`. Orphaned XFExt records are ignored silently; malformed records still warn (`xls_props_xfext_tests.rs`).
- `.xls` shapes whose drawing spans CONTINUE records after a text box’s TxO import through the same OfficeArt path as MsoDrawing (`xls_drawing_in_continue_tests.rs`).
- Rows fitted to their content (on open and after an edit) take each line's height from the font's measured default row height, n lines of a listed font being n of its rows (Arial 10 = 12.75 pt a line, as Excel stores them); fonts outside the measured table keep the size-scaled estimate (`row_fit_font_tests.rs`).
- `.xls` worksheets without DefaultRowHeight use the Normal font's measured default row height (`xls_missing_default_row_height_tests.rs`); fonts outside the measured table retain the model default.
- `.xls` Normal uses FONT record 0 regardless of the Normal style XF’s font index, including when STYLE is absent; synced default row heights use that font (`xls_normal_font_tests.rs`).
- BIFF8 shapes whose OfficeArt data is in Continue records after the preceding Obj import in order with their anchors (`xls_shapes_continue_tests.rs`).
- `.xls` names holding relative-offset references (PtgRefN/PtgAreaN) keep their name, scope and hidden flag with formula `#N/A`, as Excel does; cells keep references to them and Save As `.xlsx` writes `#N/A` (`xls_relative_name_tests.rs`).
- `.xls` and `.xlsb` worksheet formulas containing Excel 4.0 macro commands keep their saved values with a warning; saving as `.xlsx` omits invalid command formulas.
- `.xls` rectangles, ovals, lines, arrows and Office Art shapes open as shapes (fill and line colours, outline-only fills, TxO text) and save as `.xlsx`; form controls and other shapes still warn (`xls_shapes_tests.rs`).
- `.xls` pie and doughnut charts keep their first slice angle and doughnut hole size when saved as `.xlsx`.
- Empty BIFF8 LABEL strings may omit the flags byte at record end; cells retain empty text and their XF. Truncated nonempty strings are still refused (`xls_label_tail_tests.rs`).
- Excel 5.0/95 (BIFF5) `.xls` workbooks keep their fonts, fills, borders and alignment (`xls_biff5_style_tests.rs`).
- BIFF5 `.xls` sheets with BIFF8 BOFs open using BIFF5 layouts; `.xls` and `.xlsb` repair invalid or duplicate sheet names with one warning, preserving formula and defined-name targets.
- Workbook window display settings now import from the first `.xls` Window1 / `.xlsb` BrtBookView: sheet tabs, scroll bars and tab ratio survive Save As `.xlsx` (`binary_workbook_view_tests.rs`).
- Document properties from `.xls` OLEPS streams (including Manager) and `.xlsb` OPC parts (including Manager and Hyperlink base) survive Save As `.xlsx`.
- `.xls` links to other programs (DDE, OLE) keep their formulas (`[n]!Item`) and saved values; Save As `.xlsx` writes `ddeLink`/`oleLink` parts, and the workbook links after them keep their numbers (`xls_dde_ole_link_tests.rs`).
- `.xls` query tables (ODBC, OLE DB, web, text imports) and their connections survive Save As `.xlsx`; parameter queries, saved sorts, OLAP and DAO/ADO sources are dropped with a warning.
- **Evidence:** #121: Excel 97-2003 (BIFF8) `.xls` files open with values, formulas, number
  formats, merges, sizes, names, cell formatting (fonts, fills, borders, alignment, exact theme
  colours from XFExt), the sheet AutoFilter (range, simple criteria and Excel 2007+ value list,
  colour, icon and average filters), sheet protection (allowed actions and legacy passwords),
  workbook structure protection, Allow Edit Ranges (titles, references, legacy passwords and supported Windows permissions), data
  validation, conditional formats including the Excel 2007+ kinds (colour scales, data bars, icon
  sets, top/bottom, average, text and date rules), page setup, margins, headers/footers, print
  options, manual page breaks and tab colour, plus the charts, pictures, shapes and query tables
  listed above, BIFF8 notes (author, text, shown state), hyperlinks (URLs, mailto, files,
  places in the workbook, tooltips), frozen panes and split (unfrozen) panes. `.xls` is never
  written. Excel 5.0/95 (BIFF5) files open through the same reader (values, number formats, cell
  formatting, names and formulas; 8-bit code-page text); BIFF2-4 files are refused. Password-encrypted
  `.xlsx` workbooks (Agile and Standard encryption) open with their password since #11, and
  without a prompt when encrypted with Excel's default password, as `.xls` already did, and a
  workbook opened with its password saves encrypted with it as `.xlsx`/`.xlsm` (Agile AES-256,
  G0785); `file.encryptWithPassword` adds, changes or removes the password
  (G0787; no dialog in the front ends yet). Encrypted `.xls` (FILEPASS: XOR,
  RC4, RC4 CryptoAPI) open too: Excel's default password without a prompt, any other password
  when the user gives it; RC4-encrypted `.xlsx` files are still refused
  with a message.
- **Impact:** common in finance, government and anything older than 2007; encrypted files are
  routine in business.
- **Estimate:** 14–21 h (`.xls` objects 10–15, encryption 4–6). [file-format-parity.md](file-format-parity.md)

### 8. PivotTables: no slicers, calculated items, PivotCharts; unverified in Excel (F)
- **Evidence:** `parity-checklist.md` missing `insert.slicer`, `insert.timeline`,
  `insert.pivotChart`, `table.insertSlicer`; calculated items missing (calculated fields,
  values on rows, GETPIVOTDATA and Generate GetPivotData done). Show Details (double-click a value, subtotal or grand total cell) lists
  its source records on a new sheet. The "Enable show details" option (`pivot.options`
  `enableShowDetails`, saved as `enableDrill`) turns it off; it has no PivotTable Options dialog
  yet (command only).
- XLSX PivotTables on a connection, the Data Model or another workbook survive save (from #2499).
- XLSX axes drop duplicate fields after unsupported grouping is removed, keeping real database fields at their own positions; the writer also guards against duplicate cache indices.
  yet (command only). Refreshing a file's pivot keeps its sort-by-value, captions, item order and layout settings; Excel's order among items with equal sort values is not reproduced.
- **Impact:** pivots are the analyst's main tool.
- **Estimate:** 20–30 h for beta (25–40 h full).

### 9. Keyboard-first users: key tips, shortcuts, context menus (U)
- Paste Options now redoes copied-cell pastes in one undo step. Transpose uses existing Paste
  Special semantics: copying `A1:A2` with `A2 = =A1*3` to `C1` gives `D1 = =#REF!*3`.
- AutoCorrect typed entries now supports two initial capitals, day names, accidental Caps Lock and
  token replacements, with four persisted Proofing options and an editable, persisted replacement
  list in AutoCorrect Options (G0201), INitial CAps exceptions, and Capitalize first letter of
  sentences with its First Letter exceptions list. AutoFormat As You Type remains.
- Next/previous sheet navigation now skips Hidden and VeryHidden worksheets without activating a
  hidden sheet at the workbook boundary. Other keyboard gaps below remain.
- Ctrl+Shift+Page Down / Page Up (`sheet.groupNext` / `sheet.groupPrevious`) select the next /
  previous visible sheet too, extending or shrinking the sheet group from its anchor as Shift+click
  on a tab does.
- **Evidence:** key tips cover permanent ribbon tabs; Table Design, Chart Design and Header & Footer have no tab sequences; pending bindings remain for features not built yet (#33, #49); #110 audits shortcuts against Microsoft's lists (not all 200+ documented shortcuts are bound); #28 (selection).
- **Estimate:** 10–17 h (ui-parity's remaining key tips, shortcut and context-menu work). [ui-parity.md](ui-parity.md)

### 10. Crashes and freezes reported from the field (S)
- **Evidence:** #120 (Intel UHD crash on Windows), #117 (error on close, macOS), #166 (freeze opening
  from Finder; PRs #164, #167), #76 (flashing on Windows 11), #130 (caught panic in table styles).
- **Estimate:** 8–12 h plus an autosave/recovery soak.

## After beta

### 11. No localization at all (L)
- Catalog: ribbon-only in five languages (#31, #104, #82; ~12% of strings each), and 943 strings
  (~43%) in Japanese (10-17) and Brazilian Portuguese, including the dialog labels, messages, File
  view and menus. The remaining dialogs, menus and messages are English; en-US function names and
  separators (#45); German in PR #163. **Estimate:**
  100–165 h including #5. [localization-parity.md](localization-parity.md)

### 12. Get & Transform, external data, data model (F)
- No Power Query editor, connections, refresh, From Web/database/folder sources, relationships or
  data model (`data.fromWeb`, `data.relationships` missing). **Estimate:** 60–100 h.

### 13. Analysis tools: Solver, Analysis ToolPak, Forecast Sheet (F)
- What-If data tables: XLSX data tables keep their definitions and cached values through open +
  save, with text results saved as inline formula strings (`t="str"`); `{=TABLE()}` one- and
  two-variable tables (from `data.dataTable` or an XLSX file) recalculate live and refuse edits to
  part of their result cells; Data › What-If Analysis › Data Table… (and keytips A W T, D T) opens
  the Data Table dialog (row/column input cells over the selection).
- Forecast Sheet (`data.forecastSheet`) and the FORECAST.ETS family are in, including Forecast
  Start (hindcast, #785).
- Solver (`data.solver`, #327) has Simplex LP with integer/binary branch and bound, a local
  nonlinear method (augmented Lagrangian, not GRG), the Evolutionary method, and Answer,
  Sensitivity, Limits and Evolutionary Population reports. Report refusal leaves the solution, saved model and history unchanged; a
  successful solve and its reports share one Undo step (#1050). Load/Save Model writes the
  model on cells of its sheet and reads it back; Reset All removes it. Solver Options sets the
  evaluation limit, Integer Optimality and the Evolutionary options, which are saved with the
  model. AllDifferent (`dif`) constraints enforce permutations of 1..N with Simplex LP,
  GRG integer branch and bound, and Evolutionary permutation search (64 constraint cells maximum);
  the dialog and saved models support them.
- The Analysis ToolPak (`data.analysisToolPak`) has all 19 of Excel's tools; Histogram/Moving Average/Exponential Smoothing chart output and the Regression Residual, Line Fit and Normal Probability plots are in. **Estimate:** 12–20 h.

### 14. Page Layout view and print polish (U, F)
- G0455: Liberation Sans, generic Sans names, Helvetica variants, Geneva, Clear Sans and Droid Sans Fallback use Arial's measured row metrics at that size (Clear Sans 8: 66 default rows per Letter page); unmeasured sizes keep the existing fallback.
- G0407: Greek and Cyrillic overflow uses the stand-in lowercase `o` advance with Latin font scaling for pagination; CJK widths and PDF drawing are unchanged.
- G0403: Liberation Sans, generic Sans names, Helvetica variants, Geneva, Clear Sans and Droid Sans Fallback use Arial's printed digit width; Cambria uses the same measured width.

- Printed automatic `.xlsx` rows keep a non-custom saved sheet default only when it is shorter than the Normal font itself; the exact cut-off between the observed cases (kept at 9.6 pt under Arial 10, not kept at 12.8 pt under Yu Gothic 10) is not measured.
Whole-workbook output includes visible Excel 5 dialog sheets in tab order, drawing their VML frame captions and supported printable form controls. Empty forms and missing or unreadable VML add no dialog page; active-worksheet output stays scoped to that worksheet (G0395).
- Visible inherited row fills now count within the stored-cell footprint for automatic print ranges
  and trailing pages in every applicable column band; explicit cells and hidden lines take precedence.
- Without a print area, text overflowing past the last used column widens the printed range to the column its drawn text reaches (centred text half as far, and not at all when the cell to its left is filled; not from hidden rows or columns, wrapped or merged cells, or a column wider than the page), and every page of the widened range prints (G0399).
- Justified and distributed text (horizontal or vertical) prints folded inside its cell like wrapped text: it no longer spills, widens the printed range or adds strips to a column wider than the page (G0406).
- Whole-workbook print and PDF skip sheets whose stored cells have only fonts, number formats, alignment or protection. Formatting survives XLSX save/reopen; visible fills/borders, merges and explicit print ranges still print (`print_nonvisual_only_sheets.rs`).
- XLSX `pageSetup scale="0"` uses the default 100% and is omitted on save.
- Page Layout view landed (#329): paper view with rulers and in-place header/footer editing.
  Margins are dragged on the rulers (#792). Normal view shows dashed page breaks after Page Break Preview or with File › Options › Show page breaks (#2474). Different First Page and Odd & Even Pages headers/footers print, show in Page Layout view and round-trip through `.xlsx`, `.xls` and `.xlsb`. Pictures in headers/footers (`&G`) kept from an `.xlsx` file print and export to PDF at their section, at the VML shape's size (#1257). Remaining: Page Layout view doesn't draw them and the Header & Footer tab can't insert one. Desktop now submits directly through craft-print with printer choice, copies, duplex and grayscale; browser printing stays available. Print ranges and driver tray/options UI remain. **Estimate:** 5–10 h.

### 15. Remaining functions and an oracle suite (F)
- **Progress (2026-12-05):** UNIQUE, SORT, SORTBY, FILTER, TRANSPOSE, EXPAND, CHOOSEROWS, CHOOSECOLS and MAP keep a referenced empty cell as a blank element too, so COUNTA counts it; TAKE/DROP/INDEX/OFFSET of a range stay references (G0939).
- **Progress (2026-12-05):** RRI is `#NUM!` when pv and fv have opposite signs, for every nper (`RRI(1,-1,2)`); fv = 0 is still -1 (G0940, 140 measured rows).
- **Progress (2026-12-05):** LOOKUP's vector form reads a result reference from its top-left cell, down a column or right along a row or single cell, past the reference's end; INDEX area_num below 1 is `#VALUE!` (G0929; 98 measured rows).
- **Progress (2026-12-05):** IFERROR/IFNA over an array or a multi-cell range return 0 for every blank element of the result, whether it came from the value or the fallback (`IFERROR(J1:J7,"E")`, `IFNA(SORT(J1:J6),"E")`, `IFERROR({1,#N/A,3},J3:L3)`); a scalar error still hands back the fallback range as it is (G0927, 103 measured rows).
- **Progress (2026-12-05):** MATCH -1 is a forward linear scan on any data; XMATCH/XLOOKUP wildcard with binary search is `#VALUE!`; fractional match/search modes are floored (G0926, 210 measured rows).
- **Progress (2026-12-01):** a laid-out blank element is a real blank in every ignore mode: ISBLANK TRUE, COUNTA counts it, TEXTJOIN/CONCAT/ARRAYTOTEXT join it as empty text; it still spills as 0 and IFERROR/IFNA over the array give 0 (G0864).
- **Progress (2026-11-29):** VSTACK, HSTACK, TOROW, TOCOL and WRAPROWS/WRAPCOLS keep a referenced empty cell as a blank element (INDEX of it is blank; it still shows and joins as 0), SORT puts blank elements last, and DROP of a reference returns a reference (G0792).
- **Progress (2026-11-28):** array shaping converts empty referenced cells to zero after filtering or trimming; an all-empty TRIMRANGE returns `#REF!` (G0757). TRIMRANGE keeps interior empty cells empty, and TOCOL's blank cells are not numbers to COUNT (G0773).
- **Progress (2026-11-27):** approximate MATCH and LOOKUP search forward from a wrong-type midpoint in mixed-type data, matching 99 operator-supplied measured cases (G0750).
- **Progress (2026-11-27):** basis 0 discount securities, ACCRINTM and AMOR first periods retain a 31st end date after a February-end start (G0742, #2124); PRICEMAT/YIELDMAT already follow this rule. Function counts and parity scores are unchanged.
- **Progress (2026-11-27):** negative serials in 1904 workbooks render with a leading minus in TEXT and cell date/time formats, including calendar sections (G0734; 42 measured TEXT cases).
- **Progress (2026-11-26):** TEXT supports explicit Korean locale tags and `aaa` / `aaaa` weekday tokens (G0711); the default locale remains English.
- **Progress (2026-11-26):** linear approximate XMATCH/XLOOKUP include numeric candidates below text needles, including empty text (G0708, P02-129/P02-130).
- **Progress (2026-11-26):** Treasury bill numeric maturity limits match the measured serial-zero and fictitious-leap-day cases; price and yield use the actual serial difference (G0705).
- 9 missing, 8 stubs; no Excel-computed oracle corpus; #137, #138. **Estimate:** 15–25 h.
  [function-parity.md](function-parity.md)

### 16. Collaboration and review (F)
- No co-authoring and no Show Changes; cloud storage requested (#86).
  **Estimate:** 35–55 h (co-authoring scope needs the owner).

### 17. Insert objects (F)
- EMF and WMF pictures, and EMF/WMF previews of embedded objects, print (and export to PDF) as their shapes, paths, bitmaps and text runs (`EXTTEXTOUTW`/`A`, WMF `EXTTEXTOUT`/`TEXTOUT`; fonts, colour, alignment, escapement; Arial metrics stand in for every face); clipping rectangles, regions and EMF clip paths are applied in print; bitmaps drawn with source raster operations (the SRCAND/SRCPAINT/SRCINVERT mask pairs of transparent icons and logos) combine into one image with transparent pixels; ROP2 modes, glyph-index runs, non-Windows-1252 WMF text and EMF+ records are not drawn yet. On screen they draw through a pure-Rust rasterizer (`metafile::rasterize`: filled and stroked paths, bitmaps), with their text runs drawn at their saved angles over the picture; clipping rectangles, regions and clip paths apply on screen too (rasterized shapes and bitmaps; text runs to the clip path's bounding box).
- EMF `ALPHABLEND` bitmaps (soft-edged 32-bpp icons) draw with their premultiplied per-pixel alpha and constant alpha, in print/PDF and on screen.
- Picture aspect locking and proportional Height/Width edits are available as undoable commands; picture size fields and a Format Picture pane remain missing.
- Ink strokes now survive XLSX save/reopen as editable polylines. Inserted icons still lose their
  identity/artwork on save (#551); native Office InkML import is not implemented.
- SmartArt and grouped drawing objects are kept through XLSX open + save but not shown, printed or editable
  (a SmartArt graphic's place does count toward the automatic print range);
  signature line, objects, 3-D models, screenshot; most of Excel's ~170 preset shapes still show as a
  rectangle (see the presets bullet); pictures in cells (#61, PR #105). Equations exist (LaTeX source with a live
  preview, Office Math in xlsx); there is no structured (WYSIWYG) equation editing and no ink equations.
  **Estimate:** 25–40 h.
- One hundred and seventy-two presets kept from XLSX (right/left/up/down/left-right, up-down, quad, left-right-up, left-up, bent-up, striped right, notched right and curved right/left/up/down arrows, the bent, U-turn, circular, left circular and left-right circular arrows, ribbon, tilted-up ribbon, left-right ribbon, vertical scroll and horizontal scroll, the curved and curved tilted-up ribbons, the swoosh arrow, left/right/up/down/left-right/up-down and quad arrow callouts, chevron, home plate, diamond, parallelogram, trapezoid, non-isosceles trapezoid, octagon, plus, triangle, right triangle, hexagon, heptagon, decagon, dodecagon, pentagon, 4-point star, 5-point star, single-snipped-corner rectangle, snip-and-round rectangle, single-corner, same-side-corner and diagonal-corner rounded rectangles, pie wedge, two-snipped-corner rectangles (same and diagonal), half frame, corner, diagonal stripe, lightning bolt, cube, can, folded corner, bevel, sun, moon, cloud, Explosion 1, Explosion 2, donut, frame, "No" symbol, division sign, teardrop, partial circle (pie), chord, arc, block arc, plaque, heart, wave, double wave, the 6-, 7-, 8-, 10-, 12-, 16-, 24- and 32-point stars, the plus, minus, multiply, equal and not-equal equation shapes, and the flowchart decision, data, preparation, manual input, manual operation, merge, extract, card, off-page connector, predefined process, internal storage, terminator, alternate process, delay, document, multidocument, sort, collate, offline storage, magnetic disk, magnetic drum, magnetic tape, display, connector, or, summing junction, stored data and punched tape, the chart plus, X and star markers, square and corner tabs, and the left/right bracket, left/right brace, double bracket and double brace, the rectangular, rounded rectangular and oval wedge callouts, the cloud callout (thought bubble), the line callouts (`callout1-3`, `borderCallout1-3`, `accentCallout1-3`, `accentBorderCallout1-3`, leader outside the box), the smiley face, and the blank, back, forward, beginning, end and home action buttons, the help, information, return, document, sound and movie action buttons, plaque tabs, funnel, and the 6- and 9-tooth gears) draw and print their own outline; a wedge callout's tail tip stays where its adjust values put it, usually outside the shape's box, as do the cloud callout's thought bubbles, and values a definition puts outside the box (the curved ribbons' Bézier control points, the moon's inner arc radii) are kept, bounded to ten box sizes; arc angles are drawn as visual angles, so arcs on a stretched ellipse end where the definition puts them; paths a definition only fills or only strokes are drawn that way; other presets still show as a rectangle. Insert › Shapes is a gallery grouped like Excel's (`insert.shapeGallery`), Action Buttons, arrow and line callouts included, and `insert.shape {preset}` inserts any preset the renderer draws; presets not drawn yet are left out of the gallery. A path whose subpaths nest (donut, frame, a freeform with an inner subpath) fills even-odd, so the inner subpath is an open hole on the grid and in print. The cube's side and top faces, the smiley's eyes and the action buttons' symbols are shaded from the fill colour (`a:path/@fill` darkenLess/lightenLess), and a freeform's `a:custGeom` path shading (`lighten`, `lightenLess`, `darken`, `darkenLess`) is kept through open + save and drawn. The shading factors are an approximation, not measured from Excel.

### 18. Accessibility (U)
- AccessKit on, but no accessible grid/ribbon tree. A High contrast display theme (View › Display theme, Options) with 7:1 text; it does not yet follow the operating system's contrast setting. Check Accessibility (`review.checkAccessibility`) lists pictures, shapes and charts without alternative text or whose alternative text is a picture file name, merged cells and default sheet names; it also reports tables without a header row and number formats that show negative numbers only in red, blank sheets, and cells whose text colour has too little contrast with the fill. **Estimate:** 12–18 h.
  [ui-parity.md](ui-parity.md#accessibility)

### 19. XLSB/ODS beyond values; minor formats (FF)
- Workbook window display settings now import from the first `.xls` Window1 / `.xlsb` BrtBookView: sheet tabs, scroll bars and tab ratio survive Save As `.xlsx` (`binary_workbook_view_tests.rs`).
- XLSB imports values; cell, shared, array and defined-name formulas (references, operators,
  functions, text and array constants, PtgMemArea caches, other sheets, defined names, structured
  references) with their saved results; defined names; number formats, named cell styles, fonts,
  pattern fills, borders, alignment and protection; sheet layout (column widths, row heights, hidden
  and outlined rows/columns, frozen panes, view options, tab colours); workbook theme colours and
  fonts; hyperlinks and notes; tables (with calculated column and custom totals formulas) and
  AutoFilters (including AutoFilter date, colour and icon criteria); data validation and conditional formatting with their differential formats;
  PivotTables; print setup; pictures, shapes, text boxes and charts from each sheet's drawing part; sheet and workbook structure protection, Allow Edit Ranges (legacy and
  iterated passwords), and calculation settings; data connections and sheet query tables are kept on save as .xlsx,
  including cell-bound query parameters (no OLAP or data-model connections). Windows range permissions warn once per workbook.
  including cell-bound query parameters (no OLAP or data-model connections). Supported Windows range permissions survive Save As `.xlsx` as SDDL; malformed or unsupported descriptors warn once per workbook. Left:
  links to other workbooks (kept as saved results); gradient
  fills open as their first stop's colour, as in .xlsx.
- XLSB write (`write_xlsb`): values, shared strings with rich text runs, formulas with their
  cached values (Ftab functions by number, newer ones through `_xlfn.` names, 3-D references,
  defined names, array constants, one-cell array formulas, dynamic-array formulas with their cell
  metadata), styles and named cell styles, defined names,
  print areas and titles, sheet visibility, column widths, row heights, outlines, merges, frozen
  panes, tab colours, and print setup (margins, orientation, paper, scale, fit-to, headers and
  footers, page breaks). Left: tables, conditional formatting, data validation, AutoFilters,
  drawings, PivotTables, notes, hyperlinks, protection, sparklines, slicers, split panes, links to
  other workbooks and the VBA project are left out (`xlsb_save_losses` lists them); formulas with
  structured references, LET/LAMBDA or add-in functions, and array formulas over more than one
  cell, save as their values. Offered by Save As (`file.saveAs`, `file.saveBytes {format: "xlsb"}`, the
  Save As type lists) as a copy, like CSV: the workbook keeps its own file and unsaved changes, and
  what the writer leaves out is asked about first (programmatic saves return it as `warnings`).
  The file an `.xlsb` import was read from is never written over.
- ODS values only (plus page setup, column widths, row heights and hidden rows/columns), no write; valued rows repeated past the worksheet height read once with one warning per file; SYLK reads and writes active-sheet values, R1C1 formulas, number formats and column widths (other formatting and objects omitted); DIF reads typed values and saves active-sheet values; XML Spreadsheet 2003 imports; no `.prn`; CSV writes raw
  instead of displayed values; templates saved with the workbook content type.
  **Estimate:** 14–22 h.

### 20. Multiple windows; pen pressure (H)
- Desktop windows done: a native window per workbook window, New Window on the same workbook,
  Switch Windows, Arrange All, View Side by Side with Synchronous Scrolling and Reset Window
  Position. Left: Arrange All across monitors, one window on the web, no
  pressure or tilt in ink. **Estimate:** 5–8 h.
  [hardware-parity.md](hardware-parity.md)

### 21. Automation and add-ins (F)
- VBA out of scope (dropped on open, #6); no Office Scripts compatibility; no plugin or custom
  function API. **Estimate:** 25–40 h plus an owner decision.

### 22. AI features (F)
- No in-app assistant, natural-language formulas or Analyze Data; agent control via MCP is
  already strong. **Estimate:** 30–50 h; model choice needs the owner.

### 23. Mobile (platform)
- No iOS, iPadOS or Android layout. **Estimate:** 30–60 h.

### 24. Fonts and look (U)
- Font weights beyond regular/bold (#168), system font list (#4), Calibri metrics (#29), macOS
  chrome (#169, #170), Linux title bar (#54), icon consistency across apps (#173). **Estimate:** 7–12 h.

XLSX shapes, text boxes and pictures now retain click hyperlinks and tooltips on save (G0004); see [file-format-parity.md](file-format-parity.md).

`.xls` text boxes now open as text-box shapes with their text and anchors, fill, outline and first-run font; see [file-format-parity.md](file-format-parity.md).

## Revision history

| Date | Change | Summary |
|---|---|---|
| 2026-12-06 | minor | G1009: §19, `.xlsb` write: values, formulas, styles, names, sheet layout and print setup are written and read back; what is not written yet is listed by `xlsb_save_losses` (`xlsb_write_tests.rs`). |
| 2026-12-06 | minor | G1003: Ctrl+Shift+Page Down / Page Up (`sheet.groupNext` / `sheet.groupPrevious`) select the next / previous visible sheet too, extending the sheet group (#9). |
| 2026-12-06 | minor | G1013: legacy one-item array constant in OFFSET/INDIRECT inside an array-evaluated argument (ARRAYTOTEXT's) is lifted over again, and FORMULATEXT/ISFORMULA of a lifted array of references there are #VALUE! (regression from G0992; 13 measured rows). No score change. |
| 2026-12-06 | minor | G0992: legacy FORMULATEXT/ISFORMULA of a range read the top-left cell, a one-item array in OFFSET/INDEX/INDIRECT gives a reference, legacy `TYPE(D1#)` is 64 (regression; 15 measured rows). No score change. |
| 2026-12-06 | minor | G0990: linked-workbook and DDE caches (kept and written `externalLink` parts), macro-sheet cells and PivotTable cache items save `#SPILL!`, `#CALC!`, `#BLOCKED!`, `#CONNECT!`, `#CIRC!`, `#PYTHON!` and `#TIMEOUT!` as `#VALUE!`; Excel refuses a file holding one of those as plain error text (measured). Formulas keep the real error. |
| 2026-12-05 | minor | G0974: text coerced to a number (VALUE, NUMBERVALUE, arithmetic, SUM) keeps its first 15 significant digits (cut, not rounded); text from 1E+308 up or below 1E-309 is #VALUE!, and a subnormal from 1E-309 reads as 0 (measured). |
| 2026-12-05 | minor | G0966: §15: MAP with a plain scalar (number, text, logical or error; not a reference or array) as its second or later array is `#VALUE!`; BYROW/BYCOL whose function computes an array of more than one element per row/column is `#CALC!` for the whole result, not `#VALUE!` per element (arithmetic straight on a range's row or column stays `#VALUE!` per element). 10 measured rows, 23 guards. No score change. |
| 2026-12-05 | minor | G0964: §15: REDUCE/SCAN pass a range's elements as cell references and a union array is `#VALUE!`; REDUCE keeps a reference (range or union) accumulator; MAP/BYROW/BYCOL/SCAN/REDUCE pass each element of an array of references (OFFSET/INDIRECT with array arguments) as its reference; LET names and LAMBDA parameters keep an array of references; helpers accept extra optional `[x]` parameters (omitted); MAKEARRAY of a union element is `#CALC!`. 31 measured rows. No score change. |
| 2026-12-05 | minor | G0965: a name Excel reserves for R1C1 notation (`c`, `R`, `rc`, `R2C3`; row digits 1..=1048576), alone, sheet-qualified or called, is refused in cell, conditional formatting, data validation and defined-name formulas unless a LET or LAMBDA in scope binds it: Excel won't open such a workbook (drops such a name). Probes 1205zzn, 1205zzp, 1205zzq, 1205r. No score change. |
| 2026-12-05 | minor | G0957: §15: reference-only parameters (the *IF(S) ranges, SUBTOTAL refs, COUNTBLANK, RANK ref, OFFSET base, CELL, ROW/COLUMN, AREAS, FORMULATEXT, ISFORMULA, PHONETIC) given a computed array (`IF(SEQUENCE(3),A1:A3)`, CHOOSE with an array index) lift over it, one `#VALUE!` per element; arrays of references from OFFSET/INDIRECT lift in AREAS, CELL, ROW/COLUMN and FORMULATEXT; CELL lifts over an info_type array; BYROW/BYCOL pass a range's rows/columns as references. 240 measured rows. No score change. |
| 2026-12-05 | minor | G0951: §15: MAP (first array), BYROW, BYCOL, SCAN and REDUCE of one plain error value (not an array or reference) return that error without calling the LAMBDA; a 1x1 array or one-cell reference holding an error still runs it. 16 measured rows. No score change. |
| 2026-12-05 | minor | G0950: legacy formulas: FILTERXML in a reference/value parameter (SUM, AVERAGE, COUNT, CONCAT, TEXTJOIN's texts, …) reads as `@FILTERXML` (first match), and such a formula typed here saves with dynamic-array metadata; ROWS, COLUMNS, SUMPRODUCT, INDEX and ARRAYTOTEXT keep every match (measured, probe 1205ze). No score change. |
| 2026-12-05 | minor | G0958: XLOOKUP with an array lookup value is its first match's reference where a reference is taken; IF with an array condition gives values (`#VALUE!` per element in an *IF(S) range); SUMPRODUCT of an array of references is 0 (measured in Excel). No score change. |
| 2026-12-05 | minor | G0949: FILTERXML: an unprefixed name test skips prefixed elements (`//a` on `<n:a>` is `#VALUE!`); node text spelling an error stays text (measured in Excel). No score change. |
| 2026-12-05 | minor | G0942: §15: REDUCE/SCAN with initial_value omitted seed from the first element; MAP passes range elements as cell references and gives `#N/A` where arrays of different shapes do not overlap (no broadcast); `LAMBDA(x,x)()` is a catchable `#VALUE!`. 43 measured rows. No score change. |
| 2026-12-05 | minor | G0969: §6: XLOOKUP with a one-cell lookup range returns its whole return row or column as a reference, so a legacy cell intersects it with its own row or column like LET/TAKE (`XLOOKUP(1,Q2,P2:P5)` is P_r in rows 2..5, else `#VALUE!`), as Excel. No score change. |
| 2026-12-05 | minor | G0941: LAMBDA optional parameters typed as `[y]` are accepted at entry and saved as `_xlop.y`; ROWS/COLUMNS of an omitted one are `#VALUE!` (13 measured rows). No score change. |
| 2026-12-05 | minor | G0940: §15: RRI with pv and fv of opposite signs is `#NUM!` for every nper, as Excel. 140 measured rows. No score change. |
| 2026-12-05 | minor | G0929: §15: LOOKUP(x, lookup_vector, result_reference) reads the cell `pos` steps from the result's top-left cell (down a column of 2+ rows, else right), also past its end, and recalculates when that cell changes; INDEX area_num below 1 is `#VALUE!`. 98 measured rows. No score change. |
| 2026-12-05 | minor | G0927: §15: IFERROR/IFNA turn each blank element of an array or multi-cell range result into 0, as Excel (103 measured rows). No score change. |
| 2026-12-05 | minor | G0926: MATCH -1 walks the vector from the first entry (skipping other types; an equal entry, or the entry before the first smaller one, is the answer); XMATCH/XLOOKUP match_mode 2 with search_mode ±2 is `#VALUE!` even with if_not_found; match_mode and search_mode are floored. 210 measured rows; no score change. |
| 2026-12-04 | minor | G0897: §6: legacy IFERROR/IFNA take one value in a value list: a bare range as their value is intersected and an operation on an array constant gives its first element, as Excel (121 measured rows); typed formulas that would read differently are saved with dynamic-array metadata. No score change. |
| 2026-12-04 | minor | G0894: `.xlsx` scenarios are written and read as `<inputCells>` (ECMA-376 §18.3.1.52), so Excel opens files with scenarios and their changing cells are kept on open; the earlier `<inputCell>` is still read. Allow Edit Range titles are limited to 255 UTF-16 units at entry and on save ([MS-OI29500] 2.1.643 c). |
| 2026-12-02 | minor | G0890: What-If scenario changing cells and summary result cells follow inserted and deleted rows, columns and cells, as Excel; a deleted changing cell is kept and marked deleted (storytold/gridcraft#3853). |
| 2026-12-02 | minor | G0883: `home.fontName` and `home.formatCells` (cells and `chars`) refuse a font name outside 1 to 31 characters (UTF-16 units), and `.xlsx` save cuts a longer name from another file to 31 and writes an empty one as the Normal font, as Excel repairs files that break this ([MS-OI29500] 2.1.711, 2.1.672). |
| 2026-12-01 | minor | G0879: `insert.sparkline` refuses a data range of several rows and columns ("Data reference is not valid."), and `.xlsx` save leaves out such a sparkline, as Excel refuses the file ([MS-XLSX] 2.6.9). |
| 2026-12-01 | minor | G0871: A defined name's comment over 255 characters and note, comment or reply text over 32,767 characters (UTF-16 units) are refused at entry, as Excel repairs files with longer ones ([MS-OI29500] 2.1.568 j, 2.1.678 b). |
| 2026-12-01 | minor | G0863: §6: legacy IFERROR/IFNA over an array constant in a value list, and IF's array-constant result under an operator there, are read and saved intersected like Excel. No score change. |
| 2026-12-01 | minor | G0858: Replace that would leave a formula Excel refuses (a syntax error, a table that does not exist) is refused with "There's a problem with this formula" and changes nothing, instead of turning the formula into text. |
| 2026-12-01 | minor | G0850: typed formulas are also refused when a structured reference leaves out the table name outside every table (`[@Amount]`) or names no table in the workbook (a defined name is not a table); TRUE and FALSE are refused as defined and table names. Files read are not checked. |
| 2026-11-30 | minor | G0826: ODDFPRICE/ODDFYIELD long first periods match Excel with settlement in any quasi-coupon period on every basis (probe 1130r); the ODDFYIELD stopping point of Excel's iteration is still not reproduced (two yield rows differ by about 1E-10). |
| 2026-11-30 | minor | G0828: data validation date and time limits typed as dates or times (`2026-01-01`, `12:00`) are stored and saved as serial numbers, as Excel stores them; the writer never saves a limit that is not a formula. |
| 2026-11-30 | minor | G0823: chi-square P/Q at df near 1E10 use a uniform asymptotic expansion for shapes from 1e5 (exact to ~1e-16); CHIINV/CHISQ.INV.RT accept df 1E10; T.DIST/T.DIST.2T/T.DIST.RT/TDIST are #NUM! above df 1E10 or when x² overflows; NORM.DIST density is #NUM! when z² overflows; LOGNORM.DIST density is #DIV/0! for a subnormal variance. 27 measured rows; no score change. |
| 2026-11-30 | minor | G0817: §18: Check Accessibility also counts cells with hard-to-read text contrast. |
| 2026-11-30 | minor | G0816: §18: Check Accessibility also reports alt text that is a picture file name and blank sheets. |
| 2026-11-30 | minor | §18: a High contrast display theme (7:1 text); it does not follow the operating system's contrast setting yet. |
| 2026-11-30 | minor | G0814: §18: Check Accessibility also reports tables without a header row and red-only negative number formats. |
| 2026-11-29 | minor | G0806: CLEAN also removes U+0081/8D/8F/90/9D (DEL stays); DECIMAL has no 2^53 cap; BITLSHIFT by 53 is 0; MUNIT of an array takes its top-left value as one size; BYCOL/BYROW without a function is #CALC!. 30 measured rows; no score change. |
| 2026-12-06 | minor | G0982: RANDBETWEEN with no whole number between fractional bounds returns the bottom rounded up (`RANDBETWEEN(1.5,1.6)` is 2); a logical bound is #VALUE!, an omitted one #N/A. RANDARRAY with more rows or columns than the sheet is #VALUE! and lifts array arguments element-wise (`RANDARRAY({1,2})` is 1x2), as measured in Excel (`rand_args_measured_1206a.rs`). |
| 2026-12-05 | minor | G0976: T of a cell with text past 255 characters is empty text, of a computed text `#VALUE!`; HYPERLINK with a link past 255 characters is `#VALUE!` (friendly_name has no limit); VALUETOTEXT/ARRAYTOTEXT whose text would pass 32,767 characters are `#CALC!` (measured). |
| 2026-12-05 | minor | G0968: legacy formulas: SWITCH's results and default and IFS's values pass a reference through to SUM, AREAS, SUMIF, OFFSET and SUBTOTAL instead of being intersected (28 measured rows). |
| 2026-12-05 | minor | G0956: a 1x1 array (`{2}`, `SEQUENCE(1)*2`) as a size, count or option argument: SEQUENCE/RANDARRAY rows and columns, MUNIT, EXPAND, UNIQUE, TOCOL/TOROW, WRAPROWS/WRAPCOLS and SORTBY's orders lift over it and keep the top-left element; TAKE/DROP counts are #VALUE!; OFFSET and INDIRECT give an array of one reference (#VALUE! in a cell, ISREF FALSE, ROWS 1); INDEX keeps a reference only for a 1x1 array constant position, and ROW, CELL and the *IF(S) ranges take a lifted INDEX as #VALUE! per element (88 measured rows). |
| 2026-12-05 | minor | G0953: a function applied element-wise to a computed 1x1 array keeps the 1x1 array when its result is an error (`ABS(SEQUENCE(1)/0)` is `{#DIV/0!}`, also SWITCH/IFS/OFFSET); plain error arguments and one-cell references stay plain errors (96 measured rows). |
| 2026-12-05 | minor | G0943: INDIRECT accepts spill-reference text (`"D1#"`, `"Sheet1!D1#"`, `"R1C4#"` with a1 = FALSE) and returns the anchor's spill range, #REF! when the cell isn't a dynamic-array anchor or the `#` sits in a range; a typed `D1:E1#` is accepted as `D1:(E1#)`; FILTER's if_empty value is a 1x1 array (34 measured rows). |
| 2026-12-05 | minor | G0933: case-insensitive text equality follows Excel's two comparers: `=`, XLOOKUP, XMATCH, the COUNTIF family and UNIQUE treat ß/ẞ, æ, œ, ĳ, ǆ, ǳ, ﬀ, ﬁ, ﬂ, ﬃ, ﬄ, ﬆ, ﬓ and և as their letters (`"ß"="ss"`); MATCH 0, VLOOKUP/HLOOKUP FALSE and wildcard matching use the simple fold only (`MATCH("ss",{"ß"},0)` is #N/A); ſ no longer equals s. 422 measured rows; no score change. |
| 2026-12-05 | minor | G0932: INDIRECT text with a leading space is #REF! (a trailing space is still accepted); with a1 = FALSE a bare `C4` is the whole column 4 and a bare `R2` the whole row 2; a text a1 flag that is neither a number nor TRUE/FALSE is #VALUE! (228 measured rows). |
| 2026-12-05 | minor | G0928: CLEAN removes every C1 control U+0080..U+009F and CODE of one is its code point; case-insensitive matching folds Σ with final ς, does not fold İ to i or characters outside the BMP; PROPER treats a character outside the BMP as a non-letter. 925 measured rows; no score change. |
| 2026-12-04 | minor | G0898: a function call in a reference-only argument is refused at entry (and ODS import keeps its saved value) unless the function can return a reference: `COUNTIF(UNIQUE(E1:E3),1)`, `ROW(SEQUENCE(3))`, `COUNTBLANK(IFERROR(E1:E3,0))` made workbooks Excel won't open. CHOOSE, IF, IFS, SWITCH, INDEX, INDIRECT, OFFSET, TAKE, DROP, XLOOKUP, LET, LAMBDA, TRIMRANGE, ANCHORARRAY and names that aren't built-in functions stay allowed; `AREAS(B1#)` and `@`/trim forms of a reference are no longer refused. |
| 2026-12-01 | minor | G0874: `.xlsx` export: TEXTSPLIT's text and SWITCH's expression take one value in a legacy formula, so lifted calls under ROWS/COLUMNS/ARRAYTOTEXT are saved with dynamic-array metadata and read back with `@`; `SUM(SWITCH({2,4},4,1,0))` stays legacy. |
| 2026-12-01 | minor | G0864: TOCOL/TOROW/WRAPROWS/WRAPCOLS/HSTACK/VSTACK hold a laid-out empty cell as a blank element in every ignore mode: COUNTA counts it, TEXTJOIN (ignore_empty FALSE), CONCAT and ARRAYTOTEXT join it as empty text instead of 0. Spilled it still shows 0; IFERROR/IFNA over the array give 0. Covered by `shaping_blank_elements_measured_1201.rs`; no score change. |
| 2026-11-29 | minor | G0792: VSTACK/HSTACK/TOROW/TOCOL/WRAPROWS/WRAPCOLS mark a referenced empty cell as a blank element: INDEX of it is blank (ISBLANK TRUE, `&` gives ""), while spilling and TEXTJOIN still show 0. SORT orders blank elements last in either direction. DROP of a single-area reference returns a reference. 58 measured rows; no score change. |
| 2026-11-29 | minor | G0787: gap 7: `file.encryptWithPassword` (File › Info › Encrypt with Password) adds, changes or removes the password `.xlsx`/`.xlsm` saves are encrypted with; not undoable, marks the workbook changed, never echoes the password (`encrypt_with_password_cmd.rs`). |
| 2026-11-29 | minor | G0785: gap 7: a workbook opened with its password (`.xlsx`, `.xlsm`, encrypted `.xls`) saves as `.xlsx`/`.xlsm` encrypted with the same password (Agile AES-256/SHA-512); the default-password workbook stays plain (`encrypted_save.rs`). |
| 2026-11-29 | minor | G0782: gap 7: `.xls` DIB blips (1/4/8-bit indexed, 16/32-bit BI_RGB or bit fields, 24-bit; core, info, V4 and V5 headers) open as PNG pictures, and TIFF and CMYK JPEG blips with their bytes; all save to `.xlsx`. PICT stays a placeholder (`xls_dib_picture_tests.rs`). |
| 2026-11-28 | minor | G0773: TRIMRANGE returns the trimmed reference with its interior empty cells still empty (COUNT, COUNTA, COUNTBLANK, AVERAGE, MIN, TEXTJOIN, ISBLANK); IFERROR/IFNA over it still give 0 for them. TOCOL/TOROW of a reference still show blank cells as 0, but COUNT and the number aggregates skip them while COUNTA counts them. No score change. |
| 2026-11-28 | minor | G0768: typed formulas the file-format formula grammar forbids are refused at entry, since Excel won't open a workbook holding one: error literals other than the eight the grammar lists (`#SPILL!`, `#CALC!`), constants in reference-only arguments (`RANK(2,{1,2})`, `PHONETIC("a")`, COUNTIF/SUMIF ranges, SUBTOTAL/AGGREGATE references), and non-names in LET/LAMBDA name slots. Any function call counts as a reference. Files read are not checked. |
| 2026-11-28 | minor | G0757: TOCOL/TOROW, WRAPROWS/WRAPCOLS and HSTACK/VSTACK return zero for empty referenced cells; TOCOL/TOROW filter blanks before conversion. TRIMRANGE converts retained blanks to zero and returns `#REF!` when trimming an all-empty range. Plain-range TEXTJOIN is unchanged; no score change. |
| 2026-11-28 | minor | G0758: DSUM propagates the first error in a selected record's field and returns `#VALUE!` for header-only criteria; text and empty field cells are skipped. Other database functions and criteria matching are unchanged. No score change. |
| 2026-11-28 | minor | G0764: §6: legacy-formula implicit intersection follows the parameter's class (array, reference, value) in calculation and on `.xlsx` open; MATCH with a logical lookup_array that is neither a reference nor an array is `#N/A`. No score change. |
| 2026-11-27 | minor | G0750: §15: approximate lookup searches forward from a wrong-type midpoint and keeps the left half when no same-type candidate follows; 99 measured MATCH/LOOKUP cases covered. No score change. |
| 2026-11-27 | minor | G0749: formula date-text conversion requires comma-space before the year in month-first dates; typed entry is unchanged. Calculation depth only; no score change. |
| 2026-11-27 | minor | G0748: XIRR with two or more flows without both signs returns `#NUM!` (a single flow stays `#N/A`); XNPV rejects dates truncating below 1; DISC, PRICEDISC, INTRATE and RECEIVED validate basis before reporting blank required arguments. Measured synthetic regressions; no score change. |
| 2026-11-27 | minor | G0746: §15: RECEIVED multiplies discount by days before dividing by the year length, so an exactly zero denominator is #NUM! (#4159); 39 measured rows added to coverage. No score change. |
| 2026-11-27 | minor | G0742: §15: basis 0 discount securities, ACCRINTM and AMOR first periods use the written start day for the end-31 adjustment (#2124); measured discount and depreciation regressions added to coverage. No score change. |
| 2026-11-27 | minor | §15: FILTERXML added; WEBSERVICE has its host hook (8 stubs left: the 7 CUBE functions and WEBSERVICE until the app ships a fetcher); the work-list entry is one current line (9 missing by name, 8 stubs) |
| 2026-11-27 | minor | G0734: TEXT and cell date/time formats render negative 1904 serials as a minus followed by the formatted magnitude, including calendar sections; 1900 behavior unchanged (from storytold/gridcraft#3362, extended to the measured calendar cases). |
| 2026-11-27 | minor | §9: AutoCorrect capitalizes the first letter of sentences, with First Letter exceptions; dropped a stale Transpose note |
| 2026-11-27 | minor | G0730: shared text coercion matches measured minute carry, leading percent, grouped exponents and date/time rejection edges; DATEVALUE accepts time-only text as 0. Calculation depth only; no score change. |
| 2026-11-27 | minor | G0723: capped scalar concatenation keeps its overflow signal through TRIM for ERROR.TYPE and TEXT while LEN/LEFT/RIGHT read capped text (P02-159/P02-160); calculation depth only, no frozen-score change. |
| 2026-11-27 | minor | G0724: positive fractional POWER and `^` use `sqrt(x)` for exponent 0.5 and `exp(y * ln(x))` otherwise, matching measured residuals while retaining differences from SQRT and nested SQRT; integer powers, negative-base odd roots and zero-base errors are unchanged. Calculation depth only; no frozen-score improvement. |
| 2026-11-26 | minor | G0704: odd-first bonds reject the measured off-schedule coupon months and regular first period; odd-first and odd-last bonds preserve February quasi-period dates and individual basis 0/1/4 denominators (`day_odd_coupon_schedules.rs`, #4052). Function counts and parity scores unchanged. |
| 2026-11-27 | minor | G0720: BYROW/BYCOL arithmetic failures preserve per-row/per-column error shape; REDUCE keeps array and reference results, intersecting a reference only for a scalar parameter. Scalar-only MAP/SCAN/MAKEARRAY refusals are unchanged. |
| 2026-11-27 | minor | G0722: normalize a one-argument ANCHORARRAY cell range to spill evaluation so a multi-cell anchor returns `#REF!` instead of `#NAME?`; no frozen-score change. |
| 2026-11-27 | minor | G0721: EDATE rejects logical start dates; numeric month arithmetic is unchanged, with no frozen-score improvement claimed. |
| 2026-11-27 | minor | G0719: MROUND preserves measured decimal midpoint results (`6.05,0.1` → `6`; `1.15,0.1` → `1.2000000000000002`), integer ties away from zero, sign errors and zero multiples; ROUND is unchanged. No score change. |
| 2026-11-27 | minor | G0718: IMPOWER uses polar evaluation for integer powers, retaining the measured small component in `IMPOWER("i",2)`; complex suffixes, zero-base errors and other IM functions are preserved. Calculation depth only; no score change. |
| 2026-11-27 | minor | G0717: ACCRINT TRUE Actual/Actual retains the measured first-coupon period denominator across the first coupon; Actual/360 and Actual/365 controls remain unchanged. Synthetic calculation probes cover the regression; no score change. |
| 2026-11-27 | minor | G0716: WORKDAY floors fractional day offsets; WORKDAY.INTL with zero days returns its start even with every day marked as weekend. Nonzero all-weekend requests still return `#VALUE!`; no score change. |
| 2026-11-27 | minor | G0715: DATEDIF YD rolls a February 29 anniversary to March 1 in a non-leap year: 2024-02-29 to 2025-03-01 returns 0; an end date of 2025-02-28 still returns 365. MD and other units are unchanged (`day_datedif_leap_anniversary.rs`); function counts and parity estimates are unchanged. |
| 2026-11-26 | minor | G0711: TEXT and cell date formats recognize explicit Korean `[$-412]` / `[$-ko-KR]` weekday and month names, plus `aaa` / `aaaa` weekday tokens; quoted and escaped letters stay literal (P02-135, P02-136; no score change). |
| 2026-11-26 | minor | G0708: linear approximate XMATCH/XLOOKUP rank text (including empty text) above numbers; next-smaller text lookups over `{1,2,3}` select 3 and its return value. Protected synthetic regressions use the operator-supplied calcprobes1125b observations (P02-129/P02-130); no score or denominator change. |
| 2026-11-26 | minor | G0705: TBILLPRICE, TBILLYIELD and TBILLEQ reject maturity 367 at settlement 0 and accept maturity 426 at settlement 60 in the 1900 system; accepted values use the full 366-day difference, including a negative yield above par (P02-123, P02-124; calcprobes1125b, 2026-11-25/26). No score or denominator change. |
| 2026-11-25 | minor | G0698: XLSX keeps a list validation whose choices contain commas (`x12ac:list` in `mc:AlternateContent`, with its `formula1` fallback) on open and save, and lists and checks those choices, so other values stay refused, as Excel (from storytold/gridcraft#4496). |
| 2026-11-24 | minor | G0666: a form dialog of several fields (Page Setup) opens with the keyboard in its first field; a comment or note box takes Shift, Alt or Ctrl+Enter as a new line and Enter alone saves it, while other text fields (Insert Hyperlink's Display, the "text that contains" rule) stay one line; clicking a locked checkbox on a protected sheet shows the protection message, as Excel (from storytold/gridcraft#4613 by TaiyoRay, #4615 by BurkhalterY, #4624 by MMexicann). |
| 2026-11-24 | minor | A cut pastes only with a plain Paste onto one cell or an area its size: Paste Special options, a larger area and rows the filter hides are refused and the cut stays pending, so no cut cells are lost; a hidden sheet beside the last visible one can be deleted, as Excel (from storytold/gridcraft#4699, #4735). |
| 2026-11-24 | minor | G0656: opening a web page keeps each cell's link (web and mail links, `#RANGE!A5` as a cell of the page's sheet, other `#` places; page files and scripts stay text), decodes HTML 4's Latin-1 and typographic named characters, and opens a page whose tag falls at or past the first 64 KiB, as Excel (from storytold/gridcraft#4368 by Hamza0101, #4730 by chamber074). |
| 2026-11-24 | minor | §13: Data Table, Solver and Show Scenario refuse to write into part of a merged range, and a protected sheet's scenarios can't be replaced or deleted, as Excel; the workbook is unchanged after the refusal (from storytold/gridcraft#4120, #4123, #4124, #4125). |
| 2026-11-24 | minor | G0640: Save As into another folder rewrites a cell's link to a file by a relative path (`target%20note.txt`, `sub/Book.xlsx#Sheet1!B2`) so it still names the same file, as Excel; the document keeps its own links (from storytold/gridcraft#4381 by Hamza0101). |
| 2026-11-24 | minor | G0639: Save as Web Page keeps cell hyperlinks (web links, and same-sheet places as `#RANGE!A5` anchors) and writes in-cell line breaks as `<br style="mso-data-placement:same-cell">`, as Excel (from storytold/gridcraft#4366, #4369). |
| 2026-11-24 | minor | G0621: a page setup that states Letter (`paperSize="1"`, from `.xlsx`, `.xlsb`, `.xls`, `.ods` or chosen in Page Setup) keeps `paperSize="1"` on save, since Excel reads an absent paperSize as the locale's default paper ([MS-OI29500] §2.1.638 h); a sheet with no stated paper still omits it. |
| 2026-11-23 | minor | G0596: a sheet's gridline colour (`sheetView defaultGridColor="0" colorId`, ColorIndex 1..56) is kept on open and save and drawn on the grid; `view.gridlineColor` sets it (from storytold/gridcraft#3548). No File › Options control yet. |
| 2026-11-23 | minor | G0559: `.xlsx` drawing parts keep each picture, shape and chart frame in its stacking order with its `cNvPr id` and name on save; only a missing, zero or duplicate id gets the next free one. Bring Forward / Send Backward edit the saved order (from storytold/gridcraft#982). |
| 2026-11-23 | minor | G0549: references to another workbook typed by file name or path (`=[Source.xlsx]Sheet1!A1`, `='C:\links\[Source.xlsx]Sheet1'!A1`, `=Source.xlsx!Rate`) go through a link (a new one is saved as its own `externalLink` part) and show the linked file in the formula bar and the Name Manager (from storytold/gridcraft#829 by Herr-Enklo). |
| 2026-11-23 | minor | G0543: §4: chart point formats (`c:dPt`: solid fill, line, marker, explosion), Invert if Negative with its inverted fill, and each chart group's vary colors are read, written and drawn (from storytold/gridcraft#1952). |
| 2026-11-23 | minor | Hyperlinks to documents on this computer (PDF, pictures, text and office files; absolute, `file:` or relative to the workbook's folder) open after the Open Hyperlink prompt, as Excel; programs, other file types and network paths stay refused (from storytold/gridcraft#3093). |
| 2026-11-23 | minor | G0544: grid cell text sits on Excel's baseline: the line is laid out by the font's OS/2 win ascent and descent (Calibri 11 in a 20 px row: Bottom 3.9 px, Middle 5.0 px from baseline to bottom), not ~3 px high (from storytold/gridcraft#3303 and #1370). |
| 2026-11-22 | minor | G0538: §6: Excel's snap to zero: a near-cancelling add or subtract at a formula's root, as SUM's last addition and at a name's or LAMBDA's body root gives exactly 0 (from storytold/gridcraft#249). |
| 2026-11-22 | minor | G0532: §4: reversed category and value axes are kept on save and drawn mirrored (from storytold/gridcraft#1895). |
| 2026-11-22 | minor | G0507: §4: chart error bars (`c:errBars`) are read, written and drawn (from storytold/gridcraft#2623). |
| 2026-11-21 | minor | G0485: the `.xlsx` open re-fit of an automatic row also counts wrapped text in a hidden column, laid out at the column's stored width as Excel does (hidden G, width 19, 92 characters: 5 lines, 75 pt); interactive AutoFit and `.xls` still skip hidden columns. |
| 2026-11-21 | minor | G0484: opening an `.xlsx` file re-fits an automatic row (stored `ht`, no `customHeight`) that holds wrapped (justified, distributed) text with a value to the lines the text prints to, at the font's default row each (Calibri 11 at width 7, stored 300 pt: 9 lines, 135 pt), as Excel does on open; `customHeight` rows and `.xls` sheets keep their heights. |
| 2026-11-16 | minor | G0477: `.xls` Office Art shapes without a DrawingML preset open as freeforms when their FOPT carries geometry. |
| 2026-11-16 | minor | G0476: EMF and WMF text runs draw at their saved angle on screen, with the baseline origin and clipping preserved. |
| 2026-11-16 | minor | G0469: gap 17: EMF `ALPHABLEND` bitmaps draw with their per-pixel (premultiplied) and constant alpha instead of being skipped (`emf_alpha_blend.rs`). |
| 2026-11-16 | minor | G0475: gap 8: Generate GetPivotData done (clicking a PivotTable value cell while typing a formula inserts GETPIVOTDATA). |
| 2026-11-16 | minor | G0473: `.xls` and `.xlsb` cell, shared, array and defined-name formulas qualify names local to another sheet, preserving their targets instead of calculating `#NAME?`. |
| 2026-11-16 | minor | G0474: XLSX saves sparklines with blank data ranges at their cells without a formula; blank date-axis ranges are omitted too. |
| 2026-11-16 | minor | G0467: gap 17: EMF/WMF bitmaps drawn with source raster operations (SRCAND, SRCPAINT, SRCINVERT, ...) at one destination combine into one image: pixels the same over black and white are opaque, black-to-white are transparent (`emf_masked_bitmaps.rs`). |
| 2026-11-16 | minor | G0466: gap 19: `.xls` cell XFs keep the named style they are based on (`ixfParent`, a Style record naming that style XF), through Save As `.xlsx` |
| 2026-11-16 | minor | G0465: gap 17: EMF and WMF clip regions (`Item::Clip`) apply on screen: `metafile::rasterize` paints only pixels whose centre lies in the region, and text runs are clipped to it (`metafile_raster_clip.rs`). |
| 2026-11-16 | minor | G0464: XLSX PivotTables and Consolidate sources using Excel's workbook-path relationship types survive save with their original Type URIs. |
| 2026-11-16 | minor | G0463: gap 19: `.xlsb` cell formats keep the named style they are based on (`ixfeParent`), and `.xlsx` keeps the `xfId` link through open + save; dropped from Left |
| 2026-11-16 | minor | G0462: gap 17: EMF and WMF pictures (and EMF/WMF previews drawn as pictures) show on the grid, painted by `metafile::rasterize` (scanline fill, nonzero or even-odd; strokes; nearest-neighbour bitmaps) at the frame's aspect, with unrotated text runs drawn over them by the UI (`metafile_raster.rs`). |
| 2026-11-16 | minor | G0461: print/PDF applies EMF and WMF clipping rectangles and EMF rectangle regions to paths, bitmaps and text, including saved/restored device contexts (`metafile_clip.rs`); clip paths remain unsupported. |
| 2026-11-16 | minor | G0470: EMF clip paths (`EMR_SELECTCLIPPATH`) clip later drawing in print and on screen; `RGN_OR`/`XOR`/`DIFF` approximate the path by its bounding box. |
| 2026-11-16 | minor | G0460: gap 17: WMF and EMF ANSI text runs decode by their font's CharSet (Cyrillic, Greek, Central European, Turkish, Arabic, Baltic, Mac Roman); in Shift-JIS, GB2312, Big5 and Korean fonts the ASCII text prints and double-byte characters are dropped, instead of the whole run being skipped. |
| 2026-11-16 | minor | G0458: §14: header and footer pictures (`&G`) from `.xlsx` files print and export to PDF (storytold/gridcraft#3037); Page Layout view and inserting one remain |
| 2026-11-16 | minor | G0457: gap 17: WMF pictures (`.xlsx` `.wmf` parts, `.xls` WMF blips) and WMF object previews print as shapes, bitmaps and text through the metafile renderer ([MS-WMF] subset, `wmf_render.rs`). |
| 2026-11-16 | minor | G0456: gap 17: EMF text runs (`EXTTEXTOUTW`/`A` with their font, colour, alignment and escapement) print, and EMF previews of embedded objects print through the EMF renderer (`emf_text.rs`). |
| 2026-11-16 | minor | G0455: sans-serif names Excel prints in Arial use Arial's measured row metrics at that size; unmeasured sizes retain the existing fallback. |
| 2026-11-16 | minor | G0454: XLSX PivotTable conditional formats (`conditionalFormats` with their pivot areas) survive save; each `priority` is written as the renumbered priority of the sheet's `pivot` rule it matched, and one matching no `pivot` rule is dropped. |
| 2026-11-16 | minor | G0453: gap 17: EMF pictures print as vector shapes, paths and bitmaps ([MS-EMF] subset in `metafile.rs`, `emf_render.rs`); text, clipping and EMF+ records are follow-ups. |
| 2026-11-16 | minor | G0448: XLSX PivotTable formatting (`formats` with their pivot areas and dxf styles) survives save; field and item references follow the rebuilt cache. |
| 2026-11-16 | minor | G0452: `.xls`/`.xlsb` Save As `.xlsx` writes linked-workbook sheet names Excel rejects (empty, over 31 characters, holding `[ ] : * ? / \`, repeated) as valid stand-ins in the link part and in formulas, so Excel opens the file without a repair. |
| 2026-11-16 | minor | G0451: embedded OLE objects and ActiveX controls keep their saved preview picture (`.xlsx` `objectPr`/`controlPr` `r:id`, else the legacy VML `v:imagedata`; `.xls` metafile blip, no longer warned about) and print it at their place when "Print object" is on. PNG/JPEG previews are drawn in print/PDF; EMF/WMF previews are kept but not yet rendered there (as for pictures); the grid does not draw them yet. |
| 2026-11-15 | minor | G0445: formulas into linked workbooks calculate from the values saved with the link (`.xlsx` `externalLink` parts, from #464 by neilcawse; `.xls` SupBook/XCT/CRN and EXTERNNAME definitions; `.xlsb`); the linked file is never opened. |
| 2026-11-15 | minor | G0446: XLSX caches unused by PivotTables keep their workbook entries, definitions and records; connection and Data Model dependencies remain required. |
| 2026-11-15 | minor | G0449: XLSX table Alt Text titles and descriptions survive save, with character limits enforced. |
| 2026-11-15 | minor | G0439: BIFF8 `.xls` PtgNameX through a self SupBook without ExternName records resolves workbook and sheet-level defined names, keeping formulas through Save As `.xlsx`. |
| 2026-11-15 | minor | G0437: `.xls` property sets with oversized declared sizes retain readable properties; orphaned XFExt records are ignored silently, while malformed records still warn. |
| 2026-11-15 | minor | G0435: `.xls` imports BIFF8 shape flips and BIFF5 line start quadrants, preserving line and arrow direction on Save As `.xlsx`. |
| 2026-11-15 | minor | G0433: gap 7, `.xls` split (unfrozen) panes are kept (Pane in twips, top-left cell and active pane) and saved to `.xlsx`; no warning. |
| 2026-11-15 | minor | G0432: gap 7: `.xls` EMF and WMF pictures open as pictures and save to `.xlsx`. |
| 2026-11-15 | minor | G0431: §7: `.xlsx` workbooks encrypted with Excel's default password open without a prompt, as `.xls` already did. |
| 2026-11-15 | minor | G0430: XLSX PivotTables on a connection, the Data Model or another workbook survive save (from #2499). |
| 2026-11-15 | minor | G0426: elbow connectors (`bentConnector2/3/4`) draw and print as open strokes, including elbows outside the shape box. |
| 2026-11-15 | minor | G0425: XLSX PivotTable axes drop duplicate fields after unsupported grouping is removed, preferring real database fields; saving also guards against duplicate cache indices across rows, columns and pages. Data fields remain unchanged. |
| 2026-11-15 | minor | G0421: XLSX keeps `cp:revision` (1–10 ASCII digits) without incrementing it; `gridcraft-cli check` ignores core properties without non-whitespace text and dangling relationships, while unreadable parts still count as content. |
| 2026-11-15 | minor | Gap 7: `.xls` notes, hyperlinks and frozen panes are read (#121, from #2496) |
| 2026-11-15 | minor | G0414: a SmartArt graphic (`.xlsx`/`.xlsb` drawing frame with the diagram URI) extends the automatic print range and page count like a chart or picture; `cNvPr hidden` and `clientData fPrintsWithSheet="0"` leave it out. Its diagram is still not drawn, and saving is unchanged. |
| 2026-11-15 | minor | G0412: printing an `.xlsx` row with a stored height and no `customHeight` fits a medium top or bottom border like a thick one (+1 px; Calibri 11: 15.75 pt, 46 rows a Letter page), as Excel does; dashed and dash-dot medium styles and rows without `ht` add nothing. |
| 2026-11-15 | minor | G0407: Greek and Cyrillic overflow uses the stand-in lowercase `o` advance with Latin font scaling for pagination; CJK widths and PDF drawing are unchanged. |
| 2026-11-15 | minor | G0406: printing folds justified and distributed text inside its cell like wrapped text, so it no longer spills right, widens the printed range or adds page strips; printed row fits treat it as wrapped. |
| 2026-11-15 | minor | G0404: a centred cell whose left neighbour holds a value adds no column band to the automatic print range, as Excel prints; left-aligned overflow and on-page drawing are unchanged. |
| 2026-11-15 | minor | G0403: Liberation Sans, generic Sans names, Helvetica variants, Geneva, Clear Sans and Droid Sans Fallback use Arial's printed digit width; Cambria uses the same measured width. Matching accepts one pair of surrounding quotes; unknown fonts keep the Calibri fallback. No readiness score change. |
| 2026-11-15 | minor | G0401: ODS import reads column widths and row heights from the automatic `table-column`/`table-row` styles, rounded to whole pixels at 96 dpi as Excel keeps them, and `table:visibility` collapse/filter as hidden; `use-optimal-row-height="false"` rows are custom heights. Long empty row runs past the content and long column runs past the content (over 1024) are not stored line by line; the column run's width becomes the sheet default (`ods_line_sizes_tests.rs`). |
| 2026-11-14 | minor | G0399: text overflowing past the last used column widens the automatic print range to the column its drawn text reaches, blank pages of the widened range included, as Excel prints. |
| 2026-11-14 | minor | G0397: printing an `.xlsx` sheet whose `defaultRowHeight` is not custom keeps a saved default shorter than the Normal font itself (Arial 10 saved 9.6 pt) for its automatic rows, as Excel does; other saved defaults still print at the Normal font's row (Calibri 11 saved 14.5 pt: 15 pt). Import, saving and `.xls` printing are unchanged. |
| 2026-11-14 | minor | G0396: printing the whole workbook, a sheet that prints with Fit To and whose literal print area holds no stored cell, merge, table or spill (and has no printing object, gridlines or headings) gives one blank page, the area's first, instead of the fitted page count, as Excel does; the area and its Fit To settings stay as saved. Without Fit To every page of every area range still prints, manual breaks included, as Excel does on empty sheets too. |
| 2026-11-14 | minor | G0395: whole-workbook printing includes visible Excel 5 dialog sheets in tab order, with VML frame captions and form buttons; detached print views leave original parts unchanged. Empty or unreadable forms add no pages. |
| 2026-11-14 | minor | G0394: missing cells inherit visible row fills for the automatic print range and trailing pages in every applicable column band, within the stored-cell footprint; hidden lines and explicit cell overrides are excluded. Synthetic XLSX round-trip controls verify equivalence to explicit fills; frozen-set validation on a base containing G0393 remains required. |
| 2026-11-14 | minor | G0393: whole-workbook print and PDF omit sheets containing only nonvisual cell formatting; fills, borders, merges and explicit print ranges retain their reach. |
| 2026-11-15 | minor | G0410: printing an `.xlsx` row without `customHeight` that holds wrapped (justified, distributed) text with a value fits its wrapped lines at the cell font's default row each (stored 18 pt, one Arial 10 line: 12.75 pt; two lines: 25.5 pt), as Excel does; wrapped cells with no value keep the stored `ht`. Wrapped cell text breaks after spaces (which hang past the edge) and hyphens, and Calibri regular wraps at its own advance widths in Excel's usable cell width: 137 of 140 measured Calibri 11 line counts match. |
| 2026-11-15 | minor | G0447: printing an `.xlsx` row without `customHeight` that has a stored `ht` adds 1 px for its `thickBot` flag and 1 px for its `thickTop` flag (ECMA-376 18.3.1.73), whatever its cells' borders are, as Excel does (Calibri 11, `ht="15.75" thickBot="1"` with no border or a double border: 21 px; medium border without the flag: 20 px). `.xls` ROW records' fExAsc/fExDes are read as the same flags. |
| 2026-11-14 | minor | G0392: printing an `.xlsx` row without `customHeight` fits a subscript cell font or run at +4 px (Arial 10: 15.75 pt) and a superscript/subscript run at its own font size (Arial 14 run: 21 pt); a thick top or bottom border adds 1 px only on a row with a stored `ht`, as Excel's print of rows without `ht` shows. |
| 2026-11-14 | minor | G0391: printing an `.xlsx` row without `customHeight` fits a thick top border (+1 px, Trebuchet MS 11: 17.25 pt), which adds to a thick bottom border (18 pt), as Excel does. |
| 2026-11-14 | minor | G0390: printing an `.xlsx` row without `customHeight` fits a superscript/subscript cell font or string run (+2 px over its font's default row, Arial 10: 14.25 pt) and a thick bottom border (+1 px, 13.5 pt), as Excel does; the larger need wins. |
| 2026-11-14 | minor | G0388: fitted rows take each line's height from the font's measured default row height (Arial 10 = 12.75 pt, not 13.64 pt); fonts outside the table keep the estimate. |
| 2026-11-14 | minor | G0387: `.xls` drawing data after TxO characters and formatting runs imports shapes with their anchors and text, including containers split across CONTINUE records. |
| 2026-11-14 | minor | G0385: §14: printing the entire workbook prints each visible Excel 4.0 macro sheet like a worksheet, in its tab place, showing its formulas as its view does; hidden and empty macro sheets print nothing |
| 2026-11-14 | minor | G0384: BIFF5/BIFF8 `.xls` worksheets without DefaultRowHeight use the measured Normal-font default height; unknown fonts and explicit records keep their existing behavior. |
| 2026-11-14 | minor | G0383: `.xls` Normal uses FONT record 0 even when its style XF names another font; cell XFs keep their own fonts. The shared BIFF5/BIFF8 path applies the same rule (BIFF5 behaviour unverified in Excel). |
| 2026-11-12 | minor | G0372: §14: printing and PDF export print every page of a long workbook instead of stopping silently at page 2,000; a 200,000-page guard remains against hostile page setups. |
| 2026-11-11 | minor | G0300: §17: the snip-and-round rectangle (`snipRoundRect`), left-right ribbon (`leftRightRibbon`, shaded fold) and multidocument flowchart (`flowChartMultidocument`) presets kept from XLSX draw and print their own outline. One hundred and seventy-two presets in all; connectors still show as a rectangle. |
| 2026-11-10 | minor | G0271: printing: Fit To with an automatic page count tall (or wide) keeps that axis' manual page breaks, as Excel prints; an axis with a page count still ignores them. |
| 2026-11-11 | minor | G0280: §14: a print area of several ranges (`_xlnm.Print_Area` = `S!$A$1:$B$2,S!$D$3:$D$5`) prints each range starting on a new page, in the listed order, with the sheet's title rows/columns; `.xlsx` and `.xls` read every range, `.xlsx` saves every range, and inserting or deleting rows/columns moves each one (`print_multi_area.rs`). |
| 2026-11-10 | minor | G0264: drawing objects with Print object off (`xdr:clientData fPrintsWithSheet="0"`) still show on screen but are left out of print, print preview and PDF and don't extend the automatic print range; the setting is kept on save (`drawing_print_object.rs`) |
| 2026-11-10 | minor | G0260: §14: with no print area a sheet prints from A1 to its last used cell or visible drawing object, like Excel: leading empty rows and columns print as blank space and pages that fall wholly inside them print as blank pages (preview, PDF export and Page Break Preview). |
| 2026-11-10 | minor | G0249: §17: the curved and curved tilted-up ribbons, moon, cloud callout and swoosh arrow kept from XLSX draw and print their own outline; Bézier control points, arc radii and thought bubbles outside the box are kept (bounded to ten box sizes), and arcs are flattened with visual angles. One hundred and forty-three presets in all. |
| 2026-11-10 | minor | G0250: §6: with iterative calculation off, a circular reference keeps the value it shows (cached, or 0 when just entered) instead of `#CIRC!`, so open + save no longer replaces it with 0. |
| 2026-11-10 | minor | G0246: charts: 3-D column, bar, line, area and pie charts (`c:bar3DChart`, `c:line3DChart`, `c:area3DChart`, `c:pie3DChart`) keep their 3-D group, view angles, floor and walls, gap depth, shape and series axis through XLSX open and save instead of turning flat, and draw in 3-D on screen, print and PDF (shaded boxes, ribbons, extruded areas, tilted pie). 3-D types are not yet in Insert ▸ Chart. |
| 2026-11-10 | minor | G0248: §17: the twelve line callouts (`callout1-3`, `borderCallout1-3`, `accentCallout1-3`, `accentBorderCallout1-3`) kept from XLSX draw and print their box, the accent bar and the 1-3 segment leader, which lies outside the box where the adjust values put it (bounded to ten box sizes from the centre); they join Insert › Shapes › Callouts. One hundred and sixty-four presets in all. |
| 2026-11-10 | minor | G0239: §17: curved right, left, up and down arrow presets kept from XLSX draw and print their own outline and the shaded back face of the band, built from `a:arcTo` and lines. One hundred and fifty-two presets in all. |
| 2026-11-10 | minor | G0247: charts: exploded pie and doughnut slices (`c:explosion` on the series or a `c:dPt`) are kept on open and save and drawn pulled out, the pie shrinking so they fit. |
| 2026-11-10 | minor | G0242: §17: the help, information, return, document, sound and movie action buttons kept from XLSX draw and print their own outline, with the glyph's darkened and lightened faces shaded as their definitions say. One hundred and forty-eight presets in all. |
| 2026-11-10 | minor | G0244: charts: 3-D surface, wireframe 3-D surface, contour and wireframe contour are read from XLSX instead of dropped, saved as Excel writes them, and drawn on screen, in print and PDF (chart-parity Surface 4 of 4). |
| 2026-11-10 | minor | G0237: §17: plaque tabs, funnel and the 6- and 9-tooth gear presets (`plaqueTabs`, `funnel`, `gear6`, `gear9`) kept from XLSX draw and print their own outline of lines and arcs. One hundred and forty-two presets in all. |
| 2026-11-10 | minor | G0241: §17: the smiley face and the blank, back/previous, forward/next, beginning, end and home action buttons kept from XLSX draw and print their own outline, with their darkened faces shaded (`a:path/@fill` darken/darkenLess). Seventy-four presets in all. |
| 2026-11-10 | minor | G0240: §17: ribbon, tilted-up ribbon, vertical scroll and horizontal scroll presets kept from XLSX draw and print their own outline, with the folds shaded darker than the fill. One hundred and thirty-one presets in all. |
| 2026-11-10 | minor | G0238: §17: bent, U-turn, circular, left circular and left-right circular arrow presets kept from XLSX draw and print their own outline, arcs included, using the DrawingML guides. One hundred and twenty-seven presets in all. |
| 2026-11-10 | minor | G0234: §17: the rectangular, rounded rectangular and oval wedge callouts (`wedgeRectCallout`, `wedgeRoundRectCallout`, `wedgeEllipseCallout`) kept from XLSX draw and print their own outline, with the tail tip outside the box where `adj1`/`adj2` put it (bounded to ten box sizes from the centre). One hundred and twenty-two presets in all. |
| 2026-11-10 | minor | G0236: §17: the "No" symbol (`noSmoking`), division sign (`mathDivide`) and teardrop presets kept from XLSX draw and print their outline (arcs, and the teardrop's Béziers to its tip); 119 presets. |
| 2026-11-10 | minor | G0235: §17: the single-corner, same-side-corner and diagonal-corner rounded rectangles (`round1Rect`, `round2SameRect`, `round2DiagRect`) and the pie wedge (`pieWedge`) kept from XLSX draw and print their own outline from their `a:arcTo` arcs. One hundred and sixteen presets in all. |
| 2026-11-10 | minor | G0233: §17: the can (cylinder), folded corner, bevel, sun and cloud presets kept from XLSX draw and print their own outline; the can's top, the folded corner's flap and the bevel's four edges are shaded from the fill colour. One hundred and twelve presets in all. |
| 2026-11-10 | minor | G0226: §17: seven arrow callout presets kept from XLSX (left, right, up, down, left-right, up-down and quad) draw and print their own outline using the DrawingML guides. One hundred and seven presets in all. |
| 2026-11-10 | minor | G0232: §17: heart, wave and double wave (`heart`, `wave`, `doubleWave`) presets kept from XLSX draw and print their own Bézier outline; control points stay where the definition puts them, even outside the box. |
| 2026-11-10 | minor | G0231: §17: the partial circle (`pie`), chord, arc, block arc and plaque presets kept from XLSX draw and print their own outline with arcs (`a:arcTo`); the arc's open outline is stroked over a fill-only wedge. |
| 2026-11-10 | minor | G0230: §17: the left/right bracket, left/right brace, double bracket and double brace presets (`leftBracket`, `rightBracket`, `leftBrace`, `rightBrace`, `bracketPair`, `bracePair`) kept from XLSX draw and print their own outline: a filled shape without an edge and an open stroked outline, drawn from DrawingML arcs. |
| 2026-11-09 | minor | G0229: §17: nine flowchart presets built from arcs kept from XLSX (magnetic disk, magnetic drum, magnetic tape, display, connector, or, summing junction, stored data, punched tape) draw and print their own outline, with their open inner arcs and lines. Fifty-three presets in all. |
| 2026-11-09 | minor | G0225: §17: heptagon, decagon, dodecagon, non-isosceles trapezoid, two-snipped-corner rectangles (`snip2SameRect`, `snip2DiagRect`), half frame, corner, diagonal stripe and lightning bolt presets kept from XLSX draw and print their own outline. |
| 2026-11-09 | minor | G0228: §17: flowchart sort, collate and offline storage, chart plus, X and star markers, and square and corner tabs kept from XLSX draw and print their own outline, each path filled or stroked as its definition says. Forty-four presets in all. |
| 2026-11-09 | minor | G0224: §17: up-down, quad, left-right-up, left-up, bent-up and striped right arrow presets kept from XLSX draw and print their own outline using the DrawingML guides; the striped right arrow's two stripes are separate subpaths. |
| 2026-11-09 | minor | §17: math-symbol presets (`mathPlus`, `mathMinus`, `mathMultiply`, `mathEqual`, `mathNotEqual`) kept from XLSX draw and print their own outline using the DrawingML guides. |
| 2026-11-09 | minor | G0220: §17: four curved flowchart presets kept from XLSX (terminator, alternate process, delay, document) draw and print their own outline with arcs and a Bézier. Forty-eight presets in all. |
| 2026-11-09 | minor | G0221: §17: Insert › Shapes gallery by category (`insert.shapeGallery`) and `insert.shape {preset}` for every drawn preset. |
| 2026-11-10 | minor | G0251: §17: Insert › Shapes gallery lists Excel's Action Buttons category, the arrow and line callouts and the remaining rectangles. |
| 2026-11-09 | minor | G0222: §17: the 6-, 7-, 8-, 10-, 12-, 16-, 24- and 32-point star presets (`star6` … `star32`) kept from XLSX draw and print their own outline; vertices that the `hf`/`vf` scale guides push past the box are pinned into it. |
| 2026-11-09 | minor | G0219: §17: eleven straight-edged flowchart presets kept from XLSX (decision, data, preparation, manual input, manual operation, merge, extract, card, off-page connector, predefined process, internal storage) draw and print their own outline; predefined process and internal storage draw their inner lines. Thirty-six presets in all. |
| 2026-11-09 | minor | G0218: §14: Different First Page / Odd & Even Pages leave Remaining (print, Page Layout view, `.xlsx`/`.xls`/`.xlsb`); §18: Check Accessibility exists and what it reports. |
| 2026-11-09 | minor | §16: previous/next comment, Show Comments, Show All Notes and Convert to Comments are implemented, so they leave the missing list; §17: merged the two duplicate Insert objects bullets into one and replaced the stale shape-kind count with the presets bullet's status. |
| 2026-11-09 | minor | G0217: §17: donut and frame presets kept from XLSX draw and print their outline with the hole open; the closed subpaths of one path fill together even-odd (grid: bridged ear clipping; print: `f*`/`B*`), so a nested subpath is a hole. |
| 2026-11-09 | minor | §13: Analysis ToolPak Regression adds Residual Plots, Line Fit Plots (one XY chart per X variable) and the Normal Probability Plot beside the report, in the same Undo step. |
| 2026-11-09 | minor | G0213: §19: XLSB AutoFilter date, colour and icon criteria moved from Left to imported; XML Spreadsheet 2003 no longer listed as missing. |
| 2026-11-08 | minor | G0210: §15: consolidated stale function counts into one current line (10 missing, 9 stubs), counted from the CLI. |
| 2026-11-09 | minor | G0216: §17: Explosion 1 and Explosion 2 (`irregularSeal1`, `irregularSeal2`) presets kept from XLSX draw and print their own fixed outline. |
| 2026-11-09 | minor | G0211: §17: the cube preset kept from XLSX draws and prints with its three faces shaded (front plain, side darker, top lighter) and its edges; custom-geometry path shading (`a:path/@fill`, ST_PathFillMode) is kept through open + save. Shading factors are an approximation, not measured from Excel. |
| 2026-11-08 | minor | G0209: §17: 5-point star and single-snipped-corner rectangle presets kept from XLSX draw and print their own outline using the DrawingML guides. |
| 2026-11-08 | minor | G0208: §17: hexagon, pentagon and 4-point star presets kept from XLSX draw and print their own outline using the DrawingML guides. |
| 2026-11-08 | minor | G0205: XLSX VML captions accept HTML-style `br` tags as line breaks, keeping buttons, macro assignments and shown notes through open + save. |
| 2026-11-08 | minor | §17: octagon, plus, triangle, right triangle and notched right arrow presets kept from XLSX are drawn and printed with their own outline (`preset_paths`). |
| 2026-11-08 | minor | G0204: `image.setLockAspectRatio` toggles picture aspect locking; `image.setSize` preserves proportions for a single dimension while locked, including size caps. Picture size fields and a Format Picture pane remain missing. |
| 2026-11-08 | minor | G0201: AutoCorrect Options edits the persisted replacement list with Replace/With and Add/Replace/Delete; commands list, set, delete and reset entries. Older settings retain the eight built-ins. |
| 2026-11-08 | minor | G0202: XLSX Camera pictures retain `a14:cameraTool` range and shape id, their VML `Pict` shape with `FmlaPict`, and its image relationship and part across repeated saves. Snapshots are not refreshed (`camera_picture_vml_tests.rs`). |
| 2026-11-08 | minor | §17: block arrows, chevron, pentagon, diamond, parallelogram and trapezoid presets kept from XLSX are drawn and printed with their own outline (`preset_paths`). |
| 2026-11-08 | minor | `.xlsb` named styles keep builtinId, iLevel, hidden and customBuiltin on Save As `.xlsx`; `.xlsb` and `.xls` user styles keep their user identity even when named like built-ins. |
| 2026-11-08 | minor | G0198: XLSX pictures retain all `a:picLocks`, including an unlocked aspect ratio, through open + save. |
| 2026-11-08 | minor | §20: View › View Side by Side (Compare Side by Side with more than two windows), Synchronous Scrolling and Reset Window Position (`view.sideBySide`, `view.synchronousScrolling`, `view.resetWindowPosition`) |
| 2026-11-08 | minor | G0188: copied-cell Paste Options offers twelve paste modes with access keys and one-step undo; external text, pictures and cut pastes do not show the button. |
| 2026-11-08 | minor | G0189: §9: four AutoCorrect rules for typed entries and File › Options › Proofing preferences; advanced AutoCorrect and AutoFormat remain. |
| 2026-11-08 | minor | G0186: BIFF8 `.xls` shapes whose OfficeArt data continues after the previous Obj import in order with their anchors; genuine Obj continuations and TxO text handling are unchanged. |
| 2026-11-07 | minor | §7: `.xls` names holding PtgRefN/PtgAreaN open as `#N/A`, retained through Save As `.xlsx`; cells keep their name references. |
| 2026-11-07 | minor | `.xls` and `.xlsb` worksheet formulas containing Excel 4.0 macro commands keep their saved values with a warning, so Save As `.xlsx` omits invalid command formulas; macro sheets and defined names retain their existing decoding (`xls_worksheet_command_tests.rs`). |
| 2026-11-07 | minor | §19: `.xlsb` gradient fills open as their first stop's colour, as in `.xlsx`, instead of no fill |
| 2026-11-07 | minor | XLSX `rightArrow` block arrows survive Save as preset geometry instead of line arrows; block-arrow rendering remains unsupported. |
| 2026-11-07 | minor | §7: password-protected `.xls` (BIFF8 and BIFF5; XOR, RC4, RC4 CryptoAPI) asks for its password and opens, as in Excel. |
| 2026-11-07 | minor | BIFF8 `.xls` text boxes keep their fill, outline and font; text boxes and drawn shapes use the first TxO run’s FONT record, including palette text colour. |
| 2026-11-07 | minor | §7: Excel 5.0/95 (BIFF5) `.xls` Font and XF records are read: fonts, fills, borders and alignment. |
| 2026-11-06 | minor | XLSX What-If data table text results save as inline formula strings (`t="str"`), including cells after the formula anchor. |
| 2026-11-06 | minor | Evolutionary Solver Population report: best value and final-generation mean, sample standard deviation, maximum and minimum for variable and constraint cells; offered in Solver Results. |
| 2026-11-06 | minor | Data › What-If Analysis › Data Table… opens the Data Table dialog (row and column input cells, the selection is the table); a refused input keeps the dialog open with the reason. |
| 2026-11-06 | minor | Histogram, Moving Average and Exponential Smoothing offer Chart Output; report and chart share one Undo step. Regression plots remain. |
| 2026-11-06 | minor | Solver AllDifferent (`dif`) constraints, permutation search, model persistence and dialog relation |
| 2026-11-06 | minor | What-If data tables recalculate live (one- and two-variable) and refuse edits to part of a table; the dialog remains. |
| 2026-11-06 | minor | G0130: Chart theme overrides use base64 in JSON, accept legacy byte arrays, and share their bytes across sheet copies; XLSX part handling is unchanged. |
| 2026-11-06 | minor | Chart theme override parts survive XLSX open + save unchanged; invalid XML and parts over 4 MiB are dropped with a warning. |
| 2026-11-06 | minor | XLSX What-If data tables survive open + save; recalculation remains outside this change. |
| 2026-11-06 | minor | `.xls` rectangles, ovals, lines, arrows and Office Art shapes open as shapes with their fill and line colours (palette or RGB), outline-only fills and TxO text, and save as `.xlsx` shapes; form controls warn as form controls. |
| 2026-11-06 | minor | INDIRECT resolves unquoted existing sheet names starting with a digit; monthly-sheet SUMIF totals recalculate correctly. |
| 2026-11-05 | minor | INDIRECT resolves unquoted existing sheet names starting with a digit; monthly-sheet SUMIF totals recalculate correctly. |
| 2026-11-06 | minor | IF omitted scalar result arguments return Empty for CONCATENATE; final formula results still store 0. |
| 2026-11-05 | minor | Manager and Hyperlink base document properties survive XLSX open + save (also read from XLSB); `.xls` Manager (DocumentSummaryInformation PID 14) survives Save As `.xlsx`. `_PID_LINKBASE` remains unsupported. |
| 2026-11-05 | minor | Macro-free XLSX saves omit XLM defined names and their transitive dependents; macro-enabled saves retain them. |
| 2026-11-05 | minor | `.xls` text boxes open as text-box shapes with their text, client anchor, name, hidden state and TxO alignment, saved as native DrawingML shape text; rotation warns and formatting runs are skipped, never read as text. |
| 2026-11-05 | minor | `.xls` pie and doughnut charts retain their first slice angle (360 becomes 0) and doughnut hole size (clamped to 10–90%) through saving as `.xlsx`. |
| 2026-11-04 | minor | XLSX `webPublishing` retains supported encoding, image and layout preferences, including explicit false flags and escaped character-set text, through repeated saves. Invalid optional numbers and unknown screen sizes are omitted; HTML export is unchanged. |
| 2026-11-04 | minor | G0108: XLSX workbookPr image, external-link update policy, display and compatibility settings retain explicit defaults through two saves; malformed values use schema defaults. The saved theme version is retained without synthesizing one; links are never refreshed. |
| 2026-11-04 | minor | G0107: XLSX preserves sparse default-hidden rows and visible exceptions, explicit default-height flags, protection permissions and password metadata even when inactive, and per-sheet validation container prompt settings; counts follow surviving rules and invalid unsigned coordinates are dropped. |
| 2026-11-04 | minor | G0106: XLSX theme format schemes, defaults, colour lists, extensions and picture-fill relationships survive open + save. |
| 2026-11-04 | minor | G0101: XLSX keeps legacy VML form controls and their macro assignments without worksheet `<controls>`, merging notes once. |
| 2026-11-04 | minor | G0099: GROUPBY and PIVOTBY omit a detected header row from both data and output when `field_headers` is omitted, matching Excel mode 1; explicit modes and detection rules are unchanged. |
| 2026-11-03 | minor | G0097: ODS valued rows repeated past the worksheet height read once, with one warning per file; following rows continue immediately. In-bounds expansion limits, blank-row clipping and merge bounds remain enforced. |
| 2026-11-03 | minor | G0096: §7: `.xls` empty LABEL strings without a final flags byte open; truncated nonempty strings remain errors. |
| 2026-11-04 | minor | §19: XLSB cell-bound query parameters (`BrtBeginECParam` `pbt` 2) keep their connection on Save As `.xlsx`: the BIFF12 formula becomes the `cell` attribute (one cell for ODBC/OLE DB, one row or column for a web query), with `refreshOnChange`, `sqlType` and `name`; an external workbook, a range where one cell is required, a formula or a malformed `cce` drops only that connection with one warning. |
| 2026-11-03 | minor | G0092: BIFF5 `.xls` sheets with BIFF8 BOFs open using BIFF5 layouts; `.xls` and `.xlsb` repair invalid or duplicate sheet names with one warning, preserving formula and defined-name targets. |
| 2026-11-02 | minor | SYLK (.slk) export saves active-sheet values, convertible R1C1 formulas, number formats and rounded column widths (G0084). |
| 2026-11-02 | minor | §7: `.xls` query tables and their data connections are kept on save as .xlsx |
| 2026-11-02 | minor | G0086: `.xls` and XLSB Custom Views translate to XLSX workbook and sheet view XML, including panes and selections; malformed views are dropped with one warning. Per-view print settings remain unsupported. |
| 2026-11-02 | minor | DIF opens typed values and saves the active sheet's values, with CP1252/UTF-8 encoding, CRLF output and bounded file size. |
| 2026-11-02 | minor | SYLK (.slk) import reads values, cached R1C1 formulas, number formats and column widths; detected by ID header for any extension. Saving SYLK remains unsupported (G0082). |
| 2026-11-02 | minor | §7: `.xls` imports Excel 2007+ AutoFilter criteria (AutoFilter12 value lists, cell/font colour, icon, above/below average); date filters still warn |
| 2026-11-03 | minor | §9: key-tip sequences cover permanent ribbon tabs; Table Design, Chart Design and Header & Footer remain unbound |
| 2026-11-02 | minor | §17: equations (Insert › Equation, LaTeX source, gallery, editor) |
| 2026-11-02 | minor | §13: Solver Sensitivity report: shadow prices, reduced costs and allowable ranges for Simplex LP; Lagrange multipliers and reduced gradients for GRG Nonlinear |
| 2026-11-02 | minor | §4: charts, like every floating object, move and resize from eight handles (#190), so resizing is no longer listed as missing; the evidence is one paragraph again, without the stale "PRs #158, #161 open" |
| 2026-11-01 | minor | §13: the Analysis ToolPak has all 19 of Excel's tools (two-factor Anova with and without replication, z-Test, Fourier Analysis, Random Number Generation, Sampling); its chart output remains. The stale "`data.solver`, `data.analysisToolPak` missing" and "no Forecast Start" sentences removed |
| 2026-11-02 | minor | §19: XLSB data connections and sheet query tables are kept on save as .xlsx |
| 2026-11-02 | minor | .xls and .xlsb import Allow Edit Ranges with titles, references and legacy or XLSB iterated passwords; retained on XLSX save. Binary Windows permissions warn once per workbook. |
| 2026-11-01 | minor | §7: Excel 5.0/95 (BIFF5) `.xls` workbooks open with values, number formats, names and formulas; BIFF2-4 still refused |
| 2026-11-01 | minor | §19: XLSB imports pictures, shapes, text boxes and charts from each sheet's DrawingML drawing part (BrtDrawing) |
| 2026-11-01 | minor | §7: `.xls` PivotTables (pivot cache streams plus SxView views) on worksheet-range or defined-name sources import as live PivotTables that refresh and save to `.xlsx` as PivotTables; unsupported sources, calculated fields/items, grouping and missing caches keep their cells as values with a warning. |
| 2026-11-01 | minor | §19: XLSB CF/DV formulas use workbook links and array extra data; formulas using other sheets, defined names and array constants are retained, while external workbook references are still skipped. |
| 2026-11-01 | minor | §7: `.xls` imports embedded charts and chart sheets as live charts (kind, series references, titles, legend, axis bounds, colours); chart sheets survive Save As `.xlsx` |
| 2026-11-01 | minor | §7, §19: `.xls` and `.xlsb` workbook window display settings are imported and retained on Save As `.xlsx`; truncated fields keep defaults and tab ratios clamp to 1000. |
| 2026-11-01 | minor | `.xls` imports title, subject, author, keywords, description, last author, created/modified dates, category and company from OLEPS streams; `.xlsb` reads shared OPC core/extended properties. Properties survive Save As `.xlsx`; synthetic malformed-stream and round-trip tests cover import. |
| 2026-11-01 | minor | §19: XLSB imports structured references (`PtgList`) in formulas and tables' calculated column and custom totals formulas; the duplicated §19 bullets are merged into one list |
| 2026-11-01 | minor | §19: XLSB imports data validation (BrtDVal) and conditional formatting (cell value, formula, text, blanks/errors, duplicates, top/bottom, average, dates, colour scales, data bars, icon sets) with their differential formats; rules with formulas the decoder can't read are skipped with one warning |
| 2026-11-01 | minor | §7: `.xls` import reads tables (name, range, header/totals rows, columns, table style) from Feature11/Feature12/List12 records |
| 2026-11-01 | minor | §4: chart data tables implemented for column, bar, line, area and compatible combo charts, with legend keys and border settings, live source values, XLSX round-trip and print/PDF; other chart gaps remain. |
| 2026-10-31 | minor | §13: Solver Options (Max Evaluations, Integer Optimality and the Evolutionary options), saved with the model |
| 2026-10-31 | minor | §13: Solver Load/Save Model (`data.solverSaveModel`, `data.solverLoadModel`) and Reset All (`data.solverReset`), with buttons in the Solver Parameters dialog |
| 2026-10-26 | minor | §1: `packaging/windows/excel-open-check` opens saved workbooks in real Excel and records pass or the exact failure; first run: 24 of 25 open cleanly |
| 2026-10-26 | minor | §5: Arabic PDF output preserves cell direction, joined glyphs and RTL sheet geometry. Other script and UI gaps remain. |
| 2026-11-01 | minor | §19: XLSB array constants and PtgMemArea caches now stay live in cell, shared, array and defined-name formulas; malformed payloads keep saved results. |
| 2026-11-01 | minor | §3: Office add-in content survives XLSX saves: a content add-in's `mc:AlternateContent` drawing anchor, its `webextension` part (with its own rels) and its fallback snapshot picture, and the workbook's `webextensiontaskpanes` part; add-ins are not shown, and an add-in whose part is missing is left out so nothing dangles |
| 2026-11-01 | minor | §3, §17: XLSX keeps grouped pictures, text boxes and shapes (`grpSp`) and their images on save; not shown yet |
| 2026-11-01 | minor | XLSB imports sheet and workbook structure protection (legacy and ISO passwords) and calculation settings; malformed records are skipped with warnings. |
| 2026-11-01 | minor | §19: XLSB imports each sheet's print setup — page setup, margins, print options, headers/footers and manual page breaks — so it prints like Excel; print area and titles are names, still unimported. |
| 2026-11-01 | minor | XLSB imports workbook theme colours and major/minor fonts, plus theme tab colours with tints; unreadable theme parts keep defaults with one warning. |
| 2026-11-01 | minor | §19: XLSB imports tables (ListObjects: names, ranges, header/totals rows, columns, totals functions and labels, style options, filters) and the sheet AutoFilter; calculated column and custom totals formulas warn |
| 2026-11-01 | minor | `.xls` and `.xlsb` restore the first saved workbook view’s active sheet through the imported-sheet mapping; missing, malformed, skipped or hidden targets fall back to the first visible worksheet. |
| 2026-11-01 | minor | §7: `.xls` sheet protection, allowed actions, legacy password hashes and workbook structure protection survive import and Save As `.xlsx`. |
| 2026-11-01 | minor | §7: `.xls` import reads Excel 2007+ conditional formats (CondFmt12/CF12/CFEx): colour scales, data bars, icon sets, top/bottom, above/below average, text, date, blank, error and duplicate rules, and CFEx priority/stop-if-true on classic rules |
| 2026-11-01 | minor | §7: `.xls` imports page setup (paper, orientation, scale, fit to page), margins, headers and footers, print options, manual page breaks and the sheet tab colour |
| 2026-11-01 | minor | §19: XLSB imports hyperlinks and notes (comments part); note box size and visibility are not imported |
| 2026-11-01 | minor | §19: XLSB imports defined names, and formulas using names or other sheets of the same workbook stay live instead of becoming saved results |
| 2026-11-01 | minor | §19: XLSB imports shared (filled-down/right) and array formulas instead of keeping their saved results |
| 2026-11-01 | minor | §19: XLSB imports column widths, row heights, hidden and outlined rows/columns, default sizes, frozen panes, sheet view options and tab colours |
| 2026-11-01 | minor | §19: XLSB cell formulas now decode text constants (PtgStr); array constants still keep saved results. |
| 2026-11-01 | minor | §19: XLSB imports built-in and custom number formats, including formatted blanks; fonts, fills, borders and alignment remain unsupported |
| 2026-11-01 | minor | §7: `.xls` imports the sheet AutoFilter (range from `_FilterDatabase`, custom comparisons, top-10 and blanks); Excel 2007+ AutoFilter12 filters are skipped with a warning |
| 2026-11-01 | minor | §7: `.xls` imports data validation from DV records, including lists, formulas, prompts and ranges; rules survive Save As `.xlsx`. |
| 2026-11-01 | minor | §7: `.xls` import reads conditional formatting (CondFmt/CF cell-value and formula rules); CF12/CFEx still skipped |
| 2026-11-01 | minor | §19: XLSB import decodes cell formulas instead of keeping only their saved results; unsupported tokens keep the value with one warning |
| 2026-11-01 | minor | Hidden DrawingML shapes, connectors, pictures and charts keep `cNvPr hidden` on save and are excluded from drawing, hit-testing, printing and automatic print ranges |
| 2026-11-01 | minor | §3: worksheet custom properties and their binary parts survive XLSX saves with remapped relationships and distinct content types from printer settings |
| 2026-11-01 | minor | §3: XLSX keeps the volatile dependencies part (`xl/volatileDependencies.xml`, the RTD and CUBE topics) byte for byte on save, with its workbook relationship and content type override; not interpreted, and none is added to a workbook that has none |
| 2026-11-01 | minor | §3, §17: XLSX keeps SmartArt graphics (the drawing anchor and its data, layout, style, colours and diagram drawing parts) on save; not shown yet |
| 2026-11-01 | trivial | `gridcraft-cli check` treats fragment-only relationship targets as same-document references, avoiding false missing-part reports for internal drawing hyperlinks; duplicate ids and targets naming absent parts are still checked. |
| 2026-11-01 | minor | XLSX `pageSetup scale="0"` keeps the default 100% and is omitted on save; nonzero scales keep the existing 10–400 clamp, and zero paper size keeps the default paper. |
| 2026-11-01 | minor | Saved table ids are unique and never reuse a single mapped XML cell id (Excel repair prompt). |
| 2026-10-31 | minor | G0004: closed XLSX object click hyperlink loss for shapes, text boxes and pictures; external URLs and workbook locations retained with tooltips |
| 2026-10-26 | minor | Arabic shared bidi display/editing and persisted cell reading direction; other script and PDF work remain separate |
| 2026-10-26 | minor | §5: Arabic text renders in cells and the interface: a system Arabic face (Tahoma, Arial or Segoe UI on Windows, Geeza Pro on macOS, Noto Sans or Naskh Arabic on Linux) joins the script fallbacks, fontconfig's Arabic choice, when it has Arabic letters, leads the Arabic fallbacks and draws Arabic wherever the UI or cell font has none, such as the default cell fonts (part of #229; a UI font with Arabic of its own, such as DejaVu Sans in the Flatpak, still draws interface Arabic, left for a follow-up), and craft-fonts' Noto Sans Arabic is a required face allowed on the web. Workbook fonts without Arabic keep every script fallback. Shaping and bidirectional layout remain separate work |
| 2026-10-24 | minor | §14: Normal view shows dashed page breaks (Show page breaks, turned on by Page Break Preview) (#2474) |
| 2026-10-26 | minor | #2: measured with `cargo xtask bench`; 100k-dependent edit around 100 ms, whole-column SUMIFS/XLOOKUP added |
| 2026-10-24 | minor | §8: PivotTable Enable show details: `pivot.options` `enableShowDetails` turns Show Details off for a PivotTable, read and written in XLSX as `enableDrill` |
| 2026-10-24 | trivial | Docs: review fixes: §4 says per-series formatting covers colour, smoothing and trendlines |
| 2026-10-24 | trivial | Docs: §4 (chart PRs #158 and #161 are merged; charts resize from their corner handle, so that is no longer missing), §9 (key tips cover permanent ribbon tabs; contextual tabs remain unbound; estimate from ui-parity's remaining work), §15 (one count, 18 missing and 9 stubs, as function-parity.md has it), §19 (`.xltx` saves with its template type) refreshed; duplicate text removed |
| 2026-10-23 | minor | §14: Print Selection landed in File › Print › Settings (several selected areas print one after the other); "print ranges" removed from the remainder |
| 2026-10-23 | minor | §8: PivotTable Show Details: double-clicking a value cell lists its source records on a new sheet (#2364) |
| 2026-10-22 | minor | §20: a native window per workbook window, New Window on the same workbook and Arrange All on the desktop; left: Arrange All across monitors, the web's one window, pen pressure (estimate 10–14 h → 5–8 h) |
| 2026-10-20 | minor | §11: the Japanese catalog covers the dialogs, messages and menus — 943 keys (~43%), matching the pt-BR coverage; a test keeps the two catalogs in step |
| 2026-10-17 | minor | §6: the five reports it tracked are closed and their PRs merged (#57, #133, #139, #140, #134; PRs #148, #155, #156, #157); the entry stays open for §15's oracle suite |
| 2026-10-17 | minor | Conditional formatting: the 2-/3-colour scale branch of the New Formatting Rule dialog edits per-stop type/value/colour and updates rules in place (part of #1165) |
| 2026-10-15 | minor | §6: Maximum Iterations and Maximum Change in File › Options › Formulas; dropped the stale "no Options dialog yet" |
| 2026-10-15 | minor | §13: Solver prepares reports before committing the solution, model and report sheets together; report refusal preserves the workbook and Undo/Redo (#1050) |
| 2026-10-13 | minor | §8: refresh fidelity for file pivots (sort by value, captions, item order, layout settings) |
| 2026-10-13 | minor | §3: Excel 2010 conditional formats (`x14:conditionalFormattings`, cross-sheet rules) read, evaluated and written back in the extension |
| 2026-10-13 | trivial | §4: multi-level category axes landed |
| 2026-10-12 | minor | §9: next/previous sheet commands retain the current visible sheet and selection when there is no visible destination |
| 2026-10-12 | minor | §8, §15: GETPIVOTDATA added (9 functions missing) |
| 2026-10-12 | minor | rows auto-fit oversized fonts on open and whole-row/column formatting (#833) |
| 2026-10-12 | minor | Page Layout view: dragging margins on the rulers (#792) removed from the §14 remainder |
| 2026-10-12 | minor | §13: Forecast Sheet Forecast Start (hindcast) landed (#785) |
| 2026-10-12 | minor | §17: ink geometry survives XLSX saves; the icon portion of #551 remains |
| 2026-10-12 | minor | §8: values on rows (Σ Values in Rows, `dataOnRows`) laid out, moved and round-tripped |
| 2026-10-12 | minor | Desktop File > Print now discovers printers and submits PDF jobs through pinned craft-print with printer choice, copies, duplex and grayscale; browser printing and PDF export remain available. Remaining print parity includes page ranges and driver-specific tray/options UI; physical printer fidelity needs hardware validation. |
| 2026-10-11 | minor | §6: iterative calculation for circular references landed (Maximum Iterations, Maximum Change) |
| 2026-10-11 | minor | §15: trim-reference operators (`A1:.E10`, `A1.:E10`, `A1.:.E10`) parse and evaluate |
| 2026-10-11 | minor | §4: trendlines (six types, forecast, equation and R²) read, written and drawn |
| 2026-10-11 | minor | §7: password-encrypted workbooks open with their password; saving with one remains (#11) |
| 2026-10-11 | minor | §16: comment navigation, Show Comments, Show All Notes and Convert to Comments landed (#281) |
| 2026-10-11 | minor | §7: `.xls` (BIFF8) import of values, formulas and number formats (#121) |
| 2026-10-24 | minor | §3: query tables attached to tables are kept on save |
| 2026-10-11 | minor | §3: XLSX pass-through keeps custom XML, external links, connections, query tables, printer settings, controls and OLE objects (#330, #324) |
| 2026-10-11 | minor | §13: Forecast Sheet landed (#322) |
| 2026-10-11 | minor | §15: ODDFPRICE, ODDFYIELD, ODDLPRICE, ODDLYIELD added (18 functions missing) |
| 2026-10-11 | minor | §15: PERCENTOF and EUROCONVERT added (20 functions missing) |
| 2026-10-11 | minor | §15: BAHTTEXT added (21 functions missing) |
| 2026-10-11 | minor | §15: TRIMRANGE added (21 functions missing; trim-reference operators still missing) |
| 2026-10-11 | minor | §16: Allow Edit Ranges landed (#307) |
| 2026-10-11 | minor | §8: calculated fields added |
| 2026-10-11 | minor | §8: PivotCharts added |
| 2026-10-11 | minor | §13, §15: FORECAST.ETS family landed (#314) |
| 2026-10-10 | minor | Updated for the 10-10 merges (#17, #31, #38, #62, #82, #104, #116) and the new chart resize bug (#190) |
| 2026-10-10 | minor | Noted that no gap blocks the alpha gate |
| 2026-10-10 | major | Created: 24 ranked gaps with evidence, from the full re-measure and the 60 open issues |


## Contribution #2739 — scoped notes

> **Last updated:** 2026-11-15 · These notes describe this contribution. The mainline assessment and progress tables above are retained verbatim from `1d0b311b4a94`. The contribution does not revise the mainline readiness estimates.

The behavior described in these scoped notes applies to this branch and supersedes corresponding older baseline statements above. Dated rows below record the contribution history, rather than adding a new claim of general parity.

Topic change: MCP file confinement retained with upstream Arabic PDF progress.

> **Automation confinement update:** 2026-10-30 · Headless MCP accepts operator-selected read/write roots, applied before `--in` and at file I/O. Native reads and atomic saves bind their operations to open authorized directory handles; exclusive random temporary names prevent stale `.sctmp` files from blocking saves. Desktop `--connect` confinement and process-wide OS sandboxing remain outside this change. Readiness estimates unchanged. See [MCP file access](mcp.md#restrict-file-access-to-a-folder).

### Contribution revision history

| Date | Change | Summary |
|---|---|---|
| 2026-10-29 | minor | Align root flags with DeckCraft, cover nested write roots and macOS case aliases; desktop scope and readiness estimates unchanged |
| 2026-10-27 | minor | Headless MCP filesystem roots, initial `--in` confinement and regression tests; desktop control scope and readiness estimates unchanged |

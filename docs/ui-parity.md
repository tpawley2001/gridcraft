# UI parity

> **Last reviewed:** 2026-10-10 · **Last updated:** 2026-11-23 · **Change:** minor (G0573: Picture Format › Crop and Reset Crop; cropped pictures draw cropped. Earlier: G0558: list validation dropdowns show source cells with their number formats (`Jan-26`, not `46023`). Earlier: G0499: inserted rows, columns and cells take the formats of the cells above or to the left (Format Same As Above). Earlier: G0496: Insert and Delete Cells ask before a shift splits merged cells ("This operation will cause some merged cells to unmerge. Do you wish to continue?"); OK unmerges every merge reaching into the shifted cells but sticking out of them sideways, in the same undo step, instead of leaving overlapping merges (`unmerge: true` for automation; from storytold/gridcraft#2004 by Harrison-Booth). Earlier: G0476: EMF and WMF text runs draw at their saved angle on screen, with the baseline origin and clipping preserved. Earlier: G0426: elbow connectors (`bentConnector2/3/4`) draw and print as open strokes, including elbows outside the shape box. Earlier: G0407: Greek and Cyrillic overflow uses the stand-in lowercase `o` advance with Latin font scaling for pagination; CJK widths and PDF drawing are unchanged. Earlier: G0397: printing an `.xlsx` sheet whose `defaultRowHeight` is not custom keeps a saved default shorter than the Normal font itself (Arial 10 saved 9.6 pt) for its automatic rows, as Excel does; other saved defaults still print at the Normal font's row (Calibri 11 saved 14.5 pt: 15 pt). Import, saving and `.xls` printing are unchanged. Earlier: G0341: Page Setup Fit To starts from the sheet's stored page counts and keeps them when switched off; earlier: G0300: imported snip-and-round rectangle, left-right ribbon and multidocument flowchart outlines; earlier: Go To Special Same selects a rule's ranges as areas, whole columns too, and works for conditional formats)

Interaction, controls and feel, against Excel. Part of [target-app-parity.md](target-app-parity.md).
**UI/UX fidelity: ~55% ready, 50–80 h** (estimated). Ribbon command coverage is measured
separately in [parity-checklist.md](parity-checklist.md) (281 / 296).

Sources: `crates/ui-egui/src` (ribbon, grid, editor, formula bar, dialogs, panes),
`crates/engine/src/cmd` (shortcuts in command specs), the owner's black-box notes
(`plan/excel/observed-ui.md`, local only) and user issues.

## Window and chrome

| Element | Excel | GridCraft | Status |
|---|---|---|---|
| 2026-11-23 | minor | Hidden sheets never become active by hiding, deleting, moving or opening: hiding or deleting the active sheet activates the nearest visible sheet after it (else before it), instead of the first sheet or whatever sheet took its place; moving or copying a hidden sheet keeps the active sheet (a copy stays hidden); a workbook saved on a hidden or very hidden sheet opens on the nearest visible one, without being marked changed. `sheet.activate` may still show a hidden sheet (from storytold/gridcraft#1506 by nihilist-narwhal) |
| 2026-11-23 | minor | Each workbook window keeps its own formula-bar height and expansion: with two windows open the grid no longer shakes, and expanding or resizing the bar in one window leaves the others alone (from storytold/gridcraft#3615 by i0ntempest) |
| 2026-11-23 | minor | A lone `+` or `-` typed into a cell starts a formula: a click on a cell or an arrow key then inserts its reference (`+C3`) and the edit stays in the cell, as Excel (from storytold/gridcraft#3557 by msaulc) |
| 2026-11-23 | minor | Data Validation list dropdowns from a range, name, table column or `OFFSET`/`INDIRECT` source show each cell with its number format (`Jan-26` for `mmm-yy`, not the serial `46023`); checking accepts the shown label, the raw value and an equal value (from storytold/gridcraft#3147 by Cherif) |
| 2026-11-22 | minor | Data › Outline › Ungroup is a split button whose menu holds Clear Outline (`data.clearOutline`, keytip Alt A U C): it removes the sheet's or the range's outline and shows the hidden detail (from storytold/gridcraft#3235 by hectorviov) |
| 2026-11-22 | minor | Ctrl+Shift+V / Cmd+Shift+V pastes values into the destination's formatting, as Excel for Microsoft 365; the host's paired Paste event no longer pastes in full on top |
| 2026-11-22 | minor | Sheet groups: Shift/Ctrl+click tabs and Select All Sheets group sheets; edits on the active sheet repeat on every grouped sheet (#991) |
| 2026-11-08 | minor | G0191: Data › Outline › Group › Auto Outline (`data.autoOutline`, keytip Alt A G A, Group split button and header menus) builds nested row and column groups from summary formulas next to their detail, in the sheet's outline direction |
| 2026-10-14 | minor | Dialogs (Find and Replace, Go To, Format Cells, Sort and the rest) move by their title bar instead of staying pinned to the centre (#1250) |
| Title bar, Quick Access Toolbar, AutoSave toggle | yes | yes | done; macOS window controls misaligned (#170), Dock icon size (#169) |
| Ribbon: tabs, groups, split buttons, galleries, contextual tabs | yes | yes (Table Design, Chart Design, Format, PivotTable, Header & Footer tabs); Fill Color, Font Color and the Format Cells colour pickers end with Recent Colors and More Colors… (#928); large split buttons (Formulas › AutoSum); arrows at the card's edges scroll a tab wider than the window | done; missing contextual tabs for pictures, shapes, sparklines, slicers; groups do not collapse when narrow |
| Ribbon collapse, simplified ribbon, customize ribbon/QAT | yes | partial | customization missing (File ▸ Options is the one missing File command) |
| Formulas › Function Library | Insert Function, AutoSum, Recently Used and a menu per function category | yes (10-24): a big Insert Function button and three columns of labelled small buttons, the layout Excel uses when the window is not wide enough for a big button per category; each category's book icon has its own colour; a category menu shows each function's description on hover and ends with Insert Function…, which opens the dialog on that category; More Functions cascades into Statistical, Engineering, Cube, Information, Compatibility and Web; AutoSum is a split button whose menu (Sum, Average, Count Numbers, Max, Min, More Functions…) Home › Editing shares; Recently Used has the MR key tip | the wide layout with a big button per category is not offered; a function counts as recently used once its formula is entered, not when Insert Function's OK is pressed |
| Ribbon: tabs, groups, split buttons, galleries, contextual tabs | yes | yes (Table Design, Chart Design, Format, PivotTable tabs) | done; missing contextual tabs for pictures, shapes, sparklines, header/footer, slicers |
| Ribbon collapse, simplified ribbon, customize ribbon/QAT | yes | partial | customization missing |
| Key tips (Alt / F10 then letters) | yes, every ribbon control | **initial** (#43, 10-10): Alt or F10 shows key tips on Home for alignment, Paste Special and AutoFit plus legacy Alt sequences; other tabs and controls not yet (#33, #49) | 3–5 h |
| Formula bar with Name Box, expand, function hints | yes | yes; grows with its content from one to five lines (Alt+Enter, wrapped text, or viewing a multi-line cell), then scrolls with the caret in view, the Name Box and buttons staying on the first line; dragging its bottom edge sets the height in whole lines (up to half the window; one line collapses it), and the chevron or Ctrl+Shift+U expands it back to that height (five lines until it is dragged); the in-cell editor shows every line | done; the Name Box width is fixed |
| Key tips (Alt / F10 then letters) | yes, every ribbon control | **initial** (#43, 10-10): Alt or F10 shows key tips on Home for alignment, Paste Special and AutoFit plus the Excel 2003 menu keys (Alt+I, E, O, D, V, T and Alt+F, U, such as Alt+I, R or Alt+D, S); Alt+I, D, V and T, which have no ribbon tab, paint no badges, as in Excel (#941); other tabs and controls not yet (#33, #49) | 3–5 h |
| Formula bar with Name Box, expand, function hints | yes | yes; grows with its content from one to five lines (Alt+Enter, wrapped text, or viewing a multi-line cell), then scrolls with the caret in view, the Name Box and buttons staying on the first line; the chevron pins it at five; the in-cell editor shows every line | done; no drag-to-resize handle |
| Sheet tabs: rename, reorder, colour, hide, scroll | yes | yes | Ctrl-drag (Cmd or Option on macOS) drops a copy (#971); active tab revealed on navigation and resize (#681); manual wheel/trackpad browsing preserved; rename focus bug on macOS (#145) |
| Formula bar with Name Box, expand, function hints | yes | yes | done; dynamic-array spill children show the source formula muted and read-only, using current spill ownership |
| Python cells: Python mode | yes | yes (11-01): Ctrl+Alt+Shift+P (Cmd+Option+Shift+P on a Mac), `=PY` then Tab, or editing a Python cell edits the code in the formula bar's code editor, with a PY badge beside fx; Enter starts a new line with the indentation, Tab and Shift+Tab indent, Ctrl+Enter (Cmd+Enter) puts the code in the cell through `python.set`, Esc cancels. Deleting all the code and committing clears a Python cell, as an empty entry clears any other cell. The formula bar shows while a Python edit is open, also when View › Formula Bar hides it. On a protected sheet, a Python cell formatted Hidden shows no code in the formula bar and starts no edit, as a hidden formula shows none | this build stores Python code and doesn't run it: new or changed code shows `#BLOCKED!`; no `xl()` pointing on the sheet yet |
| Formulas › Error Checking arrow: Trace Error, Circular References | yes | yes: the button opens Error Checking and its arrow opens a menu with Error Checking…, Trace Error and Circular References. Trace Error (`formulas.traceError`, 11-01) follows the active cell's error back through the first reference showing the same error (in a range, its first cell showing it) to the cell it starts in, and draws red arrows along the way and blue ones from that cell's own references, as measured in Excel; on a cell without an error it draws nothing and the arrows shown stay. Circular References lists a cell on each circular reference as `Sheet!A1`, up to 100, and selects the one picked, on its own sheet (unavailable when there are none) | done; the Error Checking… item and the limit of 100 are GridCraft's own. Each trace adds its arrows to the ones shown, as in Excel; Trace Precedents / Trace Dependents again on a traced cell add the next level, and Remove Arrows is a split button whose Remove Precedent / Dependent Arrows take away the deepest level of their kind, one per click. A boxed range precedent, and a cell on another sheet, is not traced further |
| Sheet tabs: rename, reorder, colour, hide, scroll | yes | yes | active tab revealed on navigation and resize (#681); manual wheel/trackpad browsing preserved; rename focus bug on macOS (#145) |
| Sheet tabs: rename, reorder, colour, hide, scroll, group | yes | yes | active tab revealed on navigation and resize (#681); New sheet (+) right after the last tab, the strip capped at 60% of the bar (#943); manual wheel/trackpad browsing preserved; next/previous skips Hidden and VeryHidden sheets and retains the current sheet and selection when no visible destination exists; hiding or deleting the active sheet activates the nearest visible sheet after it, else before it; moving or copying a hidden sheet keeps the active sheet; a file saved on a hidden sheet opens on a visible one (#1506); Shift/Ctrl+click and Select All Sheets group sheets (`sheet.group`, `sheet.ungroup`): cell, range, edit and Home commands repeat on every grouped sheet in one undo step, grouped tabs drawn white, `[Group]` in the title (#991); rename focus bug on macOS (#145) |
| Status bar: Sum/Count/Average and more, view buttons, zoom | yes | yes; a right-click on the status bar opens a menu that turns the statistics on and off (Average, Count, Numerical Count, Minimum, Maximum, Sum; `view.statusBar`) | done for the statistics; the other status bar options are not customizable |
| Task panes (Format Chart, Comments, Watch, Selection, PivotTable fields) | yes | yes; PivotTable source-field list scrollbar sits at the right edge of its pane; source and assigned fields drag between Filters, Columns, Rows and Values, reorder with an insertion line, drag out of the pane to remove, Esc cancels; Σ Values moves between Rows and Columns (from storytold/gridcraft#698 by derechopiano) | element-level Format pane for shapes and pictures missing; picture aspect locking and proportional sizing available through commands |
| Backstage (File) view: Info, New with templates, Open recent, Export, Options | yes | partial | template gallery missing |
| Dark mode, system appearance | yes | yes | done (10-09); follows the system on first run, title-bar switch and File › Display theme (#194, #239); icons, reference colours, primary buttons and the comments pane follow the theme, and a unit test holds every token pair to WCAG 2 contrast in both themes |
| Backstage (File) view: Info, New with templates, Open recent, Export, Options | yes | yes (#174, 10-11): the File tab opens a full-window view (Esc or the back arrow return; Esc in a text field first cancels editing and leaves the field, #3035) with Home, New (blank + the three samples), Open (recent + Browse; the recent list tells when each workbook was last changed, 10-12), Info (location, properties, Protect Workbook), Save, Save As, Print (page preview, active sheet or workbook, fit to page, Page Setup), Export (PDF, CSV, web page), Close and Options (`file.options`: theme, language, formula bar, AutoSave, calculation mode and iterative calculation with Maximum Iterations and Maximum Change, 10-15) | no Account, Share or template gallery beyond the samples; Options applies at once (no OK/Cancel dialog) and holds only the settings GridCraft has |
| Dark mode, system appearance | yes | yes | done (10-09) |
| Page Layout view (paper view with rulers and header editing) | yes | yes (#329, 10-11): per-sheet view saved in XLSX, pages with margins and gaps on the print pagination, "Click to add data" pages, rulers (inches or centimetres), headers and footers drawn and edited in place with a Header & Footer tab, whose Different First Page and Different Odd & Even Pages give the first page and the even pages their own header and footer (#344), and whose Scale with Document and Align with Page Margins set whether header and footer text follows the print scale and the side margins, on paper and in the view | margins drag on the rulers (#792, with header and footer margins); header/footer pictures print and export to PDF but are not drawn in the view and can't be inserted (#1257). Unverified: with Align with Page Margins off, header and footer text sits 0.7 in from the paper edge, a value not yet measured in the target app |
| Multiple windows per workbook | yes | yes (10-22, desktop): each workbook window is a native window of its own (New, Open and New Window open one; titles "Book1", or "Book1:1" / "Book1:2" for a workbook's second window, with " — Edited" while unsaved). Each window keeps its own cell draft, dialog, Backstage view, message and grid state, and its ribbon acts on it; on macOS the menu bar acts on the window focused last. Leaving a window enters its draft as Enter would. A window's close button closes that window: one of several on a workbook closes without asking, a workbook's last asks Save / Don't Save / Cancel when unsaved. Quit asks about each unsaved workbook in its window, and Cancel stops it. The last window closed quits on Windows and Linux; macOS keeps running with the menu bar until New or Open. View › Arrange All (dialog: Tiled, Horizontal, Vertical, Cascade, Windows of active workbook; `view.arrangeAll` tiles by default) lays the visible windows out over the main window's monitor, the active one first. View › View Side by Side compares the active window with another (the Compare Side by Side dialog asks which when more than two are visible), stacked as Arrange All › Horizontal; Synchronous Scrolling scrolls the other window by as many rows and columns; Reset Window Position stacks them again; hiding or closing either ends it. Web: one window | Arrange All uses one monitor; a hidden window (View › Hide) has no native window; every window repaints when one does; see [hardware-parity.md](hardware-parity.md) |
| Switch Windows, New Window, unsaved workbooks on quit | yes | yes (10-22): View › New Window opens another window on the same workbook (no copy: saving from either saves it), each with its own selection, active sheet and scroll (showing different sheets copies nothing and leaves the workbook unchanged; Save records the sheet of the window used last); a workbook with several windows titles them "Book1:1", "Book1:2"; File › Close closes one of them without asking and asks only for the last; View › Switch Windows and the macOS Window menu list the open windows (active one checked, unsaved ones marked •) and bring the chosen one forward (`view.switchWindows {window}`, or `{doc}` for a workbook's most recent window); a cell being typed is entered into its own window and workbook before New, Open, Close, Save, Print and window switches (also between two windows on one workbook), and a refused entry stays open and stops the command; quitting (Cmd+Q, the macOS Quit item, the Dock) asks Save / Don't Save / Cancel for each unsaved workbook | |

Automatic print ranges measure overflowing Greek and Cyrillic characters using the stand-in
font's lowercase `o` advance and Latin font scaling. CJK widths and PDF drawing are unchanged.

Whole-workbook print and PDF omit sheets containing only nonvisual cell formatting (fonts,
number formats, alignment or protection). Fills, borders, merges and explicit print ranges
still print. An entirely nonprinting workbook retains the active-sheet preview fallback.

EMF and WMF pictures draw text runs at their saved angles on screen, preserving their baseline
origins and clip regions. Clip paths continue to clip text to their bounding boxes.

## Grid interaction

AutoFit column width includes dropdown space only for filter header cells (tables and ordinary
AutoFilters), then takes the maximum against body cells. Windows Excel 16.0 build 20326,
observed using synthetic workbooks via its public automation API on 2026-10-11, reserves
12.5 points at 100-200% zoom and 25 points at 50%, independently of row height. GridCraft
uses that allowance in its grid units; its existing approximate font measurement remains.
Header text aligns and clips before the button. Command and header-double-click paths share
this logic, with one undo step.

| Behaviour | Status |
|---|---|
| Click/drag/Shift/Ctrl selection, multi-area selection | rectangular drag works in one direction only in some cases (#28) |
| Cursor while dragging cells, headers, freeze handles and objects | stable for the active drag (#936); Draw tools keep their crosshair; header arrows and a custom cell cursor remain unimplemented |
| Selection outline glides to a new selection (Excel: "Provide feedback with animation") | done (10-11): 0.12 s, decelerating, with the fill and fill handle; View ▸ Animations (`view.animations`) turns it off. The timing is an estimate, not yet measured against Excel; the system's reduced-motion setting isn't followed yet |
| Highlight the active cell's row (no Excel equivalent; Focus Cell tints the row and the column) | done (11-03): File › Options › General, off by default; a preference for every sheet and workbook, nothing saved in the file. Tints over the fills and under the text, in Normal and Page Layout views (`options.highlightActiveRow`) |
| Fill handle: drag to fill series, double-click to fill down, right-drag menu | fill done (Ctrl+drag swaps copy and series; month patterns use the workbook's 1900 or 1904 date system); right-drag menu partial: Copy Cells, Fill Series, Fill Formatting Only, Fill Without Formatting, and from a date Fill Days, Fill Weekdays, Fill Months and Fill Years, then Series…; a left-drag leaves an Auto Fill Options button with the same fill choices (gone once the workbook changes or the selection moves); Linear/Growth Trend and Flash Fill missing |
| Drag-move and drag-copy cells (border drag, Ctrl/Option, Shift to insert) | border drag moves (M3) and asks "There's already data here. Do you want to replace it?" before replacing cells that hold data (`range.move`, #3136); Ctrl/Option to copy and Shift to insert are not wired to the border drag yet (reorder whole columns by their headers instead) |
| In-cell editing, Enter/Tab movement, Alt/Option+Enter line breaks | done |
| AutoCorrect as you type | done (G0189): TWo INitial CApitals, day names, accidental cAPS LOCK and token replacements; four persisted options in File › Options › Proofing (`options.autoCorrect`). Corrected typed text reaches validation; formulas, Python, paste, fill and agent edits retain their behavior. Editable replacement list in AutoCorrect Options (G0201), persisted and shared with commands. Exceptions › INitial CAps list (G0207): listed words (`IDs`) skip the TWo INitial CApitals rule, case-sensitive, persisted, edited with `options.autoCorrectException.*`. Missing: Capitalize first letter of sentences, First Letter exceptions, AutoFormat As You Type |
| Calculated columns in tables | done: one formula typed in an empty table column fills every data row (relative references follow each row, formats kept) and is saved as the column's calculated-column formula; editing a consistent calculated column updates every row; one undo step; rows inserted inside the table take the formula; File › Options › Editing › Fill formulas in tables to create calculated columns (`options.fillTableFormulas`). Missing: the inconsistent-formula indicator, the AutoCorrect undo button, table expansion when typing beside a table |
| Point mode (click/drag/arrow references), reference colouring, F4 | done; dragging over row or column headers points at whole rows or columns (`A:C`, `2:5`); Command/Ctrl-click adds separate arguments with the edit's locale separator, and Shift-click extends the current reference from a fixed anchor on the same sheet. Pointer-event regressions cover repeated/reversed selections, manual separators, sheet switches and keyboard continuation. |
| Number-format colors (`[Green]`, `[Color1]`–`[Color56]`) | Rendered in grid and PDF from shared RGB mappings (#1452) |
| Point mode (click/drag/arrow references), reference colouring, F4 | done |
| AutoComplete in columns, function and defined-name autocomplete and argument tips | done; defined names and LAMBDA names (with their parameters and comment) are offered too; cell helpers clip to the worksheet and hide when the editor scrolls out (#200) |
| Header resize and double-click AutoFit | done (#42, #88 for header dividers) |
| Data › Advanced Filter | dialog offers in-place or copy-to filtering, list and optional criteria ranges, and unique records; Alt+A,Q opens it (#1622). The engine's copy-to path clears only the result footprint and rejects worksheet overflow (#1031). |
| Outline symbols for grouped rows / columns (band beside the headers, brackets, − / +, level buttons 1…n+1) | done (#373): clicks run `data.hideDetail` / `data.showDetail` / `data.showLevels`, frozen panes and right-to-left sheets included; Data › Outline › Settings (`data.outlineSettings`) puts summary rows above and summary columns left of their detail, saved as `outlinePr`, with the Automatic styles check box saved as `outlinePr applyStyles` (the Apply Styles button is missing), View › Show Outline Symbols (Ctrl+8) hides the bands and is saved with the sheet, and a block of cells still groups rows without the Rows / Columns dialog; Group › Auto Outline (`data.autoOutline`, Alt A G A) groups the rows and columns that summary formulas total, nested, replacing the outline; Ungroup › Clear Outline (`data.clearOutline`, Alt A U C) removes it and shows the hidden detail |
| Reorder selected whole columns by dragging their headers | done (10-11) |
| Insert rows, columns and cells: the new cells take the formats of the row above or the column to the left (Format Same As Above) | done (11-22, port of #1100): at row 1 or column A, the formats of the line after; borders keep the edge shared with the source cell, and the opposite and side edges only where the cell across the insert has them too (inside a boxed list all four, below or right of one only the shared edge); row and column formats and explicit default-format overrides carry over and survive undo and XLSX/JSON save/open; Insert Copied Cells carries the copied cells' effective formats between sheets; subtotal rows bold only their label. Past 1,000,000 stored cells or 4,000,000 comparisons the formats are skipped and the result says `formattingSkipped` (a warning bar in the app). No Insert Options button (Format Same As Below, Clear Formatting) |
| Freeze panes, split panes | freeze done; split to verify |
| A Table's header names and filter buttons in the column headings once its header row scrolls away | done (#1423): with the active cell in the Table, as in Excel; the button opens the column's filter menu, the rest of the heading still selects the column. Plain AutoFilter ranges keep their letters (Excel does the same) |
| Copy as HTML table for other apps | done (#36, 10-10) |
| Context menu on cells | 16 items (Cut, Copy, Paste, Paste Special, Insert, Delete, Clear Contents, Filter by value, Sort, New Comment, New Note, Format Cells, Pick From Drop-down List, Define Name, Link). Insert Copied Cells (Insert Cut Cells for whole rows/columns) while the clipboard holds a copy (#21). Show Details on a PivotTable's value, subtotal or grand total cell (`pivot.showDetails`). Paste Options beside a pasted copy offers twelve paste modes, replacing the paste in one undo step. Paste Special › Transpose turns relative formula references with their cells, as Excel does (`=A3+1` in A4 transposed to D3 reads `=C3+1`); references with a `$` stay as they are. Missing: Insert Cut Cells for a cell block, Quick Analysis, Get Data from Table, Show Changes, Smart Lookup |
| Imported preset shape outlines | Elbow connectors (`bentConnector2/3/4`, open strokes with unclamped elbow adjustments), Snip-and-round rectangle, left-right ribbon (shaded fold), multidocument flowchart, curved and curved tilted-up ribbons, moon, cloud callout (thought bubbles below the box), swoosh arrow, plaque tabs, funnel, the 6- and 9-tooth gears, smiley face, the blank, back, forward, beginning, end, home, help, information, return, document, sound and movie action buttons, bent, U-turn and circular arrows, ribbon, tilted-up ribbon, vertical and horizontal scrolls, hexagon, heptagon, decagon, dodecagon, pentagon, 4-point star, 5-point star, single-snipped-corner rectangle, single-corner, same-side-corner and diagonal-corner rounded rectangles, pie wedge, two-snipped-corner rectangles, half frame, corner, diagonal stripe, lightning bolt, cube, can, folded corner, bevel, sun, cloud, Explosion 1, Explosion 2, donut, frame, "No" symbol, division sign, teardrop, partial circle, chord, arc, block arc, plaque, heart, wave, double wave, flowchart sort, collate, offline storage, magnetic disk, magnetic drum, magnetic tape, display, connector, or, summing junction, stored data and punched tape, chart plus/X/star markers square/corner tabs, and brackets and braces (left, right and double), wedge callouts (rectangular, rounded rectangular and oval, tail outside the box), and line callouts with and without border and accent bar (1-3 segment leader outside the box) draw with their DrawingML outline on the grid and in print (nested subpaths, as in donut and frame, leave their hole open); unsupported presets still use rectangles. Insert › Shapes is a scrollable gallery grouped like Excel's (Lines, Rectangles, Basic Shapes, Block Arrows, Equation Shapes, Flowchart, Stars and Banners, Callouts, Action Buttons) listing the kinds and every preset that draws, arrow and line callouts and the Action Buttons included, each button showing its outline |
| Move and resize charts, pictures and shapes | done (#190, #213): charts, pictures, shapes, equations and slicers select with a frame of eight handles; each handle resizes only its own edges (they never cross), the body moves the object, and the pointer shows a resize or move cursor; Delete or Backspace deletes the selected object and Escape drops the selection; double-click edits a text box, opens Format Chart for a chart; Shift on a corner handle keeps the object's proportions, Ctrl (Cmd) resizes from the centre, and Alt lines the moved or resized edges up with the nearest cell gridlines. Rotation handle and multi-object selection missing |
| Form controls: buttons, scroll bars (sliders), spin buttons, check boxes, option buttons | done (10-31; check boxes and option buttons 11-07): Insert › Controls (Button, Slider, Spin Button, Check Box, Option Button; Excel has them under Developer › Insert) places one by a drag, or at its default size by a click; a click works a control: drag the thumb, page on the track, click or hold an arrow (a drag or a hold is one undo step), press a button, which runs a macro or a command and asks first in a workbook opened from a file (an answer runs only the action it asked about: if an agent changes the button, its macro or the selection while the prompt is open, nothing runs); the control last worked takes the arrows, Page Up and Page Down, Home, End, and Space or Enter (a button gives the keyboard back as soon as the grid takes a key or a right-click; Space on a slider or spin button does what it does with no control focused: it toggles a checkbox cell or starts a cell edit like any other character); Ctrl or Cmd+click or a right-click selects it to move or resize; its menu has Edit Text, Assign Action, Format Control and Delete. A check box draws as a box with a tick (a filled square when mixed) and an option button as a circle with a dot, flat when 3-D shading is off; a click or Space toggles a check box (linked cell TRUE / FALSE, #N/A when mixed) or selects an option button. The sheet's option buttons are one group with one linked cell holding the selected button's position (no group boxes yet); typing in a linked cell moves the controls. List boxes, combo boxes and group boxes (form controls) are kept from files but not shown |
| Form list boxes, drop-downs, group boxes, labels | partial (11-07): read from and written to `.xlsx` and drawn on the sheet (a list box's items from its input range with the selected one highlighted, a drop-down's chosen item and arrow, a group box's frame and caption, a label's caption); clicking a drop-down opens its list of drop-down-lines rows and choosing an item, or clicking an item of a single-selection list box, writes its position to the linked cell as one undo step (`control.setValue`). Not yet: inserting them, Format Control for them, editing multi/extend selections |
| Context menus on row/column headers, sheet tabs, charts, shapes | headers and tabs done; objects partial |
| Quick Analysis (Ctrl+Q) | missing |
| Smooth scrolling, scrollbars | done; vertical scrollbar added 10-09 (#73); horizontal scrollbar in the tab bar (60/40 split, drag, track click pages) 10-13 (#176, #840); dragging the handle at the scrollbar's left edge gives the tabs more or less of the bar; each workbook keeps its share while it is open (not saved in the file) |
| Text overflow into empty neighbours, wrap, rotation, shrink to fit | done |

## Keyboard

| Area | Excel | GridCraft |
|---|---|---|
| Shortcuts bound to commands | 200+ documented shortcuts per platform | 59 command shortcuts plus grid and editor keys (55 distinct keys handled in `ui-egui`) |
| Ctrl+arrow, Ctrl+Shift+arrow, Ctrl+Home/End, Page Up/Down, Alt+Page | yes | done |
| Ctrl+1, Ctrl+; and Ctrl+Shift+; , Ctrl+D/R, Ctrl+E, Ctrl+T, Ctrl+K, Ctrl+Shift+L | yes | most done; audit pending |
| F2, F4, F5, F9 family, Shift+F3, F11 | yes | most; F11 chart sheet missing (no chart sheets) |
| Mac-specific (Cmd variants, Fn keys) | yes | Cmd mapping done |
| Delete selected charts, pictures and shapes | yes | done (#213) |
| Shortcuts bound to commands | 200+ documented shortcuts per platform | audited below (#110): shortcuts whose feature exists are bound, with the exceptions listed; the rest wait for their features |
| Ctrl+arrow, Ctrl+Shift+arrow, Ctrl+Home/End, Ctrl+Shift+Home/End, Page Up/Down, Alt+Page | yes | done |
| Ctrl+1, Ctrl+; and Ctrl+Shift+; , Ctrl+D/R, Ctrl+E, Ctrl+T/L, Ctrl+K, Ctrl+Shift+L, Ctrl+Shift+~!@#$%^&_ | yes | done |
| F2, F3, F4, F5, F7, F9 family, Shift+F2/F3/F10/F11, F12 | yes | done; F11 chart sheet, F8 extend mode, F4 Repeat missing |
| Mac-specific (Cmd variants, Control variants, Fn keys) | yes | done where a feature exists (`keymap.rs` picks the Mac variant) |
| Sequential Alt access keys (Alt, H, N, …) on every ribbon tab | yes | 364-sequence keytip table for all tabs: per-control badges, prefix waiting, dropdowns open for editing (type/arrows/Enter), pending bindings for not-yet-built commands; letters also work with left Alt held (Alt+H, O, A), as in Excel; each Borders letter (H, B, …) draws its own preset, H, B, M opens Format Cells on the Border tab, and Erase Border, Line Color and Line Style are reserved; QAT/Backstage excluded |
| Requests | — | #110 (more shortcuts and hot keys), #33 (sequential Alt; initial support landed in #43) |

### Shortcut audit (#110)

Checked against Microsoft's published "Keyboard shortcuts in Excel" (Windows and Mac tables,
2026-10-11). Alt key-tip sequences are tracked separately (#33). Bindings live in
`crates/ui-egui/src/grid.rs` (navigation, editing keys), `ribbon::shortcut` (Ctrl/Cmd letters),
`keymap.rs` (everything added in #110, with a `lookup` table that tests cover) and
`formula_bar.rs` (keys while editing). "Ctrl" means Cmd on a Mac unless the Mac column says
otherwise. Number-format and border keys match the physical key (Ctrl+Shift+4, wherever `$` is).
Punctuation keys go by the character the keyboard layout types, as in Excel: on a Croatian or German
keyboard Ctrl+Shift+, types `;` and inserts the date, Ctrl+Shift+. (`:`) the time, Ctrl++ opens Insert.
A character egui has no key for (`č`, `ö`, `<`) falls back to the key's position.

| Shortcut (Windows) | Mac | Action | Status |
|---|---|---|---|
| Ctrl+C / X / V, Ctrl+Z / Y, Ctrl+A, Ctrl+B / I / U | same with Cmd | clipboard, undo/redo, select all, bold/italic/underline | present |
| Ctrl+S, Ctrl+Shift+S, Ctrl+O, Ctrl+N, Ctrl+W | Cmd | save, save as, open, new, close | present |
| Ctrl+F, Ctrl+H, Ctrl+G, Ctrl+K, Ctrl+T | Cmd (Ctrl+H) | find, replace, go to, hyperlink, table | present |
| Ctrl+D, Ctrl+R, Ctrl+E, Ctrl+1, Ctrl+9 / 0, Ctrl+Shift+9 / 0 | Cmd (Ctrl+E on Mac: see below) | fill down/right, Flash Fill, Format Cells, hide/unhide | present |
| Ctrl+- , Ctrl+Shift+= , Ctrl+numpad + | Cmd | Delete / Insert cells dialog | present |
| Ctrl+; , Ctrl+` | Control+; | current date, show formulas | present (Mac Control+; added) |
| Arrows, Shift / Ctrl / Ctrl+Shift+arrows, Home, Ctrl+Home / End, Page Up / Down, Ctrl+Page Up / Down | Cmd+arrows | navigation and extension | present |
| Tab, Shift+Tab, Enter, Shift+Enter, Ctrl+Space, Shift+Space, Delete, Esc | same | entry and selection | present |
| F2, F9, F10 (key tips), F4 / Alt+Enter / Ctrl+Enter / Ctrl+Shift+Enter while editing | same | edit, calculate, references, new line, fill, array | present |
| Ctrl+Shift+~ ! @ # $ % ^ | Control+Shift | General, Number, Time, Date, Currency, Percent, Scientific | **added** |
| Ctrl+Shift+& / Ctrl+Shift+_ | Cmd+Option+0 / Cmd+Option+- (and Cmd+Option+arrows for one side) | outline border / remove borders | **added** |
| Ctrl+2 / 3 / 4 / 5 | — | bold / italic / underline / strikethrough | **added** |
| Ctrl+6 | Control+6 | hide / show objects (charts, pictures, shapes, slicers), saved as `workbookPr showObjects` | **added** |
| Ctrl+Shift+: | Cmd+; | current time | **added** |
| Ctrl+' / Ctrl+Shift+" | Control | formula / value from the cell above | **added** |
| Ctrl+L | Cmd+L is Align Left, Cmd+E Center, Control+E Flash Fill | create table | **added** |
| Ctrl+Shift+L | Cmd+Shift+F (present) / Control+Shift+L | filter | **added** |
| Ctrl+Shift+F, Ctrl+Shift+G | — | Format Cells Font tab, Workbook Statistics | **added** |
| — | Cmd+Shift+H, Cmd+Shift+R, Cmd+Shift+K / J, Control+L, Control+U | replace, sort, group / ungroup, Define Name, edit cell | **added** |
| Alt+Shift+Right / Left | Option+Right / Left is next/previous sheet | group / ungroup | **added** |
| Ctrl+Shift+* (Ctrl+Shift+8), Ctrl+Shift+Space | Cmd+Shift+Space | current region, select all | **added** |
| Ctrl+. | Control+. | Next Corner of Selection: the active cell goes clockwise to the next corner and anchors there (`selection.nextCorner`, #1442) | **added** |
| Ctrl+Shift+Home / End, Shift+Home | same | extend to A1 / last used cell / row start | **added** |
| Ctrl+P | Cmd+P | print | **added** |
| Ctrl+F2 | Cmd+F2 | File › Print (print preview); its Show Margins toggle draws the page, header and footer margins as guides you drag (one undo step per drag, arrow keys move a focused guide 0.1 inch) | **added** |
| Ctrl+Shift+> / < | Cmd+Shift+> / < | font size | **added** |
| Ctrl+Alt+V | Cmd+Control+V, Cmd+Option+V | Paste Special | **added** |
| Ctrl+Shift+V | Cmd+Shift+V | Paste Values into the destination's formatting (Microsoft 365): copied cells paste as Paste Special Values, a cut source stays in place, other text pastes as plain text; no dialog, one undo step | **added** |
| Ctrl+Alt+= / Ctrl+Alt+- | — | zoom in / out (10% steps) | **added** |
| Alt+=, Alt+Down, Alt+Page Down / Up | Option+Down, Option+Page Down / Up | AutoSum, drop-down list, one screen right / left | **added** |
| Alt+Down on a filter header | Option+Down | Open the existing AutoFilter popup; validation dropdowns keep priority | **added** (AutoFilter portion of #441; Ribbon dropdowns and column value picker are separate work) |
| Alt+F1, Alt+Shift+F1, Shift+F11 | Shift+F11 | embedded chart, new sheet | **added** |
| Alt+Q, key tip Q | — | the command search box, empty (the q the key types goes nowhere) | **added** |
| Shift+F2, Ctrl+Shift+F2 | Shift+F2, Cmd+Shift+F2 | note, threaded comment | **added** |
| Shift+F3, Ctrl+F3, Ctrl+Shift+F3 | Shift+F3, Cmd+F3 (Define Name), Cmd+Shift+F3 | Insert Function, Name Manager, Create from Selection | **added** |
| F5, Shift+F5 (Mac), F7, Shift+F9, Ctrl+Alt+F9, F12, Ctrl+F4 | same | Go To, Find, Spelling, calculate sheet / all, Save As, close | **added** |
| Shift+F10, Alt+Shift+F10, Ctrl+F1 | Shift+F10, Cmd+Option+R | context menu, Error Checking, ribbon | **added** |
| Ctrl+Alt+Shift+P | Cmd+Option+Shift+P | Python mode on or off | **added** |
| F3 | not checked | Paste Name dialog, only when the workbook has names: OK puts the name at the caret of the formula being edited (or starts `=Name`), Paste List writes each name and what it refers to from the active cell (`formulas.pasteName`) | **added** |
| F1, F4 (repeat), F6 / Shift+F6, F8 / Shift+F8, F11, End mode | same | help, Repeat, pane cycling, extend/add mode, chart sheet | missing (no such feature yet) |
| Ctrl+Q, Ctrl+Shift+U, Ctrl+Alt+P | same | Quick Analysis, formula bar height, tooltips | missing |
| F1, F4 (repeat), F6 / Shift+F6, F8 / Shift+F8, F11, End mode | same | help, Repeat, pane cycling, extend/add mode, chart sheet | missing (no such feature yet) |
| Ctrl+Q, Ctrl+Alt+P | same | Quick Analysis, tooltips | missing |
| Ctrl+A after a function name or inside a call | Cmd+A | Function Arguments on that call, its arguments filled in; OK replaces only that call. Elsewhere Ctrl+A selects the text | **added** |
| Ctrl+Shift+A after a function name | Control+Shift+A | argument names: `=SUMIF(` becomes `=SUMIF(range,criteria,sum_range)`, the `(` added when missing; one Undo takes them back | **added** |
| Ctrl+Shift+U | Control+Shift+U | expand or collapse the formula bar (`view.expandFormulaBar`), on the grid and while editing; on Windows and Linux it no longer underlines | **added** |
| Alt+F8, Ctrl+Shift+letter | Option+F8, Cmd+Shift+letter | Macros dialog, a macro's own shortcut (letters GridCraft uses keep their meaning) | **added** |
| Ctrl+Shift+Page Up / Down, Ctrl+Alt+5, Ctrl+Shift+F1, Ctrl+F5–F10, Alt+F11 / F12 | same | group sheets, shape cycling, full screen, window keys, VBA, Power Query | missing |
| — | Cmd+= (calculate), Cmd+T (references while editing; F4 works), Shift+F7, Cmd+Shift+L | Mac-only extras | missing (Cmd+= is egui's zoom key; no thesaurus or Modify Cell Style) |

On Windows, AltGr arrives as Ctrl+Alt: a Ctrl+Alt key that also types a character is treated as
text, so AltGr symbols (e.g. `~` on a German layout) and user-defined Ctrl+Alt+letter hotkeys that type
a character (e.g. Ctrl+Alt+A for `ä`) never trigger a shortcut, Ctrl+letter ones like Select All included.

## Dialogs

Insert Hyperlink loads an existing cell link's address, display text and ScreenTip for editing
(#2876). Keeping the display text unchanged preserves the cell's number or formula; Cancel
keeps the original link and an edit can be undone in one step.

Format Cells, Insert Function (search, Most Recently Used, All and each category; OK opens Function
Arguments: a reference box per argument with its value, the description and the formula result;
each box collapses the dialog while a range is picked on the grid, written as a relative reference; OK enters
the call, Cancel leaves the cell as it was; fx while editing a call opens it on that call), Find and
Replace, Go To and Go To Special, Sort,
Name Manager, Data Validation, Paste Special, Conditional Formatting manager, Page Setup (margins and the page order), Goal
Seek, Scenario Manager, Data Analysis, Forecast Sheet, Macros (macros, Automate scripts and a
note on a VBA project; Run, Step Into, Edit, Create, Delete, Options), Record Macro, the macro step
editor (Excel's VBA editor has no counterpart here) and others exist. Missing or partial: Options,
Solver, Power Query editor, Insert Object, Protect/Allow Edit Ranges,
Workbook Links, Accessibility checker. Like Excel's, every dialog opens centred and moves by its
title bar, keeping its place while it is open (#1250).
Go To lists the named ranges of every sheet (a name scoped to another sheet as `Sheet2!Name`) and
the references entered before; a double-click goes to one. Its Reference box takes several names
or references separated by commas (`Price, Type`, `B14:C22,F19:G30`) and selects them all.
Go To Special (`edit.goToSpecial`) also filters Constants and Formulas by value type (`types`:
numbers, text, logicals, errors; all by default), finds Row and Column differences (formulas
compared in relative R1C1 form, so a formula and its relative copies match), and with
`same: true` selects the ranges of the active cell's data validation rule, or of its conditional
formats, as areas over the whole sheet as Excel does (whole columns too).
New Formatting Rule's formula box points like the formula bar: a click on the grid writes the
cell's absolute reference at the caret (`=$B$2`) and a drag a range, leaving the selection the rule
applies to as it is (#2348).

Reference boxes (RefEdit) take a range by selection on the grid: while a box is the one being
picked into, clicking or dragging on the sheet writes the absolute reference into it (with the
sheet name, quoted when it needs quotes, when the selection is on another sheet:
`'Rates Table'!$A$2:$A$4`), and typing still edits it. A click on the cell already selected
writes it too, and so does a second quick click (it does not edit the cell), while clicking into
the box alone keeps the box's text. While a box picks, a click on a link or a checkbox picks its
cell, without following the link or toggling the checkbox. The box's collapse button shrinks the
dialog to the box while the person selects; Escape, Enter or the expand button restore it (Enter
there does not press OK, which is not shown while collapsed). Cancel, Escape, a ribbon command
that opens another dialog over it, and a scripted `ui.dialog.cancel` put the sheet and selection
from before picking back; OK (and `ui.dialog.confirm`, for a dialog whose OK runs a command;
Goal Seek presses its own OK and is scripted with `data.goalSeek`) puts them back before its
command runs and then stays where the command leaves things, so a Data Analysis report written
to a new sheet stays in view. Solver's Reset All, Load, Save and Replace go back the same way
before they run, since they act on the dialog's sheet, and are refused like OK once that sheet
was deleted. A text-box draft left open on the sheet picked on is saved before
the sheet changes, as any sheet switch saves it; when it cannot be saved (a script showed
another sheet meanwhile), OK does not run its command and the dialog stays open with the
reason, while Cancel still closes the dialog, shows the reason and leaves the draft and the
selection where they are (a scripted `ui.dialog.cancel` fails and keeps the dialog instead, so
the script can act). While collapsed, the arrow keys move the selection on the grid,
Shift+arrow extends it and Ctrl+arrow (Cmd on a Mac) jumps to the edge of the data, and the box
follows; expanded, the arrows edit the box. F4 in a focused box cycles the anchors of its
reference (`A1`, `$A$1`, `A$1`, `$A1`; a whole column or row between `A:A` and `$A:$A`). A click
elsewhere (the Name Box, the ribbon) neither expands nor closes a collapsed dialog, and the box
keeps picking, while the arrow keys and Escape belong to the Name Box as long as it has the
keyboard; a command that moves the selection (Undo, Go To) moves the reference with it. A
box the dialog stops showing (Solver's Options view, the Model Range of a hidden Load/Save area,
the constraint value once the operator is int or bin) is no longer picked into: a selection
made meanwhile does not land in it when it is shown again.
The dialog follows the sheet it was opened on by the sheet's identity while the app runs
(fresh for every sheet added, inserted, copied or read from a file; kept through renames,
moves, undo and redo), wherever it is moved and whatever it is renamed to. The sheet is
recorded when the dialog opens (from the ribbon or a script): a sheet shown before any box
picks is not the dialog's, so picks there carry its name, and OK or Cancel goes back to the
sheet the dialog was opened on and its selection; a Data Analysis tool chosen there takes that
sheet's selection with its name. A sheet deleted and
another inserted in its place or given its own name, or a copy of it, even in one script batch
or one undo step, is not taken for it: OK is refused and Cancel leaves the selection where it
is; an undo that brings the sheet back makes it the dialog's again. The collapse button is
reachable from the keyboard and named for screen readers. Goal Seek, Solver
(objective, variable cells, both sides of a new constraint and the Model Range of Load/Save) and
Data Analysis (input, variable, X and Y, bin and output ranges) and Select Data Source (chart data
range, Horizontal (Category) Axis Labels) use reference boxes; the other
dialogs that take ranges (Forecast Sheet, Allow Edit Ranges, Define Name, Sparklines, Advanced
Filter) still take typed references.

## Accessibility

AccessKit is enabled, but the grid, ribbon and dialogs are not exposed as an accessible tree with
cell addresses and values, so screen readers can't navigate a sheet; there is no high-contrast
theme. Review › Check Accessibility opens a partial Accessibility checker dialog (listed under
dialogs above) that lists pictures, shapes and charts without alternative text, merged cells and
default sheet names. Excel is strong here. 12–18 h. The light and dark themes' colour
pairs (text 4.5:1, glyphs 3:1) are checked by `theme::contrast_tests`.

## Feel

Mixed CJK, Latin and digits share a baseline in the grid, editor and window title when CJK
fallback fonts are used. Baseline alignment can increase line height; manual row heights
continue to clip oversized text.

Wrapped and unwrapped cells use the same vertical margins. With the same font and top
alignment, a number aligns with the first line of neighbouring wrapped text; fallback font
height does not shift the primary font's baseline between cells. Leading and trailing blank
lines retain their space when positioning wrapped text. Emoji and symbol fallbacks keep their
centering when they start a line or occupy it alone.

Offscreen macOS renders at 80%, 100% and 280% cover mixed text, regular/bold/italic/bold-italic
roles, automatic wrapping, explicit line breaks and a `yyyy年m月d日` date. The before/after
comparison uses the same synthetic cells and the default 10 pt cell role: Arial with
Hiragino Sans GB fallback on the tested Mac.
Automated regressions check baseline positions, including the actual truncated title layout.
Glyph scaling is unchanged; the original Calibri 10 visual-size case still needs confirmation
on a host with that font installed.

Pixel comparison against Excel screenshots hasn't been run since M1; fonts depend on the system
(no Calibri; Carlito would match metrics, #29, #4, #168 for weights); icons are GridCraft's own
by rule and will never match Office's, by design.

## Work (50–80 h)

Key tips 3–5 · remaining shortcuts with their features 2–4 · context menus and Quick Analysis 5–8 · Page Layout view
8–12 · Options dialog and ribbon/QAT customization 6–10 · accessibility 12–18 · selection and
scrollbar bugs 2–4 · pixel/feel pass against observed Excel 7–12.

## Revision history

| Date | Change | Summary |
|---|---|---|
| 2026-11-23 | minor | Formula AutoComplete also offers the defined names in scope (workbook names and the edited sheet's local names; hidden names are not offered), matching in any letter case and at the start of an `_`/`.` segment (`=wdv` offers BI_WDVSchedule). A LAMBDA name goes in with `(` and its hint shows its parameters and Name Manager comment; another name goes in as it is (from storytold/gridcraft#3590 by SRathinaGiri) |
| 2026-11-23 | minor | Borders take every one of Excel's 13 line styles by name (adds Medium Dash Dot Dot) and Format Cells › Border lists None and all 13; an unknown `home.borders` style or preset is refused with the valid names instead of drawing a thin line (from storytold/gridcraft#3218 by hectorviov) |
| 2026-11-23 | minor | Desktop restores the main window's size, position and maximized state from prefs.json; the normal bounds survive maximize, minimize and interface scaling, and malformed values keep the defaults (from storytold/gridcraft#1730 by TheRenegadeDev) |
| 2026-11-23 | minor | File › New › Blank workbook in separate native windows: the new workbook's window is drawn at once and takes keyboard focus, so typing goes into the new workbook and the old one is unchanged, from the root window or a child window (from storytold/gridcraft#3453 by REYBORN) |
| 2026-11-23 | minor | G0565: Select Data Source: the chart data range and the Horizontal (Category) Axis Labels are reference boxes; a range selected on the grid fills the box (`Two!$A$1:$B$3` on another sheet), OK shows the chart's sheet again before applying, and is refused once that sheet is deleted (from storytold/gridcraft#3236) |
| 2026-11-23 | minor | G0573: pictures cropped in Excel show cropped on screen and in print; Picture Format › Crop puts crop handles on the selected picture (drag an edge to cut, drag inside to move the picture under its frame, one undo step per drag; Enter or Escape ends it) and Reset Crop shows the whole picture again (`picture.crop`, from storytold/gridcraft#3456). |
| 2026-11-23 | minor | PivotTable Fields pane: fields drag between Filters, Columns, Rows and Values, reorder with an insertion line, drag out to remove and cancel with Esc; duplicate Values summaries keep their identity (from storytold/gridcraft#698 by derechopiano) |
| 2026-11-23 | minor | Excel 2003 menu access keys: 52 more routes (Alt, D, P PivotTable; Alt, E, I, S Fill Series; Alt, T, U, F Evaluate Formula; Alt, E, E Replace; Alt, I, M a note ...) finish on Excel's command or dialog, and Alt, A, D / D, N open a new Consolidate dialog (function, references list, labels in top row / left column). Alt, O, E / O, D / D, L / D, T open Format Cells, the Conditional Formatting Rules Manager, Data Validation and Data Table. Trace Error and Watch Window from a key tip or command search draw the arrows and show the window, as the ribbon does. Create links to source data is not available yet (from storytold/gridcraft#3454 by REYBORN) |
| 2026-11-23 | minor | Alt+Q and key tip Q open the command search box (Excel's Search) with an empty box; the typed q does not start a cell edit. `ui.search {query}` returns the box's matches without opening it |
| 2026-11-23 | minor | Vertical (stacked) text (`textRotation` 255) draws on the grid as a column of upright characters at the wrapped-line pitch, centred under General alignment, placed by the vertical alignment (Bottom by default) and clipped to its cell, and prints the same way (it used to draw as horizontal text and print from the top). Format Cells > Alignment has a Vertical text checkbox, so opening the dialog and pressing OK keeps it (from storytold/gridcraft#1987) |
| 2026-11-22 | minor | Formula pointing from the keyboard: Ctrl+Page Down / Ctrl+Page Up show the next / previous visible sheet without ending the edit (no wrap; hidden sheets skipped), as Excel's Point-mode keys; the arrows then point from that sheet's selected cell and write a sheet-qualified reference (`=SUM(Sheet2!C6`). They used to start from the edited cell's address, also after a tab click, and while another sheet was shown the formula bar did not take the edit's keys (#2571, from #2699) |
| 2026-11-22 | minor | Ctrl+Shift+= (or Ctrl with the numpad +) with cells copied or cut inserts them as Insert Copied Cells / Insert Cut Cells: whole rows or columns at once (a cut moves them as one undo step), a copied block through the Insert Paste dialog; a copy of several separate areas is refused before anything changes (from storytold/gridcraft#3452 by REYBORN) |
| 2026-11-22 | minor | Text to Columns keeps a field that isn't a valid formula (`=1+*`) as text instead of clearing its destination cell; fields past the last column are dropped, and a result that runs past the last row is refused with nothing written (#998) |
| 2026-11-22 | minor | File › Print: Show Margins draws the left, right, top, bottom, header and footer margins over the preview as guides you drag; `file.printPreview` pages report their margins, Center on page and where the printed block sits. Ctrl+F2 opens File › Print (from storytold/gridcraft#1508 by ASOCNEC) |
| 2026-11-22 | minor | Tables: a formula entered in an empty table column fills it as a calculated column, and editing a consistent calculated column updates every row, as in Excel; `options.fillTableFormulas` turns it off (from storytold/gridcraft#1748 by derechopiano) |
| 2026-11-22 | minor | Copy of a huge block (over 16 million cells) keeps only the part that holds something; a paste of a used block that large is refused with an error instead of running the process out of memory (from storytold/gridcraft#2772 by Harrison-Booth) |
| 2026-11-22 | minor | Inserted rows, columns and cells take the formats of the cells above or to the left (the line after, at row 1 or column A), with Excel's border edge rule; explicit default-format overrides survive insertion, undo and save/open; Insert Copied Cells carries inherited source formats; oversized inserts skip formatting and say so (`formattingSkipped`); subtotal rows bold only their label (port of #1100) |
| 2026-11-22 | minor | Row height over Select All (or rows `1:1048576`) sets the sheet default row height, as Excel stores it (`sheetFormatPr defaultRowHeight customHeight="1"`), instead of listing every row (#2762). |
| 2026-11-22 | minor | Paste Special › Transpose: relative formula references turn with the cell, as in Excel (from #2606) |
| 2026-11-22 | minor | G0496: Insert and Delete Cells ask before a shift splits merged cells ("This operation will cause some merged cells to unmerge. Do you wish to continue?"); OK unmerges every merge reaching into the shifted cells but sticking out of them sideways, in the same undo step, instead of leaving overlapping merges (`unmerge: true` for automation; from storytold/gridcraft#2004 by Harrison-Booth). |
| 2026-11-23 | minor | G0580: while a text cell is edited, the Font commands and Ctrl+B, Ctrl+I, Ctrl+U and Ctrl+5 format only the selected characters (Excel's all-covered rule for toggles), or the text typed next at the caret; the in-cell editor draws them live, Enter commits them with the text and Esc discards them. The Home › Font commands take `chars: [start, len]` to do the same on a cell's text without the GUI (from storytold/gridcraft#908 by edurbs). |
| 2026-11-16 | minor | G0476: EMF and WMF text runs draw at their saved angle on screen, with the baseline origin and clipping preserved. |
| 2026-11-15 | minor | G0426: elbow connectors (`bentConnector2/3/4`) draw and print as open strokes, including elbows outside the shape box. |
| 2026-11-15 | minor | G0407: Greek and Cyrillic overflow uses the stand-in lowercase `o` advance with Latin font scaling for pagination; CJK widths and PDF drawing are unchanged. |
| 2026-11-14 | minor | G0397: printing an `.xlsx` sheet whose `defaultRowHeight` is not custom keeps a saved default shorter than the Normal font itself (Arial 10 saved 9.6 pt) for its automatic rows, as Excel does; other saved defaults still print at the Normal font's row (Calibri 11 saved 14.5 pt: 15 pt). Import, saving and `.xls` printing are unchanged. |
| 2026-11-14 | minor | G0393: whole-workbook print and PDF omit sheets containing only nonvisual cell formatting; fills, borders, merges and explicit print ranges retain their reach. |
| 2026-11-12 | minor | G0341: `pageLayout.pageSetup` `fitToPage` starts from the page counts the sheet keeps while Fit To is off (such as 2 wide by 3 tall), a single `fitWidth`/`fitHeight` takes the other count from them, and switching to a scale or `fitToPage: false` keeps the counts, as Excel does; `pageLayout.scaleToFit` keeps them too. |
| 2026-11-12 | minor | G0337: a typed entry (`cell.set`, the cell editor, Ctrl+Enter fill) starting with `'` stores the text after it and sets the cell format's quote prefix (saved as `xf quotePrefix`); an entry without one clears it. The editor and formula bar show `'` for any text cell with the mark. |
| 2026-11-11 | minor | G0300: imported snip-and-round rectangle, left-right ribbon and multidocument flowchart presets draw and print with their own outline. |
| 2026-11-11 | minor | Go To Special `same: true` selects the active cell's rule ranges as areas (whole columns no longer refused) and works for Conditional formats too. |
| 2026-11-10 | minor | G0255: Go To Special filters Constants and Formulas by value type, finds Row and Column differences (formulas compared in relative R1C1 form) and selects only the active cell's data validation rule (`same`). |
| 2026-11-10 | minor | G0259: Find's Look in takes Notes and Comments: `edit.find` with `lookIn: notes` searches cell notes (also on empty cells), `lookIn: comments` searches threaded comments and their replies, with Match case, whole cell, wildcards, By Rows / By Columns, Within and Find All as for cells; Formulas and Values still skip them. |
| 2026-11-10 | minor | G0257: on a protected sheet with unlocked cells, Tab and Shift+Tab move to the next or previous unlocked cell in reading order, wrapping (`selection.move` `tab`); arrow keys and Enter are unchanged. |
| 2026-11-10 | minor | G0254: Fill Down/Right/Up/Left fill every area of a multi-area selection, as in Excel. |
| 2026-11-10 | minor | G0252: Flash Fill learns parts of words: characters by position from a word's start or end and letter/digit runs inside a word, and prefers the source's text over literal text (`(425) 555-0123` from `4255550123`). |
| 2026-11-10 | minor | G0249: imported curved and curved tilted-up ribbons, moon, cloud callout and swoosh arrow draw and print with their own outline, keeping control points, arc radii and thought bubbles outside the box; arcs use visual angles on a stretched ellipse. |
| 2026-11-10 | minor | G0248: imported line callouts (with and without border and accent bar, 1-3 segments) draw and print their box and their leader outside it, and join Insert › Shapes › Callouts. |
| 2026-11-10 | minor | G0239: imported curved right, left, up and down arrows draw and print with their own outline and shaded back face. |
| 2026-11-10 | minor | G0242: imported help, information, return, document, sound and movie action buttons draw and print with their own outline and shaded glyph faces. |
| 2026-11-10 | minor | G0237: imported plaque tabs, funnel and 6- and 9-tooth gear shapes draw and print with their own outline of lines and arcs. |
| 2026-11-10 | minor | G0241: imported smiley face and blank, back/previous, forward/next, beginning, end and home action buttons draw and print with their own outline and shaded faces. |
| 2026-11-10 | minor | G0240: imported ribbon, tilted-up ribbon, vertical scroll and horizontal scroll shapes draw and print with their own outline and shaded folds. |
| 2026-11-10 | minor | G0238: imported bent, U-turn, circular, left circular and left-right circular arrows draw and print with their own outline. |
| 2026-11-10 | minor | G0234: imported rectangular, rounded rectangular and oval wedge callouts draw and print with their own outline, the tail reaching outside the shape's box. |
| 2026-11-10 | minor | G0236: imported "No" symbol (`noSmoking`), division sign (`mathDivide`) and teardrop shapes draw and print their own outline. |
| 2026-11-10 | minor | G0235: imported single-corner, same-side-corner and diagonal-corner rounded rectangles and the pie wedge draw and print with their own outline. |
| 2026-11-10 | minor | G0233: imported can (cylinder), folded corner, bevel, sun and cloud shapes draw and print with their own outline; the can, folded corner and bevel faces are shaded from the fill colour. |
| 2026-11-10 | minor | G0226: imported arrow callout shapes (left, right, up, down, left-right, up-down and quad) draw and print with their own outline. |
| 2026-11-10 | minor | G0232: imported heart, wave and double wave shapes draw and print with their own curved outline. |
| 2026-11-10 | minor | G0231: imported partial circle (pie), chord, arc, block arc and plaque shapes draw and print with their own outline. |
| 2026-11-10 | minor | G0230: imported left/right bracket, left/right brace, double bracket and double brace shapes draw and print with their own open outline. |
| 2026-11-09 | minor | G0229: imported magnetic disk, magnetic drum, magnetic tape, display, connector, or, summing junction, stored data and punched tape flowchart shapes draw and print with their own outline, arcs included. |
| 2026-11-09 | minor | G0225: imported heptagon, decagon, dodecagon, non-isosceles trapezoid, two-snipped-corner rectangle, half frame, corner, diagonal stripe and lightning bolt shapes draw and print with their own outline. |
| 2026-11-09 | minor | G0228: imported flowchart sort, collate and offline storage, chart plus/X/star markers and square/corner tabs draw and print with their own outline; fill-only and stroke-only paths are drawn as defined. |
| 2026-11-09 | minor | G0224: imported shapes draw their outline: up-down, quad, left-right-up, left-up, bent-up and striped right arrows. |
| 2026-11-09 | minor | Imported equation shapes (plus, minus, multiply, equal, not equal) draw their own outline instead of a rectangle. |
| 2026-11-09 | minor | G0220: imported curved flowchart shapes (terminator, alternate process, delay, document) draw and print with their own rounded or wavy outline. |
| 2026-11-09 | minor | G0221: Insert › Shapes is a gallery by category with every drawn preset (`insert.shapeGallery`, `insert.shape {preset}`). |
| 2026-11-10 | minor | G0251: Insert › Shapes gallery lists Excel's Action Buttons category, the arrow and line callouts and the remaining rectangles. |
| 2026-11-09 | minor | G0222: imported 6-, 7-, 8-, 10-, 12-, 16-, 24- and 32-point star shapes draw and print with their own outline. |
| 2026-11-09 | minor | G0219: imported straight-edged flowchart shapes (decision, data, preparation, manual input, manual operation, merge, extract, card, off-page connector, predefined process, internal storage) draw and print with their own outline and inner lines. |
| 2026-11-09 | minor | G0218: the Accessibility section no longer lists the accessibility checker as missing; it names Review › Check Accessibility. |
| 2026-11-09 | minor | G0217: imported donut and frame shapes, and freeforms with a subpath inside another, draw and print with the hole open. |
| 2026-11-09 | minor | G0216: imported Explosion 1 and Explosion 2 shapes draw and print with their own outline. |
| 2026-11-08 | minor | G0210: F3 Paste Name is implemented and no longer listed among missing keyboard shortcuts. |
| 2026-11-08 | minor | G0209: imported 5-point star and single-snipped-corner rectangle shapes draw and print with their own outline. |
| 2026-11-08 | minor | G0208: imported hexagon, pentagon and 4-point star shapes draw and print with their own outline. |
| 2026-11-08 | minor | G0207: AutoCorrect Options › Exceptions... edits a persisted INitial CAps list; listed words keep their two capitals. Commands list, add and delete words. Older settings load an empty list. |
| 2026-11-08 | minor | G0204: `image.setLockAspectRatio` toggles picture aspect locking; `image.setSize` preserves proportions for a single dimension while locked, including size caps. Picture size fields and a Format Picture pane remain missing. |
| 2026-11-08 | minor | G0201: AutoCorrect Options edits the persisted replacement list with Replace/With and Add/Replace/Delete; commands list, set, delete and reset entries. Older settings retain the eight built-ins. |
| 2026-11-08 | minor | G0196: Shift keeps an object's proportions on a corner handle, Ctrl (Cmd) resizes it from the centre, and Alt snaps a move or resize to cell gridlines |
| 2026-11-08 | minor | G0195: Function Arguments: every argument box is a reference box with Collapse dialog / Expand dialog; a range dragged on the grid (collapsed, or while the box has the keyboard) fills it as a relative reference (`A1:A3`, `Sheet2!A1:A3`) and refreshes the previews; the cell being edited keeps its text and gets the formula on OK; Esc while collapsed expands |
| 2026-11-08 | minor | G0194: Data › Outline › Settings has the Automatic styles check box (`data.outlineSettings` `automaticStyles`, undoable), saved as `outlinePr applyStyles`; the Apply Styles button is still missing |
| 2026-11-08 | minor | View › View Side by Side (with the Compare Side by Side dialog), Synchronous Scrolling and Reset Window Position on the View ribbon; Alt W T resets the window position |
| 2026-11-08 | minor | G0188: Paste Options after an internal copied-cell paste offers twelve modes and access keys; repeated choices replace the paste in one undo step, including combined formats and column widths. |
| 2026-11-08 | minor | G0187: Function Arguments: Insert Function's OK opens a box per argument (variable-argument functions grow one box at a time) with each box's value, the description and the formula result; OK enters the call (trailing empty arguments dropped), Cancel or Esc leaves the cell as it was. Ctrl+A (Cmd+A) after a function name or inside a call, and fx while editing one, open it on that call with its arguments filled in; OK replaces only that call |
| 2026-11-08 | minor | G0190: tracer arrows add up: Trace Precedents / Dependents again add the next level, a trace of another cell or Trace Error keeps the arrows shown; Remove Arrows split button with Remove Precedent Arrows and Remove Dependent Arrows (`formulas.removePrecedentArrows`, `formulas.removeDependentArrows`, keytips M A P / M A D), one level per click; catalog 285 / 300 |
| 2026-11-08 | minor | G0189: AutoCorrect typed text before validation, with four persisted Proofing options; editable replacements, sentence capitalization, exceptions and AutoFormat As You Type remain. |
| 2026-11-07 | minor | Form list boxes, drop-downs, group boxes and labels drawn on the sheet; choosing a drop-down or single-selection list box item writes the linked cell |
| 2026-11-07 | minor | G0173: freeform shapes draw their cubic and quadratic Bézier curves and elliptical arcs instead of straight lines to each end point, and closed paths fill with the shape fill (concave outlines triangulated; self-intersecting ones are outlined only); unstroked paths can still fill |
| 2026-11-07 | minor | G0157: form check boxes and option buttons on the sheet: Insert › Controls, a click or Space toggles or selects, linked cell TRUE / FALSE / #N/A or the option's position, one option group per sheet; catalog 283 / 298 |
| 2026-11-06 | minor | Evolutionary Solver Population report: best value and final-generation mean, sample standard deviation, maximum and minimum for variable and constraint cells; offered in Solver Results. |
| 2026-11-06 | minor | Data › What-If Analysis › Data Table… and keytips A W T / D T open the Data Table dialog: Row input cell and Column input cell reference boxes over the selection; OK runs `data.dataTable`, and with no input cell or a refused one the dialog stays open with the reason ("Input cell reference is not valid."). The formula bar's Cancel and Enter are inert while no cell is being edited, as in Excel |
| 2026-11-06 | minor | G0128: Solver constraint dialog offers `dif` (AllDifferent), with no right-hand side |
| 2026-11-12 | minor | Justified and distributed text, horizontal or vertical, folds at the column width as wrapped text does, without Wrap Text, as Excel folds it (measured in Excel 365: row AutoFit gives all four the wrapped text's height). The grid drew only horizontal Justify folded; row AutoFit on open, printing and the in-cell editor folded none of them, so a row the file left to fit came out one line tall. |
| 2026-11-05 | minor | Reconcile upstream form-control coverage with the CJK baseline and cell-alignment updates |
| 2026-11-04 | minor | Keep centered emoji and symbol fallback placement when a row starts with a fallback or contains only fallbacks; use primary or baseline-aligned glyphs to anchor cell alignment |
| 2026-11-04 | minor | Preserve leading and trailing blank lines in wrapped cells when calculating vertical alignment; regression covers single, multiple and all-empty lines |
| 2026-11-04 | minor | Align wrapped and unwrapped cells with the same vertical margins; regressions compare numbers with mixed CJK/Latin text, including explicit line breaks |
| 2026-11-02 | minor | Form controls: buttons, sliders (scroll bars) and spin buttons placed, worked, selected and edited on the sheet (Insert › Controls, Assign Action, Format Control); catalog 281 / 296 |
| 2026-11-03 | minor | Find and Replace: workbook Undo/Redo works with a keyboard-focused button; focused text fields keep text-editing Undo, and a modal message blocks workbook shortcuts. Regression covers Replace All, both Redo shortcuts, actual text undo, and an error message |
| 2026-11-03 | minor | Highlight the active cell's row: a global preference that tints the whole row, off by default |
| 2026-11-03 | minor | The formula bar's bottom edge is a resize handle: dragging it sets the bar's height in whole lines, up to half the window, and dragging it to one line collapses it; expanding (the chevron, Ctrl+Shift+U) returns to the dragged height, which is kept with the UI preferences. `view.expandFormulaBar {lines}` sets it (#1246) |
| 2026-11-03 | minor | Cell context menu on a cell with a link: Edit Hyperlink… (the link dialog, titled Edit Hyperlink and filled with the link), Open Hyperlink and Remove Hyperlink, as in Excel, instead of Link… (#2120) |
| 2026-11-03 | minor | File › Options › Display options for this workbook: Show horizontal scroll bar, Show vertical scroll bar and Show sheet tabs (`view.showHorizontalScrollBar`, `view.showVerticalScrollBar`, `view.showSheetTabs`), saved with the workbook; with the sheet tabs off the scroll bar takes the bar, with the scroll bar off the tabs do, with both off the bar goes, and without the vertical scroll bar the grid takes its width (#3101) |
| 2026-11-03 | minor | Find and Replace with a range selected searches only that range, as in Excel: Find Next moves the active cell through it and keeps it selected, Find All lists its matches, Replace and Replace All change only them; one selected cell still searches the sheet. `edit.find` / `edit.replace` take `within: selection` (#3224) |
| 2026-11-03 | minor | Point mode: dragging over row or column headers extends the whole-row or whole-column reference, as it does over cells |
| 2026-11-03 | minor | Frozen panes: text in frozen columns overflows only into its own pane and keeps its whole width while the sheet scrolls; frozen gridlines and merged-cell borders reach the freeze line, and the freeze handle measures the last frozen column itself (#2544). Page Layout view gridlines stop at each page's last column |
| 2026-11-03 | minor | Excel 2003 menu access keys: 43 legacy sequences (Insert, Edit, Format, Data, View, Tools and File ▸ Page Setup, e.g. Alt+I, R inserts rows, Alt+E, A, A clears all, Alt+D, S sorts, Alt+T, O opens Options) run the existing commands and dialogs; Alt+I, D, V and T paint no badges, as in Excel (#941, #2311) |
| 2026-11-03 | minor | Paste Special: every option has Excel's access key (A, F, V, T, C, N, X, W, R, U; O, D, S, M, I; B, E; L pastes the link at once), not only F, V, T, C and E (#1482) |
| 2026-11-03 | minor | Draw tab: the stroke drawn under the pointer while dragging a pen is the ink that will be committed, in the pen's colour and thickness (translucent for a highlighter), instead of always blue at 2 pt (#1786) |
| 2026-11-03 | minor | Copy puts a cell that holds a quote on the clipboard as it is (`say "hi"`), quoting only text with a tab or line break, as Excel does; pasting text reads a field as quoted only when its closing quote ends it, so `"hi" there` pastes with its quotes (#2225) |
| 2026-11-03 | minor | Ctrl+. (Control+. on a Mac): Next Corner of Selection, `selection.nextCorner`: the active cell moves clockwise to the next corner of the selected area, which stays selected, and becomes the anchor, as in Excel (#1442) |
| 2026-11-02 | minor | Dragging the selection's border onto cells that hold data asks "There's already data here. Do you want to replace it?" (OK replaces, Cancel leaves the sheet and clipboard as they were) through the new `range.move` command (#3136); the row no longer claims Ctrl/Option copy and Shift insert for the border drag, which are not wired yet |
| 2026-11-02 | minor | RefEdit reference boxes in dialogs: pick a range on the grid, collapse the dialog while selecting; Goal Seek, Solver (with the Model Range of Load/Save) and Data Analysis use them; while collapsed the arrow keys move the selection and Shift+arrow extends it, F4 cycles a reference's anchors, a click elsewhere keeps the box picking, a dialog opened over a picking one puts the selection back, OK stays on the sheet its command showed, and scripted cancel and confirm end a pick like the buttons; the dialog's sheet is followed through the recorded undo steps, so a sheet deleted and recreated under its name is not taken for it and an undo of the deletion brings it back; a box the dialog stops showing is no longer picked into; the dialog's sheet is recorded when it opens, not at its first pick |
| 2026-11-02 | minor | Python mode edits a cell's code in the formula bar's code editor (Ctrl+Alt+Shift+P, `=PY` then Tab, editing a Python cell), with the PY badge beside fx; its keys apply in input order, also several in one frame, and Ctrl+Enter commits through `python.set` (empty code clears the cell), keeping the code and showing the command's message when the code is refused |
| 2026-11-02 | minor | Insert › Symbols: Equation split button (access keys N E), a gallery of examples, and an equation editor with quick-insert buttons, the error underlined at its position and a live preview; double-clicking an equation edits it |
| 2026-11-02 | minor | Floating objects: one selection for charts, pictures, shapes and slicers, eight resize handles with matching cursors (right-to-left sheets included), Escape drops the selection |
| 2026-11-02 | minor | Record macOS mixed CJK/Latin rendering validation, the actual fallback fonts and the unverified Calibri 10 case |
| 2026-11-01 | minor | Chart Design › Add Chart Element offers Data Table with/no legend keys and None; Format Chart Area has a Data Table section with visibility, legend keys, horizontal/vertical borders and outline. Both use engine commands. |
| 2026-11-01 | minor | Page Setup has a Page order choice (Down, then over, the default, or Over, then down) with a small picture of the order, also when Print Titles opens it on its Sheet tab; OK sets it with the margins in one undo step. Printing, PDF export, the print preview, Page Break Preview's page numbers and Page Layout view's headers and footers follow the order. The dialog is in German now too |
| 2026-11-01 | minor | Formulas › Error Checking › Trace Error (`formulas.traceError`): red arrows from the cell an error starts in to the selected cell, through the first reference showing the same error at each step, and blue arrows from that cell's own references, as measured in Excel; the command returns the source and the arrows |
| 2026-11-01 | minor | Trace arrows stay when the sheet is zoomed (View › Zoom, the status bar, Ctrl+wheel), as in Excel; every zoom used to remove them (#3097) |
| 2026-11-01 | minor | Assert shared baselines in the actual title layout and record manual visual-size validation of a compiled macOS build |
| 2026-10-31 | minor | Printing and PDF export draw the header and footer pictures (`&G`) an XLSX file brought, in their section and line (#1257). Page Layout view doesn't show them yet, and there is no Picture button on the Header & Footer tab |
| 2026-10-31 | minor | Esc in a File-page text field leaves the field and cancels editing; the next Esc returns to the sheet (#3035) |
| 2026-10-31 | minor | Recently Used lists the functions most recently entered in a formula from any source, kept with the preferences; the Insert Function dialog is titled as in Excel, its category list (Most Recently Used, All, each category) works, and its category column follows the widest name shown |
| 2026-10-31 | minor | Formulas › Function Library: Insert Function, the AutoSum split button and three columns of labelled small buttons with category colours; category menus end with Insert Function…; More Functions cascades; Home › Editing shares the AutoSum menu; MR key tip for Recently Used |
| 2026-10-31 | minor | CJK fallback text shares the Latin baseline in cells, editors and window titles; fixed row heights and clipping remain workbook-controlled |
| 2026-10-30 | minor | Checkbox cells print and export to PDF as boxes, as on screen: unchecked white with a grey outline, checked green with a white tick (#2972). They printed their value as TRUE or FALSE; other values in a checkbox cell still print as text |
| 2026-10-29 | minor | Formula pointing from the keyboard: Ctrl+arrow (⌘arrow) moves the pointed cell to the edge of its data and Ctrl+Shift+arrow (⌘⇧arrow) extends the pointed range there, as the same keys move and extend the selection, so typing `=COUNTIF(`, clicking the top of a column and pressing ⌘⇧↓ points at the whole column of data; the keys used to move or extend by one cell. A range reaching the sheet edge is written as whole columns or rows (`A:B`). The editor reads the modifiers of the arrow's own key event, so a keystroke pressed and released within one frame (a control client's `ui.key`, an automation tool) keeps its Shift and Ctrl |
| 2026-10-29 | minor | Insert Hyperlink opens with an existing link's address, display text and ScreenTip (#2876). An address-only edit preserves the cell's content and formula; Cancel leaves the link unchanged, and Undo restores the edit |
| 2026-10-27 | minor | Ctrl with the numpad's + inserts rows, columns or cells as Ctrl+Shift+= does, as in Excel; it did nothing because the numpad key arrives without Shift |
| 2026-10-25 | minor | AutoSum (Alt+=, Home › AutoSum) over a selected row puts its total to the right of the row, or in its last cell when that is empty, as in Excel; it wrote a one-cell total under each cell. A selection's empty last column takes each row's total and its empty last row each column's, with the block's total in the corner when both are empty |
| 2026-10-25 | minor | Paste Name lays out only the names in view, so a workbook with thousands of names opens it at once; the arrow keys still scroll the chosen name into view. Go To matches a `Sheet2!Name` reference and hides a workbook name behind the active sheet's own name in any case and script (`Größe` = `GRÖSSE`), as formulas do. The two Page Layout view rows are one; the 0.7 in side margin used when Align with Page Margins is off is marked unverified |
| 2026-10-24 | minor | Macro step editor: step list with breakpoints, drag to reorder and a command picker, an inspector with reference boxes, a debug bar and grid overlays |
| 2026-10-24 | minor | Automate › Macros group (Record Macro, Use Relative References, Run Macro), recording status in the status bar, Macros dialog with macros beside scripts, Record Macro dialog, Ctrl+Shift+letter macro shortcuts; View › Macros keytips open the dialogs |
| 2026-10-24 | minor | Ribbon catalog count 275 / 291 → 276 / 292 (View › Macros › Record Macro) |
| 2026-10-24 | minor | Go To lists the named ranges on every sheet, as Excel's does ("The Go to popup window shows named ranges on every worksheet in your workbook"): a name scoped to another sheet appears as `Sheet2!Name`, and hidden names, constants and formulas are left out. It keeps the references entered (newest first, ten at most), and a double-click on an entry goes there. The Reference box and `edit.goTo` take several names or references separated by commas (`Price, Type`, `B14:C22,F19:G30,H21:H29`) and select them all; `edit.goTo {list: true}` returns the list |
| 2026-10-24 | minor | Right-clicking the status bar opens a menu of its statistics, as in Excel ("If you want to customize the status bar, right-click it, and then click the options that you want"): Average, Count and Sum are on by default, and Numerical Count, Minimum and Maximum are new and off by default. The choice is a preference (`view.statusBar`), kept in `prefs.json` |
| 2026-10-24 | minor | Ctrl+Shift+U (Control+Shift+U on a Mac) expands or collapses the formula bar, as in Excel ("Expand or collapse the formula bar. Ctrl+Shift+U"), on the grid and in the cell editor or formula bar while editing. On Windows and Linux it used to underline the selection, as Ctrl+U does. The command is `view.expandFormulaBar` (`{on?}`, toggles without it) |
| 2026-10-24 | minor | Right-clicking a PivotTable's value, subtotal or grand total cell offers Show Details in the cell menu, as in Excel ("Right-click a field in the values area of the PivotTable, and then click Show Details"): it lists the cell's source records on a new sheet, as double-clicking the cell does (`pivot.showDetails`). Labels and headers of a current report don't offer it; in a report that is out of date every cell offers it, and choosing it asks for a refresh |
| 2026-10-24 | minor | Sheet tabs: the handle at the horizontal scrollbar's left edge shows the resize cursor, and dragging it moves the boundary, as in Excel ("Hover the mouse pointer at the edge of the scrollbar until you see the double-headed arrow"). Dragging it right gives the tabs more of the bar, until the scrollbar is 100 px wide (the scrollbar stays 100 px wide after the window is narrowed); dragging it left gives the scrollbar more, down to the New sheet button. Room the tabs don't fill stays empty, with New sheet after the last tab. Each open workbook keeps its own share; a workbook starts at the default (tabs up to 60%) |
| 2026-10-24 | minor | Outline Settings (Data ▸ Outline ▸ Settings, `data.outlineSettings`): clearing Summary rows below detail or Summary columns to right of detail puts the − / + buttons on the line above or left of each group, and Hide Detail, Show Detail and the level buttons mark that line collapsed. Changing a direction moves the marks of collapsed groups. Read and written as `outlinePr summaryBelow` / `summaryRight` |
| 2026-10-23 | minor | F3, Formulas › Use in Formula › Paste Names… and Alt+M, S, P open the Paste Name dialog (F3 only when the workbook has names). It lists the workbook's names and the active sheet's own in alphabetical order, hidden names left out; OK or a double-click puts the selected name at the caret of the formula being edited, in place of selected text, or starts `=Name` in the active cell (`formulas.pasteName` `{name}`), and Paste List writes each name and the text of what it refers to in two columns from the active cell (`{list: true}`). While a dialog is open over the edit, the cell editor takes no keys, and Cancel leaves the selected text selected. The Use in Formula menu lists the same names and inserts at the caret too (`formulas.useInFormula`); it used to list hidden names and other sheets' names, the menu added the name at the end of the text, and the command replaced the text being edited |
| 2026-10-23 | minor | Conditional Formatting ▸ New Rule, formula: clicking a cell on the grid writes its absolute reference at the formula box's caret (`=$B$2`, an empty box starts with `=`), a drag writes a range (`$B$2:$C$4`) and a second click replaces the reference just written, as in Excel ("Selecting cells on the worksheet inserts absolute cell references"). The selection the rule applies to doesn't move, and the box keeps the keyboard. After an operand (`=A1>5`) the click does nothing (#2348) |
| 2026-10-23 | minor | Frozen panes: Page Up, Ctrl+Up and Shift variants that move from the scrolled rows into the frozen ones bring the scrolled rows back to the top, so the rows in between are seen again (Page Up from far down used to end on row 1 with the view still a page down); Ctrl+Left and Alt+Page Up do the same for frozen columns. Other ways of selecting a frozen cell (click, Find, Go To, Undo, formula pointing) leave the view where it is |
| 2026-10-23 | minor | After a left-drag of the fill handle an Auto Fill Options button sits below the filled cells; its menu redoes the fill as Copy Cells, Fill Series, Fill Formatting Only or Fill Without Formatting (undoes the drag's fill, then `edit.autoFill` in that mode). It goes away when the workbook changes or the selection moves (#1403) |
| 2026-10-24 | minor | When the fill starts from a date, the right-drag fill menu and the Auto Fill Options button also offer Fill Days, Fill Weekdays (Saturday and Sunday skipped), Fill Months and Fill Years (`edit.autoFill` with `mode` set to `days`, `weekdays`, `months` or `years`). A lone date steps by one unit; two or more dates step by the difference between the first two in that unit, or one unit when they fall in the same one. Fill Months and Fill Years keep the day of the month, clamped to the month's last day. Every fill by months or years (these two, a drag of dates a month apart, and Series by Month or Year) keeps the time of day of a date with a time, which used to be dropped |
| 2026-10-22 | minor | Show Outline Symbols (`view.showOutlineSymbols`, Ctrl+8): a sheet can hide the outline's level buttons and brackets while keeping its outline, as Excel saves with `showOutlineSymbols="0"` (read and written); the grid then gives the bands no room |
| 2026-10-22 | minor | A number in a repeat-fill format (`*`, as in the Accounting format) that is too wide for its column shows #### like any other number, instead of the fill rebuilding the value so its leading digits were cut off (2,509.00 CHF drawn as "509.00 CHF") |
| 2026-10-22 | minor | View › New Window and Arrange All on the View ribbon; Arrange All tiles, stacks or cascades the native windows; two windows on one workbook keep their own sheet without copying the workbook; a dialog opened in one window stays there when a command run from it switches windows |
| 2026-10-22 | minor | One native window per workbook window on the desktop: per-window drafts, dialogs and ribbons; menu bar commands go to the focused window; closing one of several windows on a workbook doesn't ask; Quit asks in each unsaved workbook's window; the last window closed quits (Windows, Linux) or leaves macOS running |
| 2026-10-22 | minor | New Window opens a second window on the same workbook instead of a copy that saved over the original; windows keep their own selection, sheet and scroll; titles Name:1 / Name:2; Switch Windows, Hide and Unhide work by window; File › Close closes one window of several without asking |
| 2026-10-22 | minor | New workbook no longer loses the first one: the cell being typed is entered into its own workbook before any File or window command (an entry the workbook refuses stays open and the command doesn't run; an untouched F2 draft changes nothing), the editor is tied to its workbook, View › Switch Windows and the macOS Window menu list the open workbooks, and the macOS Quit item asks about unsaved workbooks like the close button |
| 2026-10-21 | minor | Background error checking, first part (#1994): a constant whose text would be a number if typed (signs, thousands, currency, percent, exponent, parenthesised negative) gets Excel's green corner triangle; the active cell then shows a warning button whose menu names the problem and offers Convert to Number for the selection (`formulas.convertToNumber`). Dates, times and fractions kept as text and formula results are not flagged, as in Excel |
| 2026-10-21 | minor | Paste Special laid out as Excel's: Paste and Operation options each in two columns inside a frame, Skip blanks and Transpose side by side, Paste Link as a button that pastes references at once; labels translated (the generic form didn't translate them) and the window no longer runs past the screen |
| 2026-10-21 | minor | Form dialogs (conditional-format quick rules, New Name, Remove Duplicates, Text to Columns and every other `Dialog::form`) fit their content: OK and Cancel sit in a row under the last field instead of a right-to-left layout that took the screen's whole height and left the buttons floating halfway down |
| 2026-10-20 | minor | Esc and Enter close a message over the cell editor, such as a data validation alert, and the entry stays open to fix, with the keyboard back in it. Before, the editor took them (the first Esc cancelled the edit behind the alert and only the second closed it), and after the message typing went nowhere until the cell was clicked |
| 2026-10-19 | minor | Ctrl+Enter (`range.fill`) gives each cell what typing the input there gives: a General cell gets the automatic number format (`5%`, `$5`, `3/4/2026`, `=TODAY()`) even when it already held a value, and a cell with its own format, a formatted row or column, or Text keeps it. Cells that held a value used to keep General (`5%` showed 0.05), and empty cells took the active cell's format |
| 2026-10-19 | trivial | While a mouse button is held (a click or a drag selecting cells) the selection outline is drawn on its cells at once instead of gliding after the pointer, which read as lag; keyboard moves still glide |
| 2026-10-18 | minor | Keytip letters typed with left Alt held continue the sequence (Alt+H, O, A / Alt+H, O, I ran nothing before: Alt+letter cancelled keytips); other Alt combinations, AltGr and macOS Option are unchanged (#1846) |
| 2026-10-14 | minor | Punctuation shortcuts follow the character the keyboard layout types, digits keep their position: on a Croatian or German keyboard Ctrl+Shift+, (`;`) inserts the date instead of decreasing the font size, Ctrl+Shift+. (`:`) the time, Ctrl++ opens Insert, Ctrl+' copies the formula above, and Ctrl+Shift+0 (`=`) unhides columns instead of opening Insert |
| 2026-10-17 | minor | A Ctrl+Alt+letter key that types a character (a user-defined Windows hotkey such as Ctrl+Alt+A for `ä`) types it instead of running the Ctrl+letter shortcut, e.g. Select All (#1530) |
| 2026-10-16 | minor | Right-drag on the fill handle opens the fill menu on release: Copy Cells, Fill Series, Fill Formatting Only, Fill Without Formatting, Series…; Esc cancels the drag or closes the menu without filling |
| 2026-10-16 | minor | With the active cell in a Table whose header row is scrolled out of view, the column headings show the header names and their filter buttons in place of the letters (#1423) |
| 2026-10-16 | minor | Custom Sort dialog: Sort by columns are a dropdown of the header names (Column A, B… without headers), Order follows the data (A to Z or Smallest to Largest), levels can be added, deleted, copied and reordered, the window moves and resizes, the grid selection follows "My list has headers" and is restored on close |
| 2026-10-16 | minor | Ctrl+6 hides every object (charts, pictures, shapes, slicers) and shows them again; hidden objects are not drawn, take no clicks and drop their selection, and the setting is saved with the workbook (`workbookPr showObjects`) |
| 2026-10-16 | minor | Ctrl+Shift+A (Control+Shift+A on a Mac) after a function name, or after its `(`, inserts the argument names and the closing parenthesis, as in Excel; one Undo in the editor takes them back |
| 2026-10-16 | minor | Advanced Filter ribbon dialog, optional criteria for unique-only extraction (#1622); safe copy-to output (#1031) |
| 2026-10-16 | minor | Remove Duplicates shows an editable Range field initialized from the selection and passes it to the engine on OK (#1388). Live range-picking outside the dialog remains unsupported |
| 2026-10-16 | minor | Web printing registers one-shot `afterprint` cleanup before opening the dialog; missing content windows and setup, listener or print failures also release the hidden iframe and PDF blob URL (#1054) |
| 2026-10-16 | minor | The shared UI clock delegates to the core Unix-millisecond clock, which reads Date.now() on wasm, instead of returning zero there (#1026). Native clock contract tested; browser timing remains unverified |
| 2026-10-16 | trivial | Web: preferences (theme, interface size, language, editing options…) are kept in the browser's `localStorage` between visits, as the desktop app keeps `ui.json` and `prefs.json`; before, a reload brought back light mode and the defaults (#1562) |
| 2026-10-15 | minor | File › Options › Formulas: Maximum Iterations (1 to 32767) and Maximum Change (0 or more) under Enable iterative calculation, disabled while it is off; invalid entries are refused with a message |
| 2026-10-15 | minor | Number-format named colors use their RGB values; indexed `[Color1]`–`[Color56]` resolve through the shared legacy palette in grid and PDF (#1452) |
| 2026-10-14 | minor | Spill-child formula bar uses the anchor formula with disabled theme text and blocks formula-bar edit entry; selection and recalculation restore ordinary behavior |
| 2026-10-14 | minor | PivotTable source-field list fills the pane width so its scrollbar stays at the list's right edge |
| 2026-10-14 | minor | Alt, H, B border keytips apply the preset each letter names in Excel's Borders menu (they all drew a bottom border, so H,B,N No Border added one): keytips.json entries take optional `params`; H,B,M opens Format Cells on the Border tab; Erase Border, Line Color and Line Style stay reserved |
| 2026-10-13 | minor | Dragging a sheet tab with Ctrl held (Cmd or Option on macOS) drops a copy of the sheet where the tab is released, with the copy cursor (#971) |
| 2026-10-13 | trivial | More Colors… and Recent Colors (#928) |
| 2026-10-13 | minor | Grid drags keep their own cursor over selection borders, fill handles and outside the grid; hover resumes on release (#936) |
| 2026-10-13 | minor | AutoFill month patterns retain the workbook's date system, preventing shifted dates in 1904 workbooks when filling forward or backward |
| 2026-10-13 | minor | Sheet tab bar: the tab strip shrinks to its tabs, up to 60% of the bar, so New sheet (+) sits right after the last tab and the horizontal scrollbar takes the rest (part of #943) |
| 2026-10-13 | minor | Horizontal scrollbar in the sheet tab bar: drag, track click pages, frozen columns excluded from the page (#840) |
| 2026-10-13 | minor | Formula-entry Command/Ctrl-click adds arguments and Shift-click extends references; ordinary replacement and dragging retain their behavior. Readiness estimates unchanged. |
| 2026-10-12 | minor | Next/previous sheet navigation no longer activates hidden worksheets at either workbook boundary; command tests cover Hidden, VeryHidden and selection retention |
| 2026-10-12 | minor | The File view's recent list tells when each workbook was last changed, read off the UI thread |
| 2026-10-12 | minor | Ctrl+wheel zoom steps along a ladder of percentages about 20% apart that never skips 100%, gliding to each step with animations on, so a notch out undoes a notch in (it drifted: 100 → 122 → 101); Excel steps 15 points, see decisions.md |
| 2026-10-12 | minor | Page Layout view: left/right/top/bottom margins are dragged on the rulers (#792) |
| 2026-10-12 | minor | Alt+Down opens the active filter header's existing popup, with validation priority and mirrored anchoring on right-to-left sheets (part of #441) |
| 2026-11-03 | minor | A picture on the system clipboard (a screenshot, an image copied in a browser or an image editor) pastes with Cmd/Ctrl+V, the ribbon's Paste and the Paste menu items as a floating picture whose top-left corner is the active cell, as Excel does; text on the clipboard still wins. Desktop only: the web build's paste receives clipboard text alone. Oversized or malformed pictures are refused with a message (#699, #3018, #3182) |
| 2026-10-12 | minor | Paste from the ribbon (button and options menu), the cell and header context menus and the macOS menu bar's Edit menu pastes what is on the system clipboard, as Cmd/Ctrl+V does, instead of only GridCraft's own copy (the web build, which can't read the clipboard on request, still pastes GridCraft's copy). Copy and Cut by keytip (H,C / H,X) publish to the system clipboard like the ribbon buttons. After a control-channel or MCP copy, which leaves the system clipboard alone, Paste pastes that copy until other text is copied. Once a cut has been pasted, Paste (ribbon, menus or Cmd/Ctrl+V) doesn't paste the cut's clipboard text again over the moved cells (Excel pastes a cut once), and the Paste keytip (H,V,P) pastes the system clipboard like the button. Regression test for the Paste button click freeze in 0.5.0 (#273, fixed by #272); the Paste button gets an accessible "Paste" name for screen readers |
| 2026-10-11 | minor | Ribbon: scroll arrows on a tab wider than the window, Formulas › AutoSum as a split button with its function menu, View › Show in two columns so Headings is no longer cut off |
| 2026-10-11 | minor | Theme tokens for icon, reference, on-accent and sheet-control colours; WCAG 2 contrast test over both themes (dark danger red and selected header text adjusted) |
| 2026-10-11 | minor | AutoFit accounts for table and ordinary filter dropdowns, including low zoom; header text excludes the button area |
| 2026-10-11 | minor | Outline band for grouped rows and columns, Show / Hide Detail on the Data tab, numpad navigation keys in shortcuts (#373) |
| 2026-10-11 | minor | Shift+Space / Ctrl+Space no longer start an edit; Control+Space selects the column on Mac (#338) |
| 2026-10-11 | minor | Selected whole columns can be reordered by dragging their headers to an insertion point |
| 2026-10-11 | minor | Page Layout view with rulers and in-place headers and footers (#329) |
| 2026-10-11 | minor | Forecast Sheet dialog (#322) |
| 2026-10-11 | minor | Delete and Backspace now remove the selected chart, picture or shape (#213) |
| 2026-10-10 | minor | Keep formula helpers inside the worksheet when scrolling (#200) |
| 2026-10-11 | trivial | Theme: title-bar light/dark switch, File › Display theme, system appearance on first run (#194, #239) |
| 2026-10-11 | minor | Keyboard shortcut audit against Microsoft's Windows and Mac lists; missing shortcuts for existing features added (#110) |
| 2026-10-11 | minor | File tab Backstage view and File › Options (#174) |
| 2026-10-11 | minor | Selection outline glide and the Animations setting |
| 2026-10-11 | major | Sequential Alt keytips: full-tab table (364 sequences), badges on every control, dropdowns open for typing/arrow editing, colour-palette arrows, real-Excel corrections (issues #33, #49) |
| 2026-10-10 | minor | Chart resize bug (#190) |
| 2026-10-10 | major | Created: chrome, grid, keyboard, dialogs, accessibility; key tips, Page Layout view and accessibility tree flagged |

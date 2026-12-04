# Chart parity

> **Last reviewed:** 2026-10-18 · **Last updated:** 2026-11-23 · **Change:** minor (Pareto charts: sorted columns and a cumulative percentage line on a fixed 0–100% axis; earlier: per-point formats, Invert if Negative and vary colors kept on save and drawn; earlier: combo series drawn and saved by their own kind; earlier: error bars kept on open and save, drawn, and added through `chart.addElement`; earlier: a selected chart outlines its series names, category labels and values in Excel's colours, and dragging a corner of the values outline changes the plotted block, #4389, #4390; earlier: chart-data-table keys pass the series index to the shared combo plot-kind rule, restoring compilation after #1150; earlier: doughnut charts: every series is a concentric ring, the first series innermost; hole size and first slice angle kept; rotated slices cover their own sweep; legend names categories; earlier: charts resize from eight handles, chart data tables, legend keys and borders, native XLSX round-trip and print/PDF; earlier: selected chart source outlines stay beneath floating objects) · **Target:** Microsoft Excel (Microsoft 365), Excel for Mac 16.113.4
> **Last reviewed:** 2026-10-18 · **Last updated:** 2026-11-16 · **Change:** minor (an unedited embedded chart keeps its original XML on save (#1668); chart-data-table keys pass the series index to the shared combo plot-kind rule, restoring compilation after #1150; earlier: a selected chart outlines its series names, category labels and values in Excel's colours, and dragging a corner of the values outline changes the plotted block, #4389, #4390; earlier: combo series drawn and saved by their own kind; earlier: chart-data-table keys pass the series index to the shared combo plot-kind rule, restoring compilation after #1150; earlier: doughnut charts: every series is a concentric ring, the first series innermost; hole size and first slice angle kept; rotated slices cover their own sweep; legend names categories; earlier: charts resize from eight handles, chart data tables, legend keys and borders, native XLSX round-trip and print/PDF; earlier: selected chart source outlines stay beneath floating objects) · **Target:** Microsoft Excel (Microsoft 365), Excel for Mac 16.113.4

Excel's chart types and chart elements against GridCraft. Part of
[target-app-parity.md](target-app-parity.md). **Breadth ~50%, ready ~30%, 40–60 h** (estimated).

Sources: `crates/model/src/features.rs` (`ChartKind`, `Chart`, `Series`), `crates/chart/src`
(layout and rendering), `crates/xlsx/src/chart.rs` (DrawingML chart parts), merged PRs #62, #116,
#158 and #161, and issues #1819 and #190. Behaviour checked against Microsoft's
[Pareto](https://support.microsoft.com/en-us/excel/create-a-pareto-chart) and
[pie/doughnut](https://support.microsoft.com/en-us/excel/add-a-pie-chart) support pages.

## Chart types

| Excel type | Excel subtypes | GridCraft | Notes |
|---|---|---|---|
| 2026-11-11 | minor | G0295: radar value axes scale like Excel: the axis includes 0 and ends on the first step at or past the data maximum (no headroom), with the smallest 1-2-5 step whose rings are at least 1.1 ring-label heights apart; the chart's fixed minimum, maximum and major unit (`c:valAx/c:scaling`, `c:majorUnit`) are honoured. No readiness score change. |
| Column | clustered, stacked, 100% stacked, 3-D clustered/stacked/100%, 3-D column | 3 of 7, + 4 3-D opened, drawn and saved | 3-D kept on open/save (`c:bar3DChart`, view angles, gap depth, group and per-series shape, series axis) and drawn as shaded boxes on a floor and walls; oblique projection, so perspective and `hPercent` are approximate; cylinder, cone and pyramid shapes drawn, the group shape (`c:bar3DChart/c:shape`) or a series' own (`c:ser/c:shape`) when it has one (per-series shape drawn); 3-D not yet in Insert ▸ Chart |
| Bar | clustered, stacked, 100%, 3-D ×3 | 3 of 6, + 3 3-D opened, drawn and saved | 3-D drawn and kept as for Column; not yet in Insert ▸ Chart |
| Line | line, stacked, 100% stacked, with markers ×3, 3-D line | 5 of 7 (line, with markers, stacked, 100% stacked, 100% stacked with markers), + 3-D line opened, drawn and saved | no stacked with markers; 100% stacked drawn as shares of each category's total and kept as `percentStacked` in XLSX; smoothed lines landed (#62); 3-D line kept (`c:line3DChart` with its series axis) and drawn as ribbons, one row per series |
| Pie | pie, 3-D pie, pie of pie, bar of pie, doughnut | 4 of 5 (pie, pie of pie, bar of pie, doughnut), + 3-D pie opened, drawn and saved | 3-D pie kept (`c:pie3DChart`, view angles) and drawn as a tilted ellipse with a side band, exploded slices pulled out; pie of pie and bar of pie draw the second plot, combined slice and series lines, and keep gap width, split (auto, position, value, percent, custom) and second plot size on XLSX round-trip; exploded slices (series and single-slice `c:explosion`) are kept on open and save and drawn pulled out, the pie shrinking so they fit (doughnut: outer ring); doughnut draws every series as a concentric ring, first series innermost; its legend names categories, matching Excel's default vary-by-category colours |
| Area | area, stacked, 100%, 3-D ×3 | 3 of 6, + 3 3-D opened, drawn and saved | 3-D kept (`c:area3DChart`, series axis for standard grouping) and drawn as extruded slabs; not yet in Insert ▸ Chart; 100% stacked drawn as shares of each category's total and kept as `percentStacked` in XLSX |
| X Y (scatter) | markers, smooth lines (±markers), straight lines (±markers) | 2 of 5 | no smooth lines |
| Bubble | bubble, 3-D bubble | 1 of 2 | |
| Stock | high-low-close, open-high-low-close, volume-HLC, volume-OHLC | 1 kind | |
| Surface | 3-D surface, wireframe, contour, wireframe contour | 4 of 4 | read and written as `c:surface3DChart` / `c:surfaceChart` with series axis and view; contour bands and legend follow the value axis' major unit; the 3-D view is drawn at Excel's default angles (a file's own rotation is written back as the default) with one colour per cell, not split at band edges |
| Radar | radar, with markers, filled | 3 of 3 | Filled radar opens, draws each series as a filled shape and saves as `radarStyle val="filled"`; radar with markers (no series `c:marker`) draws a marker on every point and saves without `c:marker`; a plain radar (`symbol none` on every series) draws lines only and saves with `symbol none`; the value axis picks its automatic scale like Excel (no headroom past the data maximum, the smallest 1-2-5 step whose rings are at least 1.1 label heights apart) and honours Format Axis bounds and major unit |
| Treemap, Sunburst | 1 each | 2 of 2 | |
| Histogram, Pareto | 2 | 2 of 2 | Pareto groups equal categories and sums them, sorts descending, and bins numeric-only data like a histogram |
| Box & Whisker | 1 | 1 of 1 | exclusive (default) and inclusive quartiles per series; XLSX round-trip; `chart.set {quartiles}` changes all series |
| Waterfall, Funnel | 2 | 2 of 2 | kinds survive XLSX round-trip (PR #161) |
| Filled map | 1 | 0 | needs geographic boundary data (licensing decision) |
| Combo | custom combinations, secondary axis | yes: each series drawn as its own kind (column, stacked column, line, line with markers, 100% stacked line with or without markers, area; bars stand upright as columns, pies, doughnuts, bubbles and chartex kinds are clustered columns, scatter series lines with markers, scatter-with-lines and radar series lines), secondary axis | |
| **Total** | ~60 subtypes | **33 (~55%)**, + 12 3-D subtypes opened, drawn and saved | usage-weighted breadth higher (~65%): column, bar, line, pie and scatter dominate |

## Chart elements and formatting

| Element | Excel | GridCraft |
|---|---|---|
| Move and resize the chart object | yes | yes (eight handles, each moving only its own edges; Format Chart Area Size fields) (#190) |
| Selected chart source-data outline | visible on uncovered cells, beneath floating objects | painted above cells and below charts, shapes, pictures and slicers; retains pane clipping and right-to-left cell geometry (#2861); series names red, category labels purple, values one blue block (#4390); series that are not one block keep a blue outline per series |
| Drag the source-data outline to change the chart's data | corner handles on the outline resize the plotted range | the values outline's four corners show resize cursors; a drag previews the block and the release runs `chart.setValuesRange` as one undo step: series keep their formatting, a wider block adds series and a narrower one drops them, aligned names and category labels follow; Esc cancels (#4389). Moving the block by its edge and dragging the name or category outlines are not done |
| Chart title, axis titles | text, linked to cells, full formatting | text only |
| Legend | position, overlay, formatting, per-entry delete | position only |
| Data labels | value, category, series, percentage, from cells, callouts, position | one on/off flag |
| Gridlines | major/minor per axis, formatting | one on/off flag |
| Axis options | min/max/units, log scale, reverse order, crossing point, display units, date axis, number format | reverse order ("Categories/Values in reverse order", `c:orientation maxMin`) kept on open and save for value and category (`c:catAx`/`c:dateAx`, also `.xls` CatSerRange) axes and drawn mirrored on 2-D column, bar, line, area, combo, scatter, bubble and stock charts, the crossing axis moving with it as Excel; display units (built-in and custom, with their label) and crossing points (automatic, minimum, maximum, a value or category) read, written and drawn: labels divided by the unit, axes and their labels moved to where they cross, columns and bars grow from the category axis; automatic value-axis bounds of column, bar, area and line charts follow Excel's rule (0 left off when every value is at least 5/6 of the largest, the axis then starting half the data range below the smallest, scaled on stacked positions, bars drawn from the axis bound), though steps allow at most 8 intervals (95..100 gets 92-102 by 2, Excel 92-101 by 1); date axis (`c:dateAx`: auto, base/major/minor time units, major/minor units, bounds) read and written, not yet drawn as a time scale; others **missing**; category axis label and tick-mark intervals (`c:tickLblSkip`, `c:tickMarkSkip`) kept on open and save, every n-th category label drawn |
| Multi-level category axis (a category range two or more columns wide beside the values: year beside month) | the outer levels grouped under the labels with separators | read (`multiLvlStrRef`), drawn (rows under the labels; columns beside them in bar charts; up to three outer levels), written back with Excel's level caches |
| Doughnut hole size, first slice angle | 10–90% hole (Excel default 75%), 0–359° first slice | Format Chart pane sliders; read from and written to `c:holeSize` / `c:firstSliceAng`; documents saved before the setting existed keep their old 50% hole |
| Secondary axis | any series | any combo series; a one-kind chart's secondary series keep their axis in XLSX |
| Trendlines | linear, exponential, logarithmic, polynomial, power, moving average, equation and R² | all six types, several per series, name, forward/backward forecast, set intercept, equation and R² label, line colour/width/dash; read, written and drawn on 2-D column, bar, line, area, scatter and bubble series; `chart.addElement` `trendline` adds/removes them. No Format Trendline pane, label number format kept through a save, label position not kept |
| Error bars | fixed, %, standard deviation/error, custom | fixed value, percentage, standard deviation (centred on the series mean, as Excel draws it), standard error (sample deviation / √n at each point) and custom plus/minus references or arrays; X and Y, plus/minus/both, cap or no cap, line colour/width/dash; read and written as `c:errBars`, drawn on 2-D column, bar, line, area (stacked too), scatter and bubble series, the value axis grows to hold them; `chart.addElement` `errorBars` adds, replaces and removes them. No Format Error Bars pane; 100% stacked series keep theirs in the file but don't draw them |
| Series line width (line, scatter with lines, radar) | any width, default set by the chart style | read from and written to `c:ser/c:spPr/a:ln@w`; drawn at it (0.25–20 pt), else at the style's default (1.5 pt in styles 1–8 and 49+, 2.5 pt in 9–24 and 33–48, 3.5 pt in 25–32); a series without a width is saved at 2.25 pt |
| Up/down bars, high-low lines, drop lines, series lines | yes | up/down bars of a line chart's primary group (`c:upDownBars`: gap width, fill, fill opacity, outline, inner shadow) read, written back and drawn behind the lines from the first to the last line series (default near-white up and dark grey down bars), a stock chart's up/down bars also kept and giving its open-close boxes their look; drop lines (line and area) and high-low lines (line and stock) with their colour, width and dash (`c:dropLines`, `c:hiLowLines`) read, written back and drawn over the bars, under the lines (default thin dark line); a stock chart without high-low lines is saved and drawn without them; no Format pane; series lines and 3-D drop lines **missing** |
| Data table under the chart | yes | **missing** |
| Per-series / per-point fill, line, marker, effects | Format pane for every element | series colour; per point (`c:dPt`): solid fill, line colour (bar or slice border, the segment ending at the point on a line), marker shape, size, fill and line, pie explosion, the point's own Invert if Negative; Invert if Negative per series with the c14 inverted fill; vary colors by point. Read, written in schema order and drawn on 2-D column, bar, line, pie, doughnut, scatter and bubble charts; `chart.formatSelection` / `chart.shapeFill` with `point` (Format Data Point), `invertIfNegative`, `invertColor`, `varyColors`. No Format pane UI; gradient, pattern and picture fills, effects, 3-D and per-point labels are not kept; radar and area points are kept in the file but not drawn; a smoothed line keeps the series colour. Format Chart pane covers chart-level options |
| Data table under the chart | yes | yes for column, bar, line, area and compatible combo charts: live formatted values, blank cells, grouped category headers, optional legend keys, horizontal/vertical borders and outline; native `c:dTable` XLSX round-trip; shared UI/print/PDF rendering |
| Chart styles and colour palettes | ~16 styles × colour sets | style number stored, own palettes |
| Chart sheets | yes | **kept, not editable**: not shown, and written back unchanged in their place on save (#727); whole-workbook print and PDF export print each visible one as a page; left out when a sheet they plot is deleted or renamed. No F11 / Move Chart > New sheet |
| Chart templates (`.crtx`) | yes | **missing** |
| Recommended Charts | yes | dialog with recommendations from the data's shape (own heuristic) and an All Charts list, live previews (#215) |
| Switch Row/Column, Select Data | yes | yes (Switch on charts read from files landed in #116) |
| Recommended Charts | yes | partial (Insert ▸ Recommended) |
| Switch Row/Column, Select Data | yes | yes (Switch on charts read from files landed in #116); Select Data dialog: data range, remove series, Horizontal (Category) Axis Labels (#287), both reference boxes that take a range selected on the grid (#3236). "Show data in hidden rows and columns" (hidden cells are left out by default). No series add/edit or empty cell options |
| Sparklines (line, column, win/loss, markers, axis) | yes | line, column, win/loss; High / Low / First / Last / Negative points and marker colours, horizontal axis, empty cells as gap / zero / span, Individual / Group / Custom axis limits, right-to-left and line weight drawn on screen and in print (date axis not yet) |
| PivotCharts | yes | Insert ▸ PivotChart (`insert.pivotChart`): bound to a PivotTable's report, rebuilt on refresh and layout changes, `c:pivotSource` round trip; no field buttons, innermost category level only. Opened from a file, a series whose referenced cells don't hold its cached points (Excel often points them at the PivotTable's corner cell, or takes in the grand total row) plots the cached points until the PivotTable is refreshed. A multi-level category block is compared by its innermost column (or row): when that holds the cache, the reference is kept and only the innermost level is drawn, one label per point; otherwise the innermost level is plotted from the cache; data labels and the value axis use the cache's number format, which is kept through a save |
| Animation on data change | yes (Windows) | no |

Data tables are controlled by `chart.addElement {element: "dataTable", on: true,
 dataTableKeys: true}` or `chart.set {dataTable: true}`. `chart.set` also accepts
`dataTableKeys`, `dataTableHorizontalBorder`, `dataTableVerticalBorder` and `dataTableOutline`.
Changing to an unsupported chart kind removes the table (Undo restores it). The chart legend
is independent. Bar charts keep their vertical category axis; other supported charts use the
table headers instead of repeating category-axis labels. Category headers wider than their
column wrap at spaces onto up to five lines, centred in a taller header row (one line again
when the table would not fit); other labels and values that exceed a cell's width are shortened
with an ellipsis. Tables are bounded to 128 categories, 32 series and 60% of the available
chart height; if they cannot fit, a “Data table needs more
space” notice replaces the table. Enlarge the chart or reduce its source range. Table-specific
font/fill styling and exact Excel layout fidelity are not implemented; Excel-side verification
has not been performed.

Format reference: [Microsoft's DrawingML data table documentation](https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.drawing.charts.datatable?view=openxml-3.0.1).

Analysis ToolPak Chart Output creates embedded charts for Histogram (including Pareto and cumulative percentage), Moving Average and Exponential Smoothing, and Regression Residual Plots and Line Fit Plots (one XY scatter per X variable) and the Normal Probability Plot; report and charts share one Undo step.

## XLSX round-trip

Charts are read from and written to DrawingML chart parts. A chart that was not edited keeps its
original chart part on save, with its style, colour and user-shape parts (#1668): everything the
model doesn't hold (axis scaling, label options, error bars, per-point formats, text boxes in the
chart) survives. Moving or resizing a chart is not an edit. The original part is not used, and
the chart is written from the model as before, when the chart was edited (title, series, kind,
legend…), when a sheet its formulas name was renamed or deleted (including references the model
doesn't hold, such as a title taken from a cell), or after a row or column insert that moved its
series. Then only the fields the model holds survive. Not kept: histogram, waterfall and other
chartex charts (their data goes through `_xlchart` defined names GridCraft renumbers on save),
and charts GridCraft can't read. The kept part's cached series values (`c:numCache`) are not
refreshed when cells change (#1677). That is the main reason charts are **~30% ready**: a user who
edits a chart from an Excel workbook still gets a simpler chart back (#1675).

Series data, categories and names may refer to defined names, as dynamic (OFFSET) ranges do:
Excel writes a workbook-scoped name as `[0]!Name` in `<c:f>`. GridCraft reads it as the bare
name and writes it back with `[0]!`; a sheet-scoped name is written `Sheet!Name`. Excel needs the
qualifier: with a bare name in `<c:f>` it draws the whole chart blank, without a repair prompt
(observed in Excel for Windows, Microsoft 365). External books (`[1]Sheet1!…`) are kept as they
are (#1686). A series through a name is saved with the cache Excel writes for the plain
reference when the name stands for cells without calculating (a reference, a name of a name,
`OFFSET` with literal arguments); a name that needs calculating (`OFFSET(…,COUNT(…),…)`) gets no
cache, and Excel recalculates it on open (#1690). A `numCache` carries the first source cell's
number format (`m/d/yyyy`, `0.00`), and all-number (date) categories are `numRef`/`numCache` (#1689).

Chart-space settings kept on save: rounded chart-area corners (`c:roundedCorners`; an absent element
means rounded, as Excel re-saves it), the editing language (`c:lang`) and `c:date1904` from the
workbook's date system. Rounded corners are not drawn yet.

### Point formats: how Excel draws them

Observed in Excel 365 on synthetic charts built through COM (exported pictures sampled per point):

- A negative bar with Invert if Negative is white with a dark outline when the series fill is
  automatic, whatever the c14 inverted colour says. With a series fill of its own it takes the
  inverted colour (Excel writes white when none was picked). The inversion also beats a point's own
  fill, unless the point turns Invert if Negative off. GridCraft's outline grey is its own.
- Vary colors by point colours each point from the palette for pie and doughnut charts (on when
  the file leaves `varyColors` out), and for a chart whose only series is a bar, line, scatter,
  bubble or radar series. With two or more series in the chart (also when a combo's group has a
  single series), and for area charts, Excel keeps the setting in the file but draws one colour per
  series. A series fill of its own wins over it.
- On a line, a point's line colour is the segment that ends at that point, and outlines its
  marker. Vary colors colours each segment and marker the same way.
- The legend of a single-series chart lists its points (one entry per category) when vary colors is
  on or any point has a format of its own.
- Point formats are positional (`c:idx`): like Excel, GridCraft doesn't move them when rows are
  inserted, and Select Data or Switch Row/Column, which rebuild the series, drop them. A combo
  chart keeps vary colors on its first group only, the one it is read from.

Each series is drawn and saved as the kind `Chart::series_kind` gives it: in a combo chart its
own kind (by default the first a column and the rest lines), elsewhere the chart's kind, with a
line's own markers or a scatter's own lines kept. A combo chart is drawn on category axes: its
bars as columns, its pies, doughnuts, bubbles and chartex kinds (histogram, waterfall, funnel,
treemap, sunburst, box & whisker) as clustered columns, its scatter and radar series as lines (a
markers-only scatter with markers). In
a combo chart the series of one type on one pair of axes share the first one's grouping, as Excel
keeps them: a stacked column after a clustered one is drawn clustered, and a stacked line after
an unstacked one unstacked. Changing the chart type (to any type but a combo) applies it to every
series, dropping their own kinds; setting the type a chart already has keeps them.

The XLSX writer writes one chart group per type on each pair of axes, with axes of the kind those
groups need (category axes for a combo; category, horizontal-bar or value axes otherwise), a secondary pair whenever a series is on it, and a stock group only for 3
or 4 series. A pie or doughnut chart has no axes, so its series are one group whatever their
secondary flags. A chart without series is written with one empty group of its kind, so it
reopens as that kind (an empty combo as clustered columns, an empty stock chart as a line chart)
rather than vanishing; chartex charts (histogram, waterfall and the rest) without series are
still not kept. The reader takes the primary axes from the value axis on the left or bottom, and
orders series by `c:order`, then sets the chart's kind and each series' own kind with
`Chart::set_drawn_kinds`, the rule any reader of per-series kinds shares. A combo whose series all draw as one type reopens as a chart of
that type (it draws the same).

Known gaps: a one-kind bar chart's secondary series get secondary axes in XLSX, which the
renderer does not yet draw for horizontal charts; a stock series in a combo
beside stacked lines is saved in the stacked line group but drawn unstacked; a stock series
beside columns (other than a 3- or 4-series stock group) is saved as a line and reopens as one;
a per-series line or scatter kind left in an older GridCraft JSON workbook by a type change is
honoured (markers gained or lines lost) rather than migrated, since it can't be told from a
file's own per-series kind; the Forecast Sheet's
column chart draws and saves its forecast series as columns, not lines.

## Work (40–60 h)

1. Preserve unmodelled chart XML on round-trip: the original part is kept for unedited charts (#1668); patch only edited fields (#1675) and move references the model doesn't hold (#1676): 4–8 h.
2. Axis options, label options, gridlines per axis, legend formatting: 10–15 h.
3. Format Trendline and Format Error Bars panes (trendlines and error bars landed): 3–4 h.
4. Per-element Format pane parity, smoothed lines, 100% variants: 8–12 h.
5. 3-D column/bar/line/area in Insert ▸ Chart (opening, drawing and saving landed): 6–10 h.
6. Chart sheets, templates and PivotChart field buttons: 5–8 h. Filled map: owner decision on boundary data.

## Revision history

| Date | Change | Summary |
|---|---|---|
| 2026-11-25 | minor | Horizontal bar and scatter/bubble charts draw a secondary value axis for series plotted on it: bars along the top of the plot, scatter on the right, each auto-scaled from its own series (storytold/gridcraft#4704). No readiness score change. |
| 2026-11-25 | minor | G0691: drop lines and high-low lines (`c:dropLines` §21.2.2.53, `c:hiLowLines` §21.2.2.80) of a line, area or stock chart's primary group kept on XLSX open and save in schema order with their line format, and drawn: drop lines from each point to the category axis, high-low lines per category from the highest to the lowest value; a stock chart keeps its own high-low line format and its up/down bars, and one without high-low lines is saved without them. No readiness score change. |
| 2026-11-24 | minor | G0676: line charts keep their up/down bars (`c:upDownBars`, §21.2.2.218) on XLSX open and save: gap width (default 150, at most 500), fills with opacity, outlines and inner shadows of up and down bars, on the primary line group; drawn behind the lines from the first to the last line series per category (from storytold/gridcraft#3659). No readiness score change. |
| 2026-11-24 | trivial | A line, scatter or radar series keeps its line width (`c:spPr/a:ln@w`): drawn at it, or at the chart style's default as Excel, and saved back instead of 2.25 pt (from storytold/gridcraft#3688 by Morzilla). No readiness score change. |
| 2026-11-24 | trivial | G0654: XLSX open reads the chart style Excel 2010 and later save inside `mc:AlternateContent` (`c14:style` less 100, or the `c:style` fallback), so it survives open and save instead of becoming style 2 (from storytold/gridcraft#3689 by Morzilla). No readiness score change. |
| 2026-11-24 | trivial | A trendline's equation / R² label keeps its number format (`c:trendlineLbl/c:numFmt`) through an XLSX save (from storytold/gridcraft#4688 by ViktorBystrov72). No readiness score change. |
| 2026-11-24 | minor | G0630: XLSX save writes one chart group per drawn type on each pair of axes (primary groups first, a stock group only for 3 or 4 series, an empty group for a chart without series), and open reads each series' own kind in `c:order` order, the primary axes from the left or bottom value axis, ignoring empty groups, so combos survive save and reopen (from storytold/gridcraft#4142). No readiness score change. |
| 2026-11-23 | minor | G0600: Long category labels wrap at spaces under a column, line or area chart's category axis (up to three lines) and in a data table's header row (up to five), as Excel, instead of being thinned out or cut short (from storytold/gridcraft#3701 by Morzilla). No readiness score change. |
| 2026-11-23 | minor | Column, bar, area and line charts leave 0 off an automatic value axis when the data sit far from 0, so a stacked-bar Gantt chart of dates shows its bars, as Excel (from storytold/gridcraft#2277). No readiness score change. |
| 2026-11-23 | minor | G0565: Select Data: the chart data range and category labels boxes take a range selected on the grid, as Excel (from storytold/gridcraft#3236). No readiness score change. |
| 2026-11-23 | minor | G0543: Per-point formatting (`c:dPt` fill, line, marker, explosion, point invert), Invert if Negative with the c14 inverted fill, vary colors by point: modelled, round-tripped and drawn as Excel draws them; Format Data Point through `chart.formatSelection` `point` |
| 2026-11-22 | minor | Charts plot visible cells only, as Excel: rows hidden by hand or by a filter drop their points and category labels, and a series in hidden columns leaves the chart; Select Data > "Show data in hidden rows and columns" (`chart.selectData {showHiddenData}`, not for chartex kinds) turns it off and is kept on XLSX open and save as `c:plotVisOnly` (from storytold/gridcraft#2671). No readiness score change. |
| 2026-11-22 | minor | G0532: axis reverse order (from storytold/gridcraft#1895): a category axis's `maxMin` orientation is read and written back (it was saved as `minMax`), and both reversed category and reversed value axes draw mirrored on 2-D cartesian charts, with fixed bounds; with automatic crossing the other axis moves to the reversed axis' start (value labels on the right, category labels on top), as Excel. 3-D charts unchanged. No readiness score change. |
| 2026-11-22 | minor | G0507: error bars (`c:errBars`, from storytold/gridcraft#2623): fixed value, percentage, standard deviation, standard error and custom amounts, X and Y, sides, end caps and line format are kept on XLSX open and save in every series type that has them (bar/line: one Y set; area, scatter, bubble: one per direction), drawn on 2-D column, bar, line, area, scatter and bubble charts on screen and in print, and kept through PivotChart refresh; `chart.addElement` `errorBars` adds and removes them. No readiness score change. |
| 2026-11-22 | minor | Series through defined names (names of names, `OFFSET` names) are saved with Excel's `numCache`/`strCache` and drawn with their cells' number formats; caches carry the source cell's `formatCode`, and number categories are written as `numRef` (#1689, #1690). No readiness score change. |
| 2026-11-16 | minor | A selected chart outlines its series names (red), category labels (purple) and values (one blue block), and the values outline has corner handles: dragging one changes the block the series plot through the new `chart.setValuesRange` command, keeping each series' formatting (#4389, #4390). Engine and real-input UI tests cover growing, shrinking, adding series, undo and Esc. No readiness score change. |
| 2026-11-14 | minor | Combo series drawn and saved by their own kind (`Chart::series_kind`): areas, stacked columns and marker lines in combos round-trip XLSX; the series of one type on one pair of axes share the first one's grouping on screen and in the file (as Excel keeps them); combo charts are drawn and saved on category axes (pies, doughnuts, bubbles and chartex kinds as columns, scatter and radar as lines); one-kind charts keep secondary-axis series (pie and doughnut charts stay one group); changing the type applies it to every series; charts without series survive XLSX. No readiness score change. |
| 2026-11-12 | minor | G0335: sparklines draw their group settings on screen and in print: High / Low / First / Last / Negative points and the markers colour (circles on lines, bar fills on columns and win/loss), the axis line at zero when values go below zero, empty cells as gap / zero / span, Individual / Group / Custom axis limits, right-to-left and line weight. Negative columns use the series colour unless Negative points is on; a new Win/Loss sparkline has it on. No readiness score change. |
| 2026-11-11 | minor | G0293: chart parts keep rounded chart-area corners (`c:roundedCorners`, absent = rounded, §21.2.2.156) and the editing language (`c:lang`) on open and save, and write `c:date1904` from the workbook's date system, in CT_ChartSpace order; new charts stay square-cornered. Corners not drawn yet (`chart_space_settings.rs`). |
| 2026-11-11 | minor | G0291: radar with markers (`radarStyle val="marker"`, series without `c:marker`) opens as radar with markers, draws a marker on every data point and saves back unchanged; a plain radar (`symbol none` on every series, or `radarStyle val="standard"`) draws lines only and is saved with `<c:marker><c:symbol val="none"/></c:marker>` on every series, so Excel no longer shows markers on it; `insert.chart` takes `{"type":"radarMarkers"}`. Radar 3 of 3 subtypes. |
| 2026-11-11 | minor | G0287: a category axis keeps its "Interval between labels" and "Interval between marks" (`c:tickLblSkip`, `c:tickMarkSkip`, 1–31999) on open and save, written after `c:lblOffset`; other values are dropped. 2-D column, line, area, bar and stock charts draw every n-th category label from the first instead of the automatic step. No readiness score change. |
| 2026-11-11 | minor | G0281: a chart's primary category axis stored as `c:dateAx` is written back as `c:dateAx` (was `c:catAx`) with `auto`, base/major/minor time units, major/minor units, its scaling bounds and its axis ids, in CT_DateAx order and without `lblAlgn`/`noMultiLvlLbl`; invalid values are dropped. Points are still drawn evenly spaced. No readiness score change. |
| 2026-11-11 | minor | G0276: filled radar charts (`c:radarStyle val="filled"`, ST_RadarStyle) open as a filled radar, draw each series as a filled shape in its colour (later series over earlier ones, axis labels on top) on screen, print and PDF, and save back as `filled`; `insert.chart` takes `{"type":"radar","subtype":"filled"}`. Radar 2 of 3 subtypes. |
| 2026-11-11 | minor | G0275: 3-D columns and bars draw each series with its own shape (`c:ser/c:shape`), falling back to the group shape for series without one, like Excel. No readiness score change. |
| 2026-11-10 | minor | G0256: a 3-D column or bar series keeps its own bar shape (`c:ser/c:shape`, ST_Shape) on open and save, written after `c:val`; an unknown value is dropped and a flat bar chart never gets one. The renderer still draws boxes. No readiness score change. |
| 2026-11-10 | minor | G0253: value axes keep their display units (`c:dispUnits`: `c:builtInUnit` or `c:custUnit`, `c:dispUnitsLbl`) and every axis its crossing point (`c:crosses` automatic/min/max or `c:crossesAt`) through open and save. Drawn on screen, print and PDF: tick labels divided by the unit with Excel's unit label ("Thousands", "x 10000"…), the category axis at its value with its labels beside it and columns/bars growing from it, the value axis at the left edge of its category's slot, far-end crossings with their labels outside; scatter X/Y axes likewise. No readiness score change. |
| 2026-11-10 | minor | G0258: 3-D column and bar charts draw the `c:shape` bar shape on screen, print and PDF: cylinders, cones and pyramids over the box footprint, apex at the value end; `coneToMax` and `pyramidToMax` are slices of one solid whose apex is at the value axis end. No readiness score change. |
| 2026-11-10 | minor | 3-D column, bar, line, area and pie charts stay 3-D on open and save (`c:*3DChart`, `c:view3D` values as the file had them, floor and walls, gap depth, shape, series axis) and draw in 3-D on screen, print and PDF: shaded boxes, ribbons, extruded areas and a tilted pie. No readiness score change. |
| 2026-11-10 | minor | G0247: exploded pie and doughnut slices: series `c:explosion` and per-slice `c:dPt` explosion are read (clamped to 400%) and written in pie and doughnut series, and drawn pulled out along each slice's bisector on screen, print and PDF; the pie shrinks so the farthest slice fits. No readiness score change. |
| 2026-11-10 | minor | Pie of pie and bar of pie open as their own kinds instead of a plain pie, draw and print the second pie or stacked bar with the combined slice and series lines, save back as `c:ofPieChart` with gap width, split and second plot size, and are offered in Insert ▸ Pie and All Charts. Pie row 2 of 5 → 4 of 5. |
| 2026-11-10 | minor | G0244: the four surface chart types are chart kinds: read from and written to XLSX (`c:wireframe`, three axis ids, `c:serAx`, `c:view3D`), inserted from the ribbon, All Charts and Change Chart Type, and drawn on screen, in print and PDF: contour as value bands with a band legend, 3-D surface as a projected grid with floor, walls and three labelled axes. |
| 2026-11-09 | minor | Analysis ToolPak Regression adds Residual, Line Fit and Normal Probability plots as XY scatter charts stacked right of the report. No readiness score change. |
| 2026-11-07 | minor | Chart-data-table keys use the shared plot-kind helper with their series index after #1150. A focused regression checks the first combo series uses a column key and later series use line keys. No readiness score change. |
| 2026-11-06 | minor | G0131: Histogram, Moving Average and Exponential Smoothing offer Chart Output; report and chart share one Undo step. Regression plots remain. |
| 2026-11-02 | minor | Charts move and resize from eight handles, each moving only its own edges (#190); resizing leaves the work list (1–2 h, within the 40–60 h rounding) |
| 2026-11-01 | minor | Chart data tables for column, bar, line, area and compatible combo charts: command/UI controls, formatted source values, blanks, grouped category headers, legend keys, independent borders, shared print/PDF rendering and native c:dTable import/export. Dense tables show a space notice; no readiness score change. |
| 2026-11-01 | trivial | Whole-workbook print, preview and PDF export print each visible chart sheet as one page, its chart scaled to the page |
| 2026-10-29 | minor | Selected charts highlight their source cells beneath floating objects, so the blue outline no longer crosses the chart; uncovered source cells remain highlighted (#2861) |
| 2026-10-25 | minor | 100% Stacked Line and 100% Stacked Line with Markers: inserted from the ribbon and All Charts, drawn as shares of each category's total, read and written as `percentStacked` |
| 2026-10-24 | minor | 100% Stacked Area: inserted from the ribbon and All Charts, drawn as shares of each category's total, read and written as `percentStacked` |
| 2026-10-24 | minor | An unedited embedded chart keeps its original chart part, with its style, colour and user-shape parts, on save (#1668) |
| 2026-10-18 | trivial | Stale notes: stock/combo, treemap/sunburst, box and waterfall kinds survive XLSX round-trip (PRs #158, #161) |
| 2026-10-17 | minor | Pareto charts: sorted columns, cumulative percentage line on a fixed 0–100% axis, chartex read/write (#1819) |
| 2026-10-18 | minor | Doughnut charts: every series is a ring (first series innermost), hole size and first slice angle modelled, editable and round-tripped; rotated slices split at 12 o'clock without overlap; legend names categories like Excel's default (#1823) |
| 2026-10-16 | trivial | Series that refer to defined names (`[0]!Name`, `Sheet!Name`) resolve instead of showing `#NAME?`, and are saved qualified, as Excel needs (#1686) |
| 2026-10-16 | minor | Box & whisker quartiles default to exclusive, honor each series on draw and XLSX round-trip; `chart.set {quartiles}` changes the method (#1453) |
| 2026-10-13 | minor | Multi-level category axes: read, drawn (outer levels under or beside the labels), written back with level caches |
| 2026-10-13 | minor | XLSX: PivotChart series whose referenced cells don't hold their cached points plot the cached points (they drew empty or with the grand total), in the cache's number format, and multi-level category blocks draw only their innermost level, one label per point (they drew every level's cells); `autoTitleDeleted` keeps a deleted automatic title off; array-constant series keep quoted text, gaps and their number format through a save, and literal series names keep their quotes |
| 2026-10-12 | trivial | chart sheets are kept on save, still not editable (#727) |
| 2026-10-11 | minor | Trendlines: all six types modelled, round-tripped through `c:trendline`, drawn with forecast and equation/R² labels; `chart.addElement` `trendline` |
| 2026-10-11 | minor | PivotCharts (`insert.pivotChart`) |
| 2026-10-11 | minor | Recommended Charts dialog with previews (#215) |
| 2026-10-11 | minor | Select Data dialog with category axis labels; a blank top-left cell makes the first column the categories (#287) |
| 2026-10-10 | minor | Smooth lines (#62) and Switch Row/Column on file charts (#116) landed; chart resize bug (#190) |
| 2026-10-10 | major | Created from a source audit: 25 kinds (25 of ~60 subtypes), element gaps, round-trip loss | 
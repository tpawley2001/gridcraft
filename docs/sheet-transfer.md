# Moving or copying a sheet to another workbook

Home › Format › Move or Copy Sheet (or right-click a sheet tab › Move or Copy…) can send a sheet to
another open workbook or to a new one. **To book** lists every open workbook and **(new book)**;
**Before sheet** lists the chosen workbook's sheets and **(move to end)**; **Create a copy** leaves
the original where it is. Automation calls `sheet.move` with `targetWorkbook`: an open workbook's
id (`doc` in `view.switchWindows`) or `"new"`. Without it, or with the sheet's own workbook,
the sheet moves within its workbook as before.

## What goes with the sheet

Values, formulas, array formulas, cell, row and column formats (added to the destination's
styles; cells the source shows in its Normal style keep that look), row heights and column
widths, notes, hyperlinks, merged cells, sheet view and print settings, tables, charts, pictures,
shapes, sparklines, conditional formats and data validation. The sheet's own names come along,
and so do the workbook-level names its formulas, charts and rules use.

- If the destination already has a sheet of that name, the sheet arrives as `Report (2)`, and
  its own references follow the new name; they never start reading a destination sheet that
  happens to have the old one.
- Tables and drawing objects get new ids in the destination. A copy is a new sheet; a moved
  sheet stays the same sheet through Undo and Redo.
- A chart series name the chart showed as plain text stays plain text, even when the destination
  has a sheet or name that would make it read as a reference.
- The destination takes on the source's file provenance: content copied from an opened file
  keeps asking before its active content runs.
- **(new book)** makes one unsaved workbook holding just that sheet, with the source's theme and
  date system.

## When it is refused

Nothing changes in either workbook, and the message says why, when:

- the sheet refers to sheets, tables or names that would stay behind (in formulas, names, charts,
  validation or conditional formats), uses INDIRECT (whose targets can't be checked) or refers to
  another workbook;
- for a move, other sheets or names in the source still use the sheet (copying is fine), or the
  sheet is the last visible one;
- a workbook name or table name it brings means something else in the destination;
- the workbooks have different themes or date systems, or either has a protected structure;
- the sheet holds content that can't be carried safely: a VBA project, kept file parts (embedded
  objects, diagrams), PivotTables or PivotCharts, slicers, XML- or connection-bound tables, form
  controls, Python cells, or hyperlinks to files named relative to its workbook; for a move, also
  when other sheets of the source hold form controls or Python cells;
- an undo group or a debugged macro is open in either workbook.

Formulas are never turned into values and objects are never dropped to make a transfer fit.

## Undo and Redo

A copy changes only the destination: one undo step there. A move changes both workbooks and is
one linked step: Undo or Redo in either workbook takes both back or does both again. It is
refused, with nothing changed, when the other workbook has been edited since or has been closed.
A (new book) transfer is undone in the new workbook.

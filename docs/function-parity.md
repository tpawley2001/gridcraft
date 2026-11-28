# Function parity: worksheet functions and formulas

> **Last reviewed:** 2026-10-31 · **Last updated:** 2026-11-27 · **Change:** minor (FILTERXML works and WEBSERVICE has its host hook; earlier: G0475: Generate GetPivotData: clicking a PivotTable value cell while typing a formula inserts GETPIVOTDATA; earlier: G0428: NOW, TODAY, the `&D`/`&T` print fields, Ctrl+; and date-typed years use the local clock, not UTC; earlier: G0422: one-cell known_y's with two-dimensional known_x's returns `#REF!` in TREND, GROWTH, LINEST and LOGEST)

Excel's worksheet functions, category by category, against GridCraft's function library. Part of
[target-app-parity.md](target-app-parity.md); gaps feed [gaps.md](gaps.md).

WORKDAY floors fractional day offsets: from 2024-03-01, +1.9 returns serial 45355 and -1.9 returns 45350. WORKDAY.INTL with zero days and `"1111111"` returns the start; a nonzero offset with that mask returns `#VALUE!`. Invalid numeric weekend codes still return `#NUM!`. These calculation regressions are covered by original synthetic formulas specified from saved probes (P02-145/P02-146); function counts and parity scores are unchanged.

## How this is measured

Basis 0 discount securities, ACCRINTM and the AMOR first period now retain an end day of 31 after an end-of-February start, using the start day as written. PRICEMAT and YIELDMAT already use this rule. The 14 measured synthetic cases in `basis0_feb_end_written_measured.rs` cover the discount and depreciation correction (G0742, from #2124); function counts and parity scores are unchanged.

- **Excel's list (523):** Microsoft's "Excel functions (alphabetical)" support page, fetched and
  parsed on 2026-10-10 (506 rows with their category and the Excel version that introduced
  them), plus 14 text functions the page lists under combined entries (FIND/FINDB, LEFT/LEFTB,
  LEN/LENB, MID/MIDB, REPLACE/REPLACEB, RIGHT/RIGHTB, SEARCH/SEARCHB), BETA.INV, and COPILOT and
  PY (Microsoft 365 functions not on that page when fetched).
- **Ours (514):** every function spec in `crates/functions/src/*.rs` (`f!("NAME", …)`) plus the
  evaluator's special forms in `crates/calc/src/eval.rs` (`SPECIAL_FUNCTIONS`: IF, IFS, CHOOSE,
  OFFSET, INDIRECT, INDEX, GETPIVOTDATA, SUBTOTAL, AGGREGATE, TEXT, LET, LAMBDA, MAP, REDUCE, SCAN, BYROW, BYCOL,
  MAKEARRAY…), excluding the test-only `ADD2`. Every one is an Excel name.
- **Not on Microsoft's list:** USDOLLAR and ECMA.CEILING, legacy functions Excel still evaluates (like DOLLAR),
  are in our library as Compatibility functions for files that use them. DATESTRING and NUMBERSTRING,
  hidden functions that only produce text in East Asian editions of Excel, answer `#N/A` as other
  editions do. None of these is counted above.
- **Working** excludes stubs that return an error by design: the 7 CUBE functions (`#N/A`, no
  cube connections), RTD (`#N/A`, no real-time data servers) and WEBSERVICE (`#VALUE!` until the host installs a `WebFetcher`; none ships
  yet, so no workbook makes a network request). Excel for Mac also lacks WEBSERVICE and
  FILTERXML; Excel for Windows has them.
- The measurement is **presence**. Depth (edge cases matching Excel) is estimated below.

## Coverage

**Measured: 514 / 523 by name (98.3%); 506 / 523 working (96.7%).**

| Category | Excel | Ours | Working | % working | Missing |
|---|---|---|---|---|---|
| Statistical | 111 | 111 | 111 | 100% | — |
| Math and trigonometry | 80 | 80 | 80 | 100% | — |
| Financial | 55 | 55 | 55 | 100% | — |
| Engineering | 54 | 54 | 54 | 100% | — |
| Text | 50 | 48 | 48 | 96% | DETECTLANGUAGE, TRANSLATE |
| Lookup and reference | 40 | 38 | 38 | 95% | IMAGE, RTD |
| Compatibility | 40 | 40 | 40 | 100% | — |
| Date and time | 25 | 25 | 25 | 100% | — (NOW and TODAY read the computer's local clock, daylight saving included, not UTC) |
| Information | 22 | 21 | 21 | 95% | STOCKHISTORY |
| Logical | 19 | 19 | 19 | 100% | — |
| Database | 12 | 12 | 12 | 100% | — |
| Cube | 7 | 7 | 0 | 0% | (all 7 are `#N/A` stubs; a cube formula cell keeps the value it shows through recalculation, `#N/A` when it has none) |
| Web | 3 | 3 | 2 | 67% | (WEBSERVICE is a stub until a host installs a fetcher; FILTERXML and ENCODEURL work) |
| Add-in and Automation | 3 | 1 | 1 | 33% | CALL, REGISTER.ID |
| AI and Python | 2 | 0 | 0 | 0% | COPILOT, PY |
| **Total** | **523** | **514** | **506** | **96.7%** | 9 missing, 8 stubs |

By the Excel version that introduced them (working / total): before 2010 349 / 360, 2010
56 / 56, 2013 50 / 51, 2016 5 / 5, 2019 6 / 6, 2021 11 / 11, 2024 22 / 23, Microsoft 365 7 / 11.
Dynamic-array and LAMBDA-era functions (FILTER, SORT, UNIQUE, XLOOKUP, VSTACK, TAKE, GROUPBY,
PIVOTBY, REGEXTEST…) are all present. GROUPBY and PIVOTBY automatically detect a header
row when every value column starts with text and the next row is not all text. With
`field_headers` omitted, that row is excluded from data and hidden in the result (mode 1).

FORECAST.ETS missing-point interpolation walks known points once, so filling a long gap takes
linear work in the completed timeline length (#1042). Interpolation values, nearest-value
endpoint handling, zero-fill mode and the existing 30% missing-point limit are unchanged.
This improves series preparation; it does not change the model-fitting or seasonality algorithms.

Automatic season detection only considers lengths that repeat at least three times in the
series, so 24 monthly points with one smooth yearly wave report no season (0), as Excel does.

FORECAST.ETS and FORECAST.ETS.CONFINT accept a target on the first point of the timeline, as
observed in Excel; other targets before the last point, and targets before the first, stay `#NUM!`.
The historical value itself is not yet matched digit for digit.
EDATE rejects a logical start date with `#VALUE!`. Numeric serials and month offsets still
truncate, with destination-month day clamping and the existing serial 0/60 handling
(`day_edate_logical_start.rs`). This adds measured calculation depth; no frozen-score change is claimed.
### Scope of what's missing

PERCENTOF and TRIMRANGE are implemented. The CLI lists 514 Excel names (excluding
USDOLLAR, ECMA.CEILING, DATESTRING and NUMBERSTRING); excluding the 10 stubs leaves 504 working functions.
Category counts use Excel's categories: HYPERLINK is Lookup and reference, and
FORECAST is Statistical.

| Function(s) | In scope? | Estimate | Note |
|---|---|---|---|
| FORECAST.ETS family (4) | yes | 4–6 h | AAA exponential smoothing with seasonality detection; needed for Forecast Sheet too |
| ODDFPRICE, ODDFYIELD, ODDLPRICE, ODDLYIELD | yes | 2–4 h | Odd first/last period bond maths; measured first-coupon validation and February quasi-period schedules (bases 0/1/4); February ODDFYIELD convergence still differs |
| Generate GetPivotData | done | — | Clicking a PivotTable value cell while typing a formula inserts GETPIVOTDATA (`pivot.getPivotDataFormula`; File ▸ Options ▸ Formulas toggles it) |
| IMAGE | yes | 3–5 h | Pictures in cells (see PR #105); fetching URLs needs a privacy decision |
| CUBE* (7), WEBSERVICE | partly | 4–8 h | WEBSERVICE has its semantics and `Ctx::web_get` / `Session::set_web_fetcher` hook; a real HTTP fetcher in the app needs a dependency and a privacy decision (as for IMAGE). CUBE needs an OLAP/data-model source |
| TRANSLATE, DETECTLANGUAGE, STOCKHISTORY, COPILOT, PY | no (cloud) | — | Microsoft cloud services; open equivalents only by owner decision |
| CALL, REGISTER.ID, RTD | no | — | Native DLL/COM calls; not portable or safe (RTD answers `#N/A`, as Excel does with no server) |

## Formula language

ANCHORARRAY with one cell-range argument uses spill evaluation: multi-cell and blank anchors return `#REF!`, while a scalar formula anchor remains 1×1 (G0722; calculation depth only, no frozen-score change).

| Feature | Status |
|---|---|
| Capped concatenation | `&` and CONCATENATE retain the overflow signal through TRIM: ERROR.TYPE reports 3 and TEXT returns `#VALUE!`; LEN/LEFT/RIGHT read capped text. At-limit strings remain ordinary text; CONCAT/TEXTJOIN overflow is `#CALC!` (P02-159/P02-160). |
| A1 and R1C1 references, absolute/relative/mixed, F4 cycling | done |
| 3-D references (`Sheet1:Sheet3!A1`) | done; deleting a span's end sheet keeps the rest (#140) |
| Structured references (`Table1[Col]`, `[#Totals]`, `@`; the unbracketed `[[#This Row],Col]` some writers emit) | done |
| Defined names (workbook and sheet scope), Create from Selection | done |
| Dynamic arrays, spill, `#SPILL!`, spill operator `A1#` | done; stale spills after a structural edit or a cleared blocker fixed (#133, #139; PRs #148, #157); `A1#` on a formula cell that does not spill (one value, an error, a blocked spill) is that one cell, not `#REF!` |
| Recalculation after clearing large sparse ranges | every stored cell changed by Clear is reported to recalculation, without a million-coordinate cutoff; removed formula spills are cleared, and removing empty merges still unblocks spills (#1032) |
| SUBTOTAL / AGGREGATE input size | references trim to the used range; all areas, arrays and values of one call are charged against the 16-million-cell limit before any cell is read (skipped hidden, nested and error cells count), and `#NUM!` past it (#2175) |
| AGGREGATE 1-13, MATCH/VLOOKUP/HLOOKUP with a value where a range belongs | done: AGGREGATE 1-13 give `#VALUE!` for a literal or computed value or array (`AGGREGATE(9,6,A1:A2*2)`), 14-19 still take arrays; MATCH, VLOOKUP and HLOOKUP give `#N/A` for a scalar number lookup array (`MATCH(1,1)`), a one-cell reference or array constant still works, as in Excel 16 |
| SUBTOTAL 3 / 103 (COUNTA) with an error cell | done: a cell holding an error counts as one non-empty value instead of being returned, as in Excel (`=SUBTOTAL(3,$D$3:D5)-1` is 0 when D5 is `#REF!`); SUBTOTAL 1, 2, 4–11 and AGGREGATE still return the error |
| Implicit intersection `@`, legacy CSE array formulas | done; formulas saved without dynamic-array metadata open with Excel's implicit `@` inserted where a range meets a single-value parameter, operator or cell result, and calculate like Excel's cached values (cells differing from Excel's cached values: POI's FormulaEvalTestData_Copy 197 → 3, StructuredReferences 2 → 0). T reads a reference's top-left cell |
| Implicit intersection `@`, legacy CSE array formulas | done; legacy array range fill (PR #156) |
| Implicit intersection `@`, legacy CSE array formulas | done, the entered range filled (PR #156) |
| Legacy formulas from files (no dynamic-array metadata) | done: calculated with implicit intersection like Excel, never spilled; a multi-cell reference in an operator, a value argument or the result becomes the cell in the formula's row or column (`#VALUE!` outside it), an array result shows its first value, an IF whose result is one value tests the first value of an array condition, an array constant as a VLOOKUP/HLOOKUP/MATCH/LOOKUP lookup value is looked up by its first value, and reference and array arguments (SUM, SUMPRODUCT, INDEX's array, COUNTIF's range) keep the whole range. Difference: an expression inside a range argument (`SUM(A1:A5*2)`) is still evaluated as an array |
| Array lifting: an array in a scalar argument evaluates the function per element | done. The Analysis ToolPak functions (EOMONTH, EDATE, WORKDAY(.INTL), NETWORKDAYS(.INTL), YEARFRAC, WEEKNUM, the COUP*, PRICE*, YIELD*, ODD*, TBILL*, ACCRINT*, AMOR*, DISC, DURATION, CUMIPMT/CUMPRINC, EFFECT, NOMINAL, DOLLARDE/FR, XNPV/XIRR rate and guess, FVSCHEDULE principal, ISEVEN/ISODD, QUOTIENT, MROUND, FACTDOUBLE, SQRTPI, RANDBETWEEN, SERIESSUM, the base conversions, CONVERT, DELTA, GESTEP, ERF/ERFC, BESSEL*, COMPLEX and IM* except IMSUM/IMPRODUCT) give `#VALUE!` for a reference to more than one cell in a value argument, as Excel 365 does in both dynamic-array and legacy formulas; array constants and computed arrays (`A1:A3+0`) still lift, and range arguments (holidays, schedule, cash flows) and the .INTL weekend accept ranges. Difference: BYROW/BYCOL pass their row or column to the LAMBDA as values, so `BYROW(A1:B3,LAMBDA(r,EOMONTH(r,0)))` lifts where Excel gives `#VALUE!` |
| INDIRECT of an array of texts | done in the range arguments of SUMIF, COUNTIF, AVERAGEIF, SUMIFS, COUNTIFS and AVERAGEIFS: one reference per text, the function called once per reference and the results returned as an array (`SUMPRODUCT(SUMIF(INDIRECT("M"&ROW(INDIRECT("1:"&n))&"!A:A"),x,…))` adds across sheets); a text that is not a reference is `#REF!` in its position. Elsewhere only the first text is used; unquoted existing sheet prefixes such as `1月!A:A` resolve case-insensitively, also after R1C1 conversion |
| YEARFRAC basis 0, February-end start to day 31 | done: Excel 16.0 returns 31/360 for `YEARFRAC(2021-02-28,2021-03-31,0)` (0.08611111111111111); regression also covers leap day and reversed dates |
| Trim references `A1:.E10` (trailing), `A1.:E10` (leading), `A1.:.E10` (both), also on whole rows/columns (`A:.A`) | done; evaluated as `TRIMRANGE(range, code, code)`, adjusted on insert/delete; files store `_xlfn.TRIMRANGE(range,code,code)` (Excel's own file spelling unconfirmed in public docs), `_xlfn._TRO_ALL/_TRO_LEADING/_TRO_TRAILING(...)` read too |
| LET, LAMBDA, named LAMBDAs, ISOMITTED, MAP/REDUCE/SCAN/BYROW/BYCOL/MAKEARRAY | done. A LAMBDA that calls itself more than 140 times, or a formula nested past the depth limit, gives `#NUM!` (the target app allows deeper recursion, #1581). Calling a defined name that holds an error value gives that error, not `#NAME?` |
| Set precision as displayed | done: with the option on (`formulas.calculationOptions` `{precisionAsDisplayed}`, read and saved as `<calcPr fullPrecision="0">` and the `.xls` CalcPrecision record), a formula result, each element of a spill, and a number typed or reformatted are stored as the cell's number format shows them, and other formulas read the rounded value. Fixed decimals, percent, thousands scaling (`0.0,,`), fractions and scientific formats round; General, date and time, text and digitless formats keep the full value, as observed in Excel. Conditions don't pick the section that rounds: the sign does, the first section for positives and the second for negatives, so `[<1]0.00;0` stores 2+1/3 as 2.33 though it shows `2`, and -10/3 as -3; with a condition and a single number section, negatives keep the full value; a completely empty section (`0.0;;0.000`) passes to the next. Turning it on rounds every number constant (permanently); turning it off restores formulas only. Differences: Excel also rounds General constants it shows in scientific notation when the option is turned on (GridCraft leaves General alone); a `%` inside a scientific format is left unrounded; no Options dialog checkbox yet (command only) |
| Iterative calculation for circular references | done: with Enable Iterative Calculation on (`formulas.calculationOptions` `{iterative, maxIterations, maxChange}`, saved as `<calcPr iterate iterateCount iterateDelta>`), loops are evaluated again from their previous values (blank = 0) until no cell on a loop changes by Maximum Change or Maximum Iterations is reached; off, as in Excel, the formulas on a loop keep the values they show (the cached value from the file, 0 for a formula just entered), formulas that read them calculate from those values, recalculating does not advance the loop, and the loop is listed under Circular References (also after undo and redo); switching iteration off keeps the last iterated values. Set in File › Options › Formulas (Enable iterative calculation, Maximum Iterations 1 to 32767, Maximum Change 0 or more; the two fields are disabled while iteration is off). Differences: GridCraft recalculates on open, so a loop that never settles (`=A1+1`) advances again each time the file is opened |
| 15-significant-digit comparison semantics | done (#57): `=0.1+0.2=0.3` is TRUE, and MATCH and COUNTIF compare the same way. Arithmetic keeps full precision, as Excel does — `=(0.1+0.2)-0.3` is 5.55E-17 |
| IMSQRT and the other IM* functions against Excel's text | IMSQRT follows Excel's polar route, so a negative real gives Excel's stray real part: `IMSQRT("-4")` is `1.22514845490862E-16+2i` (checked in Excel 16.0 on 79 inputs). Differences kept: IMSQRT of a number with a part above about 1E154 or below about 1E-155 gives the exact root (Excel gives `#NUM!` or 0); IMPOWER, IMEXP, IMSIN, IMCOS, IMSINH and IMCOSH keep exact results where Excel shows the same kind of noise (`IMPOWER("-4",2)` is `16-3.92047505570758E-15i`) or different trailing digits near multiples of pi/2; IMCSC and IMCSCH differ by one unit in the 15th digit; IMARGUMENT returns 16–17 digits where Excel returns 15; the text of IM* and COMPLEX results differs for some magnitudes (Excel writes `COMPLEX(1E-10,1)` as `0.0000000001+i` but `COMPLEX(0.000000123456789012345,1)` as `1.23456789012345E-07+i`, and an integer past 15 digits rounded and zero-padded) |
| MOD quotient limit | done: Excel 16.0 returns `#NUM!` when `ABS(number/divisor) >= 1.1259E12`; lower quotients retain the remainder |
| PERCENTRANK significance and precision | done: Excel 16.0 returns `#DIV/0!` from significance 309, and rounds to 15 significant digits for significance 15–308 |
| PERCENTRANK between data values; TIMEVALUE seconds of 60 or more | done: between two values the rank interpolates from the last occurrence of the lower value; a seconds field of 60 or more carries over ("0:0:90" is 90 seconds) |
| PERCENTRANK.EXC of a single value | done: with one number equal to x the rank is 1, as PERCENTRANK.INC, not 1/(n+1) |
| External workbook references (`[Book.xlsx]Sheet1!A1`) | parsed; links dropped on open, no update |
| Localized function names and `;` separators | **missing** (#45); en-US only |
| Long flat operator chains (`=A1+A2+…`, `-`, `*`, `/`, `^`, `&`, comparisons) | done: no operand limit below Excel's 8,192-character formula limit (Excel, observed: `=1+1+…` with 4,096 operands is exactly 8,192 characters with the `=` and calculates; one more character is refused). Evaluated (#484), printed (#628), stored, copied, adjusted, saved and reopened without recursing once per operand, on a 1 MiB stack (#916); written to XLSX as plain formulas, not dynamic arrays; Spanish entry accepts them |
| Error values | the seven classic errors plus `#SPILL!`, `#CALC!`, `#GETTING_DATA`, and the Python errors `#PYTHON!`, `#BUSY!`, `#TIMEOUT!`, `#BLOCKED!` done; `#FIELD!`, `#CONNECT!`, `#UNKNOWN!` missing (minor: they come from data types and cloud features). `ERROR.TYPE` gives 11 for `#BLOCKED!` as Excel does; Microsoft documents no number for `#PYTHON!`, `#BUSY!` or `#TIMEOUT!`, and GridCraft gives them 19, 20 and 21 |
| Python in cells | partial: Python cells are stored, edited (`python.set`, and Python mode in the formula bar: Ctrl+Alt+Shift+P or `=PY` then Tab), copied, moved and saved, and Excel's `_xlfn._xlws.PY` cells open with their cached results; the code doesn't run, so new or changed code shows `#BLOCKED!`. Typing `=PY(` and Enter is refused with a pointer to `python.set`, so `PY` stays counted as missing above |

## Depth (estimated)

| Function | Excel parity note |
|---|---|
| BINOM.DIST / BINOM.DIST.RANGE | Trial count is truncated, then must be at most 2,147,483,646; larger trials return `#NUM!`. |
| BETA.DIST | Density mode returns `#NUM!` at the lower or upper interval endpoint when the corresponding shape parameter is less than or equal to 1; cumulative endpoint results remain 0 and 1. |
| HARMEAN | Returns `#N/A` when arrays and references contain no numeric observations; zero and negative numeric observations still return `#NUM!`. |
| DATE | A positive day argument above 32,767 counts as 32,767 days into the normalized month (`DATE(2024,1,10000000)` = `DATE(2024,1,32767)`); month and negative-day normalization and the year 0..9999 bounds are unchanged. |
| CELL | Without a reference, describes the active sheet's active cell when the sheet calculates (an edit or Calculate Now; a selection alone recalculates nothing), as Excel; with a reference, that cell. |

**~82% ready.** The library is broad and has 96 test functions in `crates/functions` with many
assertions each, but there is no conformance suite against Excel-computed results, and user
reports keep finding edge cases: MIN() with no arguments (#138), COUNTBLANK past the used range
(#137, and past 16,384 cells #1010, fixed 10-14 for bounded references), ROUND at 15 digits and DATE(1900,2,29) (fixed 10-09), SUMIF sum-range sizing (fixed
10-09). Statistical distributions and financial functions with iterative solvers (RATE, IRR,
XIRR, YIELD) are the highest-risk for last-digit differences. RATE follows Excel's own iteration, reconstructed from observation (secant from the guess and the guess ± 0.001, at most 200 steps,
stop within 1e-7 by step and value, a looser 1e-4 check after 200 steps), so it returns the same
iterate as Excel where convergence is slow (about -100% for `RATE(n,0,-pv,0)`) and `#NUM!` where
Excel's solver gives up (very large rates); roots at 0% differ only by rounding noise (under 1e-7). XIRR follows Excel's own solver, reconstructed from observation: a sign-only search that brackets the root from the guess (doubling, halving towards 0, or stepping halfway to -100%) and bisects until half the bracket is under 1e-8 x (|rate| + 0.5) and XNPV is under 2e-8 x the first value, so its answer is the same midpoint as Excel's, about 1e-8 from the exact root, bit for bit in 888 of 910 synthetic cases with an answer (97.7% agreement on 1,283 cases including `#NUM!`). A 0 or blank first flow gives the tiny value Excel gives (the guess halved until the step is under the tolerance: about 2.98e-9 for the default guess, `#NUM!` for a negative guess). Known differences: flows with several sign changes where Excel returns about 3e-9 (a halving that reached 0), or `#NUM!` for two roots close to the guess. IRR uses Newton on the discount factor 1/(1+rate), at most 100 steps, stopping at a step under 1e-8; Excel's last digits differ by about 1e-12 (its exact iteration is not reconstructed) and a few far-from-guess cases differ in `#NUM!` (93.5% agreement on 708 cases, from 88%).

TEXT() and cell display share `crates/numfmt`; checked against Excel-cached results in
number- and text-format test workbooks (352 TEXT cells), all match:
fraction sections with literal text (`#\:#=/=#`, `#_#/#`), zero fractions, zero-padded
denominators, `?` placeholders padding the thousands separator, and booleans through the text
section (`TEXT(TRUE,";;;\@@\@")` = `@TRUE@`).
`TEXT(n,"General")` uses 11 characters for the unsigned number (the minus sign is extra) and
keeps fixed notation when it shows as many significant digits as scientific (`TEXT(1E-9,"General")`
= `0.000000001`, `TEXT(-1.234567891,"General")` = `-1.234567891`); cell display is unchanged.
Negative values with elapsed-only time formats get a leading minus (`TEXT(-7384/86400,"[h]:m:s.000")` = `-2:3:4.000`); other date/time formats stay `#VALUE!`.
Mixed elapsed-time sections treat `m`/`mm` after seconds as minutes and plain codes of the same unit as a bracketed elapsed code as elapsed totals, preserving rounding and other units' modulo values.
A section with two elapsed codes (`[h]:[mm]`, `[h]:mm:[ss]`) or a plain time code of a larger unit before its elapsed code (`h [m]`) is invalid: TEXT returns `#VALUE!`, as Excel does.
An elapsed `[h]` or `[m]` after a seconds code `s`/`ss` shows, like Excel 365, the elapsed total of half a day plus the seconds of the minute (fraction included), not of the value.
MID, REPLACE, FIND and SEARCH count positions in UTF-16 code units, as Excel does (an emoji takes two; LEN agrees, LEFT and RIGHT keep it whole); a cut through a surrogate pair keeps the half as U+FFFD.
Text is capped at Excel's 32,767-character cell limit (UTF-16 code units, a surrogate pair is never split): `&` and CONCATENATE cut to it, CONCAT and TEXTJOIN give `#CALC!` past it, and typed or CSV text is cut on entry; REPT, SUBSTITUTE and the others keep `#VALUE!`.

`MEDIAN` and `AGGREGATE` function number 12 use an overflow-safe midpoint for even-sized
inputs, so large finite middle values do not become `#NUM!` merely because their sum overflows (#1579).
Sorting, argument coercion and error propagation are unchanged; this is a numerical correction
under the documented median rule, not an extreme-value comparison against desktop Excel.

`IF` with an omitted result argument (`IF(c,,"x")`, `IF(c,"x",)`) returns an empty value, as in
Excel: a cell showing it shows 0, while CONCATENATE joins it as "".

Work to close (15–25 h in total): the in-scope missing functions (10–16 h with the table above),
an oracle corpus of Excel-computed results per function (owner runs Excel on generated
workbooks; results checked in as data, not Excel files) and fixing what it finds (6–10 h).

GCD and LCM validate the sign of the original argument before truncating it. Negative
fractions such as `-0.5` return `#NUM!`, including inside ranges and beside a zero argument.
Positive fractional inputs still truncate, and signed zero remains valid. Covered by
`gcd_and_lcm_reject_negative_fractions_before_truncation`; function counts and estimates are unchanged.

## Revision history

| Date | Change | Summary |
|---|---|---|
| 2026-11-27 | minor | IPMT and PPMT accept a period up to (not including) nper + 1, fractional nper too; XIRR gives #VALUE! for a logical guess (storytold/gridcraft#4194, #4251) |
| 2026-11-27 | minor | FILTERXML added (strict XML reader plus an XPath 1.0 evaluator, no new dependency; several matches fill a column, no match and malformed input are `#VALUE!`). WEBSERVICE enforces Excel's limits (http/https, 2048-character URL, 32,767-character response) and asks the host through `Ctx::web_get`; with no `WebFetcher` installed it is still `#VALUE!`. PERCENTOF and TRIMRANGE removed from the missing list (both landed 2026-10-11; only the category table was stale). Working 505 / 523 |
| 2026-11-27 | minor | FORECAST.ETS automatic season detection takes a season seen about 2.5 times (lag m with 2m + 3 <= n, was m <= n/3): 30 monthly points with a yearly wave report 12 as Excel; a season seen exactly twice still reports 0 |
| 2026-11-27 | minor | G0734: TEXT and cell date/time formats render negative 1904 serials as a minus followed by the formatted magnitude, including calendar sections; 1900 behavior unchanged (from storytold/gridcraft#3362, extended to the measured calendar cases). |
| 2026-11-27 | minor | G0735: WEEKNUM rejects logical return_type values, including cell references, with `#VALUE!`; an explicitly empty argument defaults to type 1. Numeric text and existing numeric return types are unchanged (measured Excel 365 behavior). |
| 2026-11-27 | minor | G0730: VALUE, TIMEVALUE and typed entry accept minute carry, h:, leading percent and grouped exponents; reject long time fields, dotted short dates and attached one-letter hour suffixes. DATEVALUE returns 0 for time-only text. |
| 2026-11-27 | minor | G0723: oversized scalar `&` and CONCATENATE retain capped text for LEN/LEFT/RIGHT and an overflow signal for ERROR.TYPE (3) and TEXT (`#VALUE!`); TRIM preserves the signal, extraction clears it, and exactly-at-limit text remains ordinary text. CONCAT/TEXTJOIN still return `#CALC!`. Synthetic observations P02-159/P02-160; calculation depth only, no frozen-score change. |
| 2026-11-27 | minor | FORECAST.ETS automatic season detection needs a season to repeat at least three times: 24 monthly points with a yearly wave report no season (0) as Excel, where a 12-point season was detected |
| 2026-11-27 | minor | G0724: positive fractional POWER and `^` use `sqrt(x)` for exponent 0.5 and `exp(y * ln(x))` otherwise, matching measured residuals while retaining differences from SQRT and nested SQRT; integer powers, negative-base odd roots and zero-base errors are unchanged. Calculation depth only; no frozen-score improvement. |
| 2026-11-27 | minor | FORECAST.ETS and .CONFINT accept a target on the first timeline point (was `#NUM!`); other historical targets stay `#NUM!` |
| 2026-11-26 | minor | G0704: odd-first bonds reject the measured off-schedule coupon months and regular first period; odd-first and odd-last bonds preserve February quasi-period dates and individual basis 0/1/4 denominators (`day_odd_coupon_schedules.rs`, #4052). Function counts and parity scores unchanged. |
| 2026-11-27 | minor | G0720: BYROW/BYCOL keep one `#VALUE!` per input row/column when arithmetic returns several values; a directly returned multi-cell reference or literal array still gives `#CALC!`. REDUCE returns its final result whole (array accumulators keep working, SUM reads a returned range), and a REDUCE given directly to a scalar parameter reads a returned reference by implicit intersection (`ERROR.TYPE` sees `#VALUE!`). MAP, SCAN and MAKEARRAY still require scalar results. No frozen-score improvement claimed. |
| 2026-11-27 | minor | G0722: ANCHORARRAY over a multi-cell range returns `#REF!` through spill evaluation; scalar formula anchors remain 1×1 and blank anchors return `#REF!`. No frozen-score change. |
| 2026-11-27 | minor | G0731: T.INV(0, df) is `#DIV/0!` only when df truncates to 1 and `#NUM!` for df >= 2 (#4488); DAYS360's US method treats the fictitious 29 February 1900 as February's end (#4252); TBILLPRICE and TBILLEQ return 0 at the zero-price boundary (#4466). Function counts and parity scores unchanged. |
| 2026-11-27 | minor | G0721: EDATE rejects a logical start date before numeric date conversion; numeric truncation, serials 0/60 and leap-day clamping are unchanged. No frozen-score improvement claimed. |
| 2026-11-27 | minor | G0719: MROUND preserves measured decimal midpoint results (`6.05,0.1` → `6`; `1.15,0.1` → `1.2000000000000002`), integer ties away from zero, sign errors and zero multiples; ROUND is unchanged. No score change. |
| 2026-11-27 | minor | G0732: MROUND rounds the count `x/m` to 14 decimal places before rounding half away, reproducing all 181 measured Excel ties (`6.05,0.1` → `6`, `0.95,0.1` → `1`, `2.505,0.01` → `2.5`, `2.675,0.01` → `2.68`). No score change. |
| 2026-11-27 | minor | G0716: WORKDAY floors fractional day offsets; WORKDAY.INTL with zero days returns its start even with every day marked as weekend. Nonzero all-weekend requests still return `#VALUE!`; no score change. |
| 2026-11-27 | minor | G0715: DATEDIF YD rolls a February 29 anniversary to March 1 in a non-leap year: 2024-02-29 to 2025-03-01 returns 0; an end date of 2025-02-28 still returns 365. MD and other units are unchanged (`day_datedif_leap_anniversary.rs`); function counts and parity estimates are unchanged. |
| 2026-11-27 | minor | G0738: XMATCH and XLOOKUP read a blank lookup value (a blank cell or a written empty argument) as blank, not zero: it matches only blank entries, ranks above numbers for next smaller / larger, and empty text does not match a blank cell; MATCH / VLOOKUP keep zero coercion, as measured in Excel (`xlookup_blank_needle_measured.rs`, from storytold/gridcraft#4256 by gmrmad1) |
| 2026-11-27 | minor | XMATCH and XLOOKUP binary search (search mode 2 / -2) no longer stop at the first equal entry: they remember it and keep bisecting, toward the start for 2 and the end for -2, so a sorted run of equal values gives its first (2) or last (-2) entry; a blank compares above every value before the descending flip. Matches all 252 measured rows (`xmatch_binary_duplicates_measured.rs`) |
| 2026-11-27 | minor | G0729: XMATCH and XLOOKUP binary search (search mode 2 / -2) run a plain bisection that stops at the first equal entry it lands on, and next smaller / larger take the final bound, as measured in Excel; unsorted data, data sorted the other way and runs of equal values now match (P02-169/P02-170; `day_xmatch_binary_bisection.rs`) |
| 2026-11-27 | minor | ACCRINT with calc_method FALSE and settlement before a first_interest more than one period after an issue on a coupon date accrues only from the coupon date one period before first_interest (negative when settlement is earlier); an issue inside a period still adds its part of that period; a first_interest below serial 1 is #NUM! (`accrint_measured.rs`, from storytold/gridcraft#4233) |
| 2026-11-27 | minor | DATE caps a large positive day argument at 32,767, as measured in Excel (`day_date_large_day.rs`) |
| 2026-11-27 | minor | XNPV gives #NUM! for a discount rate of zero or below, as Excel documents; positive rates are unchanged (`day_xnpv_rate_domain.rs`) |
| 2026-11-27 | minor | G0712: SUMSQ and MEDIAN also return the first error of a computed argument (`-E2`, `1/0`, `N(E2)`) before an error read from a reference, like Excel (`SUMSQ(<#REF!>,-<#VALUE!>)` is `#VALUE!`); bare and parenthesized references and `IF(TRUE,E2)` keep the first error in order |
| 2026-11-26 | minor | G0711: TEXT and cell date formats recognize explicit Korean `[$-412]` / `[$-ko-KR]` weekday and month names, plus `aaa` / `aaaa` weekday tokens; quoted and escaped letters stay literal (P02-135, P02-136; no score change). |
| 2026-11-26 | minor | G0708: linear approximate XMATCH/XLOOKUP rank text (including empty text) above numbers; next-smaller text lookups over `{1,2,3}` select 3 and its return value. Protected synthetic regressions use the operator-supplied calcprobes1125b observations (P02-129/P02-130); no score or denominator change. |
| 2026-11-26 | minor | AMORLINC and AMORDEGRC reject a negative fractional period (`-0.5`) with #NUM! before truncating; a period between 0 and 1 is not the purchase period: AMORLINC answers as period 1 and AMORDEGRC answers 0, as measured in Excel (storytold/gridcraft#4069; `day_amor_fractional_period.rs`) |
| 2026-11-26 | minor | G0706: COUPDAYBS, COUPDAYS, COUPDAYSNC, COUPNCD and COUPPCD accept a 1900-system schedule whose previous coupon date is 31 December 1899 (serial 0): settlement 1 to a 30 June maturity, semiannual basis 0, gives 1, 180, 179, 182 and 0. COUPNUM still returns `#NUM!` there (`day_coupon_epoch_boundary.rs`) |
| 2026-11-26 | minor | G0705: TBILLPRICE, TBILLYIELD and TBILLEQ reject maturity 367 at settlement 0 and accept maturity 426 at settlement 60 in the 1900 system; accepted values use the full 366-day difference, including a negative yield above par (P02-123, P02-124; calcprobes1125b, 2026-11-25/26). No score or denominator change. |
| 2026-11-24 | minor | VSTACK and HSTACK keep an error read from a cell or held in an array as one element of the result; only a direct scalar error argument (`NA()`, `1/0`) gives that single error. IFERROR and IFNA with an array fallback over an array value pick the fallback element by element (#4130) |
| 2026-11-24 | minor | Financial edges as Excel: YEARFRAC/ACCRINTM actual/actual count 1900 as 365 days and year 9999 in full; PRICEMAT/YIELDMAT US 30/360 count settlement to maturity as DIM - A; an omitted required argument of DISC, INTRATE, PRICEDISC, RECEIVED is #N/A; an overflowing intermediate no longer gives #NUM! (`financial_edges_excel.rs`, ports of storytold/gridcraft#4157, #4172, #4154, #4191, #4181, #4177) |
| 2026-11-24 | minor | CELL without a reference describes the active cell when the sheet calculates (an edit, Calculate Now, or opening the file), not the formula's own cell, as Excel, so the highlight-the-active-row rule `CELL("row")=CELL("row",A1)` works (from storytold/gridcraft#3662 by Morzilla) |
| 2026-11-24 | minor | INT rounds down the value taken to 15 significant digits, as FLOOR.MATH and Excel: `INT(3-2^-51)` is 3, `INT(-3-2^-51)` is -3, a difference visible in 15 digits still counts (`excel_edge_1124_tests.rs`, from storytold/gridcraft#4378) |
| 2026-11-24 | minor | EVEN and ODD take the ceiling of the stored value below 2^53, as Excel: `EVEN(4+2^-50)` is 6, `ODD(3+2^-51)` is 5 (from storytold/gridcraft#4343) |
| 2026-11-24 | minor | MATCH with match_type -1 gives the first of equal descending entries, as Excel: `MATCH(1,{2,1,1},-1)` is 2; ascending searches still give the last (from storytold/gridcraft#4406) |
| 2026-11-24 | minor | PROB needs its weights to total 1 to 15 significant digits, as Excel compares numbers: `{0.5,0.50000001}` is `#NUM!`, ten weights of 0.1 still work (from storytold/gridcraft#4379) |
| 2026-11-24 | minor | DB answers a period between 0 and 1 as the first period, and with a life under a year answers period 1 with the last-period formula: `DB(1000,100,0.5,1,6)` is 249.975, `DB(1000,100,0.5,1,12)` is `#NUM!` (from storytold/gridcraft#4062) |
| 2026-11-24 | minor | AGGREGATE options outside 0 to 7 (8, -1, -0.5, "8") are #VALUE! and a k argument read through a reference that holds an error is #VALUE!; SUBTOTAL/AGGREGATE COUNT passes over error cells and COUNTA counts them; a formula leaves a cell out of SUBTOTAL only when it really calls SUBTOTAL or AGGREGATE, not when the name sits in quoted text; measured in Excel (`aggregate_upstream_1124.rs`, from storytold/gridcraft#4347, #4344, #4348, #4349) |
| 2026-11-24 | minor | SMALL and LARGE (and AGGREGATE 14/15) check the rank as given (below 1 or above the count is #NUM!), then round a fraction down for SMALL and up for LARGE, and return the rank's error before the data's; QUARTILE and QUARTILE.INC refuse a negative quart; FREQUENCY skips error bins and, with no numeric bin, counts against a single bin 0; as Excel (from storytold/gridcraft#4338, #4341, #4340, #4342) |
| 2026-11-24 | minor | Statistical edge cases measured in Excel: SKEW.P of fewer than three numbers is #DIV/0!; NEGBINOM.DIST probability 1, BINOM.INV probability or alpha of 0 or 1, and BETA.INV probability 0 or 1 are #NUM!; PERCENTRANK.EXC of one number is 1 (from storytold/gridcraft#4035, #4036, #4037, #4061, #4064 by Hamza0101) |
| 2026-11-23 | minor | Text sorts and compares with Excel's collation in SORT, SORTBY, MATCH/XMATCH/LOOKUP and `< = >`: symbols before digits before letters, hyphens, dashes and apostrophes only break ties (`ab` < `ac` < `a-c`), `ß` = `ss`, `æ` = `ae`, accented letters right after their base letter (`e` < `é` < `f`); measured in Excel (`text_collation_excel.rs`, from storytold/gridcraft#3458 by haisondb35-blip) |
| 2026-11-23 | minor | Recalculate workbook before saving (on by default): in manual calculation mode every save, copy and CSV/HTML export recalculates the workbook first, so the file holds current results; `formulas.calculationOptions` takes `recalculateBeforeSave` (from storytold/gridcraft#3553 by iluebbe) |
| 2026-11-23 | minor | HYPGEOM.DIST and HYPGEOMDIST give 0 (or 1 cumulative above the support) for a sample count the draw can't produce, instead of #NUM!; only k < 0, n > N or K > N stay #NUM!, as Excel (from storytold/gridcraft#3004) |
| 2026-11-22 | minor | BESSELI and BESSELK return Excel's values: orders 0 and 1 use the Abramowitz & Stegun 9.8.1-9.8.8 approximations with their printed coefficients, BESSELK higher orders recur upward from those, and BESSELI higher orders use Miller's downward recurrence normalised by that I0 (from storytold/gridcraft#2835 by Harrison-Booth) |
| 2026-11-22 | minor | SORT, SORTBY and Data > Sort order numbers by their exact value, as Excel does: 0.3 sorts before `=0.1+0.2` ascending; `=` and criteria still compare at 15 significant digits (#2503) |
| 2026-11-22 | minor | Date text with a month name reads as Excel reads it (storytold/gridcraft#1359 by Harrison-Booth, #1342): touching or spaced parts (`1Jan`, `Mar 15`, `Sept 5`, `15Mar2024`), month and year (`March 2024`, `Jan2021`) and a month then 1-2 digits as a day of the current year (`Jan-21`) or else a two-digit year (`Jan 32`), in DATEVALUE, VALUE, text arithmetic, cell entry and CSV import; `4.Mar.2026`, `4 Mar, 2026`, `1Jan, 2021`, `32Jan` and `2021Jan` stay text (`date_text_month_names.rs`). |
| 2026-11-22 | minor | IFERROR in a chain of formulas deeper than the 64 calculated in one go: a fallback it does not use is no longer counted as a dependency, so a fallback that refers back to the chain is not reported as a circular reference; a used one still is (port of storytold/gridcraft#2156) (`unused_error_fallback.rs`). |
| 2026-11-22 | minor | POISSON.DIST, BINOM.DIST, BINOM.DIST.RANGE and HYPGEOM.DIST (and POISSON, BINOMDIST, HYPGEOMDIST) return #NUM! for a negative count before truncating it (`POISSON.DIST(-0.5,2,FALSE)` is #NUM!, not the value at 0), as measured in Excel; HYPGEOM.DIST accepts a zero sample size, zero population successes, and a population that truncates to 0 (`HYPGEOM.DIST(0,0,0,0.5,FALSE)` is 1) (`distribution_counts_check_the_sign_before_truncating`) |
| 2026-11-22 | minor | AGGREGATE 1-13 need references and MATCH/VLOOKUP/HLOOKUP give `#N/A` for a scalar number table; XIRR without both signs is `#N/A`; AMORDEGRC gives `#NUM!` for a first period date equal to the purchase date and for a life under 3 years other than 1 or 2 or strictly between 4 and 5; ACCRINTM requires par (from storytold/gridcraft#2796 and #2856) |
| 2026-11-22 | minor | Number literals as Excel stores them: a typed number (cell entry or a literal in a typed formula) keeps its first 15 significant digits, cut not rounded (`=12345678901234567890-12345678901234500000` is 0); formula literals must be 0 or from 1E-309 to 9.99999999999999E+307 (`=1E+308` and `=1E-310` are refused, literals below the smallest normal number read as 0); formulas read from files keep every digit (ports of storytold/gridcraft#2781 and #2957) (`typed_numbers_15_digits.rs`, `number_literals_excel.rs`). |
| 2026-11-22 | minor | SUMIF, SUMIFS, COUNTIFS, AVERAGEIF(S), MAXIFS and MINIFS over references read the first criteria range in full, later criteria ranges only where earlier pairs matched, and the target range only where every pair matched, as Excel does (observed with synthetic workbooks). A formula in an unselected cell that refers back to the function is no longer a false circular reference; selected cells that lead back are still circular. COUNTIF, and SUMIF/AVERAGEIF without a sum range, read their whole range as before (from #1344) |
| 2026-11-22 | minor | Text is capped at 32,767 UTF-16 code units like Excel: `&` and CONCATENATE cut (`LEN(REPT("x",20000)&REPT("x",20000))` is 32767), CONCAT and TEXTJOIN give `#CALC!` (were `#VALUE!`), `cell.set`, `range.setValues` and CSV/TSV fields cut longer text; REPT counts UTF-16 units (from storytold/gridcraft#2656) |
| 2026-11-26 | minor | T.INV.2T and TINV: probability zero with one degree of freedom returns `#DIV/0!` (other degrees stay `#NUM!`); probabilities above one and below two return the negative t whose upper tail is half the probability, as Excel computes them |
| 2026-11-27 | minor | REGEXTEST, REGEXEXTRACT and REGEXREPLACE accept PCRE2 lookahead, lookbehind, backreferences (`\1`, `\k<name>`) and atomic groups (were `#VALUE!`): a pattern the `regex` crate cannot parse is compiled by `fancy-regex` with a backtrack limit of 1,000,000 steps, past which the result is `#VALUE!`; patterns `regex` accepts are unchanged |
| 2026-11-16 | minor | G0475: Generate GetPivotData done: in formula point mode a click on a PivotTable value, subtotal or grand total cell inserts `GETPIVOTDATA("<data field>",<report corner>,"<field>",<item>,...)` (`pivot.getPivotDataFormula`; option `options.generateGetPivotData`, on by default) (`pivot_generate_getpivotdata.rs`, `formula_point_getpivotdata.rs`). |
| 2026-11-16 | minor | IFS and SWITCH return the number 0 for an omitted chosen result or default (`=IFS(TRUE,)&"x"` is `0x`), and COUNT counts the empty value of an omitted IF branch (`=COUNT(IF(TRUE,))` is 1), as measured in Excel; IF, CHOOSE, IFERROR, IFNA and LET still return an empty value (`switch_ifs_omitted_result_tests.rs`) |
| 2026-11-15 | minor | G0428: NOW() and TODAY() (and the `&D`/`&T` header fields, "Today" conditional formats, Ctrl+; and the year for dates typed without one) read the computer's local wall clock with daylight saving, as Excel does, instead of UTC (`crates/calc/tests/local_clock.rs`). |
| 2026-11-15 | minor | G0422: TREND, GROWTH, LINEST and LOGEST reject known_x's with more than one row and more than one column for a one-cell known_y's with `#REF!`, before checking size or x values; single-row and single-column x are unchanged. |
| 2026-11-15 | minor | COUNTIF(S), SUMIF(S), AVERAGEIF(S), MAXIFS and MINIFS return an error written as a range argument (`=SUMIF(#REF!,">0")` is `#REF!`, not 0), as Excel does; error cells inside a real range are unchanged. `^` and POWER take the real root of a negative base when 1/y, at 15 significant digits, is an odd whole number (`(-8)^(1/3)` = -2); other fractional powers of a negative base stay `#NUM!` (`criteria_ref_error_tests.rs`) |
| 2026-11-12 | minor | TREND, GROWTH, LINEST and LOGEST with a one-cell known_y's read it as one observation: every known_x's cell in a single row or column is an x variable, new_x's needs the same cell count (else `#REF!`) and the result is one value; with a constant every slope is 0 and the intercept is y, without one the fit goes to the x with the largest absolute value, as Excel does, instead of `#REF!` (`regression_one_cell_y_excel.rs`) |
| 2026-11-12 | minor | Formulas from files without dynamic-array metadata: GROUPBY's row_fields, values and filter_array (and PIVOTBY's row_fields, col_fields, values and filter_array) take arrays, not implicit intersection, so a filter such as `E1:E10>3` works as in Excel (`legacy_groupby_filter_array.rs`) |
| 2026-11-12 | minor | MAKEARRAY with a fractional rows or cols (such as 2.7) gives `#VALUE!` instead of rounding down, as Excel does (`makearray_size_excel.rs`) |
| 2026-11-12 | minor | The spill operator `A1#` on a formula cell with no spilled range (a single value, an error, or a blocked `#SPILL!`) refers to that one cell, as Excel does, instead of `#REF!`; a constant or blank cell is still `#REF!` (`spill_operator_single_value_excel.rs`) |
| 2026-11-11 | minor | MID, REPLACE, FIND and SEARCH count UTF-16 code units, so positions after an emoji agree with Excel; half a surrogate pair becomes U+FFFD (`text_positions_utf16_excel.rs`) |
| 2026-11-11 | minor | Month-end maturities: COUPDAYS with basis 1 measures the coupon period on dates stepped back from maturity one period at a time with the day clamped (31 Aug, 28 Feb, 28 Aug…), ending at the first such date after settlement and starting one period earlier (on the month end when that date is one); COUPDAYBS basis 0 from an end-of-February coupon date to a 31st keeps the 31st (COUPDAYSNC follows). PRICE, YIELD and DURATION keep COUPNCD - COUPPCD as the period length (`coup_eom_excel.rs`) |
| 2026-11-11 | minor | AMORLINC and AMORDEGRC with basis 1 or 3 count a purchase on 29 February as 28 February in the first period, as Excel does (`amor_feb_end_excel.rs`) |
| 2026-11-11 | minor | MATCH with match_type -1 probes the first entry of the lookup value's type before bisecting, as Excel does: smaller than the lookup value gives `#N/A`, equal gives that position, so ascending or unsorted data answers like Excel (`MATCH(1,{1..10},-1)` is 1, `MATCH(5,{1..10},-1)` is `#N/A`). Sorted data is unchanged; VLOOKUP, HLOOKUP and LOOKUP share the helper but only search ascending (`match_binary_search_excel.rs`) |
| 2026-11-11 | minor | G0314: a LAMBDA that is not called is a value of its own kind: TYPE gives 128, ERROR.TYPE `#N/A`, ISERROR/ISERR FALSE (a cell left holding one still shows `#CALC!`); GROUPBY and PIVOTBY take PERCENTOF (each group's sum over the total of the filtered values) and `HSTACK`/`VSTACK` of functions (one value column per function, headed by its name), as Excel does (`lambda_value_groupby_excel.rs`) |
| 2026-11-11 | minor | Number to text (`&`, CONCATENATE, LEN, EXACT) rounds to 15 significant digits (an exact tie goes toward zero) and writes plain digits below 1E+20 (`2^53` → `9007199254740990`, `1E+20` → `1E+20`) and fixed decimals down to 1E-15 (`1E-15` → `0.000000000000001`); LOWER and PROPER lowercase Σ to ς unless a letter or digit follows (`LOWER("ΑΣ1")` → `ασ1`, `LOWER("Σ")` → `ς`), as Excel does (`number_text_sigma_excel.rs`) |
| 2026-11-11 | minor | CUMIPMT and CUMPRINC round a fractional start period up and end period down (an empty span gives 0) and keep a fractional nper for the payment and balances, as Excel does (`cumipmt_fractional_excel.rs`) |
| 2026-11-11 | minor | DISC, INTRATE, RECEIVED, PRICEDISC and YIELDDISC with basis 1 over at most a year divide by 366 when the span holds a 29 February (or lies in one leap year), else 365, like YEARFRAC(settlement, maturity, 1), instead of the settlement year's length, as Excel does (`disc_family_basis1_excel.rs`) |
| 2026-11-11 | minor | PRICEMAT and YIELDMAT with basis 1 use one year length for all three fractions, the one YEARFRAC(issue, settlement, 1) divides by (365 or 366 within a year, else the average of the calendar years spanned), as Excel does (`pricemat_yieldmat_excel.rs`) |
| 2026-11-11 | minor | G0306: PRICE, YIELD, DURATION and MDURATION count settlement to the next coupon as E - A under actual/360 and actual/365 (not actual days); YIELD with one period left counts settlement to redemption on the 30/360 calendar for bases 0 and 4 and in actual days for bases 2 and 3; COUPDAYSNC basis 4 counts 30E/360 days directly, as in Excel (`bond_dsc_tests.rs`) |
| 2026-11-11 | minor | DISC, INTRATE, RECEIVED, PRICEDISC and YIELDDISC with basis 1 over more than a year divide by the average length of the calendar years spanned, like YEARFRAC (365.3 for 2008-2017), as Excel does (`disc_family_basis`) |
| 2026-11-11 | minor | G0304: ACCRINT matches Excel 365 for calc_method FALSE (a settlement before first_interest gives a negative amount) and for every basis: the span after the coupon date before settlement (or one period before first_interest) is one ratio over that period's length, and each earlier quasi-coupon period counts on its own (`accrint_excel.rs`) |
| 2026-11-11 | minor | G0301: with several error arguments, SUM, PRODUCT, MAX/MIN, AVERAGE, STDEV/VAR, AND/OR/XOR, TEXTJOIN, CONCAT and NPV return the first error of a computed argument (a literal, `-A1`, `A1+0`, `1/0`, a function result) before any error inside a reference, like Excel (`SUM(<#REF!>,-<#VALUE!>)` is `#VALUE!`); functions with fixed arguments and operators keep the first error in order (`error_precedence.rs`) |
| 2026-11-11 | minor | AND, OR and XOR skip a typed-in text argument that is not TRUE/FALSE, like text in a reference (`AND("1",1)` is TRUE; `#VALUE!` only when nothing logical is left); PHONETIC of a number is `#N/A`, as in Excel (`logical_text_args.rs`) |
| 2026-11-10 | minor | G0268: a formula that calls a cube function keeps the value it shows (the one saved in the file) through every recalculation, as Excel does without a cube connection; a newly entered one is `#N/A`; dependents calculate from the kept value and save keeps it (`cube_keeps_saved_value.rs`) |
| 2026-11-10 | minor | TEXT and cell display: `[h]`/`[m]` after a seconds code show Excel 365's value (half a day plus the seconds of the minute, as elapsed hours or minutes: `TEXT(3.14159,"s:m"" @ hour ""[hh]")` = `53:23 @ hour 1293`) |
| 2026-11-10 | minor | G0250: with iterative calculation off, a circular reference keeps the value it shows (cached, or 0 when just entered) instead of `#CIRC!`, dependents calculate from it, and open + save keeps it (`circular_keeps_value.rs`) |
| 2026-11-09 | minor | Legacy formulas from files (.xlsx without `cm`, .xlsb without dynamic-array metadata, .xls) calculate with implicit intersection instead of spilling or showing `#SPILL!`, as Excel does (`legacy_implicit_intersection.rs`) |
| 2026-11-09 | minor | Dropped the stale "Scope of what's missing" rows for the exponential-smoothing forecast functions and the odd-period bond functions (ODDFPRICE, ODDFYIELD, ODDLPRICE, ODDLYIELD), which are implemented. |
| 2026-11-08 | minor | G0210: Recounted function coverage from the CLI; PERCENTOF and TRIMRANGE are implemented, with 10 missing and 9 stubs remaining. |
| 2026-11-06 | minor | INDIRECT resolves unquoted existing sheet names starting with a digit, including A1 and converted R1C1 text. |
| 2026-11-05 | minor | INDIRECT resolves unquoted existing sheet names starting with a digit, including A1 and converted R1C1 text. |
| 2026-11-05 | minor | IF returns an empty value for an omitted value_if_true / value_if_false, so CONCATENATE joins it as ""; a cell showing the IF result still shows 0 |
| 2026-11-04 | minor | GCD and LCM reject negative fractional arguments before truncation; scalar and range regressions in the extracted math tests preserve positive truncation and signed-zero behavior; estimates unchanged |
| 2026-11-04 | minor | SUBTOTAL 3 and 103 (COUNTA) count a cell holding an error instead of returning it, as in Excel; SUBTOTAL's other function numbers and AGGREGATE are unchanged |
| 2026-11-04 | minor | G0099: GROUPBY and PIVOTBY omit a detected header row from both data and output when `field_headers` is omitted, matching Excel mode 1; explicit modes and detection rules are unchanged. |
| 2026-11-03 | minor | INDIRECT of an array of texts gives an array of references to SUMIF, COUNTIF, AVERAGEIF and the *IFS functions, which return one result per reference; `ROW(1:3)` lists all three rows on a sheet whose used range is smaller |
| 2026-11-03 | minor | IRR's Newton solver checks its scaled polynomial residual before accepting a small step; a tiny step with a large residual continues iterating |
| 2026-11-03 | minor | GROUPBY: a total depth of 2 or more adds a subtotal line for each group of the leading key columns (after the group, or before it for a negative depth) and labels the last line Grand Total; a depth past the key columns, or above 1 with `field_relationship` 1, is `#VALUE!`, as in Excel (#1456 item 1) |
| 2026-11-01 | minor | Python in cells row: Python mode in the formula bar |
| 2026-11-01 | minor | Python in cells (stored, not run): `#PYTHON!`, `#BUSY!`, `#TIMEOUT!` and `#BLOCKED!` done, with their `ERROR.TYPE` numbers; `PY` still counted as missing |
| 2026-11-01 | minor | TEXT: a lowercase `e+` / `e-` exponent code makes the format invalid (`TEXT(3.14159,"#,##0.00e+00")` is `#VALUE!`), like Excel 365; uppercase `E+` / `E-` and cell display formats are unchanged |
| 2026-11-01 | minor | TEXT and cell display resolve minutes after seconds and apply elapsed totals to matching plain time codes within each section |
| 2026-11-01 | minor | TEXT of a negative value with an elapsed-only format (`[h]`, `[m]`, `[s]`, no date or AM/PM codes) prints a leading minus, matching Excel; cell display unchanged |
| 2026-11-01 | minor | `TEXT(n,"General")` matches Excel: the minus sign is outside the 11-character budget and fixed notation is kept when it shows as many digits (`0.000000001`) |
| 2026-10-31 | minor | BIN2*, HEX2* and OCT2* reject surrounding spaces and tabs in source strings with `#NUM!`, matching Excel; plain unpadded values remain valid |
| 2026-10-31 | minor | DEC2BIN, DEC2HEX and DEC2OCT validate `places` before returning negative two's-complement output, and Boolean places return `#VALUE!`, matching Excel |
| 2026-10-31 | minor | BITLSHIFT and BITRSHIFT return `0` for zero operands shifted beyond 53 bits in either direction; nonzero operands retain the `#NUM!` limit, matching Excel |
| 2026-10-31 | minor | UNICHAR returns `#N/A` for U+FDD0–U+FDEF and U+FFFE/U+FFFF on every plane; adjacent valid characters and existing invalid-range/surrogate errors remain unchanged, matching Excel |
| 2026-10-31 | minor | UPPER, LOWER and PROPER use single-character casing: `UPPER("Straße")` keeps ß, `LOWER("İ")` returns i, and `PROPER("İSTANBUL")` returns Istanbul, matching Windows Excel 16.0 build 20527 in LCID 1033 |
| 2026-10-31 | minor | FIXED and DOLLAR format the rounded number's shortest decimal representation before padding requested fractional zeroes, so 1.1 at 16 places and 1.005 at 20 places do not expose binary noise; measured in Windows Excel 16.0 build 20527, LCID 1033 |
| 2026-10-31 | minor | FIXED accepts output through 255 characters; DOLLAR accepts output through 254. Windows Excel 16.0 build 20527 (LCID 1033) confirmed the distinct cutoffs with grouped and ungrouped values, signs, currency layout and decimal places |
| 2026-10-31 | minor | DOLLAR uses the input sign for negative amounts that round to zero at nonnegative decimal places (`DOLLAR(-0.0001,0)` is `($0)`); when negative decimal places round to zero, Excel returns `$0`. Exact zero and negative zero stay unsigned; FIXED still returns `0` for `FIXED(-0.0001,0)` |
| 2026-10-31 | minor | F.DIST, F.DIST.RT, F.INV and F.INV.RT accept degrees of freedom at the 10-billion boundary; F.INV uses the complementary tail, with a gamma-tail limit when numerator degrees dominate, to preserve inverse accuracy; values above the limit remain invalid |
| 2026-10-31 | minor | T.DIST returns `#DIV/0!` in density mode and `#NUM!` in cumulative mode when degrees truncate to zero; negative integer degrees remain `#NUM!` |
| 2026-10-31 | minor | Student-t density uses an asymptotic log-gamma ratio for large degrees of freedom, avoiding cancellation while preserving bounded work; checked against Excel at 100 million and 10 billion degrees |
| 2026-10-31 | minor | T.INV probability zero returns `#DIV/0!`, while other out-of-range probabilities and invalid degrees remain `#NUM!`; T.INV.2T keeps its separate boundary behavior |
| 2026-10-31 | minor | GAMMA.DIST density at x=0 and shape 1 returns `#NUM!` for all positive scales; the cumulative branch and other shape boundaries are unchanged |
| 2026-11-10 | minor | Data-array statistics (PERCENTILE, QUARTILE, LARGE, SMALL, RANK, TRIMMEAN, ...) read a one-cell reference like any other: text, TRUE/FALSE and empty cells are ignored, so `PERCENTILE(A1,0.3)` with text in A1 is `#NUM!` (was `#VALUE!`) |
| 2026-11-10 | minor | Legacy formulas: an IF whose result is one value (`AVERAGE(ABS(IF(FREQUENCY(…)>0,1)))`) tests the first value of an array condition, and an array constant as a lookup value (`VLOOKUP({"a","b"},…)`) takes its first element, as Excel does (`legacy_array_value_positions.rs`) |
| 2026-11-10 | minor | Legacy formulas: T over a multi-cell reference reads its top-left cell instead of implicit intersection (`T(H12:J12)` is `""` when H12 is a number), and SUMPRODUCT counts text in a one-cell range as zero (`SUMPRODUCT(G30:G30,I30:I30)` with G30 = "4" is 0) |
| 2026-11-11 | minor | TEXT rejects time formats with two elapsed codes (`[h]:[mm]`) or a larger plain unit before the elapsed code (`h [m]`) with `#VALUE!`, like Excel |
| 2026-11-12 | minor | RTD, DATESTRING and NUMBERSTRING are known functions answering `#N/A` (no real-time data servers; East Asian text only), as English Excel does, instead of `#NAME?`; by name 514 / 523 |
| 2026-10-31 | minor | WEIBULL.DIST returns zero at x=0 in both density and cumulative modes, including shape below one; negative x remains `#NUM!` |
| 2026-10-31 | minor | BINOM.DIST and BINOM.DIST.RANGE reject trial counts above 2,147,483,646 after truncation |
| 2026-10-31 | minor | BETA.DIST density returns `#NUM!` at the lower endpoint with alpha less than or equal to 1 and upper endpoint with beta less than or equal to 1; cumulative behavior is unchanged |
| 2026-10-31 | minor | HARMEAN returns `#N/A` when array or reference inputs contain no numbers; nonpositive numeric observations remain `#NUM!` |
| 2026-10-31 | minor | YEARFRAC basis 0 tests the end-31 rule against the original start day; MOD returns `#NUM!` from a quotient of 1.1259E12; PERCENTRANK returns `#DIV/0!` from significance 309 and 15 significant digits from 15 (Excel 16) |
| 2026-10-27 | minor | ECMA.CEILING added to the functions that are in our library but not on Microsoft's list (with USDOLLAR), so the counts don't change |
| 2026-10-26 | minor | IMSQRT uses Excel's polar route with its cosine reduction, so `IMSQRT("-4")` is `1.22514845490862E-16+2i` as in Excel (exact `2i` before); the rows list the IM* differences still open |
| 2026-10-25 | minor | LAMBDA row: a LAMBDA that calls itself more than 140 times, and a formula nested past the depth limit, give `#NUM!` (#1809; nesting gave `#CALC!` before). `=Foo(1)` where the defined name Foo holds `#N/A` gives `#N/A`, not `#NAME?` |
| 2026-10-23 | minor | Number text coercion (VALUE, arithmetic, typed entry): a dollar sign before accounting parentheses (`$(1,234)`, `$ (5)`) and a percent sign after them (`(5)%`) read as negatives; `(-5)`, `((5))`, `($-5)`, `$5%`, `$(5)%` and dates or times in parentheses are `#VALUE!`, as observed in Excel 365 |
| 2026-10-23 | minor | INDEX with only a row index on a reference of several rows and columns (`INDEX(A1:C3,2)`, `INDEX(A1:C3,0)`) is `#REF!`, as observed in Excel, so it also fails as a range endpoint and inside other functions; an empty column argument (`INDEX(A1:C3,2,)`) still gives the row. Checked that a column array with one index stays a 1×1 array (`TYPE` 64), which is what Excel returns |
| 2026-10-21 | minor | SUBTOTAL and AGGREGATE charge every argument against the evaluator's 16-million-cell limit before scanning; a value in XFD1048576 no longer makes `SUBTOTAL(9,A:XFD)` read the whole sheet (#2175) |
| 2026-10-19 | minor | LET and LAMBDA names compare case-insensitively in any script, as in Excel: `=LET(dług,100,DŁUG*2)` is 200 (was #NAME?); also LET-bound lambdas called or passed by name (`żar(2)`, `MAP(…,Λ)`), `ISOMITTED`, and formula-bar alias translation (one shared `gridcraft_formula::same_name`, which matches `ß` with `ẞ` and keeps dotless `ı` apart from `i`) |
| 2026-10-19 | minor | Long flat operator chains (#916): 4,096 operands (Excel's 8,192-character limit) no longer overflow the stack when entered, filled, adjusted or saved; chains past 64 operands are no longer saved as dynamic-array formulas; Spanish entry no longer refuses chains past 256 operands |
| 2026-10-17 | minor | 15-significant-digit comparison moved from missing to done (#57), and the resolved caveats on the 3-D reference, dynamic-array and legacy-array rows cleared (#140, #133, #139, #156) |
| 2026-10-16 | minor | FORECAST.ETS gap interpolation uses a forward-only known-point scan instead of rescanning each gap for every missing value; numerical behavior and missing-point limits are preserved (#1042) |
| 2026-10-15 | minor | XIRR follows Excel's bisection (answers bit for bit, about 1e-8 from the exact root; dates before the first allowed; guess <= -1 is `#NUM!`); IRR uses Newton on the discount factor (`IRR` of -100, 19 zeros, 1E-5 is `#NUM!` like Excel; guess <= -1 is `#VALUE!`) |
| 2026-10-20 | minor | XIRR counts a blank cash-flow cell as 0 and ignores a blank date next to a blank or 0 flow, instead of returning `#VALUE!`; XNPV now returns the `#NUM!` Excel gives for a blank or text value or a blank date after the first row, and `#VALUE!` for a blank value or date in the first row (observed on synthetic workbooks); XIRR with a 0 or blank first flow returns Excel's tiny value (about 2.98e-9), and a first nonzero flow with a blank date reads the date as day 0 |
| 2026-10-15 | minor | Iterative calculation: Maximum Iterations and Maximum Change are set in File › Options › Formulas (dropped "no Options dialog yet") |
| 2026-10-15 | minor | MEDIAN and AGGREGATE median use an overflow-safe midpoint (#1579); regressions cover finite extremes, tiny values and dependent recalculation |
| 2026-10-15 | minor | ADDRESS quotes a sheet name the way Excel does: names that read as an A1 cell (`A1`) or an R1C1 reference (`R1C1`, `RC`) and names starting with `.` get quotes; `TRUE` / `FALSE` stay bare (#1458) |
| 2026-10-14 | minor | SORT, SORTBY and Data > Sort (including the AutoFilter and table sorts) order numbers exactly, as Excel 365 does: 0.3 sorts before `=0.1+0.2` (0.30000000000000004) ascending and after it descending, in either input order. UNIQUE, RANK / RANK.EQ / RANK.AVG, LARGE, SMALL and MODE were already exact, also as observed; `=` and COUNTIF keep comparing at 15 significant digits |
| 2026-10-14 | minor | MATCH, XMATCH, VLOOKUP, HLOOKUP, XLOOKUP and LOOKUP compare numbers exactly in every match and search mode, as Excel 365 does: `MATCH(0.1+0.2,{0.3},0)` is `#N/A` and 0.3 sorts below 0.30000000000000004 in approximate and binary search. `=`, SWITCH and the criteria functions (COUNTIF(S), SUMIF(S), AVERAGEIF(S), MAXIFS…) keep comparing at 15 significant digits, also as observed |
| 2026-10-14 | minor | Analysis ToolPak value arguments (EOMONTH, WORKDAY, YEARFRAC, COUPDAYS, DISC, BIN2DEC, IM* and the rest, observed in Excel 365) give `#VALUE!` for a multi-cell reference instead of lifting it |
| 2026-10-13 | minor | Clear reports changed stored cells sparsely, including those beyond the first million coordinates; dependent formulas and removed spills update, while clearing empty merges still unblocks spills (#1032) |
| 2026-10-14 | minor | Set precision as displayed: results, spills and typed or reformatted numbers are stored as their format shows them when the option is on (#1343) |
| 2026-10-14 | minor | Number-to-text (`&`, CONCAT, TEXTJOIN, VALUETOTEXT, the IM functions' complex text, and also formula printing, pivot and chart labels) rounds to 15 significant digits before choosing decimal or scientific, so `=(1E15-0.5)&""` is `1E+15`, not `1000000000000000`; and below 1 it switches to scientific when the decimal would be longer than 21 characters (sign not counted), as Excel caches IMCSCH/IMEXP/IMTAN results: `1.28233995888454E-06`, so `9.99999999999999E-09` (was `0.00000001`), but `0.0000692361330972509`. Only 15-digit positive mantissas are Excel-verified; the limit for shorter mantissas and for negatives is inferred |
| 2026-10-14 | minor | Bounded references up to 1,048,576 cells (`D3:AZ400`) keep their full shape instead of stopping at the used range, so `SUMPRODUCT(D3:AZ400*B3:B400,(A3:A400=x)*(D1:AZ1=y))` broadcasts like Excel and `ROWS`, `COUNTBLANK` and `--(r="")` count the blanks; references that run to the edge of the sheet (`A:A`) still stop at the used range (#1010) |
| 2026-10-14 | minor | RATE follows Excel's iteration (secant, 200 steps, 1e-7 by step and value): `RATE(5,0,-100,0)` is -0.999999409145182 like Excel instead of `#NUM!`, `RATE(4,0,-0.0001,100)` is `#NUM!` like Excel instead of 30.62 |
| 2026-10-13 | minor | Legacy formulas from files (no dynamic-array metadata) evaluate with implicit intersection: cells differing from Excel's cached values 68,964 → 49,866 across 4,224 test-corpus workbooks (none gets more) |
| 2026-10-13 | minor | Clear reports changed stored cells sparsely, including those beyond the first million coordinates; dependent formulas and removed spills update, while clearing empty merges still unblocks spills (#1032) |
| 2026-10-12 | minor | GETPIVOTDATA added: 514 / 523 by name, 505 working |
| 2026-10-12 | minor | USDOLLAR added as a Compatibility function (not on Microsoft's list, so the counts don't change); MIRR with no positive flow is -1, COUNTIF's bare `"<="` / `">="` skip empty strings, INDIRECT with `a1` = FALSE gives `#REF!` for A1-style text (#738) |
| 2026-10-11 | minor | TEXT / number formats fixed against Excel-cached results: fraction literals and zero fractions, `0` denominators zero padded, `?` pads the thousands separator, booleans use the text section (226 mismatches → 0 in 352 TEXT cells) |
| 2026-10-11 | minor | Iterative calculation: circular references iterate up to Maximum Iterations / Maximum Change when enabled |
| 2026-10-11 | minor | Trim-reference operators (`:.`, `.:`, `.:.`) and unbracketed `[[#This Row],Col]` done; dropped the stale "Scope of what's missing" rows for TRIMRANGE, PERCENTOF, BAHTTEXT and the trim references |
| 2026-10-11 | minor | Fixes from the cached-value oracle (`gridcraft-cli check`): MODE / MODE.SNGL / MODE.MULT give `#VALUE!` for text in a direct argument or single-cell reference; `VALUE("")` is `#VALUE!`; SUMPRODUCT with a text scalar argument is `#VALUE!`; ADDRESS leaves `[Book]Sheet` unquoted; VLOOKUP / HLOOKUP / LOOKUP / MATCH approximate match bisect like Excel on unsorted mixed-type data; XLOOKUP / XMATCH binary search compares across types in sort order; SUBTOTAL leaves out filtered rows for every function number (table and sheet AutoFilters) |
| 2026-10-11 | minor | ODDFPRICE, ODDFYIELD, ODDLPRICE, ODDLYIELD added: Financial 55 / 55; 505 / 523 by name, 496 working |
| 2026-10-11 | minor | PERCENTOF and EUROCONVERT added: 503 / 523 by name, 494 working |
| 2026-10-11 | minor | BAHTTEXT added: 502 / 523 by name, 493 working |
| 2026-10-11 | minor | TRIMRANGE added (the trim-reference operators not yet): 502 / 523 by name, 493 working |
| 2026-10-11 | minor | FORECAST.ETS, .CONFINT, .SEASONALITY, .STAT added (AAA exponential smoothing; Excel's optimiser is undocumented, so last digits on noisy data may differ): 505 / 523 by name, 496 working |
| 2026-10-10 | major | Created: 501 / 523 by name, 492 working, per category, against Microsoft's published list |

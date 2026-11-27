use super::{CT_PIVOT_CACHE_DEF, CT_PIVOT_CACHE_REC, CT_PIVOT_TABLE, NS_REL};
use super::{
    CUSTOM_SUBTOTALS, CellRef, Ctx, DateSystem, EXT_GC_DATA_FIELD, EXT_X14_FIELD, EXT_X14_TABLE, EXT_XPDL_TABLE, El, HashMap, IoError, MAX_FIELDS,
    PivotArea, PivotAreaField, PivotAreaItem, PivotAreaReference, PivotCalcField, PivotConditionalFormat, PivotDateGroup, PivotField, PivotFilter,
    PivotFormat, PivotFunc, PivotLayout, PivotScopeItem, PivotShowAs, PivotSort, PivotTable, PivotValue, RangeRef, VALUES_FIELD, abs_range,
    func_caption, func_from, number_to_text, quote_sheet, same, serial_from_iso_ymd,
};
use gridcraft_model::{PreservedPart, PreservedPivot, PreservedRel};

/// A cache field as read.
#[derive(Clone, Debug, Default)]
struct FieldIn {
    name: String,
    database: bool,
    /// Shared item captions.
    items: Vec<String>,
    /// (base field, grouping, group item captions); grouping `None` = unsupported grouping.
    group: Option<(Option<usize>, Option<PivotDateGroup>, Vec<String>)>,
    /// A calculated field's formula.
    formula: Option<String>,
}

impl FieldIn {
    fn labels(&self) -> &[String] {
        match &self.group {
            Some((_, _, items)) if !items.is_empty() => items,
            _ => &self.items,
        }
    }
}

#[derive(Clone, Debug, Default)]
struct CacheIn {
    source: String,
    fields: Vec<FieldIn>,
    /// Set when the PivotTables on this cache are kept as they are, not modelled.
    kept: Option<KeptSource>,
    /// The cache asks for a refresh on open (`refreshOnLoad`) and wasn't refreshed by this app.
    refresh_on_load: bool,
    /// Something in the cache was left out when it was read (it warned).
    lossy: bool,
}

/// Where the data of a PivotTable GridCraft keeps unchanged (doesn't model) comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeptSource {
    /// A range or name in another workbook.
    OtherWorkbook,
    /// A data connection of the workbook (`xl/connections.xml`) other than its Data Model.
    Connection,
    /// The workbook's Data Model (Power Pivot), through its model connection.
    DataModel,
}

impl KeptSource {
    pub(crate) fn describe(self) -> &'static str {
        match self {
            KeptSource::OtherWorkbook => "another workbook",
            KeptSource::Connection => "a data connection",
            KeptSource::DataModel => "the workbook's Data Model",
        }
    }
}

/// A PivotTable GridCraft doesn't model (its data is in another workbook, a data connection or
/// the Data Model), kept unchanged for saving.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExternalPivot {
    /// The id of the sheet's relationship to the PivotTable part.
    pub rel_id: String,
    /// The pivot cache definition part it uses.
    pub cache_part: String,
    pub source: KeptSource,
}

/// The PivotTables of a sheet: those modelled, and those kept as they are.
#[derive(Debug, Default)]
pub struct SheetPivots {
    pub tables: Vec<PivotTable>,
    /// The parts each modelled PivotTable was read from (see [`PreservedPivot`]).
    pub kept: Vec<PreservedPivot>,
    pub external: Vec<ExternalPivot>,
}

/// Workbook-level pivot cache lookup, filled from `<pivotCaches>`; caches are parsed once.
#[derive(Default)]
pub struct CachesIn {
    by_id: HashMap<u32, String>,
    parsed: HashMap<String, Option<CacheIn>>,
    next_id: u32,
    /// The parts of each cache as read (definition, records), for keeping them; `None` when
    /// they can't be kept.
    raw: HashMap<String, Option<(PreservedPart, Option<PreservedPart>)>>,
    /// The workbook's data connections (`connectionId` → whether it is the Data Model's).
    connections: HashMap<u32, bool>,
}

impl CachesIn {
    pub fn new(wb_xml: &El, wb_rels: &[crate::package::Rel]) -> CachesIn {
        let mut by_id = HashMap::new();
        if let Some(pc) = wb_xml.child("pivotCaches") {
            for c in pc.kids("pivotCache") {
                if let (Some(id), Some(rid)) = (c.attr_u32("cacheId"), c.attr("id"))
                    && let Some(r) = wb_rels.iter().find(|r| r.id == rid)
                {
                    by_id.insert(id, r.target.clone());
                }
            }
        }
        CachesIn { by_id, parsed: HashMap::new(), next_id: 1, raw: HashMap::new(), connections: HashMap::new() }
    }

    /// Cache parts reached by PivotTables, including tables that could not be imported.
    pub(crate) fn used_parts(&self) -> impl Iterator<Item = &str> {
        self.parsed.keys().map(String::as_str)
    }

    pub(crate) fn connection_source(&self, id: u32) -> Option<KeptSource> {
        self.connections.get(&id).map(|model| if *model { KeptSource::DataModel } else { KeptSource::Connection })
    }

    /// Reads the ids of the workbook's data connections (`xl/connections.xml`), which caches on a
    /// connection or the Data Model name by `connectionId`.
    pub fn read_connections(&mut self, cx: &mut Ctx<'_>, wb_rels: &[crate::package::Rel]) {
        let Some(r) = wb_rels.iter().find(|r| r.kind == "connections" && !r.external) else { return };
        let Ok(Some(x)) = cx.optional_xml(&r.target) else { return };
        for c in x.kids("connection").take(MAX_CONNECTIONS) {
            let Some(id) = c.attr_u32("id") else { continue };
            // The model connection: `<x15:connection model="1">` in its extension list (Excel
            // also gives it `<dbPr command="Model">`).
            let x15_model = c.child("extLst").is_some_and(|l| l.kids("ext").filter_map(|e| e.child("connection")).any(|x| x.flag("model", false)));
            let dbpr_model = c.attr("type") == Some("5") && c.child("dbPr").and_then(|d| d.attr("command")) == Some("Model");
            self.connections.insert(id, x15_model || dbpr_model);
        }
    }
}

/// Most data connections read from `xl/connections.xml`.
const MAX_CONNECTIONS: usize = 100_000;

fn item_label_el(e: &El, sys: DateSystem) -> String {
    let v = e.attr("v").unwrap_or("");
    match e.name.as_str() {
        "m" => "(blank)".into(),
        "n" => v.trim().parse::<f64>().ok().filter(|n| n.is_finite()).map(number_to_text).unwrap_or_else(|| v.to_string()),
        "b" => if matches!(v.trim(), "1" | "true") { "TRUE" } else { "FALSE" }.into(),
        // Cache dates count real days from the epoch, as Excel writes them (see `iso`).
        "d" => crate::sheet_read::parse_iso_datetime_with(v, |y, m, d| serial_from_iso_ymd(sys, y, m, d))
            .map(number_to_text)
            .unwrap_or_else(|| v.to_string()),
        _ => v.to_string(),
    }
}

fn read_cache(cx: &mut Ctx<'_>, part: &str, sheet_name: &str, connections: &HashMap<u32, bool>) -> Option<CacheIn> {
    // A cache that can't be read loses its PivotTable: say so instead of dropping it silently.
    // An oversized cache is refused before it inflates, so warning and opening the rest is safe.
    let x = match cx.optional_xml(part) {
        Ok(Some(x)) => x,
        Ok(None) => {
            cx.warn(format!("a PivotTable's cache {part} is missing or could not be read; kept as plain cells"));
            return None;
        }
        Err(IoError::TooLarge(m)) => {
            cx.warn(format!("a PivotTable's cache is too large to read ({m}); kept as plain cells"));
            return None;
        }
        Err(e) => {
            cx.warn(format!("a PivotTable's cache could not be read ({e}); kept as plain cells"));
            return None;
        }
    };
    if x.name != "pivotCacheDefinition" {
        cx.warn(format!("{part} is not a pivot cache definition; its PivotTable was kept as plain cells"));
        return None;
    }
    let src = x.child("cacheSource");
    let ty = src.and_then(|s| s.attr("type")).unwrap_or("worksheet");
    // A data connection or the Data Model (OLAP): kept as it is when the workbook has that
    // connection.
    if ty == "external" {
        let model = src.and_then(|s| s.attr_u32("connectionId")).and_then(|id| connections.get(&id).copied());
        let Some(model) = model else {
            cx.warn("a PivotTable's data connection is not in the workbook; kept as plain cells");
            return None;
        };
        let kept = if model { KeptSource::DataModel } else { KeptSource::Connection };
        return Some(CacheIn { kept: Some(kept), ..CacheIn::default() });
    }
    if ty != "worksheet" {
        cx.warn(format!("PivotTables with a data source of type \"{ty}\" are not supported; kept as plain cells"));
        return None;
    }
    let ws = src.and_then(|s| s.child("worksheetSource"));
    // A source in another workbook: `r:id` names the cache's link to that workbook's path.
    // One that names no relationship at all is read from this workbook's sheet of that name,
    // which stands in for it (with a warning).
    if let Some(rid) = ws.and_then(|w| w.attr("id")) {
        let rels = cx.pkg.rels(part).unwrap_or_default();
        let linked = rels.iter().any(|r| r.id == rid && r.external && crate::passthrough::is_workbook_path_rel(&r.kind));
        if linked {
            return Some(CacheIn { kept: Some(KeptSource::OtherWorkbook), ..CacheIn::default() });
        }
        if rels.iter().any(|r| r.id == rid) {
            cx.warn("a PivotTable's source is in another workbook that its cache doesn't name; kept as plain cells");
            return None;
        }
        cx.warn("a PivotTable's source is in another workbook the file doesn't link to; it is read from this workbook's sheet of the same name");
    }
    let source = match ws {
        Some(w) if w.attr("name").is_some_and(|n| !n.trim().is_empty()) => w.attr("name").unwrap_or("").trim().to_string(),
        Some(w) => {
            let r = w.attr("ref").map(|r| r.replace('$', "")).and_then(|r| RangeRef::parse(&r));
            let Some(r) = r else {
                cx.warn("a PivotTable's source reference is missing or invalid; kept as plain cells");
                return None;
            };
            let sheet = w.attr("sheet").filter(|s| !s.is_empty()).unwrap_or(sheet_name);
            format!("{}!{}", quote_sheet(sheet), abs_range(&r))
        }
        None => {
            cx.warn("a PivotTable's cache has no worksheet source; kept as plain cells");
            return None;
        }
    };
    let sys = cx.date_system;
    let mut fields = Vec::new();
    let mut truncated = false;
    if let Some(cf) = x.child("cacheFields") {
        for f in capped(cf.kids("cacheField"), &mut truncated) {
            let items = f.child("sharedItems").map(|si| si.children.iter().map(|e| item_label_el(e, sys)).collect()).unwrap_or_default();
            let group = f.child("fieldGroup").map(|g| {
                let base = g.attr_u32("base").map(|b| b as usize);
                let by = match g.child("rangePr").map(|r| r.attr("groupBy").unwrap_or("range")) {
                    Some("years") => Some(PivotDateGroup::Years),
                    Some("quarters") => Some(PivotDateGroup::Quarters),
                    Some("months") => Some(PivotDateGroup::Months),
                    Some("days") => Some(PivotDateGroup::Days),
                    _ => None,
                };
                let gi = g.child("groupItems").map(|gi| gi.children.iter().map(|e| item_label_el(e, sys)).collect()).unwrap_or_default();
                (base, by, gi)
            });
            fields.push(FieldIn {
                name: f.attr("name").unwrap_or("").to_string(),
                database: f.flag("databaseField", true),
                items,
                group,
                formula: f.attr("formula").map(str::to_string),
            });
        }
    }
    if truncated {
        cx.warn(format!("{part}: cache fields past {MAX_FIELDS} were dropped; its PivotTables may be incomplete"));
    }
    if fields.is_empty() {
        cx.warn("a PivotTable's cache has no fields; kept as plain cells");
        return None;
    }
    // Calculated items (§18.10.1.9) live on the cache; they aren't modelled.
    if x.child("calculatedItems").is_some() {
        cx.warn("calculated items in PivotTables are not supported");
    }
    let refresh_on_load = x.flag("refreshOnLoad", false) && x.attr("refreshedBy") != Some(super::REFRESHED_BY);
    Some(CacheIn { source, fields, kept: None, refresh_on_load, lossy: false })
}

/// A part's bytes for keeping: `None` when it is missing, unreadable or Strict Open XML (what is
/// saved is Transitional).
fn raw_part(cx: &mut Ctx<'_>, part: &str, content_type: &str) -> Result<Option<PreservedPart>, IoError> {
    let data = match cx.pkg.read(part) {
        Ok(Some(d)) => d,
        Ok(None) => return Ok(None),
        Err(IoError::TooLarge(m)) => return Err(IoError::TooLarge(m)),
        Err(_) => return Ok(None),
    };
    if data.windows(STRICT_NS.len()).any(|w| w == STRICT_NS) {
        return Ok(None);
    }
    // The styles part's ids it uses, so they can be renumbered on save.
    let (dxfs, num_fmts) = crate::passthrough::style_refs(cx, &data).unwrap_or_default();
    Ok(Some(PreservedPart { name: part.to_string(), content_type: content_type.to_string(), data: data.into(), rels: vec![], dxfs, num_fmts }))
}

const STRICT_NS: &[u8] = b"http://purl.oclc.org/ooxml/";

/// The definition and records parts of a cache, as read (once per cache).
fn raw_cache(cx: &mut Ctx<'_>, caches: &mut CachesIn, cache_part: &str) -> Result<Option<(PreservedPart, Option<PreservedPart>)>, IoError> {
    if let Some(c) = caches.raw.get(cache_part) {
        return Ok(c.clone());
    }
    let kept = match raw_part(cx, cache_part, CT_PIVOT_CACHE_DEF)? {
        None => None,
        Some(mut def) => {
            // The records part: the relationship the root's `r:id` names, else the first one.
            let root_rid = crate::xml::parse(&def.data).ok().and_then(|x| x.attr("id").map(str::to_string));
            let rels = cx.pkg.rels(cache_part)?;
            let recs: Vec<&crate::package::Rel> = rels.iter().filter(|r| r.kind == "pivotCacheRecords" && !r.external).collect();
            let rel = recs.iter().find(|r| root_rid.as_deref() == Some(r.id.as_str())).or_else(|| recs.first());
            let records = match rel {
                Some(r) => {
                    let records = raw_part(cx, &r.target, CT_PIVOT_CACHE_REC)?;
                    if records.is_some() {
                        def.rels.push(PreservedRel {
                            id: r.id.clone(),
                            rel_type: format!("{NS_REL}/pivotCacheRecords"),
                            target: r.target.clone(),
                            external: false,
                        });
                    }
                    records
                }
                None => None,
            };
            Some((def, records))
        }
    };
    caches.raw.insert(cache_part.to_string(), kept.clone());
    Ok(kept)
}

/// Reads the PivotTables related to a worksheet part, with the parts each was read from (to keep
/// when its cache can't be rebuilt on save). Those whose source is in another workbook, a data
/// connection or the Data Model are listed in [`SheetPivots::external`] (with a warning), not
/// modelled.
pub fn read_pivots(cx: &mut Ctx<'_>, caches: &mut CachesIn, sheet_part: &str, sheet_name: &str) -> Result<SheetPivots, IoError> {
    let rels = cx.pkg.rels(sheet_part)?;
    let mut out = SheetPivots::default();
    for rel in rels.iter().filter(|r| r.kind == "pivotTable" && !r.external) {
        let Some(x) = cx.optional_xml(&rel.target)? else { continue };
        if x.name != "pivotTableDefinition" {
            cx.warn(format!("{} is not a PivotTable definition; skipped", rel.target));
            continue;
        }
        // The cache: the table's own relationship, else the workbook's cache id.
        let trels = cx.pkg.rels(&rel.target)?;
        let cache_part = trels
            .iter()
            .find(|r| r.kind == "pivotCacheDefinition" && !r.external)
            .map(|r| r.target.clone())
            .or_else(|| x.attr_u32("cacheId").and_then(|id| caches.by_id.get(&id).cloned()));
        let Some(cache_part) = cache_part else {
            cx.warn(format!("PivotTable in {} has no cache; kept as plain cells", rel.target));
            continue;
        };
        let cache = match caches.parsed.get(&cache_part) {
            Some(c) => c.clone(),
            None => {
                let before = cx.warned;
                let mut c = read_cache(cx, &cache_part, sheet_name, &caches.connections);
                if let Some(c) = &mut c {
                    c.lossy = cx.warned > before;
                }
                caches.parsed.insert(cache_part.clone(), c.clone());
                c
            }
        };
        let Some(cache) = cache else { continue };
        if let Some(source) = cache.kept {
            let name = x.attr("name").unwrap_or("");
            let from = source.describe();
            cx.warn(format!(
                "PivotTable \"{name}\" on sheet \"{sheet_name}\" gets its data from {from}: it is kept for saving as it is, but can't be edited or refreshed here"
            ));
            out.external.push(ExternalPivot { rel_id: rel.id.clone(), cache_part, source });
            continue;
        }
        let before = cx.warned;
        if let Some(mut pt) = read_table(cx, &x, &cache, caches.next_id) {
            caches.next_id = caches.next_id.saturating_add(1);
            // A refresh on open rebuilds the report from the model: one read with something left
            // out would come out different from what the file shows, so it keeps its saved cells.
            if cache.refresh_on_load {
                if cache.lossy || cx.warned > before {
                    cx.warn(format!("PivotTable \"{}\" isn't refreshed on open, so it shows the values saved in the file", pt.name));
                } else {
                    pt.refresh_on_load = true;
                }
            }
            if let Some(table) = raw_part(cx, &rel.target, CT_PIVOT_TABLE)?
                && let Some((def, records)) = raw_cache(cx, caches, &cache_part)?
            {
                let cache_id =
                    x.attr_u32("cacheId").or_else(|| caches.by_id.iter().filter(|(_, t)| **t == cache_part).map(|(id, _)| *id).min()).unwrap_or(0);
                out.kept.push(PreservedPivot { id: pt.id, name: pt.name.clone(), table, cache_id, cache: def, records });
            }
            out.tables.push(pt);
        }
    }
    Ok(out)
}

/// A pivot field's data items (not subtotal or grand-total items).
fn items_of(e: &El) -> Vec<&El> {
    e.child("items").map(|it| it.kids("item").filter(|i| i.attr("t").is_none_or(|t| t == "data")).collect()).unwrap_or_default()
}

/// Whether a `<pivotField>` shows subtotals: custom subtotal functions (Field Settings ›
/// Subtotals › Custom, `sumSubtotal` and the like, ECMA-376 §18.10.1.69) turn them on as
/// well as `defaultSubtotal`.
fn field_subtotals(e: &El) -> bool {
    has_custom_subtotals(e) || e.flag("defaultSubtotal", true)
}

fn has_custom_subtotals(e: &El) -> bool {
    CUSTOM_SUBTOTALS.iter().any(|a| e.flag(a, false))
}

/// The x14 element of an `<extLst><ext uri>` (e.g. `x14:pivotField`), if present.
fn x14_ext<'a>(e: &'a El, uri: &str) -> Option<&'a El> {
    let ext = e.child("extLst")?.kids("ext").find(|x| x.attr("uri").is_some_and(|u| u.eq_ignore_ascii_case(uri)))?;
    ext.children.first()
}

/// A pivot field's sort by value, from its `<autoSortScope>`: the data field (dataFields
/// position) the scope's Values reference (`4294967294`) names, and the other references as
/// (cache field, index into that field's `<items>`). `Err(())` for a scope GridCraft can't
/// represent (a reference naming no item or several).
type AutoSort = Result<(usize, Vec<(usize, usize)>), ()>;

fn auto_sort_scope(e: &El) -> Option<AutoSort> {
    let refs = e.path(&["autoSortScope", "pivotArea", "references"])?;
    let r = refs.kids("reference").find(|r| r.attr("field") == Some(VALUES_FIELD))?;
    let data = r.child("x").and_then(|x| x.attr_u32("v"))? as usize;
    let mut scope = Vec::new();
    for r in refs.kids("reference").filter(|r| r.attr("field") != Some(VALUES_FIELD)) {
        let xs: Vec<&El> = r.kids("x").collect();
        match (r.attr_u32("field"), xs.as_slice()) {
            (Some(f), [x]) if !r.flag("byPosition", false) && !r.flag("relative", false) => match x.attr_u32("v") {
                Some(v) => scope.push((f as usize, v as usize)),
                None => return Some(Err(())),
            },
            _ => return Some(Err(())),
        }
    }
    Some(Ok((data, scope)))
}

/// (source column name, date grouping) of a cache field used on an axis.
fn field_ref(cx: &mut Ctx<'_>, cache: &CacheIn, i: usize) -> Option<(String, PivotDateGroup)> {
    let f = cache.fields.get(i)?;
    if f.formula.is_some() {
        cx.warn("calculated PivotTable fields are not supported");
        return None;
    }
    match &f.group {
        Some((base, by, _)) => {
            let by = match by {
                Some(b) => *b,
                None => {
                    cx.warn(format!("PivotTable grouping of \"{}\" is not supported; the field is ungrouped", f.name));
                    PivotDateGroup::None
                }
            };
            let base_name = if f.database { f.name.clone() } else { base.and_then(|b| cache.fields.get(b))?.name.clone() };
            Some((base_name, by))
        }
        None if !f.database => {
            cx.warn(format!("PivotTable field \"{}\" (grouped items) is not supported", f.name));
            None
        }
        None => Some((f.name.clone(), PivotDateGroup::None)),
    }
}

fn read_table(cx: &mut Ctx<'_>, x: &El, cache: &CacheIn, id: u32) -> Option<PivotTable> {
    let mut pt = PivotTable { id, ..PivotTable::default() };
    if let Some(n) = x.attr("name").filter(|n| !n.trim().is_empty()) {
        pt.name = n.to_string();
    } else {
        pt.name = format!("PivotTable{id}");
    }
    pt.source = cache.source.clone();
    pt.cache_fields = cache.fields.iter().filter(|f| f.database).map(|f| f.name.clone()).collect();
    let Some(loc) = x.child("location").and_then(|l| l.attr("ref")).and_then(|r| RangeRef::parse(&r.replace('$', ""))) else {
        cx.warn(format!("PivotTable \"{}\" has no valid location; kept as plain cells", pt.name));
        return None;
    };
    // Field lists are capped, and a field is used once (Excel puts a field on one axis, once):
    // each use walks the field's items.
    // A list cut at the cap is reported, so an incomplete PivotTable can be told apart.
    let mut truncated = false;
    let pfs: Vec<&El> = x.child("pivotFields").map(|p| capped(p.kids("pivotField"), &mut truncated)).unwrap_or_default();
    let pf = |i: usize| pfs.get(i).copied();
    let mut used_fields = std::collections::HashSet::new();
    let mut idx_list = |name: &str, attr: &str| -> Vec<i64> {
        x.child(name)
            .map(|e| capped(e.children.iter().filter_map(|f| f.attr_i64(attr)).filter(|&i| i < 0 || used_fields.insert(i)), &mut truncated))
            .unwrap_or_default()
    };
    let row_x = idx_list("rowFields", "x");
    let col_x = idx_list("colFields", "x");
    let mut page_fields = std::collections::HashSet::new();
    let pages: Vec<&El> = x
        .child("pageFields")
        .map(|p| capped(p.kids("pageField").filter(|f| f.attr_i64("fld").is_none_or(|i| page_fields.insert(i))), &mut truncated))
        .unwrap_or_default();

    // Layout from the first axis field (pivotField defaults: compact and outline on).
    let first_axis = row_x.iter().chain(col_x.iter()).find(|i| **i >= 0).and_then(|i| pf(*i as usize));
    let (compact, outline) = match first_axis {
        Some(f) => (f.flag("compact", true), f.flag("outline", true)),
        None => (x.flag("compact", true), x.flag("outline", false)),
    };
    pt.layout = if compact {
        PivotLayout::Compact
    } else if outline {
        PivotLayout::Outline
    } else {
        PivotLayout::Tabular
    };
    if let Some(f) = first_axis {
        pt.subtotals = x14_ext(x, EXT_XPDL_TABLE)
            .and_then(|e| e.attr("EnabledSubtotalsDefault"))
            .map_or_else(|| field_subtotals(f), |v| v == "1" || v.eq_ignore_ascii_case("true"));
        pt.subtotals_top = f.flag("subtotalTop", true);
    }
    pt.grand_totals_rows = x.flag("colGrandTotals", true);
    pt.grand_totals_cols = x.flag("rowGrandTotals", true);
    pt.show_headers = x.flag("showHeaders", true);
    pt.row_header_caption = x.attr("rowHeaderCaption").map(str::to_string);
    pt.col_header_caption = x.attr("colHeaderCaption").map(str::to_string);
    pt.enable_show_details = x.flag("enableDrill", true);
    pt.style = x.child("pivotTableStyleInfo").and_then(|s| s.attr("name")).unwrap_or("").to_string();
    let caption = |a: &str| x.attr(a).filter(|c| !c.is_empty()).map(str::to_string);
    pt.row_header_caption = caption("rowHeaderCaption");
    pt.col_header_caption = caption("colHeaderCaption");
    pt.data_caption = caption("dataCaption").filter(|c| c != "Values");
    pt.grand_total_caption = caption("grandTotalCaption");
    pt.empty_caption = caption("missingCaption").filter(|_| x.flag("showMissing", true));
    pt.show_values_row = !x14_ext(x, EXT_X14_TABLE).is_some_and(|e| e.flag("hideValuesRow", false));
    pt.classic_layout = x.flag("gridDropZones", false);
    if x.child("calculatedItems").is_some() || x.path(&["filters", "filter"]).is_some() {
        cx.warn(format!("PivotTable \"{}\": calculated items and label/value filters are not supported", pt.name));
    }

    let mut filters: Vec<PivotFilter> = Vec::new();

    // Reserve real database fields before walking the layout: an unsupported group may
    // precede its base on another axis, but must not displace that base's own position.
    let real_fields: Vec<&str> = row_x
        .iter()
        .chain(&col_x)
        .copied()
        .chain(pages.iter().filter_map(|p| p.attr_i64("fld")))
        .filter(|i| *i >= 0)
        .filter_map(|i| cache.fields.get(i as usize))
        .filter(|f| f.database && f.formula.is_none())
        .map(|f| f.name.as_str())
        .collect();
    let mut placed: Vec<(String, PivotDateGroup)> = Vec::new();
    let mut place = |cx: &mut Ctx<'_>, i: usize, name: &str, group: PivotDateGroup| {
        let Some(field) = cache.fields.get(i) else { return false };
        // Supported date groups remain distinct cache fields. Ungrouped copies and
        // repeated axis entries would otherwise produce XML that Excel cannot open.
        let replaced = !field.database && group == PivotDateGroup::None && real_fields.iter().any(|n| same(n, name));
        // Exact names: two cache fields that differ only by case are two fields.
        if replaced || placed.iter().any(|(n, g)| n == name && *g == group) {
            cx.warn(format!(
                "PivotTable \"{}\": field \"{}\" duplicates \"{}\" after ungrouping; removed from the layout",
                pt.name, field.name, name
            ));
            return false;
        }
        placed.push((name.to_string(), group));
        true
    };

    // Per axis field (in rows-then-columns order): its cache field and its sort by value.
    let mut sort_by: Vec<Option<AutoSort>> = Vec::new();
    let mut axis_ix: Vec<usize> = Vec::new();
    let table_subtotals = pt.subtotals;
    // Lower-cased names of the fields already filtered on an axis, the first of which wins (as
    // `same` compares them): scanning the filters for each field would be quadratic.
    let mut axis_filtered: std::collections::HashSet<String> = std::collections::HashSet::new();
    // (fields, position of Σ Values (`-2`) among them)
    let mut axis = |cx: &mut Ctx<'_>, list: &[i64], filters: &mut Vec<PivotFilter>| -> (Vec<PivotField>, Option<usize>) {
        let mut v = Vec::new();
        let mut values_at = None;
        for &i in list {
            if i == -2 {
                values_at = Some(v.len());
                continue;
            }
            if i < 0 {
                continue;
            }
            let i = i as usize;
            let Some((name, group)) = field_ref(cx, cache, i) else { continue };
            if !place(cx, i, &name, group) {
                continue;
            }
            let labels: &[String] = cache.fields.get(i).map(|f| f.labels()).unwrap_or(&[]);
            let mut f = PivotField { source_col: name.clone(), date_group: group, sort: PivotSort::None, ..PivotField::default() };
            let mut by = None;
            if let Some(e) = pf(i) {
                f.sort = match e.attr("sortType") {
                    Some("ascending") => PivotSort::Asc,
                    Some("descending") => PivotSort::Desc,
                    _ => PivotSort::None,
                };
                by = auto_sort_scope(e);
                f.caption = e.attr("name").filter(|n| !n.is_empty()).map(str::to_string);
                let custom = has_custom_subtotals(e);
                if custom {
                    cx.warn(format!("PivotTable field \"{name}\": custom subtotal functions are not supported; it shows the automatic subtotal"));
                }
                let own = field_subtotals(e);
                f.subtotal = (own != table_subtotals).then_some(own);
                f.repeat_labels = x14_ext(e, EXT_X14_FIELD).is_some_and(|x| x.flag("fillDownLabels", false));
                if group == PivotDateGroup::None {
                    f.number_format = e
                        .attr_u32("numFmtId")
                        .filter(|id| *id != 0)
                        .and_then(|id| crate::tables::builtin_format(id).map(str::to_string).or_else(|| cx.num_fmts.get(&id).cloned()));
                }
                let items = items_of(e);
                let lab = |it: &El| it.attr_u32("x").and_then(|k| labels.get(k as usize)).cloned();
                f.collapsed_items = items.iter().filter(|it| !it.flag("sd", true)).filter_map(|it| lab(it)).collect();
                f.item_captions = items.iter().filter_map(|it| Some((lab(it)?, it.attr("n").filter(|n| !n.is_empty())?.to_string()))).collect();
                // Not auto-sorted: the `<items>` list fixes the order, even when it happens to be
                // cache order (new items follow it). The engine shows date groups in date order,
                // so they keep a list only when it was reordered.
                let xs: Vec<u32> = items.iter().filter_map(|it| it.attr_u32("x")).collect();
                let reordered = xs.windows(2).any(|w| w[0] > w[1]);
                if f.sort == PivotSort::None && (group == PivotDateGroup::None || reordered) {
                    f.item_order = items.iter().filter_map(|it| lab(it)).collect();
                }
                if items.iter().any(|it| it.flag("h", false)) && axis_filtered.insert(name.to_lowercase()) {
                    let shown: Vec<String> = items.iter().filter(|it| !it.flag("h", false)).filter_map(|it| lab(it)).collect();
                    filters.push(PivotFilter { source_col: name.clone(), selected: Some(shown) });
                }
            }
            sort_by.push(by);
            axis_ix.push(i);
            v.push(f);
        }
        (v, values_at)
    };
    let mut axis_filters = Vec::new();
    let (rows, rows_values) = axis(cx, &row_x, &mut axis_filters);
    let (columns, cols_values) = axis(cx, &col_x, &mut axis_filters);
    let mut page_filters = Vec::new();
    for p in &pages {
        let Some(i) = p.attr_i64("fld").filter(|i| *i >= 0).map(|i| i as usize) else { continue };
        let Some((name, group)) = field_ref(cx, cache, i) else { continue };
        // A page field on an axis field stays a filter (saved as that axis field's hidden items);
        // a grouped copy goes through the axis dedupe, and a repeated page filter is dropped.
        let copy = cache.fields.get(i).is_some_and(|f| !f.database);
        if (copy && !place(cx, i, &name, group)) || page_filters.iter().any(|f: &PivotFilter| same(&f.source_col, &name)) {
            continue;
        }
        let labels: &[String] = cache.fields.get(i).map(|f| f.labels()).unwrap_or(&[]);
        let selected = if let Some(k) = p.attr_u32("item") {
            // `item` counts the pivot field's items, whose `x` names the cache item (§18.10.1.45);
            // a field that lists no items counts the cache's.
            let shared = match pf(i).and_then(|e| e.child("items")) {
                Some(items) => {
                    items.kids("item").nth(k as usize).filter(|it| it.attr("t").is_none_or(|t| t == "data")).and_then(|it| it.attr_u32("x"))
                }
                None => Some(k),
            };
            let one = shared.and_then(|x| labels.get(x as usize)).map(|l| vec![l.clone()]);
            if one.is_none() {
                cx.warn(format!(
                    "PivotTable \"{}\": the item its report filter \"{name}\" shows isn't one of the field's values; it shows all",
                    pt.name
                ));
            }
            one
        } else {
            pf(i).and_then(|e| {
                let items = items_of(e);
                items.iter().any(|it| it.flag("h", false)).then(|| {
                    items
                        .iter()
                        .filter(|it| !it.flag("h", false))
                        .filter_map(|it| it.attr_u32("x").and_then(|k| labels.get(k as usize)).cloned())
                        .collect()
                })
            })
        };
        page_filters.push(PivotFilter { source_col: name, selected });
    }
    pt.rows = rows;
    pt.columns = columns;
    // Σ Values: where its `-2` entry is, else `dataOnRows` and `dataPosition`; after the last
    // field by default. In Columns it always comes last, as the column layout puts it there.
    pt.values_on_rows = rows_values.is_some() || (cols_values.is_none() && x.flag("dataOnRows", false));
    pt.values_position =
        if pt.values_on_rows { rows_values.or_else(|| x.attr_u32("dataPosition").map(|p| p as usize)).filter(|p| *p < pt.rows.len()) } else { None };
    filters.extend(page_filters);
    filters.extend(axis_filters);
    pt.filters = filters;

    // Values.
    // dataFields position -> value index.
    let mut data_value: Vec<Option<usize>> = Vec::new();
    if let Some(df) = x.child("dataFields") {
        truncated |= df.kids("dataField").nth(MAX_FIELDS).is_some();
        for d in df.kids("dataField").take(MAX_FIELDS) {
            data_value.push(None);
            let Some(i) = d.attr_u32("fld").map(|i| i as usize) else { continue };
            let Some(f) = cache.fields.get(i) else { continue };
            let func = match d.attr("subtotal") {
                None => PivotFunc::Sum,
                Some(s) => func_from(s).unwrap_or_else(|| {
                    cx.warn(format!("PivotTable function {s} is not supported; using Sum"));
                    PivotFunc::Sum
                }),
            };
            let exts = || d.child("extLst").into_iter().flat_map(|l| l.kids("ext"));
            // GridCraft's marker for a Distinct Count written as Count; ignored when the subtotal
            // was changed to something else since.
            let distinct = exts()
                .filter(|e| e.attr("uri") == Some(EXT_GC_DATA_FIELD))
                .filter_map(|e| e.child("summary"))
                .any(|e| e.attr("func") == Some("distinctCount"));
            let func = if distinct && func == PivotFunc::Count { PivotFunc::DistinctCount } else { func };
            let ext = exts().filter_map(|e| e.child("dataField")).find_map(|e| e.attr("pivotShowAs").map(str::to_string));
            let show_as = match (ext.as_deref(), d.attr("showDataAs")) {
                (Some("rankDescending"), _) => PivotShowAs::Rank,
                (Some(other), _) => {
                    cx.warn(format!("PivotTable show-values-as {other} is not supported"));
                    PivotShowAs::Normal
                }
                (None, None | Some("normal")) => PivotShowAs::Normal,
                (None, Some("percentOfTotal")) => PivotShowAs::PercentOfGrandTotal,
                (None, Some("percentOfCol")) => PivotShowAs::PercentOfColumnTotal,
                (None, Some("percentOfRow")) => PivotShowAs::PercentOfRowTotal,
                (None, Some("runTotal")) => PivotShowAs::RunningTotal,
                (None, Some(other)) => {
                    cx.warn(format!("PivotTable show-values-as {other} is not supported"));
                    PivotShowAs::Normal
                }
            };
            let number_format = d
                .attr_u32("numFmtId")
                .filter(|id| *id != 0)
                .and_then(|id| crate::tables::builtin_format(id).map(str::to_string).or_else(|| cx.num_fmts.get(&id).cloned()));
            let name = d.attr("name").map(str::to_string).unwrap_or_else(|| format!("{} of {}", func_caption(func), f.name));
            if let Some(last) = data_value.last_mut() {
                *last = Some(pt.values.len());
            }
            pt.values.push(PivotValue { source_col: f.name.clone(), func, name, show_as, number_format });
        }
    }
    // Sort scopes: each reference must name an item of a field on the other axis.
    let n_rows = pt.rows.len();
    let keys: Vec<(String, PivotDateGroup)> = pt.rows.iter().chain(pt.columns.iter()).map(|f| (f.source_col.clone(), f.date_group)).collect();
    let item_label = |j: usize, x: usize| -> Option<String> {
        let k = items_of(pf(j)?).get(x)?.attr_u32("x")?;
        cache.fields.get(j)?.labels().get(k as usize).cloned()
    };
    let mut sorts: Vec<Option<(usize, Vec<PivotScopeItem>)>> = Vec::with_capacity(sort_by.len());
    for (p, by) in sort_by.into_iter().enumerate() {
        let others = if p < n_rows { n_rows..keys.len() } else { 0..n_rows };
        let resolved = by.map(|by| {
            let (d, refs) = by?;
            let scope = refs
                .into_iter()
                .map(|(j, x)| {
                    let k = others.clone().find(|k| axis_ix.get(*k) == Some(&j)).ok_or(())?;
                    let (source_col, date_group) = keys.get(k).cloned().ok_or(())?;
                    Ok(PivotScopeItem { source_col, date_group, item: item_label(j, x).ok_or(())? })
                })
                .collect::<Result<Vec<_>, ()>>()?;
            Ok((d, scope))
        });
        if matches!(resolved, Some(Err(()))) {
            cx.warn(format!(
                "PivotTable \"{}\": a sort by value of \"{}\" has a scope that is not supported; it sorts by the label",
                pt.name,
                keys.get(p).map(|k| k.0.as_str()).unwrap_or("")
            ));
        }
        sorts.push(resolved.and_then(Result::ok));
    }
    let values = &pt.values;
    for (f, by) in pt.rows.iter_mut().chain(pt.columns.iter_mut()).zip(sorts) {
        let Some((d, scope)) = by else { continue };
        f.sort_by = data_value.get(d).copied().flatten().and_then(|v| values.get(v)).map(|v| v.name.clone());
        if f.sort_by.is_some() {
            f.sort_scope = scope;
        }
    }

    // Calculated fields of the cache (each PivotTable on it can use them); the first of a
    // lower-cased name wins, looked up in a set rather than by scanning the fields kept so far.
    let mut calc_names: std::collections::HashSet<String> = pt.calculated_fields.iter().map(|c| c.name.to_lowercase()).collect();
    for f in &cache.fields {
        if let Some(formula) = &f.formula
            && !f.name.trim().is_empty()
            && calc_names.insert(f.name.to_lowercase())
        {
            let formula = formula.trim();
            let formula = if formula.starts_with('=') { formula.to_string() } else { format!("={formula}") };
            pt.calculated_fields.push(PivotCalcField { name: f.name.clone(), formula });
        }
    }

    pt.formats = read_formats(cx, x, cache, &pt.name);
    pt.conditional_formats = read_conditional_formats(cx, x, cache, &pt.name);
    if truncated {
        cx.warn(format!("PivotTable \"{}\": field lists past {MAX_FIELDS} entries were dropped; the table is incomplete", pt.name));
    }

    pt.anchor = loc.start;
    let above = if pages.is_empty() { 0 } else { filter_rows(x, pages.len()).saturating_add(1) };
    // The filter area can be wider than a narrow report: each filter is a label and a value cell.
    let end_col =
        if pages.is_empty() { loc.end.col } else { loc.end.col.max(loc.start.col.saturating_add(filter_cols(x, pages.len()).saturating_sub(1))) };
    pt.last_range = Some(RangeRef::new(CellRef::new(loc.start.row.saturating_sub(above), loc.start.col), CellRef::new(loc.end.row, end_col)));
    Some(pt)
}

/// How many rows the report filters take above the report (§18.10.1.73): one filter per row,
/// wrapping to a new column after `pageWrap` of them, or with `pageOverThenDown` across a row,
/// wrapping to a new row after `pageWrap`. `pageWrap` 0 doesn't wrap.
fn filter_rows(x: &El, filters: usize) -> u32 {
    let wrap = x.attr_u32("pageWrap").map(|w| w as usize).filter(|w| *w > 0);
    let rows = if x.flag("pageOverThenDown", false) { wrap.map_or(1, |w| filters.div_ceil(w)) } else { wrap.map_or(filters, |w| filters.min(w)) };
    u32::try_from(rows).unwrap_or(u32::MAX)
}

/// How many columns the report filters take (§18.10.1.73): each column of filters is a label
/// and a value cell, with one empty column between columns of filters.
fn filter_cols(x: &El, filters: usize) -> u32 {
    let wrap = x.attr_u32("pageWrap").map(|w| w as usize).filter(|w| *w > 0);
    let groups = if x.flag("pageOverThenDown", false) { wrap.map_or(filters, |w| filters.min(w)) } else { wrap.map_or(1, |w| filters.div_ceil(w)) };
    u32::try_from(groups.saturating_mul(3).saturating_sub(1)).unwrap_or(u32::MAX)
}

/// Most `format` elements read per PivotTable.
const MAX_FORMATS: usize = 100_000;
/// Most `pivotArea` elements read per conditional format.
const MAX_CF_AREAS: usize = 16_384;
/// Most references read per pivot area, and items per reference.
const MAX_AREA_REFS: usize = 16_384;
const MAX_AREA_ITEMS: usize = 1_048_576;

/// A `field` attribute of a pivot area or reference: the data field (`-2`, or 4294967294 as
/// unsigned) or a cache field by name. `None` when it names no field of the cache.
fn area_field(cache: &CacheIn, v: &str) -> Option<PivotAreaField> {
    let i: i64 = v.trim().parse().ok()?;
    if i == -2 || i == 4_294_967_294 {
        return Some(PivotAreaField::Data);
    }
    let f = cache.fields.get(usize::try_from(i).ok()?)?;
    Some(PivotAreaField::Name(f.name.clone()))
}

/// The subtotal flags of a pivot area reference (§18.3.1.75).
pub(super) const SUBTOTAL_FLAGS: [&str; 13] = [
    "defaultSubtotal",
    "sumSubtotal",
    "countASubtotal",
    "avgSubtotal",
    "maxSubtotal",
    "minSubtotal",
    "productSubtotal",
    "countSubtotal",
    "stdDevSubtotal",
    "stdDevPSubtotal",
    "varSubtotal",
    "varPSubtotal",
    "applyToAll",
];

/// A pivot area, its fields and items named rather than indexed. `None` when a field index or
/// shared item index is out of range.
fn read_area(a: &El, cache: &CacheIn, pfs: &[&El]) -> Option<PivotArea> {
    let mut area = PivotArea {
        field: match a.attr("field") {
            Some(v) => Some(area_field(cache, v)?),
            None => None,
        },
        kind: a.attr("type").unwrap_or("normal").to_string(),
        data_only: a.flag("dataOnly", true),
        label_only: a.flag("labelOnly", false),
        grand_row: a.flag("grandRow", false),
        grand_col: a.flag("grandCol", false),
        cache_index: a.flag("cacheIndex", false),
        outline: a.flag("outline", true),
        offset: a.attr("offset").map(str::to_string),
        collapsed_levels_are_subtotals: a.flag("collapsedLevelsAreSubtotals", false),
        axis: a.attr("axis").map(str::to_string),
        field_position: a.attr_u32("fieldPosition"),
        references: vec![],
    };
    for r in a.child("references").into_iter().flat_map(|r| r.kids("reference")).take(MAX_AREA_REFS) {
        let field = match r.attr("field") {
            Some(v) => Some(area_field(cache, v)?),
            None => None,
        };
        let by_position = r.flag("byPosition", false);
        let labels = match &field {
            Some(PivotAreaField::Name(n)) => cache.fields.iter().find(|f| f.name == *n).map(|f| f.labels()),
            _ => None,
        };
        let mut items = Vec::new();
        for x in r.kids("x").take(MAX_AREA_ITEMS) {
            let v = x.attr_u32("v").unwrap_or(0);
            let item = match (&field, by_position) {
                (Some(PivotAreaField::Name(_)), false) => {
                    // Without cacheIndex, `v` is a position in the pivotField's whole `items` list
                    // (view order, subtotal items included); with it, a shared item index.
                    let shared = if area.cache_index {
                        v as usize
                    } else {
                        let fi = r.attr("field").and_then(|f| f.trim().parse::<usize>().ok())?;
                        let it = pfs.get(fi)?.child("items")?.kids("item").nth(v as usize)?;
                        it.attr_u32("x")? as usize
                    };
                    PivotAreaItem::Label(labels.as_ref()?.get(shared)?.clone())
                }
                _ => PivotAreaItem::Index(v),
            };
            items.push(item);
        }
        area.references.push(PivotAreaReference {
            field,
            items,
            selected: r.flag("selected", true),
            by_position,
            relative: r.flag("relative", false),
            subtotals: SUBTOTAL_FLAGS.iter().filter(|f| r.flag(f, false)).map(|f| f.to_string()).collect(),
        });
    }
    Some(area)
}

/// The PivotTable's own formatting (`formats`, §18.10.1.40/41). A format whose area can't be
/// mapped to the cache is skipped, with one warning per PivotTable.
fn read_formats(cx: &mut Ctx<'_>, x: &El, cache: &CacheIn, name: &str) -> Vec<PivotFormat> {
    let pfs: Vec<&El> = x.child("pivotFields").map(|p| p.kids("pivotField").collect()).unwrap_or_default();
    let mut out = Vec::new();
    let mut skipped = false;
    for f in x.child("formats").into_iter().flat_map(|f| f.kids("format")).take(MAX_FORMATS) {
        let Some(area) = f.child("pivotArea").and_then(|a| read_area(a, cache, &pfs)) else {
            skipped = true;
            continue;
        };
        let style = f.attr_u32("dxfId").and_then(|i| cx.dxfs.get(i as usize)).cloned();
        out.push(PivotFormat { style, action: f.attr("action").unwrap_or("formatting").to_string(), area });
    }
    if skipped {
        cx.warn(format!("PivotTable \"{name}\": some of its formatting refers to fields or items it doesn't have; that formatting was dropped"));
    }
    out
}

/// The PivotTable's conditional formats (`conditionalFormats`, §18.10.1.18/19). An area that
/// can't be mapped to the cache is skipped, and a conditional format left with no area is
/// dropped, with one warning per PivotTable.
fn read_conditional_formats(cx: &mut Ctx<'_>, x: &El, cache: &CacheIn, name: &str) -> Vec<PivotConditionalFormat> {
    let pfs: Vec<&El> = x.child("pivotFields").map(|p| p.kids("pivotField").collect()).unwrap_or_default();
    let mut out = Vec::new();
    let mut skipped = false;
    for f in x.child("conditionalFormats").into_iter().flat_map(|f| f.kids("conditionalFormat")).take(MAX_FORMATS) {
        let Some(priority) = f.attr_u32("priority") else {
            skipped = true;
            continue;
        };
        let mut areas = Vec::new();
        for a in f.child("pivotAreas").into_iter().flat_map(|a| a.kids("pivotArea")).take(MAX_CF_AREAS) {
            match read_area(a, cache, &pfs) {
                Some(area) => areas.push(area),
                None => skipped = true,
            }
        }
        if areas.is_empty() {
            skipped = true;
            continue;
        }
        out.push(PivotConditionalFormat {
            priority,
            scope: f.attr("scope").unwrap_or("selection").to_string(),
            cf_type: f.attr("type").unwrap_or("none").to_string(),
            areas,
        });
    }
    if skipped {
        cx.warn(format!(
            "PivotTable \"{name}\": some of its conditional formatting refers to fields or items it doesn't have; that part was dropped"
        ));
    }
    out
}

/// The first [`MAX_FIELDS`] items; sets `truncated` when there were more.
fn capped<T>(items: impl Iterator<Item = T>, truncated: &mut bool) -> Vec<T> {
    let mut v: Vec<T> = items.take(MAX_FIELDS.saturating_add(1)).collect();
    if v.len() > MAX_FIELDS {
        v.truncate(MAX_FIELDS);
        *truncated = true;
    }
    v
}

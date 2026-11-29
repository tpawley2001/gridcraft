use super::*;

/// A part's relationships with full type URIs (Strict types translated to Transitional, which is
/// what is saved). `Ok(vec![])` when it has none; an error when the rels part is damaged or too
/// large (its part then can't be kept faithfully).
pub(crate) fn raw_rels(cx: &mut Ctx<'_>, part: &str) -> Result<Vec<PreservedRel>, String> {
    let mut rels = rels_as_written(cx, part)?;
    for r in &mut rels {
        if let Cow::Owned(t) = strict_rel_type_to_transitional(&r.rel_type) {
            r.rel_type = t;
        }
    }
    Ok(rels)
}

/// [`raw_rels`] with the relationship types as the package spells them.
fn rels_as_written(cx: &mut Ctx<'_>, part: &str) -> Result<Vec<PreservedRel>, String> {
    let name = rels_part_name(part);
    let bytes = match cx.pkg.read_limited(&name, MAX_META) {
        Ok(Some(b)) => b,
        Ok(None) => return Ok(vec![]),
        Err(e) => return Err(e.to_string()),
    };
    let root = xml::parse(&bytes).map_err(|e| format!("{name}: {e}"))?;
    let (dir, _) = package::split_dir(part);
    let mut out = vec![];
    for r in root.kids("Relationship") {
        if out.len() >= MAX_RELS {
            return Err(format!("{name}: too many relationships"));
        }
        let (Some(id), Some(target)) = (r.attr("Id"), r.attr("Target")) else { continue };
        let external = r.attr("TargetMode").is_some_and(|m| m.eq_ignore_ascii_case("External"));
        out.push(PreservedRel {
            id: id.to_string(),
            rel_type: r.attr("Type").unwrap_or("").to_string(),
            target: if external { target.to_string() } else { package::resolve(dir, target) },
            external,
        });
    }
    Ok(out)
}

// ---------------------------------------------------------------- reading

/// The `<sheet>` entries of the workbook that are kept sheets (chart, dialog and macro sheets), each
/// with the number of worksheets (model sheets) before it.
fn kept_sheet_entries<'a>(wb_xml: &'a xml::El, wb_rels: &[PreservedRel], file_to_model: &[Option<usize>]) -> Vec<(usize, &'a xml::El)> {
    let mut out = vec![];
    let mut worksheets = 0usize;
    for (i, se) in wb_xml.child("sheets").into_iter().flat_map(|s| s.kids("sheet")).enumerate() {
        if file_to_model.get(i).copied().flatten().is_some() {
            worksheets += 1;
        } else if se.attr("id").and_then(|id| wb_rels.iter().find(|r| r.id == id)).is_some_and(|r| is_kind(r, KEPT_SHEET_KINDS)) {
            out.push((worksheets, se));
        }
    }
    out
}

/// What a kept `<sheet>` entry is, for warnings.
fn sheet_kind_label(se: &xml::El, wb_rels: &[PreservedRel]) -> &'static str {
    match se.attr("id").and_then(|id| wb_rels.iter().find(|r| r.id == id)) {
        Some(r) if is_kind(r, &["dialogsheet"]) => "dialog sheet",
        Some(r) if is_kind(r, MACRO_SHEET_KINDS) => "macro sheet",
        _ => "chart sheet",
    }
}

/// Collects kept content while a package is read.
pub struct KeptReader {
    on: bool,
    /// A Strict package: kept XML is translated to Transitional.
    strict: bool,
    /// The warning about a Strict namespace with no Transitional spelling was given.
    warned_unknown_namespace: bool,
    defaults: HashMap<String, String>,
    overrides: HashMap<String, String>,
    budget: usize,
    parts_left: usize,
    /// The workbook has Custom Views: every sheet is scanned for its `<customSheetViews>`.
    custom_views: bool,
    /// Cache definition parts of the PivotTables kept with their sheets (source in another
    /// workbook, a data connection or the Data Model), kept with the workbook.
    pivot_caches: Vec<(String, KeptSource)>,
}

impl KeptReader {
    /// Whether unmodelled content is kept for this package (not for Strict Open XML files).
    pub fn keeps(&self) -> bool {
        self.on
    }

    pub fn new(cx: &mut Ctx<'_>) -> KeptReader {
        let mut k = KeptReader {
            on: true,
            strict: false,
            warned_unknown_namespace: false,
            defaults: HashMap::new(),
            overrides: HashMap::new(),
            budget: kept_total(),
            parts_left: MAX_KEPT_PARTS,
            custom_views: false,
            pivot_caches: vec![],
        };
        if let Ok(root) = rels_as_written(cx, "")
            && root.iter().any(|r| r.rel_type.starts_with("http://purl.oclc.org/"))
        {
            k.strict = true;
        }
        match cx.pkg.read_limited("[Content_Types].xml", MAX_META).ok().flatten().and_then(|b| xml::parse(&b).ok()) {
            Some(types) => {
                for d in types.kids("Default") {
                    if let (Some(e), Some(t)) = (d.attr("Extension"), d.attr("ContentType")) {
                        k.defaults.insert(e.to_ascii_lowercase(), t.to_string());
                    }
                }
                for o in types.kids("Override") {
                    if let (Some(p), Some(t)) = (o.attr("PartName"), o.attr("ContentType")) {
                        k.overrides.insert(normalize(p), t.to_string());
                    }
                }
            }
            None => k.on = false,
        }
        k
    }

    /// Kept XML of a Strict package (`name` names it in warnings) as Transitional; other content
    /// unchanged. An error when it holds values Transitional can't express (the part is dropped).
    fn transitional(&mut self, cx: &mut Ctx<'_>, name: &str, xml: String) -> Result<String, String> {
        if !self.strict {
            return Ok(xml);
        }
        match to_transitional(&xml) {
            Ok(Cow::Borrowed(_)) => Ok(xml),
            Ok(Cow::Owned(x)) => Ok(x),
            Err(Untranslatable::UnknownNamespace(ns)) => {
                if !self.warned_unknown_namespace {
                    self.warned_unknown_namespace = true;
                    cx.warn(format!(
                        "{name} uses the Strict Open XML namespace {ns}, which has no Transitional equivalent known here; it is kept unchanged"
                    ));
                }
                Ok(xml)
            }
            Err(Untranslatable::StrictValue) => Err(format!("{name} holds Strict Open XML values that can't be saved as Transitional")),
            Err(Untranslatable::Damaged) => Err(format!("{name} could not be translated from Strict Open XML")),
        }
    }

    /// [`Self::transitional`] for a kept part's bytes; binary parts are kept byte for byte.
    fn transitional_part(&mut self, cx: &mut Ctx<'_>, name: &str, content_type: &str, data: Vec<u8>) -> Result<Vec<u8>, String> {
        if !self.strict || !is_xml_part(name, content_type) {
            return Ok(data);
        }
        let (bom, body) = match data.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
            Some(rest) => (true, rest),
            None => (false, data.as_slice()),
        };
        let Ok(text) = std::str::from_utf8(body) else {
            // UTF-16 (or not text): only a part with no Strict namespace can be kept as it is.
            let decoded = xml::to_utf8(&data);
            return if String::from_utf8_lossy(&decoded).contains("http://purl.oclc.org/") {
                Err(format!("{name} could not be translated from Strict Open XML"))
            } else {
                Ok(data)
            };
        };
        if !text.contains("http://purl.oclc.org/") {
            return Ok(data);
        }
        let out = self.transitional(cx, name, text.to_string())?;
        let mut bytes = Vec::with_capacity(out.len() + 3);
        if bom {
            bytes.extend_from_slice(&[0xEF, 0xBB, 0xBF]);
        }
        bytes.extend_from_slice(out.as_bytes());
        Ok(bytes)
    }

    fn content_type(&self, part: &str) -> Option<String> {
        let key = normalize(part);
        if let Some(t) = self.overrides.get(&key) {
            return Some(t.clone());
        }
        let (_, file) = package::split_dir(&key);
        let ext = file.rsplit_once('.').map(|(_, e)| e)?;
        self.defaults.get(ext).cloned()
    }

    /// The parts reachable from `root` that aren't in `seen` yet. Fails (and keeps nothing) when the
    /// graph reaches rewritten content, a missing or damaged part, or a size limit.
    fn closure(&mut self, cx: &mut Ctx<'_>, root: &PreservedRel, seen: &HashSet<String>, through: &[&str]) -> Result<Vec<PreservedPart>, String> {
        if root.external {
            return Ok(vec![]);
        }
        let blocked = |r: &PreservedRel| rewritten(r) && !through.iter().any(|k| k.eq_ignore_ascii_case(kind(&r.rel_type)));
        if blocked(root) {
            return Err(format!("it refers to {}", kind(&root.rel_type)));
        }
        let mut parts = vec![];
        let mut bytes = 0usize;
        let mut local: HashSet<String> = HashSet::new();
        let mut queue = VecDeque::from([(root.target.clone(), 0usize)]);
        while let Some((name, depth)) = queue.pop_front() {
            let key = normalize(&name);
            if seen.contains(&key) || !local.insert(key) {
                continue;
            }
            if depth > MAX_CHAIN {
                return Err("its relationships are nested too deeply".into());
            }
            if parts.len() >= self.parts_left {
                return Err("it has too many parts".into());
            }
            let content_type = self.content_type(&name).ok_or_else(|| format!("{name} has no content type"))?;
            let data = match cx.pkg.read_limited(&name, MAX_KEPT_PART) {
                Ok(Some(d)) => d,
                Ok(None) => return Err(format!("{name} is missing")),
                Err(e) => return Err(e.to_string()),
            };
            let data = self.transitional_part(cx, &name, &content_type, data)?;
            bytes = bytes.saturating_add(data.len());
            if bytes > self.budget {
                return Err("it is too large".into());
            }
            let rels = raw_rels(cx, &name)?;
            for r in rels.iter().filter(|r| !r.external) {
                if blocked(r) {
                    return Err(format!("it refers to {}", kind(&r.rel_type)));
                }
                queue.push_back((r.target.clone(), depth + 1));
            }
            let (dxfs, num_fmts) = if content_type == CT_PIVOT_TABLE || content_type == CT_PIVOT_CACHE_DEF {
                style_refs(cx, &data).ok_or_else(|| format!("{name} is damaged"))?
            } else {
                (vec![], vec![])
            };
            parts.push(PreservedPart { name, content_type, data: Arc::from(data), rels, dxfs, num_fmts });
        }
        self.budget = self.budget.saturating_sub(bytes);
        self.parts_left = self.parts_left.saturating_sub(parts.len());
        Ok(parts)
    }

    /// Keeps a set of relationships (all or nothing) and the parts behind them.
    fn keep(&mut self, cx: &mut Ctx<'_>, p: &mut Preserved, roots: &[PreservedRel], seen: &mut HashSet<String>) -> Result<(), String> {
        self.keep_through(cx, p, roots, seen, &[])
    }

    /// [`Self::keep`] for roots whose graph may reach the rewritten kinds in `through`.
    fn keep_through(
        &mut self,
        cx: &mut Ctx<'_>,
        p: &mut Preserved,
        roots: &[PreservedRel],
        seen: &mut HashSet<String>,
        through: &[&str],
    ) -> Result<(), String> {
        p.parts.extend(self.parts_of(cx, roots, seen, through)?);
        for r in roots {
            if !p.rels.iter().any(|x| x.id == r.id) {
                p.rels.push(r.clone());
            }
        }
        Ok(())
    }

    /// The parts behind a set of relationships (all or nothing), added to `seen`.
    fn parts_of(
        &mut self,
        cx: &mut Ctx<'_>,
        roots: &[PreservedRel],
        seen: &mut HashSet<String>,
        through: &[&str],
    ) -> Result<Vec<PreservedPart>, String> {
        let mut new_parts: Vec<PreservedPart> = vec![];
        let mut scratch = seen.clone();
        for r in roots {
            let parts = self.closure(cx, r, &scratch, through)?;
            scratch.extend(parts.iter().map(|q| normalize(&q.name)));
            new_parts.extend(parts);
        }
        *seen = scratch;
        Ok(new_parts)
    }

    /// The theme's relationships and their target graph, charged to the workbook's kept budget.
    pub fn theme(&mut self, cx: &mut Ctx<'_>, part: &str) -> Option<Arc<Preserved>> {
        if !self.on {
            return None;
        }
        let mut p = Preserved::default();
        let result = raw_rels(cx, part).and_then(|roots| self.keep_through(cx, &mut p, &roots, &mut HashSet::new(), REWRITTEN));
        if let Err(e) = result {
            cx.warn(format!("theme relationships could not be kept: {e}"));
            return None;
        }
        (!p.is_empty()).then(|| Arc::new(p))
    }

    /// Package-root and workbook-level content.
    pub fn workbook(
        &mut self,
        cx: &mut Ctx<'_>,
        wb_part: &str,
        wb_xml: &xml::El,
        file_to_model: &[Option<usize>],
        caches: &crate::pivot::CachesIn,
    ) -> Option<Arc<Preserved>> {
        if !self.on {
            let wb_rels = raw_rels(cx, wb_part).unwrap_or_default();
            for (_, se) in kept_sheet_entries(wb_xml, &wb_rels, file_to_model) {
                let what = sheet_kind_label(se, &wb_rels);
                cx.warn(format!("{what} \"{}\" was skipped and is not kept on save", se.attr("name").unwrap_or("")));
            }
            return None;
        }
        let mut p = Preserved::default();
        let mut seen = HashSet::new();
        // Package root: custom document properties, ribbon customisation, task panes, sensitivity label,
        // Dell Data Protection parts.
        if let Ok(root) = raw_rels(cx, "") {
            for r in root.iter().filter(|r| is_package_root(r)) {
                let mut q = Preserved::default();
                match self.keep(cx, &mut q, std::slice::from_ref(r), &mut seen) {
                    Ok(()) => {
                        p.parts.extend(q.parts);
                        p.package_rels.extend(q.rels);
                    }
                    Err(why) => cx.warn(format!("{} was dropped: {why}", kind(&r.rel_type))),
                }
            }
        }
        let wb_rels = raw_rels(cx, wb_part).unwrap_or_default();
        for r in wb_rels.iter().filter(|r| is_kind(r, WORKBOOK_ROOTS)) {
            let history = is_kind(r, &[revisions::REVISION_HEADERS]);
            let kept = if history { revisions::check_headers(cx, r) } else { Ok(()) };
            match kept.and_then(|()| self.keep(cx, &mut p, std::slice::from_ref(r), &mut seen)) {
                Ok(()) if history && !p.elements.iter().any(|e| e.slot == revisions::SHEETS_SLOT) => {
                    p.elements.push(revisions::sheets_snapshot(wb_xml, file_to_model));
                    cx.warn(
                        "the shared workbook revision history is kept as it is; it is dropped on save if sheets are added, deleted, moved or renamed",
                    );
                }
                Ok(()) => {}
                Err(why) => cx.warn(format!("{} part {} was dropped: {why}", kind(&r.rel_type), r.target)),
            }
        }
        // Office add-in task panes: the task panes part and the web extension parts it names.
        for r in wb_rels.iter().filter(|r| is_kind(r, WORKBOOK_WEB_EXTENSIONS)) {
            match self.keep(cx, &mut p, std::slice::from_ref(r), &mut seen) {
                Ok(()) => cx.warn("Office add-in task panes are not shown; they are kept for saving"),
                Err(why) => cx.warn(format!("Office add-in task panes were dropped: {why}")),
            }
        }
        self.data_model(cx, &mut p, &wb_rels, &mut seen);
        // Chart, dialog and macro sheets: the sheet entry (name, state, position) plus the sheet
        // part and the drawing, chart, style, colour, VML and control parts behind it.
        for (worksheets, se) in kept_sheet_entries(wb_xml, &wb_rels, file_to_model) {
            let name = se.attr("name").unwrap_or("").to_string();
            let Some(r) = se.attr("id").and_then(|id| wb_rels.iter().find(|r| r.id == id)) else { continue };
            let what = sheet_kind_label(se, &wb_rels);
            if !is_kind(r, &["chartsheet"]) {
                let note = if is_kind(r, MACRO_SHEET_KINDS) { "; kept only when saved as a macro-enabled workbook" } else { "" };
                cx.warn(format!("{what} \"{name}\" is kept as it is but can't be shown or edited{note}"));
            }
            match self.keep_through(cx, &mut p, std::slice::from_ref(r), &mut seen, KEPT_SHEET_GRAPH) {
                Ok(()) => p.sheets.push(PreservedSheet {
                    name,
                    visibility: match se.attr("state") {
                        Some("hidden") => Visibility::Hidden,
                        Some("veryHidden") => Visibility::VeryHidden,
                        _ => Visibility::Visible,
                    },
                    rel_id: r.id.clone(),
                    before: worksheets,
                    sheet_id: se.attr_u32("sheetId").unwrap_or(0),
                }),
                Err(why) => cx.warn(format!("{what} \"{name}\" was dropped: {why}")),
            }
        }
        // Links to external workbooks: `[1]` in formulas is the position in <externalReferences>,
        // so they are kept all together or not at all.
        let ids: Vec<&str> =
            wb_xml.child("externalReferences").map(|e| e.kids("externalReference").filter_map(|x| x.attr("id")).collect()).unwrap_or_default();
        if !ids.is_empty() {
            let roots: Option<Vec<PreservedRel>> =
                ids.iter().map(|id| wb_rels.iter().find(|r| r.id == *id && is_kind(r, &["externalLink"])).cloned()).collect();
            let kept = match roots {
                Some(roots) => self.keep(cx, &mut p, &roots, &mut seen),
                None => Err("a link has no part".into()),
            };
            match kept {
                Ok(()) => {
                    let mut x = format!("<externalReferences xmlns:r=\"{NS_REL}\">");
                    for id in &ids {
                        let _ = write!(x, "<externalReference r:id=\"{}\"/>", esc_attr(id));
                    }
                    x.push_str("</externalReferences>");
                    p.elements.push(PreservedXml { slot: "externalReferences".into(), xml: x });
                    cx.warn("links to external workbooks were kept; they are not followed or refreshed (formulas use the values saved with them)");
                }
                Err(why) => cx.warn(format!("links to external workbooks were dropped: {why}")),
            }
        }
        // Parts other applications link with their own relationship types (Google Sheets' workbook
        // metadata): kept byte for byte, as Excel keeps them. Unknown OOXML and Microsoft types are not.
        self.third_party(cx, &mut p, &wb_rels, &mut seen);
        self.keep_pivot_caches(cx, wb_xml, &wb_rels, &mut p, &mut seen);
        self.keep_unused_pivot_caches(cx, wb_xml, &wb_rels, &mut p, &mut seen, caches);
        // Excel trusts the saved cell values only when both are present; without them it
        // recalculates everything on open, and links into closed workbooks come back as errors.
        // Custom Views (View > Custom Views); each sheet keeps its part of them.
        if let Some(v) = wb_xml.child("customWorkbookViews") {
            match custom_workbook_views_xml(v, &|id| id) {
                Ok(x) => p.elements.push(PreservedXml { slot: "customWorkbookViews".into(), xml: x }),
                Err(why) => cx.warn(format!("custom views were dropped: {why}")),
            }
        }
        if let Some(v) = wb_xml.child("fileVersion") {
            let mut x = String::from("<fileVersion");
            for k in FILE_VERSION_ATTRS {
                if let Some(a) = v.attr(k) {
                    let _ = write!(x, " {k}=\"{}\"", esc_attr(a));
                }
            }
            x.push_str("/>");
            p.elements.push(PreservedXml { slot: "fileVersion".into(), xml: x });
        }
        // The Data Model's description (its tables and relationships) goes with the kept model.
        let model_entry = data_model_entry(cx, wb_part, wb_xml, &p);
        let model_uri = model_entry.is_some().then_some(DATA_MODEL_EXT_URI);
        if let Some(xml) = model_entry {
            p.elements.push(PreservedXml { slot: DATA_MODEL_SLOT.into(), xml });
        }
        // calcFeatures and the self-contained extensions (x14/x15 workbookPr, Mac entries).
        crate::extlist::keep_workbook(cx, wb_xml.child("extLst"), &mut p, model_uri);
        (!p.is_empty()).then(|| Arc::new(p))
    }

    /// The workbook relationships of third-party types (see [`is_third_party`]) not kept yet, with
    /// their parts.
    fn third_party(&mut self, cx: &mut Ctx<'_>, p: &mut Preserved, wb_rels: &[PreservedRel], seen: &mut HashSet<String>) {
        for r in wb_rels.iter().filter(|r| is_third_party(&r.rel_type)) {
            if p.rels.iter().any(|x| x.id == r.id) {
                continue;
            }
            if let Err(why) = self.keep(cx, p, std::slice::from_ref(r), seen) {
                cx.warn(format!("{} part {} was dropped: {why}", kind(&r.rel_type), r.target));
            }
        }
    }

    /// Notes whether the workbook part `wb_xml` lists Custom Views, before its sheets are read.
    pub fn note_custom_views(&mut self, wb_xml: &xml::El) {
        self.custom_views = wb_xml.child("customWorkbookViews").is_some();
    }

    /// The workbook's Data Model part, kept only with the data connections.
    fn data_model(&mut self, cx: &mut Ctx<'_>, p: &mut Preserved, wb_rels: &[PreservedRel], seen: &mut HashSet<String>) {
        // The Data Model: its tables are loaded through the workbook's connections, so it is kept
        // only with them.
        let connections = p.rels.iter().any(|r| is_kind(r, &["connections"]));
        for r in wb_rels.iter().filter(|r| !r.external && is_kind(r, DATA_MODEL_GRAPH)).take(1) {
            let kept = if connections {
                self.keep_through(cx, p, std::slice::from_ref(r), seen, DATA_MODEL_GRAPH)
            } else {
                Err("the workbook's data connections were not kept".into())
            };
            match kept {
                Ok(()) => cx.warn("the workbook's Data Model is kept for saving as it is; it can't be viewed, edited or refreshed here"),
                Err(why) => cx.warn(format!("the workbook's Data Model was dropped: {why}")),
            }
        }
    }

    /// Keeps the original chart part, and the parts behind it, of each chart read into `sheet`
    /// from a chart part (`Ctx::chart_parts`), with the chart as read. A chart that can't be kept
    /// (missing or damaged part, size limits) is written from the model on save, as before.
    pub fn charts(&mut self, cx: &mut Ctx<'_>, sheet: &mut Sheet) {
        let read = std::mem::take(&mut cx.chart_parts);
        if !self.on || read.is_empty() {
            return;
        }
        let mut kept = vec![];
        for (id, part) in read {
            let Some(ch) = sheet.charts.iter().find(|c| c.id == id) else { continue };
            let root = PreservedRel { id: String::new(), rel_type: format!("{NS_REL}/chart"), target: part.clone(), external: false };
            if let Ok(parts) = self.closure(cx, &root, &HashSet::new(), CHART_GRAPH) {
                kept.push(PreservedChart { id, chart: unplaced(ch), part, parts });
            }
        }
        if !kept.is_empty() {
            let mut p = sheet.preserved.as_deref().cloned().unwrap_or_default();
            p.charts = kept;
            sheet.preserved = Some(Arc::new(p));
        }
    }

    /// The caches of the kept PivotTables, each with its `<pivotCache>` entry (original `cacheId`
    /// and relationship id).
    fn keep_pivot_caches(&mut self, cx: &mut Ctx<'_>, wb_xml: &xml::El, wb_rels: &[PreservedRel], p: &mut Preserved, seen: &mut HashSet<String>) {
        let caches = std::mem::take(&mut self.pivot_caches);
        // A cache names its connection by id in the kept connections part, and a Data Model cache
        // reads the kept model: without them Excel refuses the file or can't refresh it.
        let connections = p.rels.iter().any(|r| is_kind(r, &["connections"]));
        let model = p.rels.iter().any(|r| is_kind(r, DATA_MODEL_GRAPH));
        let (mut no_connections, mut no_model) = (0usize, 0usize);
        let mut ids = HashSet::new();
        for (cache, source) in &caches {
            match source {
                KeptSource::Connection | KeptSource::DataModel if !connections => {
                    no_connections += 1;
                    continue;
                }
                KeptSource::DataModel if !model => {
                    no_model += 1;
                    continue;
                }
                _ => {}
            }
            let entry = wb_xml.child("pivotCaches").into_iter().flat_map(|c| c.kids("pivotCache")).find_map(|c| {
                let id = c.attr_u32("cacheId")?;
                let r = wb_rels.iter().find(|r| Some(r.id.as_str()) == c.attr("id") && !r.external && is_kind(r, &["pivotCacheDefinition"]))?;
                (normalize(&r.target) == normalize(cache)).then(|| (id, r.clone()))
            });
            let Some((id, r)) = entry else {
                cx.warn(format!(
                    "the cache {cache} of a PivotTable on {} is not in the workbook's list; the PivotTable was dropped",
                    source.describe()
                ));
                continue;
            };
            if !ids.insert(id) {
                continue;
            }
            match self.keep_through(cx, p, std::slice::from_ref(&r), seen, PIVOT_CACHE_GRAPH) {
                Ok(()) => p.elements.push(PreservedXml {
                    slot: "pivotCache".into(),
                    xml: format!("<pivotCache xmlns:r=\"{NS_REL}\" cacheId=\"{id}\" r:id=\"{}\"/>", esc_attr(&r.id)),
                }),
                Err(why) => cx.warn(format!("the cache of a PivotTable on {} was dropped with its PivotTables: {why}", source.describe())),
            }
        }
        if no_connections > 0 {
            cx.warn(format!(
                "{no_connections} PivotTable cache(s) on a data connection or the Data Model were dropped with their PivotTables (kept as plain cells): the workbook's data connections were not kept"
            ));
        }
        if no_model > 0 {
            cx.warn(format!(
                "{no_model} PivotTable cache(s) on the workbook's Data Model were dropped with their PivotTables (kept as plain cells): the Data Model was not kept"
            ));
        }
    }

    /// Caches unused when opened have workbook lifetime, independent of sheet deletion.
    fn keep_unused_pivot_caches(
        &mut self,
        cx: &mut Ctx<'_>,
        wb_xml: &xml::El,
        wb_rels: &[PreservedRel],
        p: &mut Preserved,
        seen: &mut HashSet<String>,
        caches: &crate::pivot::CachesIn,
    ) {
        let used: HashSet<String> = caches.used_parts().map(normalize).collect();
        let mut ids: HashSet<u32> = wb_xml
            .child("pivotCaches")
            .into_iter()
            .flat_map(|c| c.kids("pivotCache"))
            .filter_map(|c| {
                let r = wb_rels.iter().find(|r| Some(r.id.as_str()) == c.attr("id"))?;
                used.contains(&normalize(&r.target)).then(|| c.attr_u32("cacheId")).flatten()
            })
            .collect();
        let connections = p.rels.iter().any(|r| is_kind(r, &["connections"]));
        let model = p.rels.iter().any(|r| is_kind(r, DATA_MODEL_GRAPH));
        let mut parts = used;
        for entry in wb_xml.child("pivotCaches").into_iter().flat_map(|c| c.kids("pivotCache")) {
            let Some(id) = entry.attr_u32("cacheId") else { continue };
            let Some(r) = wb_rels.iter().find(|r| Some(r.id.as_str()) == entry.attr("id") && !r.external && is_kind(r, &["pivotCacheDefinition"]))
            else {
                continue;
            };
            if ids.contains(&id) || parts.contains(&normalize(&r.target)) {
                continue;
            }
            let kept = (|| {
                let root = cx.pkg.read_xml(&r.target).map_err(|e| e.to_string())?.ok_or("its cache part is missing")?;
                if root.name != "pivotCacheDefinition" {
                    return Err("its part is not a pivot cache definition".into());
                }
                if let Some(source) = root.child("cacheSource").filter(|s| s.attr("type") == Some("external")) {
                    let source = source.attr_u32("connectionId").and_then(|id| caches.connection_source(id));
                    if !connections {
                        return Err("the workbook's data connections were not kept".into());
                    }
                    let source = source.ok_or("its data connection is not in the workbook")?;
                    if source == KeptSource::DataModel && !model {
                        return Err("the Data Model was not kept".into());
                    }
                }
                self.keep_through(cx, p, std::slice::from_ref(r), seen, PIVOT_CACHE_GRAPH)
            })();
            match kept {
                Ok(()) => {
                    ids.insert(id);
                    parts.insert(normalize(&r.target));
                    p.elements.push(PreservedXml {
                        slot: "unusedPivotCache".into(),
                        xml: format!("<pivotCache xmlns:r=\"{NS_REL}\" cacheId=\"{id}\" r:id=\"{}\"/>", esc_attr(&r.id)),
                    });
                }
                Err(why) => cx.warn(format!("unused pivot cache {} was dropped: {why}", r.target)),
            }
        }
    }

    /// Sheet-level content of the sheet part `part`; `pivots` are its PivotTables whose source is
    /// in another workbook. `controls` says which form controls the
    /// sheet reader modelled (their VML shapes are left out of the kept content) and whether the
    /// VML drawing holds others that only it lists.
    pub fn sheet(
        &mut self,
        cx: &mut Ctx<'_>,
        part: &str,
        name: &str,
        pivots: &[ExternalPivot],
        controls: &crate::controls::ReadControls,
    ) -> Option<Arc<Preserved>> {
        if !self.on {
            if !pivots.is_empty() {
                cx.warn(format!(
                    "sheet \"{name}\": PivotTables on another workbook, a data connection or the Data Model are not kept on save in this file"
                ));
            }
            return None;
        }
        let rels = match raw_rels(cx, part) {
            Ok(r) => r,
            Err(e) => {
                cx.warn(format!("sheet \"{name}\": relationships could not be read ({e}); unmodelled content was dropped"));
                return None;
            }
        };
        let mut p = Preserved::default();
        let mut seen = HashSet::new();
        for r in rels.iter().filter(|r| is_kind(r, SHEET_ROOTS)) {
            if let Err(why) = self.keep(cx, &mut p, std::slice::from_ref(r), &mut seen) {
                cx.warn(format!("sheet \"{name}\": {} was dropped: {why}", kind(&r.rel_type)));
            }
        }
        if let Some(r) = rels.iter().find(|r| !r.external && is_kind(r, &["drawing"])) {
            self.drawing_anchors(cx, name, r, &mut p, &mut seen);
        }
        // Notes have one VML drawing per sheet; another one holds the header and footer pictures.
        let vml_drawings = rels.iter().filter(|r| is_kind(r, &["vmlDrawing"])).count();
        let notes = rels.iter().filter(|r| is_kind(r, &["comments"])).count();
        if rels.iter().any(|r| is_kind(r, SHEET_ELEMENT_KINDS))
            || vml_drawings > notes
            || controls.vml_only_unmodelled
            || rels.iter().any(|r| is_kind(r, &["customProperty"]))
            || self.custom_views
            || controls.data_consolidate
        {
            self.sheet_elements(cx, part, name, &rels, &mut p, &mut seen, controls);
        }
        for ep in pivots {
            let Some(r) = rels.iter().find(|r| r.id == ep.rel_id && !r.external && is_kind(r, &["pivotTable"])) else { continue };
            // The cache is kept with the workbook, not followed from here.
            let mut scoped = seen.clone();
            scoped.insert(normalize(&ep.cache_part));
            match self.keep_through(cx, &mut p, std::slice::from_ref(r), &mut scoped, PIVOT_TABLE_GRAPH) {
                Ok(()) => {
                    scoped.remove(&normalize(&ep.cache_part));
                    seen = scoped;
                    if !self.pivot_caches.iter().any(|(c, _)| normalize(c) == normalize(&ep.cache_part)) {
                        self.pivot_caches.push((ep.cache_part.clone(), ep.source));
                    }
                }
                Err(why) => cx.warn(format!("sheet \"{name}\": a PivotTable on {} was dropped: {why}", ep.source.describe())),
            }
        }
        drop_orphan_compat_sp(cx, name, &mut p);
        (!p.is_empty()).then(|| Arc::new(p))
    }

    /// The unmodelled anchors (SmartArt graphics and the like) of the drawing of a sheet part
    /// whose own content is not XML (an XLSB sheet): the drawing and the parts it refers to are
    /// the same as in `.xlsx`.
    pub fn sheet_drawing(&mut self, cx: &mut Ctx<'_>, part: &str, name: &str) -> Option<Arc<Preserved>> {
        if !self.on {
            return None;
        }
        let rels = match raw_rels(cx, part) {
            Ok(r) => r,
            Err(e) => {
                cx.warn(format!("sheet \"{name}\": relationships could not be read ({e}); unmodelled content was dropped"));
                return None;
            }
        };
        let mut p = Preserved::default();
        let mut seen = HashSet::new();
        if let Some(r) = rels.iter().find(|r| !r.external && is_kind(r, &["drawing"])) {
            self.drawing_anchors(cx, name, r, &mut p, &mut seen);
        }
        // No VML drawing is kept for a binary sheet, so its OLE and control placeholders go.
        drop_orphan_compat_sp(cx, name, &mut p);
        (!p.is_empty()).then(|| Arc::new(p))
    }

    /// Keeps, in `p`, the parts sheet `name`'s XML points at that the model doesn't read: printer
    /// settings, the header/footer picture drawing, and the controls and embedded objects not in
    /// `controls.modelled`. What can't be kept is dropped with a warning.
    #[allow(clippy::too_many_arguments)]
    fn sheet_elements(
        &mut self,
        cx: &mut Ctx<'_>,
        part: &str,
        name: &str,
        rels: &[PreservedRel],
        p: &mut Preserved,
        seen: &mut HashSet<String>,
        controls: &crate::controls::ReadControls,
    ) {
        let read_controls = &controls.modelled;
        let scan = match cx.pkg.read(part) {
            Ok(Some(bytes)) => scan_sheet(&bytes),
            _ => None,
        };
        let Some(scan) = scan else {
            cx.warn(format!("sheet \"{name}\": controls and embedded objects could not be read and were dropped"));
            return;
        };
        // Printer settings (a binary part per sheet) hang off <pageSetup r:id>.
        if let Some(id) = scan.page_setup.as_deref()
            && let Some(r) = rels.iter().find(|r| r.id == id && is_kind(r, &["printerSettings"]))
        {
            match self.keep(cx, p, std::slice::from_ref(r), seen) {
                Ok(()) => p.elements.push(PreservedXml { slot: "pageSetup".into(), xml: r.id.clone() }),
                Err(why) => cx.warn(format!("sheet \"{name}\": printer settings were dropped: {why}")),
            }
        }
        // Header and footer pictures (`&G`): a VML drawing of their own and the images it shows,
        // kept byte for byte (GridCraft writes the header text, not the pictures). Printing reads
        // them from what is kept (`hf_pictures`).
        if let Some(id) = scan.legacy_drawing_hf.as_deref()
            && scan.legacy_drawing.as_deref() != Some(id)
            && let Some(r) = rels.iter().find(|r| r.id == id && is_kind(r, &["vmlDrawing"]))
        {
            match self.keep_through(cx, p, std::slice::from_ref(r), seen, &["vmlDrawing"]) {
                Ok(()) => {
                    let xml = format!("<legacyDrawingHF xmlns:r=\"{NS_REL}\" r:id=\"{}\"/>", esc_attr(&r.id));
                    p.elements.push(PreservedXml { slot: "legacyDrawingHF".into(), xml });
                    cx.warn(format!("sheet \"{name}\": pictures in the header and footer are printed and kept for saving, but not shown in Page Layout view and can't be edited"));
                }
                Err(why) => cx.warn(format!("sheet \"{name}\": header and footer pictures were dropped: {why}")),
            }
        }
        // Form controls the sheet reader modelled are written from the model; the others stay.
        let mut frags: Vec<(String, String)> = scan
            .fragments
            .into_iter()
            .filter_map(|(slot, x)| if slot == "controls" { without_controls(&x, read_controls).map(|x| (slot, x)) } else { Some((slot, x)) })
            .collect();
        // Worksheet custom properties: add-in tags, each naming a part of its own.
        if let Some(x) = frags.iter().position(|(slot, _)| slot == "customProperties").map(|i| frags.remove(i).1) {
            match self.custom_properties(cx, &x, rels, p, seen) {
                Ok(()) => p.elements.push(PreservedXml { slot: "customProperties".into(), xml: x }),
                Err(why) => cx.warn(format!("sheet \"{name}\": custom properties were dropped: {why}")),
            }
        }
        // The sheet's part of the Custom Views: print settings may name printer settings parts.
        if let Some(x) = frags.iter().position(|(slot, _)| slot == "customSheetViews").map(|i| frags.remove(i).1) {
            match self.custom_sheet_views(cx, name, x, rels, p, seen) {
                Ok(x) => p.elements.push(PreservedXml { slot: "customSheetViews".into(), xml: x }),
                Err(why) => cx.warn(format!("sheet \"{name}\": custom views were dropped: {why}")),
            }
        }
        // The Data > Consolidate settings: sources in other workbooks name external relationships.
        if let Some(x) = frags.iter().position(|(slot, _)| slot == SHEET_SLOT_CONSOLIDATE).map(|i| frags.remove(i).1) {
            match self.data_consolidate(cx, name, x, rels, p, seen) {
                Ok(x) => p.elements.push(PreservedXml { slot: SHEET_SLOT_CONSOLIDATE.into(), xml: x }),
                Err(why) => cx.warn(format!("sheet \"{name}\": Consolidate settings were dropped: {why}")),
            }
        }
        // Controls and OLE objects are drawn from shapes in the legacy VML drawing. Controls only
        // the drawing lists need it too, whether or not a `<controls>` element is left.
        if frags.iter().any(|(slot, _)| slot != "picture") || controls.vml_only_unmodelled {
            match self.vml(cx, rels, scan.legacy_drawing.as_deref(), seen, read_controls) {
                Ok((vml, parts)) => {
                    p.parts.extend(parts);
                    p.vml = Some(vml);
                }
                Err(why) => {
                    cx.warn(format!("sheet \"{name}\": controls and embedded objects were dropped: {why}"));
                    frags.retain(|(slot, _)| slot == "picture");
                }
            }
        }
        for (slot, x) in frags {
            let x = match self.transitional(cx, &format!("sheet \"{name}\": {slot}"), x) {
                Ok(x) => x,
                Err(why) => {
                    cx.warn(format!("sheet \"{name}\": {slot} were dropped: {why}"));
                    continue;
                }
            };
            let mut ids = vec![];
            let ok = map_rel_ids(&x, &mut |id| {
                ids.push(id.to_string());
                Some(id.to_string())
            })
            .is_some();
            let roots: Option<Vec<PreservedRel>> = ids.iter().map(|id| rels.iter().find(|r| r.id == *id).cloned()).collect();
            let kept = match (ok, roots) {
                (true, Some(roots)) => self.keep(cx, p, &roots, seen),
                (false, _) => Err("its XML is damaged".into()),
                (_, None) => Err("it refers to a missing relationship".into()),
            };
            match kept {
                Ok(()) => p.elements.push(PreservedXml { slot, xml: x }),
                Err(why) => cx.warn(format!("sheet \"{name}\": {slot} were dropped: {why}")),
            }
        }
        if p.elements.iter().any(|e| e.slot == "oleObjects" || e.slot == "controls") || (controls.vml_only_unmodelled && p.vml.is_some()) {
            cx.warn(format!("sheet \"{name}\": embedded objects and form controls are not shown; they are kept for saving"));
        } else {
            p.vml = None;
        }
    }

    /// The anchors of the sheet's drawing part the drawing reader does not model (form and ActiveX
    /// control shapes wrapped in `mc:AlternateContent`, SmartArt graphics), with the parts they
    /// refer to.
    fn drawing_anchors(&mut self, cx: &mut Ctx<'_>, name: &str, drawing: &PreservedRel, p: &mut Preserved, seen: &mut HashSet<String>) {
        let anchors = match cx.pkg.read_limited(&drawing.target, MAX_META) {
            Ok(Some(bytes)) => scan_drawing(&bytes),
            _ => return,
        };
        let Some(anchors) = anchors else {
            cx.warn(format!(
                "sheet \"{name}\": drawing objects in markup-compatibility blocks and SmartArt graphics could not be read and were dropped"
            ));
            return;
        };
        if anchors.is_empty() {
            return;
        }
        let drels = match raw_rels(cx, &drawing.target) {
            Ok(r) => r,
            Err(e) => {
                cx.warn(format!("sheet \"{name}\": drawing objects in markup-compatibility blocks and SmartArt graphics were dropped ({e})"));
                return;
            }
        };
        let mut smartart = false;
        let mut group = false;
        let mut webextension = false;
        for (index, xml, kind) in anchors {
            let xml = match self.transitional(cx, &drawing.target, xml) {
                Ok(x) => x,
                Err(why) => {
                    cx.warn(format!("sheet \"{name}\": a drawing object in a markup-compatibility block or a SmartArt graphic was dropped: {why}"));
                    continue;
                }
            };
            let mut ids = vec![];
            let ok = map_rel_ids(&xml, &mut |id| {
                ids.push(id.to_string());
                Some(id.to_string())
            })
            .is_some();
            let mut roots: Option<Vec<PreservedRel>> = ids.iter().map(|id| drels.iter().find(|r| r.id == *id).cloned()).collect();
            if kind == AnchorKind::SmartArt
                && let Some(roots) = roots.as_mut()
                && let Some(r) = self.diagram_drawing(cx, roots, &drels)
                && !roots.iter().any(|x| x.id == r.id)
            {
                roots.push(r);
            }
            let unsupported = if kind == AnchorKind::Group { group_unsupported(&xml) } else { None };
            let kept = match (ok, roots) {
                _ if unsupported.is_some() => Err(unsupported.unwrap_or_default().to_string()),
                (false, _) => Err("its XML is damaged".to_string()),
                (_, None) => Err("it refers to a missing relationship".to_string()),
                (true, Some(_)) if xml.len() > self.budget => Err("it is too large".to_string()),
                (true, Some(roots)) => self.parts_of(cx, &roots, seen, &[]).map(|parts| (roots, parts)),
            };
            match kept {
                Ok((roots, parts)) => {
                    self.budget = self.budget.saturating_sub(xml.len());
                    p.parts.extend(parts);
                    for r in roots {
                        if !p.drawing_rels.iter().any(|x| x.id == r.id) {
                            p.drawing_rels.push(r);
                        }
                    }
                    p.anchors.push(PreservedAnchor { index, xml });
                    smartart |= kind == AnchorKind::SmartArt;
                    group |= kind == AnchorKind::Group;
                    webextension |= kind == AnchorKind::WebExtension;
                }
                Err(why) => match kind {
                    AnchorKind::Control => cx.warn(format!("sheet \"{name}\": a drawing object in a markup-compatibility block was dropped: {why}")),
                    AnchorKind::SmartArt => cx.warn(format!("sheet \"{name}\": a SmartArt graphic was dropped: {why}")),
                    AnchorKind::Group => cx.warn(format!("sheet \"{name}\": a group of drawing objects was dropped: {why}")),
                    AnchorKind::WebExtension => cx.warn(format!("sheet \"{name}\": an Office add-in was dropped: {why}")),
                },
            }
        }
        if smartart {
            cx.warn(format!("sheet \"{name}\": SmartArt graphics are not shown; they are kept for saving"));
        }
        if group {
            cx.warn(format!("sheet \"{name}\": grouped drawing objects are not shown; they are kept for saving"));
        }
        if webextension {
            cx.warn(format!("sheet \"{name}\": Office add-ins are not shown; they are kept for saving"));
        }
    }

    /// The drawing relationship of a SmartArt graphic's pre-rendered shapes (the diagram drawing
    /// part): its id is not in the anchor but in the data part's `dsp:dataModelExt relId`.
    fn diagram_drawing(&self, cx: &mut Ctx<'_>, roots: &[PreservedRel], drels: &[PreservedRel]) -> Option<PreservedRel> {
        let data = roots.iter().find(|r| !r.external && is_kind(r, &["diagramData"]))?;
        let bytes = cx.pkg.read_limited(&data.target, MAX_META).ok()??;
        let id = data_model_ext_rel_id(&bytes)?;
        drels.iter().find(|r| r.id == id && !r.external).cloned()
    }

    /// Keeps the parts behind a sheet's `<customProperties>`: every `<customPr>` must name a
    /// `customProperty` relationship of the sheet, and each part must have that content type.
    fn custom_properties(
        &mut self,
        cx: &mut Ctx<'_>,
        x: &str,
        rels: &[PreservedRel],
        p: &mut Preserved,
        seen: &mut HashSet<String>,
    ) -> Result<(), String> {
        let el = xml::parse(x.as_bytes()).map_err(|_| "its XML is damaged".to_string())?;
        let mut roots = vec![];
        for pr in el.kids("customPr") {
            let id = pr.attr("id").ok_or("a custom property has no part")?;
            let r = rels.iter().find(|r| r.id == id && is_kind(r, &["customProperty"])).ok_or("it refers to a missing relationship")?;
            if !roots.iter().any(|q: &PreservedRel| q.id == r.id) {
                roots.push(r.clone());
            }
        }
        if roots.is_empty() {
            return Err("it names no part".into());
        }
        let mut q = Preserved::default();
        self.keep(cx, &mut q, &roots, seen)?;
        if let Some(bad) = q.parts.iter().find(|part| !part.content_type.eq_ignore_ascii_case(CT_CUSTOM_PROPERTY)) {
            return Err(format!("{} is not a custom property part", bad.name));
        }
        p.parts.extend(q.parts);
        p.rels.extend(q.rels);
        Ok(())
    }

    /// The sheet's `<dataConsolidate>`, with the external relationships its `<dataRef r:id>`s
    /// name kept. An id that names no external workbook path is dropped from its `<dataRef>`.
    fn data_consolidate(
        &mut self,
        cx: &mut Ctx<'_>,
        name: &str,
        x: String,
        rels: &[PreservedRel],
        p: &mut Preserved,
        seen: &mut HashSet<String>,
    ) -> Result<String, String> {
        let x = self.transitional(cx, &format!("sheet \"{name}\": Consolidate settings"), x)?;
        let source = |id: &str| rels.iter().find(|r| r.id == id && r.external && is_workbook_path_rel(kind(&r.rel_type)));
        let mut roots: Vec<PreservedRel> = vec![];
        let mut missing = false;
        map_rel_ids(&x, &mut |id| {
            match source(id) {
                Some(r) if !roots.iter().any(|q| q.id == r.id) => roots.push(r.clone()),
                Some(_) => {}
                None => missing = true,
            }
            Some(id.to_string())
        })
        .ok_or("their XML is damaged")?;
        let x = if missing { retain_rel_ids(&x, &|id| source(id).is_some()).ok_or("their XML is damaged")? } else { x };
        if !roots.is_empty() {
            self.keep(cx, p, &roots, seen)?;
        }
        Ok(x)
    }

    /// A sheet's `<customSheetViews>` as kept: each view must have a `guid`. The printer settings
    /// parts its `<pageSetup r:id>`s name are kept with it; when they can't be, the (optional)
    /// `r:id`s are removed rather than left naming nothing.
    fn custom_sheet_views(
        &mut self,
        cx: &mut Ctx<'_>,
        name: &str,
        x: String,
        rels: &[PreservedRel],
        p: &mut Preserved,
        seen: &mut HashSet<String>,
    ) -> Result<String, String> {
        let x = self.transitional(cx, &format!("sheet \"{name}\": custom views"), x)?;
        let el = xml::parse(x.as_bytes()).map_err(|_| "their XML is damaged".to_string())?;
        if el.children.is_empty() {
            return Err("there are none".into());
        }
        for v in &el.children {
            if v.name != "customSheetView" {
                return Err(format!("they hold an unexpected <{}>", v.name));
            }
            if v.attr("guid").is_none_or(|g| g.trim().is_empty()) {
                return Err("a view has no guid".into());
            }
        }
        let mut ids = vec![];
        map_rel_ids(&x, &mut |id| {
            ids.push(id.to_string());
            Some(id.to_string())
        })
        .ok_or("their XML is damaged")?;
        if ids.is_empty() {
            return Ok(x);
        }
        let roots: Option<Vec<PreservedRel>> =
            ids.iter().map(|id| rels.iter().find(|r| r.id == *id && is_kind(r, &["printerSettings"])).cloned()).collect();
        let mut q = Preserved::default();
        let kept = match roots {
            Some(roots) => self.keep(cx, &mut q, &roots, seen),
            None => Err("a view refers to a missing relationship".into()),
        };
        match kept {
            Ok(()) => {
                p.parts.extend(q.parts);
                for r in q.rels {
                    if !p.rels.iter().any(|x| x.id == r.id) {
                        p.rels.push(r);
                    }
                }
                Ok(x)
            }
            Err(why) => {
                cx.warn(format!("sheet \"{name}\": printer settings of custom views were dropped: {why}"));
                drop_rel_ids(&x).ok_or_else(|| "their XML is damaged".to_string())
            }
        }
    }

    /// The sheet's VML drawing without its notes and the form controls read into the model
    /// (GridCraft writes those), and the parts its shapes refer to (preview images).
    fn vml(
        &mut self,
        cx: &mut Ctx<'_>,
        rels: &[PreservedRel],
        rid: Option<&str>,
        seen: &mut HashSet<String>,
        read_controls: &HashSet<u64>,
    ) -> Result<(PreservedPart, Vec<PreservedPart>), String> {
        let rel = rid.and_then(|id| rels.iter().find(|r| r.id == id && !r.external)).ok_or("the sheet has no VML drawing")?;
        // Charged to the kept total like any other part: many sheets can point at one highly
        // compressed VML drawing, and each keeps its own copy.
        if self.budget == 0 {
            return Err("it is too large".into());
        }
        let limit = MAX_META.min(u64::try_from(self.budget).unwrap_or(u64::MAX));
        let data = match cx.pkg.read_limited(&rel.target, limit) {
            Ok(Some(d)) => d,
            Ok(None) => return Err(format!("{} is missing", rel.target)),
            Err(IoError::TooLarge(_)) => return Err("it is too large".into()),
            Err(e) => return Err(e.to_string()),
        };
        self.budget = self.budget.saturating_sub(data.len());
        let text = String::from_utf8(data).map_err(|_| "the VML drawing is not UTF-8".to_string())?;
        let text = strip_shapes(&text, read_controls);
        let text = self.transitional(cx, &rel.target, text)?;
        let vrels = raw_rels(cx, &rel.target)?;
        let mut q = Preserved::default();
        let roots: Vec<PreservedRel> = vrels.iter().filter(|r| !r.external).cloned().collect();
        self.keep(cx, &mut q, &roots, seen)?;
        let vml = PreservedPart {
            name: rel.target.clone(),
            content_type: CT_VML.into(),
            data: Arc::from(text.into_bytes()),
            rels: vrels,
            ..Default::default()
        };
        Ok((vml, q.parts))
    }
}

/// Attribute values of `local` (any prefix) in an XML part, in document order. `None` when the
/// XML is damaged.
fn attr_values(data: &[u8], local: &[&[u8]], mut f: impl FnMut(&[u8], &str)) -> Option<()> {
    let text = xml::to_utf8(data);
    let mut reader = Reader::from_reader(text.as_ref());
    let mut buf = vec![];
    loop {
        match reader.read_event_into(&mut buf).ok()? {
            Event::Eof => return Some(()),
            Event::Start(e) | Event::Empty(e) => {
                for a in e.attributes().with_checks(false) {
                    let a = a.ok()?;
                    let k = a.key.local_name();
                    if let Some(name) = local.iter().find(|n| **n == k.as_ref())
                        && let Ok(v) = std::str::from_utf8(&a.value)
                    {
                        f(name, v);
                    }
                }
            }
            _ => {}
        }
        buf.clear();
    }
}

/// The differential formats (`dxfId`) and custom number formats (`numFmtId`) of the source
/// styles part a kept PivotTable or pivot cache refers to. `None` when its XML is damaged.
pub(crate) type StyleRefs = (Vec<(u32, gridcraft_model::Style)>, Vec<(u32, String)>);
pub(crate) fn style_refs(cx: &Ctx<'_>, data: &[u8]) -> Option<StyleRefs> {
    let mut dxfs: Vec<(u32, gridcraft_model::Style)> = vec![];
    let mut fmts: Vec<(u32, String)> = vec![];
    // Membership sets: a crafted part can name many distinct ids, so scanning the vectors would be quadratic.
    let (mut seen_dxfs, mut seen_fmts) = (HashSet::new(), HashSet::new());
    attr_values(data, &[b"dxfId", b"numFmtId"], |name, v| {
        let Ok(id) = v.trim().parse::<u32>() else { return };
        if name == b"dxfId" {
            if let Some(s) = cx.dxfs.get(id as usize)
                && seen_dxfs.insert(id)
            {
                dxfs.push((id, s.clone()));
            }
        } else if let Some(code) = cx.num_fmts.get(&id)
            && seen_fmts.insert(id)
        {
            fmts.push((id, code.clone()));
        }
    })?;
    Some((dxfs, fmts))
}

/// What a sheet part holds for pass-through.
struct SheetScan {
    /// (slot, XML with the namespace declarations it needs).
    fragments: Vec<(String, String)>,
    legacy_drawing: Option<String>,
    /// The relationship id on `<legacyDrawingHF>` (header and footer pictures).
    legacy_drawing_hf: Option<String>,
    /// The relationship id on `<pageSetup>` (printer settings).
    page_setup: Option<String>,
}

/// Finds the sheet's `<customProperties>`, `<picture>`, `<oleObjects>`, `<controls>` (also inside
/// `<mc:AlternateContent>`) and the `<legacyDrawing>` and `<legacyDrawingHF>` ids. `None` when the XML is damaged.
fn scan_sheet(bytes: &[u8]) -> Option<SheetScan> {
    let data = xml::to_utf8(bytes);
    let text = std::str::from_utf8(&data).ok()?;
    let mut reader = Reader::from_str(text);
    let mut decls: Vec<(String, String)> = vec![];
    let mut out = SheetScan { fragments: vec![], legacy_drawing: None, legacy_drawing_hf: None, page_setup: None };
    let mut in_root = false;
    loop {
        let start = usize::try_from(reader.buffer_position()).ok()?;
        match reader.read_event().ok()? {
            Event::Eof => break,
            Event::Start(e) if !in_root => {
                in_root = true;
                for a in e.attributes().with_checks(false).flatten() {
                    if let Some(p) = a.key.as_ref().strip_prefix(b"xmlns:")
                        && let (Ok(p), Ok(v)) = (std::str::from_utf8(p), std::str::from_utf8(&a.value))
                        && !v.contains('"')
                    {
                        decls.push((p.to_string(), v.to_string()));
                    }
                }
            }
            Event::Start(e) => {
                let local = e.local_name().as_ref().to_vec();
                match local.as_slice() {
                    b"pageSetup" => out.page_setup = rel_id_attr(&e),
                    b"legacyDrawing" => out.legacy_drawing = rel_id_attr(&e),
                    b"legacyDrawingHF" => out.legacy_drawing_hf = rel_id_attr(&e),
                    _ => {}
                }
                reader.read_to_end(e.name()).ok()?;
                let end = usize::try_from(reader.buffer_position()).ok()?;
                let wanted = matches!(
                    local.as_slice(),
                    b"customProperties" | b"customSheetViews" | b"dataConsolidate" | b"picture" | b"oleObjects" | b"controls" | b"AlternateContent"
                );
                if wanted && end.saturating_sub(start) <= MAX_FRAGMENT {
                    let frag = text.get(start..end)?;
                    push_fragment(&mut out, frag, &local, &decls);
                }
            }
            Event::Empty(e) if in_root => {
                let local = e.local_name().as_ref().to_vec();
                if local == b"legacyDrawing" || local == b"legacyDrawingHF" || local == b"pageSetup" {
                    let id = rel_id_attr(&e);
                    match local.as_slice() {
                        b"pageSetup" => out.page_setup = id,
                        b"legacyDrawing" => out.legacy_drawing = id,
                        _ => out.legacy_drawing_hf = id,
                    }
                } else if local == b"picture"
                    && let Some(frag) = text.get(start..usize::try_from(reader.buffer_position()).ok()?)
                {
                    push_fragment(&mut out, frag, &local, &decls);
                }
            }
            Event::End(_) => break,
            _ => {}
        }
    }
    Some(out)
}

/// The namespace of `com14:compatSp` ([MS-ODRAWXML] 2.3.1), the DrawingML placeholder of an OLE
/// object or control drawn by a legacy VML shape.
const NS_COMPAT: &[u8] = b"http://schemas.microsoft.com/office/drawing/2010/compatibility";

/// The `spid` values of the `compatSp` elements of an anchor fragment (namespace declarations
/// included). `None` when the XML is damaged.
fn compat_sp_ids(frag: &str) -> Option<Vec<String>> {
    if !frag.contains("compatSp") {
        return Some(vec![]);
    }
    let mut reader = quick_xml::NsReader::from_reader(frag.as_bytes());
    let mut out = vec![];
    loop {
        match reader.read_event().ok()? {
            Event::Eof => return Some(out),
            Event::Start(e) | Event::Empty(e) => {
                let (ns, local) = reader.resolver().resolve_element(e.name());
                if local.as_ref() == b"compatSp" && matches!(ns, quick_xml::name::ResolveResult::Bound(n) if n.as_ref() == NS_COMPAT) {
                    let spid = e
                        .attributes()
                        .with_checks(false)
                        .flatten()
                        .find(|a| a.key.as_ref() == b"spid")
                        .and_then(|a| String::from_utf8(a.value.to_vec()).ok())
                        .unwrap_or_default();
                    out.push(spid);
                }
            }
            _ => {}
        }
    }
}

/// The shape numbers a VML drawing's shapes go by: each shape's `id` (`_x0000_s1025`) and `o:spid`.
fn vml_shape_numbers(vml: &str) -> HashSet<u64> {
    let mut out = HashSet::new();
    for (a, b) in shape_spans(vml) {
        if let Some(shape) = xml::first_start(vml.get(a..b).unwrap_or("").as_bytes(), "shape") {
            out.extend(shape.attr("id").and_then(crate::controls::shape_number));
            out.extend(shape.attr("spid").and_then(crate::controls::shape_number));
        }
    }
    out
}

/// Drops the kept drawing anchors whose `compatSp` names a shape the kept VML drawing (`p.vml`,
/// the one written for the sheet) doesn't have: the placeholder's object is not saved, and a
/// placeholder naming a missing shape makes Excel repair the file. The relationships only those
/// anchors used, and the parts only those reach, go with them. Call once the sheet's kept content
/// is settled.
fn drop_orphan_compat_sp(cx: &mut Ctx<'_>, name: &str, p: &mut Preserved) {
    if !p.anchors.iter().any(|a| a.xml.contains("compatSp")) {
        return;
    }
    let shapes = p.vml.as_ref().map(|v| vml_shape_numbers(&String::from_utf8_lossy(&v.data))).unwrap_or_default();
    let orphan = |a: &PreservedAnchor| match compat_sp_ids(&a.xml) {
        Some(ids) => ids.iter().any(|id| crate::controls::shape_number(id).is_none_or(|n| !shapes.contains(&n))),
        None => true,
    };
    let (dropped, kept): (Vec<PreservedAnchor>, Vec<PreservedAnchor>) = std::mem::take(&mut p.anchors).into_iter().partition(|a| orphan(a));
    p.anchors = kept;
    if dropped.is_empty() {
        return;
    }
    cx.warn(format!("sheet \"{name}\": a drawing object in a markup-compatibility block was dropped: its object is not kept"));
    let rel_ids = |anchors: &[PreservedAnchor]| {
        let mut ids = HashSet::new();
        for a in anchors {
            let _ = map_rel_ids(&a.xml, &mut |id| {
                ids.insert(id.to_string());
                Some(id.to_string())
            });
        }
        ids
    };
    let still_used = rel_ids(&p.anchors);
    let gone: HashSet<String> = rel_ids(&dropped).into_iter().filter(|id| !still_used.contains(id)).collect();
    if gone.is_empty() {
        return;
    }
    let (removed, drawing_rels): (Vec<PreservedRel>, Vec<PreservedRel>) =
        std::mem::take(&mut p.drawing_rels).into_iter().partition(|r| gone.contains(&r.id));
    p.drawing_rels = drawing_rels;
    // Parts reachable from the removed relationships but not from anything still kept.
    let reach = |roots: Vec<&PreservedRel>, parts: &[PreservedPart]| {
        let mut found: HashSet<String> = HashSet::new();
        let mut queue: VecDeque<String> = roots.into_iter().filter(|r| !r.external).map(|r| normalize(&r.target)).collect();
        while let Some(n) = queue.pop_front() {
            if !found.insert(n.clone()) {
                continue;
            }
            if let Some(part) = parts.iter().find(|q| normalize(&q.name) == n) {
                queue.extend(part.rels.iter().filter(|r| !r.external).map(|r| normalize(&r.target)));
            }
        }
        found
    };
    let orphaned = reach(removed.iter().collect(), &p.parts);
    let live_roots: Vec<&PreservedRel> =
        p.package_rels.iter().chain(&p.rels).chain(&p.drawing_rels).chain(p.vml.iter().flat_map(|v| v.rels.iter())).collect();
    let live = reach(live_roots, &p.parts);
    p.parts.retain(|q| {
        let n = normalize(&q.name);
        !orphaned.contains(&n) || live.contains(&n)
    });
}

/// What a kept drawing anchor holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AnchorKind {
    /// An `mc:AlternateContent` block (form and ActiveX control shapes).
    Control,
    /// An anchor whose graphic frame is a SmartArt graphic (ECMA-376 Part 1 §21.4).
    SmartArt,
    /// An anchor whose object is a group of drawing objects (`xdr:grpSp`, ECMA-376 Part 1 §20.5.2.17).
    Group,
    /// An anchor holding an Office add-in (a web extension, [MS-OWEXML] 2.1.1).
    WebExtension,
}

/// The `graphicData` URI of a SmartArt graphic, and its Strict spelling (ISO/IEC 29500-1 Annex A).
const URI_DIAGRAM: &str = "http://schemas.openxmlformats.org/drawingml/2006/diagram";
const URI_DIAGRAM_STRICT: &str = "http://purl.oclc.org/ooxml/drawingml/diagram";

/// Whether a `graphicData` URI is a SmartArt graphic's (Transitional or Strict).
fn is_diagram_uri(uri: Option<&str>) -> bool {
    matches!(uri, Some(URI_DIAGRAM | URI_DIAGRAM_STRICT))
}
/// The `graphicData` URIs of charts.
const URI_CHART: &str = "http://schemas.openxmlformats.org/drawingml/2006/chart";
const URI_CHARTEX: &str = "http://schemas.microsoft.com/office/drawing/2014/chartex";
/// The `graphicData` URI of an Office add-in's web extension ([MS-OWEXML] 2.1.1).
const URI_WEB_EXTENSION: &str = "http://schemas.microsoft.com/office/webextensions/webextension/2010/11";

/// Whether an anchor fragment (`twoCellAnchor`, `oneCellAnchor`, `absoluteAnchor`) holds an
/// Office add-in: a `graphicFrame` whose `graphicData` is a web extension, in the anchor itself or
/// in an `mc:Choice` of it (the fallback holds the add-in's snapshot picture).
fn is_web_extension_anchor(frag: &str) -> bool {
    if !frag.contains(URI_WEB_EXTENSION) {
        return false;
    }
    let Ok(el) = xml::parse(frag.as_bytes()) else { return false };
    let frames = el
        .children
        .iter()
        .filter(|c| c.name == "graphicFrame")
        .chain(el.children.iter().filter(|c| c.name == "AlternateContent").flat_map(|c| c.kids("Choice")).flat_map(|c| c.kids("graphicFrame")));
    frames.filter_map(|c| c.path(&["graphic", "graphicData"])).any(|gd| gd.attr("uri") == Some(URI_WEB_EXTENSION))
}

/// Whether an anchor fragment (`twoCellAnchor`, `oneCellAnchor`, `absoluteAnchor`) holds a
/// SmartArt graphic frame.
fn is_smartart_anchor(frag: &str) -> bool {
    if !frag.contains(URI_DIAGRAM) && !frag.contains(URI_DIAGRAM_STRICT) {
        return false;
    }
    let Ok(el) = xml::parse(frag.as_bytes()) else { return false };
    el.children
        .iter()
        .filter(|c| c.name == "graphicFrame")
        .filter_map(|c| c.path(&["graphic", "graphicData"]))
        .any(|gd| is_diagram_uri(gd.attr("uri")))
}

/// Whether an anchor fragment's object (the child after `from`/`to`/`pos`/`ext`) is a group.
fn is_group_anchor(frag: &str) -> bool {
    if !frag.contains("grpSp") {
        return false;
    }
    let Ok(el) = xml::parse(frag.as_bytes()) else { return false };
    el.children.iter().find(|c| !matches!(c.name.as_str(), "from" | "to" | "pos" | "ext")).is_some_and(|c| c.name == "grpSp")
}

/// Why a kept group can't be kept as it is: it holds a chart or a SmartArt graphic, whose parts
/// the writer would not know about. `None` when it holds neither.
fn group_unsupported(frag: &str) -> Option<&'static str> {
    let Ok(el) = xml::parse(frag.as_bytes()) else { return Some("its XML is damaged") };
    let mut stack = vec![&el];
    while let Some(e) = stack.pop() {
        if e.name == "graphicData" {
            match e.attr("uri") {
                Some(URI_CHART) | Some(URI_CHARTEX) => return Some("it contains a chart"),
                uri if is_diagram_uri(uri) => return Some("it contains a SmartArt graphic"),
                _ => {}
            }
        }
        stack.extend(e.children.iter());
    }
    None
}

/// The `relId` of a diagram data part's `dsp:dataModelExt` (the diagram drawing relationship).
fn data_model_ext_rel_id(bytes: &[u8]) -> Option<String> {
    let data = xml::to_utf8(bytes);
    let text = std::str::from_utf8(&data).ok()?;
    let mut reader = Reader::from_str(text);
    loop {
        match reader.read_event().ok()? {
            Event::Eof => return None,
            Event::Start(e) | Event::Empty(e) if e.local_name().as_ref() == b"dataModelExt" => {
                return e
                    .attributes()
                    .with_checks(false)
                    .flatten()
                    .find(|a| a.key.as_ref() == b"relId")
                    .and_then(|a| String::from_utf8(a.value.to_vec()).ok());
            }
            _ => {}
        }
    }
}

/// The workbook's `<extLst>` entry describing the Data Model (`x15:dataModel`), as written in
/// the workbook part with the namespace declarations of its ancestors added, when the model
/// itself is kept in `p`.
fn data_model_entry(cx: &mut Ctx<'_>, wb_part: &str, wb_xml: &xml::El, p: &Preserved) -> Option<String> {
    if !p.rels.iter().any(|r| is_kind(r, DATA_MODEL_GRAPH)) {
        return None;
    }
    wb_xml.child("extLst")?.kids("ext").find(|e| e.attr("uri").is_some_and(|u| u.trim().eq_ignore_ascii_case(DATA_MODEL_EXT_URI)))?;
    let part = if cx.pkg.has(wb_part) { wb_part } else { "xl/workbook.xml" };
    let bytes = cx.pkg.read_limited(part, MAX_KEPT_PART).ok().flatten()?;
    workbook_ext_fragment(&bytes, DATA_MODEL_EXT_URI)
}

/// The `<ext>` child of the workbook's `<extLst>` whose `uri` is `uri` (the first one), as written,
/// with the namespace declarations of the root and of `<extLst>` added to it so it stands on its
/// own. `None` when there is none, it is too large or the XML is damaged.
fn workbook_ext_fragment(bytes: &[u8], uri: &str) -> Option<String> {
    let data = xml::to_utf8(bytes);
    let text = std::str::from_utf8(&data).ok()?;
    let mut reader = Reader::from_str(text);
    let mut decls: Vec<(String, String)> = vec![];
    let collect = |e: &BytesStart<'_>, decls: &mut Vec<(String, String)>| {
        for a in e.attributes().with_checks(false).flatten() {
            let key = a.key.as_ref();
            let prefix = if key == b"xmlns" { Some(&b""[..]) } else { key.strip_prefix(b"xmlns:") };
            if let Some(pfx) = prefix
                && let (Ok(pfx), Ok(v)) = (std::str::from_utf8(pfx), std::str::from_utf8(&a.value))
                && !v.contains('"')
                && !v.contains('<')
                && !v.contains('&')
            {
                decls.retain(|(k, _)| k != pfx);
                decls.push((pfx.to_string(), v.to_string()));
            }
        }
    };
    let mut depth = 0usize;
    loop {
        let start = usize::try_from(reader.buffer_position()).ok()?;
        match reader.read_event().ok()? {
            Event::Eof => return None,
            Event::Start(e) if depth == 0 => {
                collect(&e, &mut decls);
                depth = 1;
            }
            Event::Start(e) if depth == 1 && e.local_name().as_ref() == b"extLst" => {
                collect(&e, &mut decls);
                depth = 2;
            }
            Event::Start(e) => {
                let found = depth == 2 && e.local_name().as_ref() == b"ext" && ext_uri_is(&e, uri);
                reader.read_to_end(e.name()).ok()?;
                if found {
                    let end = usize::try_from(reader.buffer_position()).ok()?;
                    if end.saturating_sub(start) > MAX_FRAGMENT {
                        return None;
                    }
                    let frag = text.get(start..end)?;
                    // Only the prefixes the entry uses (and the default namespace), so a save of a
                    // saved file writes the same entry; declarations on the `<ext>` itself win.
                    decls.retain(|(p, _)| p.is_empty() || frag.contains(&format!("{p}:")));
                    return Some(with_decls(frag, &decls));
                }
            }
            Event::End(_) => return None,
            _ => {}
        }
    }
}

/// Whether the `uri` attribute of `e` is `uri` (case and surrounding space ignored).
fn ext_uri_is(e: &BytesStart<'_>, uri: &str) -> bool {
    e.attributes()
        .with_checks(false)
        .flatten()
        .any(|a| a.key.as_ref() == b"uri" && std::str::from_utf8(&a.value).is_ok_and(|v| v.trim().eq_ignore_ascii_case(uri)))
}

/// The children of a drawing part's root GridCraft keeps as they are (`mc:AlternateContent`
/// blocks and SmartArt anchors), each with its position among the root's children and the root's
/// namespace declarations added. `None` when the XML is damaged.
fn scan_drawing(bytes: &[u8]) -> Option<Vec<(usize, String, AnchorKind)>> {
    let data = xml::to_utf8(bytes);
    let text = std::str::from_utf8(&data).ok()?;
    let mut reader = Reader::from_str(text);
    let mut decls: Vec<(String, String)> = vec![];
    let mut out = vec![];
    let mut in_root = false;
    let mut index = 0usize;
    loop {
        let start = usize::try_from(reader.buffer_position()).ok()?;
        match reader.read_event().ok()? {
            Event::Eof => break,
            Event::Start(e) if !in_root => {
                in_root = true;
                for a in e.attributes().with_checks(false).flatten() {
                    let key = a.key.as_ref();
                    let prefix = if key == b"xmlns" { Some(&b""[..]) } else { key.strip_prefix(b"xmlns:") };
                    if let Some(p) = prefix
                        && let (Ok(p), Ok(v)) = (std::str::from_utf8(p), std::str::from_utf8(&a.value))
                        && !v.contains('"')
                    {
                        decls.push((p.to_string(), v.to_string()));
                    }
                }
            }
            Event::Start(e) => {
                let local = e.local_name().as_ref().to_vec();
                reader.read_to_end(e.name()).ok()?;
                let end = usize::try_from(reader.buffer_position()).ok()?;
                if end.saturating_sub(start) <= MAX_FRAGMENT {
                    let frag = text.get(start..end)?;
                    let kind = match local.as_slice() {
                        b"AlternateContent" => Some(AnchorKind::Control),
                        b"twoCellAnchor" | b"oneCellAnchor" | b"absoluteAnchor" if is_smartart_anchor(frag) => Some(AnchorKind::SmartArt),
                        b"twoCellAnchor" | b"oneCellAnchor" | b"absoluteAnchor" if is_group_anchor(frag) => Some(AnchorKind::Group),
                        b"twoCellAnchor" | b"oneCellAnchor" | b"absoluteAnchor" if is_web_extension_anchor(frag) => Some(AnchorKind::WebExtension),
                        _ => None,
                    };
                    if let Some(kind) = kind {
                        out.push((index, with_decls(frag, &decls), kind));
                    }
                }
                index = index.saturating_add(1);
            }
            Event::Empty(_) if in_root => index = index.saturating_add(1),
            Event::End(_) => break,
            _ => {}
        }
    }
    Some(out)
}

/// The `r:id` of an element (an `id` attribute with a namespace prefix).
fn rel_id_attr(e: &BytesStart<'_>) -> Option<String> {
    e.attributes()
        .with_checks(false)
        .flatten()
        .find(|a| a.key.local_name().as_ref() == b"id" && a.key.prefix().is_some())
        .and_then(|a| String::from_utf8(a.value.to_vec()).ok())
}

fn push_fragment(out: &mut SheetScan, frag: &str, local: &[u8], decls: &[(String, String)]) {
    let frag = with_decls(frag, decls);
    let slot = if local == b"AlternateContent" {
        // The kept element is the one the first choice holds.
        let Ok(el) = xml::parse(frag.as_bytes()) else { return };
        match el.child("Choice").and_then(|c| c.children.first()) {
            Some(c) => c.name.clone(),
            None => return,
        }
    } else {
        String::from_utf8_lossy(local).into_owned()
    };
    let known = [SHEET_SLOTS, SHEET_SLOTS_EARLY, SHEET_SLOTS_MID, &[SHEET_SLOT_CONSOLIDATE]].iter().any(|slots| slots.contains(&slot.as_str()));
    if known && !out.fragments.iter().any(|(s, _)| *s == slot) {
        out.fragments.push((slot, frag));
    }
}

/// `<customWorkbookViews>` written from its parsed element, each view's `activeSheetId` passed
/// through `active`. Only CT_CustomWorkbookView's attributes are written (no extensions). An
/// error when a view lacks its name, guid or active sheet.
pub(crate) fn custom_workbook_views_xml(el: &xml::El, active: &dyn Fn(u32) -> u32) -> Result<String, String> {
    let mut x = String::from("<customWorkbookViews>");
    let mut n = 0usize;
    for v in &el.children {
        if v.name != "customWorkbookView" {
            return Err(format!("they hold an unexpected <{}>", v.name));
        }
        if v.attr("name").is_none() || v.attr("guid").is_none_or(|g| g.trim().is_empty()) {
            return Err("a view has no name or guid".into());
        }
        let sheet = v.attr_u32("activeSheetId").ok_or("a view has no active sheet")?;
        x.push_str("<customWorkbookView");
        for k in CUSTOM_WORKBOOK_VIEW_ATTRS {
            if *k == "activeSheetId" {
                let _ = write!(x, " {k}=\"{}\"", active(sheet));
            } else if let Some(a) = v.attr(k) {
                let _ = write!(x, " {k}=\"{}\"", esc_attr(a));
            }
        }
        x.push_str("/>");
        n += 1;
    }
    if n == 0 {
        return Err("there are none".into());
    }
    x.push_str("</customWorkbookViews>");
    Ok(x)
}

/// An XML fragment without its relationship-id attributes (any attribute in the relationships
/// namespace). `None` when the fragment is damaged.
fn drop_rel_ids(x: &str) -> Option<String> {
    retain_rel_ids(x, &|_| false)
}

/// An XML fragment with only the relationship-id attributes whose value passes `keep`. `None`
/// when the fragment is damaged.
fn retain_rel_ids(x: &str, keep: &dyn Fn(&str) -> bool) -> Option<String> {
    let mut reader = Reader::from_str(x);
    let mut writer = Writer::new(Vec::with_capacity(x.len()));
    let mut prefixes: HashSet<Vec<u8>> = HashSet::new();
    let strip = |e: &BytesStart<'_>, prefixes: &mut HashSet<Vec<u8>>| -> Option<BytesStart<'static>> {
        for a in e.attributes().with_checks(false) {
            let a = a.ok()?;
            if let Some(p) = a.key.as_ref().strip_prefix(b"xmlns:")
                && (a.value.as_ref() == NS_REL.as_bytes() || a.value.as_ref() == NS_REL_STRICT.as_bytes())
            {
                prefixes.insert(p.to_vec());
            }
        }
        let mut out = BytesStart::new(String::from_utf8(e.name().as_ref().to_vec()).ok()?);
        for a in e.attributes().with_checks(false) {
            let a = a.ok()?;
            let key = a.key.as_ref();
            let is_rel = !key.starts_with(b"xmlns") && a.key.prefix().is_some_and(|p| prefixes.contains(p.as_ref()));
            if !is_rel || std::str::from_utf8(&a.value).is_ok_and(keep) {
                out.push_attribute(Attribute { key: QName(key), value: a.value.clone() });
            }
        }
        Some(out.into_owned())
    };
    loop {
        match reader.read_event().ok()? {
            Event::Eof => break,
            Event::Start(e) => writer.write_event(Event::Start(strip(&e, &mut prefixes)?)).ok()?,
            Event::Empty(e) => writer.write_event(Event::Empty(strip(&e, &mut prefixes)?)).ok()?,
            ev => writer.write_event(ev).ok()?,
        }
    }
    String::from_utf8(writer.into_inner()).ok()
}

/// Adds the root's namespace declarations a fragment doesn't declare itself.
pub(crate) fn with_decls(frag: &str, decls: &[(String, String)]) -> String {
    let Some(name_end) = frag.char_indices().skip(1).find(|(_, c)| c.is_whitespace() || *c == '/' || *c == '>').map(|(i, _)| i) else {
        return frag.to_string();
    };
    let head = frag.get(..frag.find('>').unwrap_or(frag.len())).unwrap_or("");
    let mut add = String::new();
    for (p, v) in decls {
        if p.is_empty() {
            if !head.contains(" xmlns=") {
                let _ = write!(add, " xmlns=\"{v}\"");
            }
        } else if !head.contains(&format!("xmlns:{p}=")) {
            let _ = write!(add, " xmlns:{p}=\"{v}\"");
        }
    }
    format!("{}{add}{}", frag.get(..name_end).unwrap_or(""), frag.get(name_end..).unwrap_or(""))
}

/// Byte ranges of the `<v:shape …>…</v:shape>` (or self-closed) elements in VML text.
pub(super) fn shape_spans(vml: &str) -> Vec<(usize, usize)> {
    let mut spans = vec![];
    let mut from = 0;
    while let Some(i) = vml.get(from..).and_then(|s| s.find("<v:shape")).map(|i| i + from) {
        let after = i + "<v:shape".len();
        let is_shape = vml.get(after..).and_then(|s| s.chars().next()).is_some_and(|c| c.is_whitespace() || c == '>' || c == '/');
        if !is_shape {
            from = after;
            continue;
        }
        let Some(tag_end) = vml.get(i..).and_then(|s| s.find('>')).map(|j| i + j + 1) else { break };
        let end = if vml.get(..tag_end).is_some_and(|t| t.ends_with("/>")) {
            tag_end
        } else {
            match vml.get(tag_end..).and_then(|s| s.find("</v:shape>")) {
                Some(j) => tag_end + j + "</v:shape>".len(),
                None => break,
            }
        };
        spans.push((i, end));
        from = end;
    }
    spans
}

/// VML without its note shapes and the shapes numbered in `drop`, each judged as the control
/// reader judges it, from the shape's own tags and never from text elsewhere in it: a note by its
/// client data's `ObjectType` ([`crate::controls::is_note_data`]), its number from its `id`, else
/// its `o:spid` ([`crate::controls::number_of`]). Each tag is read on its own ([`xml::first_start`]),
/// so a caption's unclosed `<br>` doesn't hide the client data after it. A shape with no number
/// that isn't a note is kept.
fn strip_shapes(vml: &str, drop: &HashSet<u64>) -> String {
    let mut out = String::with_capacity(vml.len());
    let mut last = 0;
    for (a, b) in shape_spans(vml) {
        let shape = vml.get(a..b).unwrap_or("").as_bytes();
        let note = xml::first_start(shape, "ClientData").is_some_and(|d| crate::controls::is_note_data(&d));
        let numbered = xml::first_start(shape, "shape").and_then(|s| crate::controls::number_of(&s)).is_some_and(|n| drop.contains(&n));
        if note || numbered {
            out.push_str(vml.get(last..a).unwrap_or(""));
            last = b;
        }
    }
    out.push_str(vml.get(last..).unwrap_or(""));
    out
}

/// Shape numbers (`_x0000_s1025` → 1025) used in VML text.
fn shape_numbers(vml: &str) -> Vec<u64> {
    vml.match_indices("_x0000_s")
        .filter_map(|(i, m)| {
            let digits: String = vml.get(i + m.len()..)?.chars().take_while(char::is_ascii_digit).take(18).collect();
            digits.parse().ok()
        })
        .collect()
}

/// The highest shape block VML text claims in `<o:idmap data>` or uses in a shape id.
pub(super) fn vml_block_max(vml: &str) -> u64 {
    let used = shape_numbers(vml).into_iter().max().unwrap_or(0) / 1024;
    let claimed = vml
        .find("<o:idmap")
        .and_then(|i| vml.get(i..)?.find("data=\"").map(|d| i + d + "data=\"".len()))
        .and_then(|d| Some((d, d + vml.get(d..)?.find('"')?)))
        .and_then(|(d, e)| vml.get(d..e))
        .map(|list| list.split(',').filter_map(|b| b.trim().parse::<u64>().ok()).max().unwrap_or(0))
        .unwrap_or(0);
    used.max(claimed)
}

/// The first shape block free in kept VML: GridCraft's own shapes (notes, then form controls) are
/// numbered from `block * 1024 + 1` when they join it ([`merge_vml`]).
pub(super) fn first_free_block(kept: &str) -> u64 {
    shape_numbers(kept).into_iter().max().unwrap_or(0) / 1024 + 1
}

/// Kept VML (controls, OLE objects) plus GridCraft's note and form control shapes: ours get ids
/// in fresh shape blocks so they can't collide with the kept shapes the sheet XML refers to.
pub(super) fn merge_vml(kept: &str, ours: &str) -> String {
    let Some(close) = kept.rfind("</xml>") else { return ours.to_string() };
    let block = first_free_block(kept);
    let mut add = String::new();
    // Our shape types (notes, form controls) that the kept drawing doesn't define.
    let mut from = 0;
    while let Some(i) = ours.get(from..).and_then(|s| s.find("<v:shapetype")).map(|i| i + from) {
        let Some(j) = ours.get(i..).and_then(|s| s.find("</v:shapetype>")).map(|j| i + j + "</v:shapetype>".len()) else { break };
        let ty = ours.get(i..j).unwrap_or("");
        let id = attr_value(ty, "id").unwrap_or("");
        if !id.is_empty() && !kept.contains(&format!("id=\"{id}\"")) && !kept.contains(&format!("id='{id}'")) {
            add.push_str(ty);
        }
        from = j;
    }
    let spans = shape_spans(ours);
    let blocks = (spans.len() as u64 + 1).div_ceil(1024).max(1);
    for (k, (a, b)) in spans.into_iter().enumerate() {
        let shape = ours.get(a..b).unwrap_or("");
        let id = block.saturating_mul(1024).saturating_add(1 + k as u64);
        match (shape.find("id=\"_x0000_s"), shape.find("id=\"_x0000_s").and_then(|i| shape.get(i + 4..)?.find('"').map(|j| i + 4 + j))) {
            (Some(i), Some(j)) => {
                let _ = write!(add, "{}id=\"_x0000_s{id}\"{}", shape.get(..i).unwrap_or(""), shape.get(j + 1..).unwrap_or(""));
            }
            _ => add.push_str(shape),
        }
    }
    let mut head = kept.get(..close).unwrap_or("").to_string();
    // Claim the blocks in the drawing's id map.
    if let Some(i) = head.find("<o:idmap")
        && let Some(d) = head.get(i..).and_then(|s| s.find("data=\"")).map(|d| i + d + "data=\"".len())
        && let Some(e) = head.get(d..).and_then(|s| s.find('"')).map(|e| d + e)
    {
        let claimed: String = (block..block.saturating_add(blocks)).map(|b| format!(",{b}")).collect();
        head.insert_str(e, &claimed);
    }
    format!("{head}{add}{}", kept.get(close..).unwrap_or(""))
}

/// The value of the first attribute `name` in XML text `x`, in either quote style (`name="v"` or
/// `name='v'`), when it has one. The name must start a token (`id` is not the end of `spid`).
fn attr_value<'a>(x: &'a str, name: &str) -> Option<&'a str> {
    let mut from = 0;
    while let Some(i) = x.get(from..)?.find(name).map(|i| i + from) {
        from = i + name.len();
        let starts_token = x.get(..i).is_some_and(|before| before.ends_with(|c: char| c.is_whitespace() || c == '<'));
        let Some(rest) = x.get(from..).map(str::trim_start).and_then(|r| r.strip_prefix('=')).map(str::trim_start) else { continue };
        if !starts_token {
            continue;
        }
        if let Some(q) = rest.chars().next().filter(|q| *q == '"' || *q == '\'') {
            let body = rest.get(q.len_utf8()..)?;
            return body.find(q).and_then(|e| body.get(..e));
        }
    }
    None
}

/// A kept `<controls>` fragment without the controls whose `shapeId` is in `drop` (they are
/// written from the model): a bare `<control>` child goes when it is one of them, and within an
/// `mc:AlternateContent` child only those controls go, in each of its branches, the wrapper
/// staying while a control remains. `None` when nothing is left. A fragment that doesn't parse
/// is returned unchanged.
fn without_controls(frag: &str, drop: &HashSet<u64>) -> Option<String> {
    if drop.is_empty() {
        return Some(frag.to_string());
    }
    let mut reader = Reader::from_str(frag);
    let mut out = String::with_capacity(frag.len());
    let (mut last, mut left, mut inside) = (0usize, 0usize, false);
    loop {
        let Ok(start) = usize::try_from(reader.buffer_position()) else { return Some(frag.to_string()) };
        let ev = match reader.read_event() {
            Ok(ev) => ev,
            Err(_) => return Some(frag.to_string()),
        };
        let child = match ev {
            Event::Eof => break,
            Event::Start(e) if e.local_name().as_ref() == b"controls" => {
                inside = true;
                continue;
            }
            Event::End(e) if e.local_name().as_ref() == b"controls" => {
                inside = false;
                continue;
            }
            Event::Start(e) if inside => {
                if reader.read_to_end(e.name()).is_err() {
                    return Some(frag.to_string());
                }
                true
            }
            Event::Empty(_) if inside => true,
            _ => false,
        };
        if !child {
            continue;
        }
        let Ok(end) = usize::try_from(reader.buffer_position()) else { return Some(frag.to_string()) };
        let text = frag.get(start..end).unwrap_or("");
        let Some((kept, controls, dropped)) = controls_kept(text, drop) else { return Some(frag.to_string()) };
        if dropped == 0 {
            // Nothing of ours in it: the child stays as it is.
            left += 1;
        } else {
            out.push_str(frag.get(last..start).unwrap_or(""));
            if controls > 0 {
                out.push_str(&kept);
                left += 1;
            }
            last = end;
        }
    }
    out.push_str(frag.get(last..).unwrap_or(""));
    (left > 0).then_some(out)
}

/// One child of a `<controls>` element with the `<control>` elements numbered in `drop` taken
/// out, wherever they are in it (a bare control, or the Choice and Fallback branches of an
/// `mc:AlternateContent`), as (the text, the controls that remain, the controls taken out). The
/// `shapeId` is read as the control reader reads it (an attribute, in either quote style). `None`
/// when the child doesn't parse.
fn controls_kept(child: &str, drop: &HashSet<u64>) -> Option<(String, usize, usize)> {
    let mut reader = Reader::from_str(child);
    let mut out = String::with_capacity(child.len());
    let (mut last, mut kept, mut dropped) = (0usize, 0usize, 0usize);
    loop {
        let start = usize::try_from(reader.buffer_position()).ok()?;
        let (e, has_end) = match reader.read_event().ok()? {
            Event::Eof => break,
            Event::Start(e) => (e, true),
            Event::Empty(e) => (e, false),
            _ => continue,
        };
        if e.local_name().as_ref() != b"control" {
            // A wrapper or a branch: its controls are the events that follow.
            continue;
        }
        let number =
            e.try_get_attribute("shapeId").ok().flatten().and_then(|a| std::str::from_utf8(&a.value).ok().and_then(crate::controls::shape_number));
        if has_end {
            reader.read_to_end(e.name()).ok()?;
        }
        let end = usize::try_from(reader.buffer_position()).ok()?;
        if number.is_some_and(|n| drop.contains(&n)) {
            out.push_str(child.get(last..start)?);
            last = end;
            dropped += 1;
        } else {
            kept += 1;
        }
    }
    out.push_str(child.get(last..)?);
    Some((out, kept, dropped))
}

/// Rewrites relationship-id attributes (`r:id`, `r:embed`…: any attribute in the relationships
/// namespace) of an XML fragment through `map`. `None` when the fragment is damaged or `map` has
/// no id for one of them.
pub fn map_rel_ids(x: &str, map: &mut dyn FnMut(&str) -> Option<String>) -> Option<String> {
    let mut reader = Reader::from_str(x);
    let mut writer = Writer::new(Vec::with_capacity(x.len()));
    let mut prefixes: HashSet<Vec<u8>> = HashSet::new();
    let mut depth = 0usize;
    loop {
        match reader.read_event().ok()? {
            Event::Eof => break,
            Event::Start(e) => {
                depth += 1;
                if depth > MAX_FRAGMENT_DEPTH {
                    return None;
                }
                let e = map_start(&e, &mut prefixes, map)?;
                writer.write_event(Event::Start(e)).ok()?;
            }
            Event::Empty(e) => {
                let e = map_start(&e, &mut prefixes, map)?;
                writer.write_event(Event::Empty(e)).ok()?;
            }
            Event::End(e) => {
                depth = depth.saturating_sub(1);
                writer.write_event(Event::End(e)).ok()?;
            }
            ev => writer.write_event(ev).ok()?,
        }
    }
    String::from_utf8(writer.into_inner()).ok()
}

fn map_start(e: &BytesStart<'_>, prefixes: &mut HashSet<Vec<u8>>, map: &mut dyn FnMut(&str) -> Option<String>) -> Option<BytesStart<'static>> {
    for a in e.attributes().with_checks(false) {
        let a = a.ok()?;
        if let Some(p) = a.key.as_ref().strip_prefix(b"xmlns:")
            && (a.value.as_ref() == NS_REL.as_bytes() || a.value.as_ref() == NS_REL_STRICT.as_bytes())
        {
            prefixes.insert(p.to_vec());
        }
    }
    let name = String::from_utf8(e.name().as_ref().to_vec()).ok()?;
    let mut out = BytesStart::new(name);
    for a in e.attributes().with_checks(false) {
        let a = a.ok()?;
        let key = a.key.as_ref();
        let is_rel = !key.starts_with(b"xmlns") && a.key.prefix().is_some_and(|p| prefixes.contains(p.as_ref()));
        if is_rel {
            let old = std::str::from_utf8(&a.value).ok()?;
            let new = map(old)?;
            out.push_attribute(Attribute { key: QName(key), value: Cow::Owned(esc_attr(&new).into_bytes()) });
        } else {
            out.push_attribute(Attribute { key: QName(key), value: a.value.clone() });
        }
    }
    Some(out)
}

#[cfg(test)]
mod group_tests {
    use super::*;

    const GROUP: &str =
        r#"<xdr:twoCellAnchor xmlns:xdr="x" xmlns:a="a"><xdr:from/><xdr:to/><xdr:grpSp><xdr:sp/>{}</xdr:grpSp><xdr:clientData/></xdr:twoCellAnchor>"#;

    fn group_with(inner: &str) -> String {
        GROUP.replace("{}", inner)
    }

    #[test]
    fn group_anchor_is_recognised_by_its_object() {
        assert!(is_group_anchor(&group_with("")));
        // A shape whose name mentions grpSp is not a group.
        assert!(!is_group_anchor(r#"<xdr:oneCellAnchor xmlns:xdr="x"><xdr:from/><xdr:ext/><xdr:sp name="grpSp"/></xdr:oneCellAnchor>"#));
    }

    #[test]
    fn group_with_chart_or_smartart_is_not_kept() {
        assert_eq!(group_unsupported(&group_with("")), None);
        let frame = |uri: &str| format!(r#"<xdr:graphicFrame><a:graphic><a:graphicData uri="{uri}"/></a:graphic></xdr:graphicFrame>"#);
        assert_eq!(group_unsupported(&group_with(&frame(URI_CHART))), Some("it contains a chart"));
        let nested = group_with(&format!("<xdr:grpSp>{}</xdr:grpSp>", frame(URI_DIAGRAM)));
        assert_eq!(group_unsupported(&nested), Some("it contains a SmartArt graphic"));
        assert_eq!(group_unsupported(&group_with(&frame(URI_DIAGRAM_STRICT))), Some("it contains a SmartArt graphic"));
    }
}

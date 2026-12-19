//! Looks across all incidents for patterns and explains each incident.
//! Output is language-neutral (`Msg` keys), so the language can change live.

use crate::i18n::Msg;
use crate::knowledge::{self, ModuleRole};
use crate::model::{Category, Incident, Kind, KindTag, Severity};
use chrono::{DateTime, Duration, Local, NaiveDate};
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, Clone)]
pub struct Finding {
    pub severity: Severity,
    pub title: Msg,
    pub body: Vec<Msg>,
    /// Locale key of the repair steps list (`steps.gpu` ...).
    pub steps: String,
    pub related: Vec<usize>,
}

#[derive(Debug, Clone)]
pub struct Explanation {
    pub title: Msg,
    pub what: Msg,
    pub cause: Msg,
    pub steps: String,
    /// `(label key, value)` technical facts.
    pub facts: Vec<(String, String)>,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Bucket {
    pub critical: usize,
    pub warning: usize,
    pub info: usize,
}

impl Bucket {
    pub fn total(&self) -> usize {
        self.critical + self.warning + self.info
    }
}

pub struct Analysis {
    pub days: u32,
    pub incidents: Vec<Incident>,
    pub findings: Vec<Finding>,
    pub score: u8,
    pub counts: HashMap<KindTag, usize>,
    /// Oldest first. One bucket per day (per week for long periods).
    pub timeline: Vec<(NaiveDate, Bucket)>,
    pub bucket_days: i64,
}

impl Analysis {
    pub fn count(&self, tag: KindTag) -> usize {
        self.counts.get(&tag).copied().unwrap_or(0)
    }
    pub fn get(&self, id: usize) -> Option<&Incident> {
        self.incidents.iter().find(|i| i.id == id)
    }
}

pub fn score_label_key(score: u8) -> &'static str {
    match score {
        90..=100 => "score.stable",
        70..=89 => "score.fair",
        40..=69 => "score.unstable",
        _ => "score.critical",
    }
}

fn weight(k: &Kind) -> u32 {
    match k {
        Kind::Bsod { .. } => 12,
        Kind::Shutdown { forced: false, .. } => 10,
        Kind::Shutdown { forced: true, .. } => 6,
        Kind::Hardware { fatal: true, .. } => 15,
        Kind::Hardware { fatal: false, .. } => 2,
        Kind::Disk { event_id: 7 | 51 | 55, .. } => 10,
        Kind::Disk { .. } => 3,
        Kind::GpuReset { .. } => 4,
        Kind::AppCrash { .. } => 2,
        Kind::AppHang { .. } => 1,
    }
}

pub fn incident_category(k: &Kind) -> Category {
    match k {
        Kind::Bsod { code, .. } => knowledge::bugcheck(*code).map(|b| b.category).unwrap_or(Category::Unknown),
        Kind::Shutdown { .. } => Category::Power,
        Kind::GpuReset { .. } => Category::Gpu,
        Kind::Hardware { component, .. } if component == "memory" => Category::Memory,
        Kind::Hardware { .. } => Category::Hardware,
        Kind::Disk { .. } => Category::Disk,
        Kind::AppCrash { module, exception, .. } => match knowledge::module_role(module) {
            Some(ModuleRole::Gpu(_)) => Category::Gpu,
            _ => exception.and_then(knowledge::exception).map(|e| e.category).unwrap_or(Category::App),
        },
        Kind::AppHang { .. } => Category::App,
    }
}

fn vendor_of(k: &Kind) -> Option<&'static str> {
    match k {
        Kind::GpuReset { driver } => knowledge::gpu_vendor(driver).map(|v| v.name()),
        Kind::AppCrash { module, .. } => knowledge::gpu_vendor(module).map(|v| v.name()),
        _ => None,
    }
}

fn hex(v: u64) -> String {
    format!("0x{v:X}")
}

/// Plain-language explanation of one incident.
pub fn explain(inc: &Incident) -> Explanation {
    let cat = incident_category(&inc.kind);
    let mut facts = vec![
        ("fact.time".to_string(), inc.time.format("%Y-%m-%d %H:%M:%S").to_string()),
        ("fact.source".to_string(), inc.source.clone()),
    ];
    let steps = format!("steps.{}", cat.key());
    let cause = Msg::new(format!("cause.{}", cat.key()));
    match &inc.kind {
        Kind::Bsod { code, params, dump } => {
            let name = knowledge::bugcheck_name(*code);
            facts.push(("fact.stop_code".into(), format!("0x{code:08X}")));
            facts.push(("fact.stop_name".into(), name.clone()));
            if params.iter().any(|p| *p != 0) {
                facts.push(("fact.params".into(), params.iter().map(|p| hex(*p)).collect::<Vec<_>>().join("  ")));
            }
            facts.push(("fact.dump".into(), dump.clone().unwrap_or_else(|| "-".into())));
            let key = knowledge::bugcheck_key(*code);
            let what = if knowledge::bugcheck(*code).is_some() {
                Msg::new(key)
            } else {
                Msg::new("bug.unknown").arg("code", format!("0x{code:08X}"))
            };
            Explanation { title: Msg::new("title.bsod").arg("name", name), what, cause, steps, facts }
        }
        Kind::Shutdown { forced, sleeping } => {
            if *sleeping {
                facts.push(("fact.note".into(), "sleep".into()));
            }
            let (t, w, c, s) = if *forced {
                ("title.forced", "shutdown.forced.what", "shutdown.forced.cause", "steps.freeze")
            } else {
                ("title.power_loss", "shutdown.power.what", "shutdown.power.cause", "steps.power_loss")
            };
            Explanation { title: Msg::new(t), what: Msg::new(w), cause: Msg::new(c), steps: s.into(), facts }
        }
        Kind::GpuReset { driver } => {
            facts.push(("fact.driver".into(), driver.clone()));
            let vendor = vendor_of(&inc.kind).unwrap_or("GPU");
            Explanation {
                title: Msg::new("title.gpu_reset").arg("vendor", vendor),
                what: Msg::new("gpu_reset.what").arg("driver", driver),
                cause: Msg::new("gpu_reset.cause"),
                steps,
                facts,
            }
        }
        Kind::Hardware { fatal, component, detail } => {
            if !detail.is_empty() {
                facts.push(("fact.device".into(), detail.clone()));
            }
            Explanation {
                title: Msg::new(if *fatal { "title.hw_fatal" } else { "title.hw_corrected" })
                    .arg("component", format!("@comp.{component}")),
                what: Msg::new(if *fatal { "hw.fatal.what" } else { "hw.corrected.what" }),
                cause: Msg::new(format!("hw.cause.{component}")),
                steps,
                facts,
            }
        }
        Kind::Disk { device, event_id } => {
            facts.push(("fact.device".into(), device.clone()));
            Explanation {
                title: Msg::new("title.disk"),
                what: Msg::new(format!("disk.e{event_id}")).arg("device", device),
                cause,
                steps,
                facts,
            }
        }
        Kind::AppCrash { app, version, module, exception, path, dotnet } => {
            if !version.is_empty() {
                facts.push(("fact.version".into(), version.clone()));
            }
            if !path.is_empty() {
                facts.push(("fact.path".into(), path.clone()));
            }
            facts.push(("fact.module".into(), if module.is_empty() { "-".into() } else { module.clone() }));
            if let Some(e) = exception {
                let name = knowledge::exception(*e).map(|x| x.name).unwrap_or("?");
                facts.push(("fact.exception".into(), format!("0x{e:08X} {name}")));
            }
            if let Some(d) = dotnet {
                facts.push(("fact.dotnet".into(), d.clone()));
            }
            let what = match exception {
                Some(e) if knowledge::exception(*e).is_some() => Msg::new(knowledge::exception_key(*e)),
                Some(e) => Msg::new("exc.unknown").arg("code", format!("0x{e:08X}")),
                None => Msg::new("exc.none"),
            };
            let cause = match knowledge::module_role(module) {
                Some(ModuleRole::Gpu(v)) => Msg::new("app.cause.gpu").arg("vendor", v.name()),
                Some(ModuleRole::WindowsCore) => Msg::new("app.cause.core").arg("module", module),
                Some(ModuleRole::Runtime) => Msg::new("app.cause.runtime").arg("module", module),
                Some(ModuleRole::DotNet) => Msg::new("app.cause.dotnet"),
                Some(ModuleRole::Graphics) => Msg::new("app.cause.graphics").arg("module", module),
                Some(ModuleRole::Network(v)) | Some(ModuleRole::Audio(v)) => {
                    Msg::new("app.cause.driver").arg("vendor", v.name()).arg("module", module)
                }
                None if module.is_empty() => Msg::new("app.cause.app").arg("app", app),
                None => Msg::new("app.cause.module").arg("module", module).arg("app", app),
            };
            let cause = if dotnet.is_some() && !matches!(knowledge::module_role(module), Some(ModuleRole::Gpu(_))) {
                Msg::new("app.cause.dotnet")
            } else {
                cause
            };
            Explanation { title: Msg::new("title.app_crash").arg("app", app), what, cause, steps, facts }
        }
        Kind::AppHang { app, version } => {
            if !version.is_empty() {
                facts.push(("fact.version".into(), version.clone()));
            }
            Explanation {
                title: Msg::new("title.app_hang").arg("app", app),
                what: Msg::new("hang.what"),
                cause: Msg::new("hang.cause"),
                steps: "steps.app_hang".into(),
                facts,
            }
        }
    }
}

fn ids<'a>(it: impl Iterator<Item = &'a Incident>) -> Vec<usize> {
    it.map(|i| i.id).collect()
}

fn find_patterns(incs: &[Incident]) -> Vec<Finding> {
    let mut out = Vec::new();

    // Blue screens, grouped by stop code.
    let mut by_code: BTreeMap<u32, Vec<&Incident>> = BTreeMap::new();
    for i in incs {
        if let Kind::Bsod { code, .. } = &i.kind {
            by_code.entry(*code).or_default().push(i);
        }
    }
    for (code, list) in &by_code {
        let cat = knowledge::bugcheck(*code).map(|b| b.category).unwrap_or(Category::Unknown);
        let name = knowledge::bugcheck_name(*code);
        let what = if knowledge::bugcheck(*code).is_some() {
            Msg::new(knowledge::bugcheck_key(*code))
        } else {
            Msg::new("bug.unknown").arg("code", format!("0x{code:08X}"))
        };
        let title = if list.len() > 1 {
            Msg::new("f.bsod_repeat.title").arg("n", list.len()).arg("name", &name)
        } else {
            Msg::new("title.bsod").arg("name", &name)
        };
        out.push(Finding {
            severity: Severity::Critical,
            title,
            body: vec![what, Msg::new(format!("cause.{}", cat.key()))],
            steps: format!("steps.{}", cat.key()),
            related: ids(list.iter().copied()),
        });
    }
    if by_code.len() >= 3 {
        out.push(Finding {
            severity: Severity::Critical,
            title: Msg::new("f.bsod_mixed.title").arg("n", by_code.len()),
            body: vec![Msg::new("f.bsod_mixed.body")],
            steps: "steps.memory".into(),
            related: ids(incs.iter().filter(|i| i.kind.tag() == KindTag::Bsod)),
        });
    }

    // Graphics: blue screens with GPU codes, driver resets, crashes inside GPU modules.
    let gpu: Vec<&Incident> = incs.iter().filter(|i| incident_category(&i.kind) == Category::Gpu).collect();
    if gpu.len() >= 2 || gpu.iter().any(|i| matches!(i.kind, Kind::GpuReset { .. })) {
        let mut votes: HashMap<&str, usize> = HashMap::new();
        for i in &gpu {
            if let Some(v) = vendor_of(&i.kind) {
                *votes.entry(v).or_default() += 1;
            }
        }
        let vendor = votes.into_iter().max_by_key(|(_, n)| *n).map(|(v, _)| v);
        let resets = gpu.iter().filter(|i| matches!(i.kind, Kind::GpuReset { .. })).count();
        let bsods = gpu.iter().filter(|i| matches!(i.kind, Kind::Bsod { .. })).count();
        let apps = gpu.len() - resets - bsods;
        let title = match vendor {
            Some(v) => Msg::new("f.gpu.title_vendor").arg("vendor", v),
            None => Msg::new("f.gpu.title"),
        };
        out.push(Finding {
            severity: if bsods > 0 { Severity::Critical } else { Severity::Warning },
            title,
            body: vec![
                Msg::new("f.gpu.body").arg("resets", resets).arg("bsods", bsods).arg("apps", apps),
                Msg::new("cause.gpu"),
            ],
            steps: "steps.gpu".into(),
            related: ids(gpu.iter().copied()),
        });
    }

    // Hardware (WHEA) errors.
    let hw: Vec<&Incident> = incs.iter().filter(|i| matches!(i.kind, Kind::Hardware { .. })).collect();
    let fatal = hw.iter().filter(|i| matches!(i.kind, Kind::Hardware { fatal: true, .. })).count();
    if !hw.is_empty() {
        let mut comp: HashMap<String, usize> = HashMap::new();
        for i in &hw {
            if let Kind::Hardware { component, .. } = &i.kind {
                *comp.entry(component.clone()).or_default() += 1;
            }
        }
        let main = comp.into_iter().max_by_key(|(_, n)| *n).map(|(c, _)| c).unwrap_or_else(|| "unknown".into());
        let severity = if fatal > 0 {
            Severity::Critical
        } else if hw.len() >= 3 {
            Severity::Warning
        } else {
            Severity::Info
        };
        out.push(Finding {
            severity,
            title: Msg::new("f.hw.title").arg("n", hw.len()).arg("component", format!("@comp.{main}")),
            body: vec![
                Msg::new("f.hw.body").arg("fatal", fatal).arg("corrected", hw.len() - fatal),
                Msg::new(format!("hw.cause.{main}")),
            ],
            steps: if main == "memory" { "steps.memory".into() } else { "steps.hardware".into() },
            related: ids(hw.iter().copied()),
        });
    }

    // Disk.
    let disk: Vec<&Incident> = incs.iter().filter(|i| matches!(i.kind, Kind::Disk { .. })).collect();
    if !disk.is_empty() {
        let severe = disk.iter().any(|i| i.kind.severity() == Severity::Critical);
        out.push(Finding {
            severity: if severe { Severity::Critical } else { Severity::Warning },
            title: Msg::new("f.disk.title").arg("n", disk.len()),
            body: vec![Msg::new("f.disk.body"), Msg::new("cause.disk")],
            steps: "steps.disk".into(),
            related: ids(disk.iter().copied()),
        });
    }

    // Sudden power loss and forced shutdowns.
    let power: Vec<&Incident> = incs.iter().filter(|i| matches!(i.kind, Kind::Shutdown { forced: false, .. })).collect();
    if !power.is_empty() {
        out.push(Finding {
            severity: if power.len() >= 2 { Severity::Critical } else { Severity::Warning },
            title: Msg::new("f.power.title").arg("n", power.len()),
            body: vec![Msg::new("shutdown.power.what"), Msg::new("shutdown.power.cause")],
            steps: "steps.power_loss".into(),
            related: ids(power.iter().copied()),
        });
    }
    let forced: Vec<&Incident> = incs.iter().filter(|i| matches!(i.kind, Kind::Shutdown { forced: true, .. })).collect();
    if !forced.is_empty() {
        out.push(Finding {
            severity: Severity::Warning,
            title: Msg::new("f.freeze.title").arg("n", forced.len()),
            body: vec![Msg::new("shutdown.forced.what"), Msg::new("shutdown.forced.cause")],
            steps: "steps.freeze".into(),
            related: ids(forced.iter().copied()),
        });
    }

    // Apps that crash again and again.
    let mut by_app: HashMap<String, Vec<&Incident>> = HashMap::new();
    let mut by_module: HashMap<String, Vec<&Incident>> = HashMap::new();
    for i in incs {
        if let Kind::AppCrash { app, module, .. } = &i.kind {
            by_app.entry(app.to_ascii_lowercase()).or_default().push(i);
            if !module.is_empty() {
                by_module.entry(module.to_ascii_lowercase()).or_default().push(i);
            }
        }
    }
    let mut apps: Vec<_> = by_app.into_iter().filter(|(_, l)| l.len() >= 2).collect();
    apps.sort_by(|a, b| b.1.len().cmp(&a.1.len()).then(a.0.cmp(&b.0)));
    for (_, list) in apps.into_iter().take(3) {
        let Kind::AppCrash { app, module, .. } = &list[0].kind else { continue };
        let ex = explain(list[0]);
        let gpu_module = knowledge::gpu_vendor(module).is_some();
        out.push(Finding {
            severity: Severity::Warning,
            title: Msg::new("f.app.title").arg("app", app).arg("n", list.len()),
            body: vec![ex.what, ex.cause],
            steps: if gpu_module { "steps.gpu".into() } else { ex.steps },
            related: ids(list.iter().copied()),
        });
    }

    // Many different programs failing inside the same module.
    for (module, list) in by_module {
        let mut distinct: Vec<String> = list
            .iter()
            .filter_map(|i| match &i.kind {
                Kind::AppCrash { app, .. } => Some(app.to_ascii_lowercase()),
                _ => None,
            })
            .collect();
        distinct.sort();
        distinct.dedup();
        if distinct.len() < 3 || knowledge::gpu_vendor(&module).is_some() {
            continue;
        }
        let core = matches!(knowledge::module_role(&module), Some(ModuleRole::WindowsCore));
        out.push(Finding {
            severity: Severity::Warning,
            title: Msg::new("f.shared.title").arg("n", distinct.len()).arg("module", &module),
            body: vec![Msg::new(if core { "f.shared.body_core" } else { "f.shared.body" }).arg("module", &module)],
            steps: if core { "steps.memory".into() } else { "steps.system".into() },
            related: ids(list.iter().copied()),
        });
    }

    // Programs that freeze often.
    let mut hangs: HashMap<String, Vec<&Incident>> = HashMap::new();
    for i in incs {
        if let Kind::AppHang { app, .. } = &i.kind {
            hangs.entry(app.to_ascii_lowercase()).or_default().push(i);
        }
    }
    let mut hangs: Vec<_> = hangs.into_iter().filter(|(_, l)| l.len() >= 3).collect();
    hangs.sort_by(|a, b| b.1.len().cmp(&a.1.len()).then(a.0.cmp(&b.0)));
    for (_, list) in hangs.into_iter().take(2) {
        let Kind::AppHang { app, .. } = &list[0].kind else { continue };
        out.push(Finding {
            severity: Severity::Info,
            title: Msg::new("f.hang.title").arg("app", app).arg("n", list.len()),
            body: vec![Msg::new("hang.what"), Msg::new("hang.cause")],
            steps: "steps.app_hang".into(),
            related: ids(list.iter().copied()),
        });
    }

    if !out.iter().any(|f| f.severity >= Severity::Warning) {
        let body = if incs.is_empty() { "f.ok.body_empty" } else { "f.ok.body" };
        out.push(Finding {
            severity: Severity::Info,
            title: Msg::new("f.ok.title"),
            body: vec![Msg::new(body)],
            steps: "steps.ok".into(),
            related: Vec::new(),
        });
    }

    out.sort_by(|a, b| b.severity.cmp(&a.severity).then(b.related.len().cmp(&a.related.len())));
    out
}

pub fn analyze(all: &[Incident], days: u32, now: DateTime<Local>) -> Analysis {
    let cutoff = now - Duration::days(days as i64);
    let incidents: Vec<Incident> = all.iter().filter(|i| i.time >= cutoff && i.time <= now + Duration::hours(1)).cloned().collect();

    let mut counts = HashMap::new();
    for i in &incidents {
        *counts.entry(i.kind.tag()).or_insert(0) += 1;
    }

    // Diminishing scale: one blue screen costs ~14 points, ten cost ~78.
    let penalty: u32 = incidents.iter().map(|i| weight(&i.kind)).sum();
    let score = (100.0 * (-(penalty as f64) / 80.0).exp()).round() as u8;

    let bucket_days: i64 = if days > 120 { 7 } else { 1 };
    let n = ((days as i64) + bucket_days - 1) / bucket_days;
    let today = now.date_naive();
    let mut timeline: Vec<(NaiveDate, Bucket)> = (0..n)
        .rev()
        .map(|k| (today - Duration::days(k * bucket_days), Bucket::default()))
        .collect();
    for i in &incidents {
        let age = (today - i.time.date_naive()).num_days();
        if age < 0 {
            continue;
        }
        let idx = n - 1 - age / bucket_days;
        if idx < 0 {
            continue;
        }
        let b = &mut timeline[idx as usize].1;
        match i.kind.severity() {
            Severity::Critical => b.critical += 1,
            Severity::Warning => b.warning += 1,
            Severity::Info => b.info += 1,
        }
    }

    let findings = find_patterns(&incidents);
    Analysis { days, incidents, findings, score, counts, timeline, bucket_days }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::demo;

    #[test]
    fn demo_analysis_finds_the_planted_problems() {
        let now = Local::now();
        let c = demo::collect(now);
        let incs = crate::classify::classify(&c.events, &c.dumps);
        let a = analyze(&incs, 30, now);
        let keys: Vec<&str> = a.findings.iter().map(|f| f.title.key.as_str()).collect();
        assert!(keys.contains(&"f.bsod_repeat.title"), "{keys:?}");
        assert!(keys.contains(&"f.gpu.title_vendor"), "{keys:?}");
        assert!(keys.contains(&"f.freeze.title"), "{keys:?}");
        assert!(keys.contains(&"f.app.title"), "{keys:?}");
        assert!(keys.contains(&"f.disk.title"), "{keys:?}");
        assert!(a.findings[0].severity == Severity::Critical);
        assert!(a.score < 70);
        assert_eq!(a.timeline.len(), 30);
        let total: usize = a.timeline.iter().map(|(_, b)| b.total()).sum();
        assert_eq!(total, a.incidents.len());
        let gpu = a.findings.iter().find(|f| f.title.key == "f.gpu.title_vendor").unwrap();
        assert_eq!(gpu.title.args[0].1, "NVIDIA");
    }

    #[test]
    fn empty_is_all_good() {
        let a = analyze(&[], 7, Local::now());
        assert_eq!(a.score, 100);
        assert_eq!(a.findings.len(), 1);
        assert_eq!(a.findings[0].title.key, "f.ok.title");
        assert_eq!(a.findings[0].body[0].key, "f.ok.body_empty");
    }

    #[test]
    fn year_uses_weeks() {
        let a = analyze(&[], 365, Local::now());
        assert_eq!(a.bucket_days, 7);
        assert_eq!(a.timeline.len(), 53);
    }

    #[test]
    fn every_explanation_key_exists() {
        let i18n = crate::i18n::I18n::new("en");
        let now = Local::now();
        let c = demo::collect(now);
        let incs = crate::classify::classify(&c.events, &c.dumps);
        let check = |m: &Msg| assert!(i18n.has(&m.key), "missing key {}", m.key);
        for inc in &incs {
            let e = explain(inc);
            check(&e.title);
            check(&e.what);
            check(&e.cause);
            assert!(i18n.has(&e.steps), "missing {}", e.steps);
            for (k, _) in &e.facts {
                assert!(i18n.has(k), "missing {k}");
            }
        }
        for days in [7, 30, 90, 365] {
            for f in analyze(&incs, days, now).findings {
                check(&f.title);
                f.body.iter().for_each(check);
                assert!(i18n.has(&f.steps), "missing {}", f.steps);
            }
        }
        for cat in ["gpu", "driver", "memory", "disk", "hardware", "power", "system", "app", "unknown"] {
            assert!(i18n.has(&format!("steps.{cat}")));
            assert!(i18n.has(&format!("cause.{cat}")));
        }
        for c in ["cpu", "memory", "pcie", "unknown"] {
            assert!(i18n.has(&format!("comp.{c}")));
            assert!(i18n.has(&format!("hw.cause.{c}")));
        }
        for e in [7, 51, 153, 55] {
            assert!(i18n.has(&format!("disk.e{e}")));
        }
    }
}

//! Plain-text and JSON reports (for `whycrash report`, export and clipboard).

use crate::analyze::{Analysis, explain, score_label_key};
use crate::i18n::I18n;
use crate::model::{KindTag, Severity, SystemInfo};
use serde_json::json;
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

/// Word wrap that also breaks CJK text, which has no spaces.
pub fn wrap(text: &str, width: usize) -> Vec<String> {
    let width = width.max(8);
    let mut lines = Vec::new();
    for para in text.split('\n') {
        let mut line = String::new();
        let mut w = 0usize;
        let mut word = String::new();
        let mut ww = 0usize;
        let flush_word = |line: &mut String, w: &mut usize, word: &mut String, ww: &mut usize, lines: &mut Vec<String>| {
            if *w + *ww > width && *w > 0 {
                lines.push(line.trim_end().to_string());
                line.clear();
                *w = 0;
                let t = word.trim_start().to_string();
                *ww = t.chars().map(|c| c.width().unwrap_or(0)).sum();
                *word = t;
            }
            line.push_str(word);
            *w += *ww;
            word.clear();
            *ww = 0;
        };
        for c in para.chars() {
            let cw = c.width().unwrap_or(0);
            let wide = cw > 1;
            if c == ' ' || wide {
                if wide {
                    flush_word(&mut line, &mut w, &mut word, &mut ww, &mut lines);
                    word.push(c);
                    ww += cw;
                    flush_word(&mut line, &mut w, &mut word, &mut ww, &mut lines);
                } else {
                    flush_word(&mut line, &mut w, &mut word, &mut ww, &mut lines);
                    word.push(c);
                    ww += 1;
                }
            } else {
                // Hard-break words longer than the line (paths).
                if ww + cw > width {
                    flush_word(&mut line, &mut w, &mut word, &mut ww, &mut lines);
                    if w > 0 {
                        lines.push(line.trim_end().to_string());
                        line.clear();
                        w = 0;
                    }
                }
                word.push(c);
                ww += cw;
            }
        }
        flush_word(&mut line, &mut w, &mut word, &mut ww, &mut lines);
        lines.push(line.trim_end().to_string());
    }
    fix_cjk_punctuation(&mut lines);
    lines
}

/// CJK rule: a line must not start with closing punctuation. Pull the last
/// character of the previous line down with it.
fn fix_cjk_punctuation(lines: &mut [String]) {
    const CLOSING: &str = "。，、）」』”’：；！？…";
    for k in 1..lines.len() {
        let starts = lines[k].chars().next().is_some_and(|c| CLOSING.contains(c));
        if !starts {
            continue;
        }
        let (prev, rest) = lines.split_at_mut(k);
        let prev = &mut prev[k - 1];
        if let Some(c) = prev.pop() {
            if prev.chars().count() > 0 && c.width().unwrap_or(0) > 1 {
                rest[0].insert(0, c);
            } else {
                prev.push(c);
            }
        }
    }
}

/// Upper case that respects Turkish dotted/dotless i.
pub fn upper(lang: &str, s: &str) -> String {
    if lang == "tr" {
        s.replace('i', "İ").replace('ı', "I").to_uppercase()
    } else {
        s.to_uppercase()
    }
}

pub fn severity_mark(s: Severity) -> &'static str {
    match s {
        Severity::Critical => "[!!]",
        Severity::Warning => "[! ]",
        Severity::Info => "[i ]",
    }
}

pub fn text(a: &Analysis, sys: &SystemInfo, i18n: &I18n) -> String {
    let width = 78;
    let mut out = String::new();
    let rule = "=".repeat(width);
    let thin = "-".repeat(width);
    let now = chrono::Local::now().format("%Y-%m-%d %H:%M");
    out.push_str(&format!("{rule}\n WhyCrash · {} · {now}\n", i18n.t("report.title")));
    out.push_str(&format!(" {}: {}   {}: {}\n", i18n.t("ui.computer"), sys.computer, i18n.t("ui.system"), sys.os));
    if sys.demo {
        out.push_str(&format!(" {}\n", i18n.t("ui.demo_banner")));
    }
    out.push_str(&format!(
        " {}   {}: {}/100 ({})\n{rule}\n\n",
        i18n.fmt("ui.period_days", &[("n".into(), a.days.to_string())]),
        i18n.t("ui.stability"),
        a.score,
        i18n.t(score_label_key(a.score))
    ));
    out.push_str(&format!("{}\n{thin}\n", upper(i18n.code(), &i18n.t("report.summary"))));
    for tag in KindTag::ALL {
        let label = i18n.t(&format!("kind.{}", tag.key()));
        let gap = 30usize.saturating_sub(label.width());
        out.push_str(&format!("  {label}{}{:>4}\n", " ".repeat(gap), a.count(tag)));
    }
    out.push_str(&format!("\n{}\n{thin}\n", upper(i18n.code(), &i18n.t("ui.findings"))));
    for (n, f) in a.findings.iter().enumerate() {
        out.push_str(&format!("{} {}. {}\n", severity_mark(f.severity), n + 1, i18n.msg(&f.title)));
        for b in &f.body {
            for l in wrap(&i18n.msg(b), width - 6) {
                out.push_str(&format!("      {l}\n"));
            }
        }
        out.push_str(&format!("      {}:\n", i18n.t("ui.what_to_do")));
        for (k, s) in i18n.list(&f.steps).iter().enumerate() {
            for (j, l) in wrap(s, width - 10).iter().enumerate() {
                if j == 0 {
                    out.push_str(&format!("       {:>2}. {l}\n", k + 1));
                } else {
                    out.push_str(&format!("           {l}\n"));
                }
            }
        }
        out.push('\n');
    }
    out.push_str(&format!("{}\n{thin}\n", upper(i18n.code(), &i18n.t("ui.events"))));
    if a.incidents.is_empty() {
        out.push_str(&format!("  {}\n", i18n.t("ui.no_events")));
    }
    for inc in &a.incidents {
        let e = explain(inc);
        let tag = i18n.t(&format!("kind_short.{}", inc.kind.tag().key()));
        out.push_str(&format!(
            "{} {}  {tag}{} {}\n",
            severity_mark(inc.kind.severity()),
            inc.time.format("%Y-%m-%d %H:%M"),
            " ".repeat(8usize.saturating_sub(tag.width())),
            i18n.msg(&e.title)
        ));
    }
    out.push_str(&format!("\n{}\n", i18n.t("report.footer")));
    out
}

pub fn json(a: &Analysis, sys: &SystemInfo, i18n: &I18n) -> serde_json::Value {
    let findings: Vec<_> = a
        .findings
        .iter()
        .map(|f| {
            json!({
                "severity": f.severity,
                "title": i18n.msg(&f.title),
                "details": f.body.iter().map(|b| i18n.msg(b)).collect::<Vec<_>>(),
                "steps": i18n.list(&f.steps),
                "related": f.related,
            })
        })
        .collect();
    let incidents: Vec<_> = a
        .incidents
        .iter()
        .map(|i| {
            let e = explain(i);
            json!({
                "id": i.id,
                "time": i.time.to_rfc3339(),
                "severity": i.kind.severity(),
                "kind": i.kind,
                "source": i.source,
                "title": i18n.msg(&e.title),
                "what": i18n.msg(&e.what),
                "cause": i18n.msg(&e.cause),
                "steps": i18n.list(&e.steps),
            })
        })
        .collect();
    let counts: serde_json::Map<_, _> = KindTag::ALL
        .iter()
        .map(|t| (t.key().to_string(), json!(a.count(*t))))
        .collect();
    json!({
        "tool": "whycrash",
        "version": env!("CARGO_PKG_VERSION"),
        "language": i18n.code(),
        "generated": chrono::Local::now().to_rfc3339(),
        "system": sys,
        "days": a.days,
        "stability": { "score": a.score, "label": i18n.t(score_label_key(a.score)) },
        "counts": counts,
        "findings": findings,
        "incidents": incidents,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_words_paths_and_cjk() {
        let l = wrap("the quick brown fox jumps over the lazy dog", 10);
        assert!(l.iter().all(|x| x.chars().count() <= 10), "{l:?}");
        assert_eq!(l.join(" "), "the quick brown fox jumps over the lazy dog");
        let p = wrap("C:\\Windows\\System32\\drivers\\nvlddmkm.sys", 12);
        assert!(p.iter().all(|x| x.chars().count() <= 12), "{p:?}");
        let z = wrap("显卡驱动程序停止响应并已成功恢复。", 10);
        assert!(z.iter().all(|x| x.chars().map(|c| c.width().unwrap_or(0)).sum::<usize>() <= 10), "{z:?}");
        assert!(z.len() >= 3);
        assert_eq!(wrap("a\nb", 10), vec!["a", "b"]);
        // No line may start with closing CJK punctuation.
        for l in wrap("检查显卡在高负载下的温度（例如在任务管理器中）。清理风扇灰尘。", 12) {
            assert!(!l.starts_with('。') && !l.starts_with('）'), "{l}");
        }
        assert_eq!(upper("tr", "Kritik ılık"), "KRİTİK ILIK");
        assert_eq!(upper("en", "critical"), "CRITICAL");
    }

    #[test]
    fn report_in_every_language() {
        let now = chrono::Local::now();
        let c = crate::demo::collect(now);
        let incs = crate::classify::classify(&c.events, &c.dumps);
        let a = crate::analyze::analyze(&incs, 30, now);
        for l in crate::i18n::LANGS {
            let i = I18n::new(l.code);
            let t = text(&a, &c.system, &i);
            assert!(t.contains("VIDEO_TDR_FAILURE"));
            assert!(!t.contains("{n}") && !t.contains("{app}") && !t.contains("{name}"), "{}: unfilled placeholder", l.code);
            let j = json(&a, &c.system, &i);
            assert_eq!(j["language"], l.code);
            assert!(j["incidents"].as_array().unwrap().len() > 10);
        }
    }
}

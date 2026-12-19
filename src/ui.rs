//! Drawing. Every screen is built from the same few pieces: a title bar with
//! tabs, bordered panels, and a key-hint bar, so the layout stays predictable.

use crate::analyze::{Explanation, explain, score_label_key};
use crate::app::{App, Modal, PERIODS, Screen};
use crate::i18n::{I18n, LANGS};
use crate::model::{Incident, KindTag, Severity};
use crate::report::{upper, wrap};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::symbols::border;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, List, ListItem, ListState, Paragraph};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

pub const LOGO: [&str; 5] = [
    r"__      ___         ___             _    ",
    r"\ \    / / |_ _  _ / __|_ _ __ _ __| |_  ",
    r" \ \/\/ /| ' \ || | (__| '_/ _` (_-< ' \ ",
    r"  \_/\_/ |_||_\_, |\___|_| \__,_/__/_||_|",
    r"              |__/                       ",
];

/// Colors and glyphs. With `--no-color` every color is the terminal default
/// and only bold/reverse are used; with `--ascii` only 7-bit characters.
pub struct Theme {
    pub color: bool,
    pub ascii: bool,
}

impl Theme {
    fn c(&self, c: Color) -> Style {
        if self.color { Style::new().fg(c) } else { Style::new() }
    }
    fn accent(&self) -> Style {
        self.c(Color::Cyan)
    }
    fn dim(&self) -> Style {
        if self.color { Style::new().fg(Color::DarkGray) } else { Style::new().add_modifier(Modifier::DIM) }
    }
    fn text(&self) -> Style {
        Style::new()
    }
    fn sev(&self, s: Severity) -> Style {
        self.c(match s {
            Severity::Critical => Color::LightRed,
            Severity::Warning => Color::Yellow,
            Severity::Info => Color::LightBlue,
        })
    }
    fn badge(&self, s: Severity) -> Style {
        if self.color {
            Style::new()
                .bg(match s {
                    Severity::Critical => Color::Red,
                    Severity::Warning => Color::Yellow,
                    Severity::Info => Color::Blue,
                })
                .fg(match s {
                    Severity::Warning => Color::Black,
                    _ => Color::White,
                })
                .add_modifier(Modifier::BOLD)
        } else {
            Style::new().add_modifier(Modifier::REVERSED)
        }
    }
    fn selected(&self) -> Style {
        if self.color {
            Style::new().bg(Color::Rgb(40, 60, 80)).add_modifier(Modifier::BOLD)
        } else {
            Style::new().add_modifier(Modifier::REVERSED)
        }
    }
    fn key(&self) -> Style {
        if self.color {
            Style::new().bg(Color::Cyan).fg(Color::Black).add_modifier(Modifier::BOLD)
        } else {
            Style::new().add_modifier(Modifier::REVERSED)
        }
    }
    fn heading(&self) -> Style {
        self.accent().add_modifier(Modifier::BOLD)
    }
    fn border(&self, focused: bool) -> Style {
        if focused { self.accent() } else { self.dim() }
    }
    fn set(&self) -> border::Set<'static> {
        if self.ascii {
            border::Set {
                top_left: "+",
                top_right: "+",
                bottom_left: "+",
                bottom_right: "+",
                vertical_left: "|",
                vertical_right: "|",
                horizontal_top: "-",
                horizontal_bottom: "-",
            }
        } else {
            border::PLAIN
        }
    }
    fn pointer(&self) -> &'static str {
        if self.ascii { "> " } else { "► " }
    }
    fn dot(&self) -> &'static str {
        if self.ascii { "*" } else { "●" }
    }
    fn bar_full(&self) -> &'static str {
        if self.ascii { "#" } else { "█" }
    }
    fn bar_empty(&self) -> &'static str {
        if self.ascii { "." } else { "░" }
    }
    fn sep(&self) -> &'static str {
        if self.ascii { "|" } else { "│" }
    }
}

fn theme(app: &App) -> Theme {
    Theme { color: app.opts.color, ascii: app.opts.ascii }
}

fn panel<'a>(t: &Theme, title: String, focused: bool) -> Block<'a> {
    Block::new()
        .borders(Borders::ALL)
        .border_set(t.set())
        .border_style(t.border(focused))
        .title(Span::styled(format!(" {title} "), if focused { t.heading() } else { t.text().add_modifier(Modifier::BOLD) }))
}

/// Cut a string to `w` terminal cells, adding an ellipsis.
pub fn fit(s: &str, w: usize) -> String {
    if s.width() <= w {
        return s.to_string();
    }
    let mut out = String::new();
    let mut used = 0;
    for c in s.chars() {
        let cw = c.width().unwrap_or(0);
        if used + cw + 1 > w {
            break;
        }
        out.push(c);
        used += cw;
    }
    out.push('…');
    out
}

fn pad(s: &str, w: usize) -> String {
    let s = fit(s, w);
    let n = w.saturating_sub(s.width());
    format!("{s}{}", " ".repeat(n))
}

/// Severity label padded to the widest label, so list rows line up.
fn sev_badge(i18n: &I18n, s: Severity) -> String {
    let w = [Severity::Critical, Severity::Warning, Severity::Info].iter().map(|x| sev_label(i18n, *x).width()).max().unwrap_or(4);
    let l = sev_label(i18n, s);
    let left = (w - l.width()) / 2;
    format!(" {}{l}{} ", " ".repeat(left), " ".repeat(w - l.width() - left))
}

fn sev_label(i18n: &I18n, s: Severity) -> String {
    i18n.t(match s {
        Severity::Critical => "sev.critical",
        Severity::Warning => "sev.warning",
        Severity::Info => "sev.info",
    })
}

// ------------------------------------------------------------------ frame

pub fn draw(f: &mut Frame, app: &App) {
    let t = theme(app);
    let area = f.area();
    if area.width < 60 || area.height < 18 {
        let msg = app.i18n.fmt("ui.too_small", &[("w".into(), "60".into()), ("h".into(), "18".into())]);
        f.render_widget(Paragraph::new(msg).style(t.accent()).wrap(ratatui::widgets::Wrap { trim: true }), area);
        return;
    }
    let [top, body, bottom] = Layout::vertical([Constraint::Length(1), Constraint::Min(5), Constraint::Length(1)]).areas(area);
    draw_title(f, app, &t, top);
    match app.screen {
        Screen::Overview => draw_overview(f, app, &t, body),
        Screen::Events => draw_events(f, app, &t, body),
        Screen::Help => draw_help(f, app, &t, body),
    }
    draw_keys(f, app, &t, bottom);
    match &app.modal {
        Some(Modal::Detail(id)) => {
            if let Some(inc) = app.analysis.get(*id) {
                draw_detail_modal(f, app, &t, inc);
            }
        }
        Some(Modal::Lang(sel)) => draw_lang_modal(f, app, &t, *sel),
        None => {}
    }
    if let Some(msg) = app.toast_text() {
        draw_toast(f, &t, msg, area);
    }
}

fn draw_title(f: &mut Frame, app: &App, t: &Theme, area: Rect) {
    let i = &app.i18n;
    let bar = if t.color { Style::new().bg(Color::Rgb(20, 30, 45)) } else { Style::new().add_modifier(Modifier::REVERSED) };
    let mut spans = vec![Span::styled(" WhyCrash ", t.key()), Span::raw(" ")];
    for (n, (s, key)) in [(Screen::Overview, "tab.overview"), (Screen::Events, "tab.events"), (Screen::Help, "tab.help")].iter().enumerate() {
        let label = format!(" {} {} ", n + 1, i.t(key));
        if app.screen == *s {
            spans.push(Span::styled(label, t.accent().add_modifier(Modifier::BOLD | Modifier::UNDERLINED)));
        } else {
            spans.push(Span::styled(label, t.dim()));
        }
    }
    let sys = &app.data.system;
    let period = i.fmt("ui.period_days", &[("n".into(), PERIODS[app.period].to_string())]);
    let demo = if sys.demo { format!("{} · ", i.t("ui.demo")) } else { String::new() };
    // Most detail first; drop parts until it fits.
    let candidates = [
        format!("{demo}{} · {} · {period} · {} ", sys.computer, sys.os, i.native()),
        format!("{demo}{} · {period} · {} ", sys.computer, i.native()),
        format!("{demo}{period} · {} ", i.native()),
        format!("{period} "),
    ];
    let left_w: usize = spans.iter().map(|s| s.width()).sum();
    let room = (area.width as usize).saturating_sub(left_w + 1);
    let right = candidates.iter().find(|c| c.width() <= room).cloned().unwrap_or_default();
    spans.push(Span::raw(" ".repeat(room.saturating_sub(right.width()))));
    spans.push(Span::styled(right, if sys.demo { t.c(Color::Yellow) } else { t.text() }));
    f.render_widget(Paragraph::new(Line::from(spans)).style(bar), area);
}

fn draw_keys(f: &mut Frame, app: &App, t: &Theme, area: Rect) {
    let i = &app.i18n;
    let up_down = if t.ascii { "Up/Dn" } else { "↑↓" };
    let lr = if t.ascii { "<-/->" } else { "←→" };
    let keys: Vec<(&str, String)> = match (&app.modal, app.screen, app.searching) {
        (Some(Modal::Detail(_)), _, _) => vec![(up_down, i.t("key.scroll")), (lr, i.t("key.prev_next")), ("C", i.t("key.copy")), ("Esc", i.t("key.close"))],
        (Some(Modal::Lang(_)), _, _) => vec![(up_down, i.t("key.move")), ("Enter", i.t("key.choose")), ("Esc", i.t("key.cancel"))],
        (_, _, true) => vec![("Enter", i.t("key.done")), ("Esc", i.t("key.clear"))],
        (_, Screen::Overview, _) => vec![
            (up_down, i.t("key.move")),
            ("Enter", i.t("key.show_events")),
            ("PgUp/PgDn", i.t("key.scroll")),
            ("Tab", i.t("key.screen")),
            ("P", i.t("key.period")),
            ("L", i.t("key.language")),
            ("E", i.t("key.export")),
            ("C", i.t("key.copy")),
            ("Q", i.t("key.quit")),
        ],
        (_, Screen::Events, _) => vec![
            (up_down, i.t("key.move")),
            ("Enter", i.t("key.details")),
            (lr, i.t("key.filter")),
            ("/", i.t("key.search")),
            ("Esc", i.t("key.back")),
            ("Tab", i.t("key.screen")),
            ("P", i.t("key.period")),
            ("L", i.t("key.language")),
            ("Q", i.t("key.quit")),
        ],
        (_, Screen::Help, _) => vec![("Tab", i.t("key.screen")), ("L", i.t("key.language")), ("Esc", i.t("key.back")), ("Q", i.t("key.quit"))],
    };
    let mut spans = Vec::new();
    let mut used = 0usize;
    for (k, label) in keys {
        let w = k.width() + label.width() + 4;
        if used + w > area.width as usize {
            break;
        }
        used += w;
        spans.push(Span::styled(format!(" {k} "), t.key()));
        spans.push(Span::styled(format!(" {label} "), t.dim()));
    }
    f.render_widget(Paragraph::new(Line::from(spans)), area);
}

fn draw_toast(f: &mut Frame, t: &Theme, msg: &str, area: Rect) {
    let w = (msg.width() as u16 + 4).min(area.width.saturating_sub(4));
    let r = Rect { x: area.right().saturating_sub(w + 2), y: area.bottom().saturating_sub(4), width: w, height: 3 };
    f.render_widget(Clear, r);
    let block = Block::new().borders(Borders::ALL).border_set(t.set()).border_style(t.c(Color::Green));
    f.render_widget(Paragraph::new(fit(msg, w as usize - 2)).block(block).style(t.c(Color::LightGreen)), r);
}

// --------------------------------------------------------------- overview

fn big_digits(t: &Theme, n: u8) -> [String; 3] {
    const BLOCK: [[&str; 3]; 10] = [
        ["█▀█", "█ █", "█▄█"],
        ["▄█ ", " █ ", "▄█▄"],
        ["▀▀█", "█▀▀", "█▄▄"],
        ["▀▀█", " ▀█", "▄▄█"],
        ["█ █", "▀▀█", "  █"],
        ["█▀▀", "▀▀█", "▄▄█"],
        ["█▀▀", "█▀█", "█▄█"],
        ["▀▀█", "  █", "  █"],
        ["█▀█", "█▀█", "█▄█"],
        ["█▀█", "▀▀█", "▄▄█"],
    ];
    const SEG: [[&str; 3]; 10] = [
        [" _ ", "| |", "|_|"],
        ["   ", "  |", "  |"],
        [" _ ", " _|", "|_ "],
        [" _ ", " _|", " _|"],
        ["   ", "|_|", "  |"],
        [" _ ", "|_ ", " _|"],
        [" _ ", "|_ ", "|_|"],
        [" _ ", "  |", "  |"],
        [" _ ", "|_|", "|_|"],
        [" _ ", "|_|", " _|"],
    ];
    let font = if t.ascii { &SEG } else { &BLOCK };
    let mut rows = [String::new(), String::new(), String::new()];
    for (k, ch) in n.to_string().chars().enumerate() {
        let d = ch.to_digit(10).unwrap() as usize;
        for r in 0..3 {
            if k > 0 {
                rows[r].push(' ');
            }
            rows[r].push_str(font[d][r]);
        }
    }
    rows
}

fn score_style(t: &Theme, score: u8) -> Style {
    t.c(match score {
        90..=100 => Color::LightGreen,
        70..=89 => Color::Yellow,
        40..=69 => Color::LightRed,
        _ => Color::Red,
    })
    .add_modifier(Modifier::BOLD)
}

fn draw_score(f: &mut Frame, app: &App, t: &Theme, area: Rect) {
    let i = &app.i18n;
    let a = &app.analysis;
    let block = panel(t, i.t("ui.stability"), false);
    let inner = block.inner(area);
    f.render_widget(block, area);
    let style = score_style(t, a.score);
    let digits = big_digits(t, a.score);
    let label = upper(i.code(), &i.t(score_label_key(a.score)));
    let mut lines: Vec<Line> = digits
        .iter()
        .enumerate()
        .map(|(r, d)| {
            let side = match r {
                1 => Span::styled("  /100".to_string(), t.dim()),
                2 => Span::styled(format!("  {label}"), style),
                _ => Span::raw(""),
            };
            Line::from(vec![Span::raw(" "), Span::styled(d.clone(), style), side])
        })
        .collect();
    let w = inner.width.saturating_sub(2) as usize;
    let filled = (a.score as usize * w).div_ceil(100).min(w);
    lines.push(Line::from(vec![
        Span::raw(" "),
        Span::styled(t.bar_full().repeat(filled), style),
        Span::styled(t.bar_empty().repeat(w - filled), t.dim()),
    ]));
    f.render_widget(Paragraph::new(lines), inner);
}

fn draw_timeline(f: &mut Frame, app: &App, t: &Theme, area: Rect) {
    let i = &app.i18n;
    let a = &app.analysis;
    let title = if a.bucket_days > 1 { i.t("ui.timeline_weeks") } else { i.t("ui.timeline") };
    let block = panel(t, title, false);
    let inner = block.inner(area);
    f.render_widget(block, area);
    if inner.height < 2 || inner.width < 10 {
        return;
    }
    let chart_h = inner.height.saturating_sub(1) as usize;
    let max = a.timeline.iter().map(|(_, b)| b.total()).max().unwrap_or(0).max(1);
    let axis_w = max.to_string().len() + 1;
    let avail = (inner.width as usize).saturating_sub(axis_w);
    let n = a.timeline.len().max(1);
    // Stretch the buckets over the full width; keep a gap between wide bars.
    let col = (avail / n).clamp(1, 6);
    let bar_w = if col >= 2 { col - 1 } else { 1 };
    let shown = (avail / col).min(n);
    let data = &a.timeline[n - shown..];
    // Right-align so "today" is always at the right edge.
    let lead = avail.saturating_sub(shown * col);
    const EIGHTHS: [&str; 9] = [" ", "▁", "▂", "▃", "▄", "▅", "▆", "▇", "█"];
    let mut lines = Vec::new();
    for row in 0..chart_h {
        let level = chart_h - row; // 1-based from the bottom
        let label = if row == 0 { format!("{max:>w$} ", w = axis_w - 1) } else if row == chart_h - 1 { format!("{:>w$} ", 0, w = axis_w - 1) } else { " ".repeat(axis_w) };
        let mut spans = vec![Span::styled(label, t.dim()), Span::raw(" ".repeat(lead))];
        for (_, b) in data {
            let total = b.total();
            let sev = if b.critical > 0 { Severity::Critical } else if b.warning > 0 { Severity::Warning } else { Severity::Info };
            // Height in eighths of a row.
            let h8 = (total * chart_h * 8).div_ceil(max);
            let below = (level - 1) * 8;
            let cell = if total == 0 {
                if level == 1 { if t.ascii { "." } else { "·" } } else { " " }
            } else if h8 >= below + 8 {
                t.bar_full()
            } else if h8 > below {
                if t.ascii { if h8 - below >= 4 { "#" } else { "_" } } else { EIGHTHS[h8 - below] }
            } else {
                " "
            };
            let style = if total == 0 { t.dim() } else { t.sev(sev) };
            let cell = if total == 0 && level == 1 {
                // Empty day: a single dot, centred under the bar.
                format!("{}{cell}{}", " ".repeat((bar_w - 1) / 2), " ".repeat(bar_w - 1 - (bar_w - 1) / 2))
            } else {
                cell.repeat(bar_w)
            };
            spans.push(Span::styled(cell, style));
            if col >= 2 {
                spans.push(Span::raw(" ".repeat(col - bar_w)));
            }
        }
        lines.push(Line::from(spans));
    }
    // Date axis: first, middle and last bucket.
    let mut axis = vec![' '; avail];
    let put = |axis: &mut Vec<char>, pos: usize, s: &str| {
        let start = pos.min(avail.saturating_sub(s.len()));
        for (k, c) in s.chars().enumerate() {
            if start + k < axis.len() {
                axis[start + k] = c;
            }
        }
    };
    if let (Some(first), Some(last)) = (data.first(), data.last()) {
        put(&mut axis, lead, &first.0.format("%m-%d").to_string());
        let mid = &data[data.len() / 2];
        let mid_pos = lead + (data.len() / 2) * col;
        if mid_pos > lead + 7 && mid_pos + 12 < avail {
            put(&mut axis, mid_pos.saturating_sub(2), &mid.0.format("%m-%d").to_string());
        }
        put(&mut axis, avail.saturating_sub(5 + col - bar_w), &last.0.format("%m-%d").to_string());
    }
    lines.push(Line::from(vec![Span::raw(" ".repeat(axis_w)), Span::styled(axis.into_iter().collect::<String>(), t.dim())]));
    f.render_widget(Paragraph::new(lines), inner);
}

fn kind_severity(tag: KindTag) -> Severity {
    match tag {
        KindTag::Bsod | KindTag::Shutdown => Severity::Critical,
        KindTag::AppHang => Severity::Info,
        _ => Severity::Warning,
    }
}

fn summary_spans(app: &App, t: &Theme, with_score: bool) -> Vec<Span<'static>> {
    let i = &app.i18n;
    let mut spans = Vec::new();
    if with_score {
        let a = &app.analysis;
        spans.push(Span::styled(format!(" {} ", i.t("ui.stability")), t.text()));
        spans.push(Span::styled(format!("{}/100", a.score), score_style(t, a.score)));
        spans.push(Span::styled(format!(" {}  ", i.t(score_label_key(a.score))), score_style(t, a.score)));
    }
    for tag in KindTag::ALL {
        let n = app.analysis.count(tag);
        let style = if n == 0 { t.dim() } else { t.sev(kind_severity(tag)).add_modifier(Modifier::BOLD) };
        spans.push(Span::styled(format!(" {} ", t.dot()), if n == 0 { t.dim() } else { t.sev(kind_severity(tag)) }));
        spans.push(Span::styled(format!("{n}"), style));
        spans.push(Span::styled(format!(" {}  ", i.t(&format!("kind.{}", tag.key()))), if n == 0 { t.dim() } else { t.text() }));
    }
    spans
}

/// Lay the summary tiles out in rows that fit `w`, never splitting a tile.
fn summary_rows(app: &App, t: &Theme, w: usize, with_score: bool) -> Vec<Line<'static>> {
    let spans = summary_spans(app, t, with_score);
    let mut rows = Vec::new();
    let mut cur: Vec<Span> = Vec::new();
    let mut used = 0;
    for tile in spans.chunks(3) {
        let tw: usize = tile.iter().map(|s| s.width()).sum();
        if used + tw > w && !cur.is_empty() {
            rows.push(Line::from(std::mem::take(&mut cur)));
            used = 0;
        }
        cur.extend(tile.iter().cloned());
        used += tw;
    }
    if !cur.is_empty() {
        rows.push(Line::from(cur));
    }
    rows
}

fn summary_lines(app: &App, t: &Theme, w: usize, with_score: bool) -> usize {
    summary_rows(app, t, w, with_score).len() + app.data.notes.len()
}

fn draw_summary(f: &mut Frame, app: &App, t: &Theme, area: Rect, with_score: bool) {
    let i = &app.i18n;
    let block = panel(t, i.t("report.summary"), false);
    let inner = block.inner(area);
    f.render_widget(block, area);
    let mut lines = summary_rows(app, t, inner.width as usize, with_score);
    for note in &app.data.notes {
        let text = note.strip_prefix('!').map(str::to_string).unwrap_or_else(|| i.t(note));
        lines.push(Line::from(Span::styled(format!(" i  {text}"), t.c(Color::Yellow))));
    }
    f.render_widget(Paragraph::new(lines), inner);
}

/// Body text, cause and numbered steps, wrapped to `w` with hanging indents.
fn explanation_lines(t: &Theme, i: &I18n, sections: &[(String, Vec<String>)], steps_key: &str, w: usize) -> Vec<Line<'static>> {
    let mut lines = Vec::new();
    let bar = if t.ascii { "- " } else { "▌ " };
    for (head, paras) in sections {
        lines.push(Line::from(vec![Span::styled(bar.to_string(), t.accent()), Span::styled(upper(i.code(), head), t.heading())]));
        for p in paras {
            for l in wrap(p, w.saturating_sub(2)) {
                lines.push(Line::from(Span::styled(format!("  {l}"), t.text())));
            }
        }
        lines.push(Line::raw(""));
    }
    let steps = i.list(steps_key);
    if !steps.is_empty() {
        lines.push(Line::from(vec![Span::styled(bar.to_string(), t.c(Color::LightGreen)), Span::styled(upper(i.code(), &i.t("ui.what_to_do")), t.c(Color::LightGreen).add_modifier(Modifier::BOLD))]));
        for (n, s) in steps.iter().enumerate() {
            for (k, l) in wrap(s, w.saturating_sub(6)).into_iter().enumerate() {
                let num = if k == 0 { format!("  {:>2} ", n + 1) } else { "     ".to_string() };
                lines.push(Line::from(vec![Span::styled(num, t.c(Color::LightGreen).add_modifier(Modifier::BOLD)), Span::styled(format!(" {l}"), t.text())]));
            }
        }
    }
    lines
}

fn draw_overview(f: &mut Frame, app: &App, t: &Theme, area: Rect) {
    let i = &app.i18n;
    let a = &app.analysis;
    let show_top = area.height >= 26;
    let summary_h = 2 + summary_lines(app, t, area.width.saturating_sub(2) as usize, !show_top) as u16;
    let rows = if show_top {
        Layout::vertical([Constraint::Length(7), Constraint::Length(summary_h), Constraint::Min(6)]).split(area)
    } else {
        Layout::vertical([Constraint::Length(0), Constraint::Length(summary_h), Constraint::Min(6)]).split(area)
    };
    if show_top {
        let [score, timeline] = Layout::horizontal([Constraint::Length(28), Constraint::Min(20)]).areas(rows[0]);
        draw_score(f, app, t, score);
        draw_timeline(f, app, t, timeline);
    }
    draw_summary(f, app, t, rows[1], !show_top);

    let narrow = area.width < 100;
    let [list_area, detail_area] = if narrow {
        Layout::vertical([Constraint::Percentage(40), Constraint::Percentage(60)]).areas(rows[2])
    } else {
        Layout::horizontal([Constraint::Percentage(42), Constraint::Percentage(58)]).areas(rows[2])
    };

    // Findings list.
    let block = panel(t, i.fmt("ui.findings_n", &[("n".into(), a.findings.len().to_string())]), true);
    let inner_w = block.inner(list_area).width as usize;
    let items: Vec<ListItem> = a
        .findings
        .iter()
        .map(|fd| {
            let badge = sev_badge(i, fd.severity);
            let badge_w = badge.width();
            let title = i.msg(&fd.title);
            ListItem::new(Line::from(vec![
                Span::styled(badge, t.badge(fd.severity)),
                Span::raw(" "),
                Span::styled(fit(&title, inner_w.saturating_sub(badge_w + 3)), t.text()),
            ]))
        })
        .collect();
    let list = List::new(items).block(block).highlight_style(t.selected()).highlight_symbol(t.pointer());
    let mut state = ListState::default().with_selected(Some(app.finding));
    f.render_stateful_widget(list, list_area, &mut state);

    // Finding details.
    if let Some(fd) = a.findings.get(app.finding) {
        let block = panel(t, fit(&i.msg(&fd.title), detail_area.width.saturating_sub(6) as usize), false);
        let inner = block.inner(detail_area);
        let w = inner.width as usize;
        let mut lines = vec![Line::from(vec![
            Span::styled(format!(" {} ", sev_label(i, fd.severity)), t.badge(fd.severity)),
            Span::styled(
                if fd.related.is_empty() { String::new() } else { format!("  {}", i.fmt("ui.related_n", &[("n".into(), fd.related.len().to_string())])) },
                t.dim(),
            ),
        ])];
        lines.push(Line::raw(""));
        let body: Vec<String> = fd.body.iter().map(|m| i.msg(m)).collect();
        let (what, cause) = body.split_at(1.min(body.len()));
        let mut sections = vec![(i.t("ui.what_happened"), what.to_vec())];
        if !cause.is_empty() {
            sections.push((i.t("ui.likely_cause"), cause.to_vec()));
        }
        lines.extend(explanation_lines(t, i, &sections, &fd.steps, w));
        if !fd.related.is_empty() {
            lines.push(Line::raw(""));
            lines.push(Line::from(vec![Span::styled(" Enter ", t.key()), Span::styled(format!(" {}", i.t("ui.enter_related")), t.dim())]));
        }
        let max_scroll = (lines.len() as u16).saturating_sub(inner.height);
        f.render_widget(Paragraph::new(lines).block(block).scroll((app.scroll.min(max_scroll), 0)), detail_area);
    }
}

// ----------------------------------------------------------------- events

fn incident_title(i: &I18n, inc: &Incident, e: &Explanation) -> String {
    let _ = inc;
    i.msg(&e.title)
}

fn draw_events(f: &mut Frame, app: &App, t: &Theme, area: Rect) {
    let i = &app.i18n;
    let [filter_area, rest] = Layout::vertical([Constraint::Length(3), Constraint::Min(4)]).areas(area);

    // Filter bar: kind tabs, finding chip and search box.
    let block = panel(t, i.t("ui.filter"), app.searching);
    let mut spans = Vec::new();
    if let Some((title, _)) = &app.related {
        spans.push(Span::styled(format!(" {} ", fit(title, 50)), t.key()));
        spans.push(Span::styled(format!(" Esc {} ", i.t("key.clear")), t.dim()));
        spans.push(Span::raw("  "));
    }
    // Full names if they fit, short tags otherwise.
    let opts = app.filter_options();
    let label_of = |opt: Option<KindTag>, short: bool| match opt {
        None => (i.t("ui.all"), app.analysis.incidents.len()),
        Some(tag) => (i.t(&format!("{}.{}", if short { "kind_short" } else { "kind" }, tag.key())), app.analysis.count(tag)),
    };
    let used: usize = spans.iter().map(|s| s.width()).sum();
    let full_w: usize = opts.iter().map(|o| { let (l, n) = label_of(*o, false); l.width() + n.to_string().len() + 4 }).sum();
    let short = used + full_w + 16 > filter_area.width as usize;
    for opt in opts {
        let (label, n) = label_of(opt, short);
        let text = format!(" {label} {n} ");
        if app.filter == opt {
            spans.push(Span::styled(text, t.key()));
        } else {
            spans.push(Span::styled(text, t.dim()));
        }
        spans.push(Span::raw(" "));
    }
    if app.searching || !app.search.is_empty() {
        let cursor = if app.searching { "_" } else { "" };
        spans.push(Span::styled(format!("  / {}{cursor}", app.search), t.c(Color::Yellow).add_modifier(Modifier::BOLD)));
    } else {
        spans.push(Span::styled(format!("  / {}", i.t("key.search")), t.dim()));
    }
    f.render_widget(Paragraph::new(Line::from(spans)).block(block), filter_area);

    let visible = app.visible();
    let narrow = area.width < 110;
    let [list_area, detail_area] = if narrow {
        Layout::vertical([Constraint::Percentage(50), Constraint::Percentage(50)]).areas(rest)
    } else {
        Layout::horizontal([Constraint::Percentage(55), Constraint::Percentage(45)]).areas(rest)
    };

    let block = panel(t, i.fmt("ui.events_count", &[("n".into(), visible.len().to_string())]), !app.searching);
    let inner_w = block.inner(list_area).width as usize;
    if visible.is_empty() {
        let msg = if app.analysis.incidents.is_empty() { i.t("ui.no_events") } else { i.t("ui.no_match") };
        f.render_widget(Paragraph::new(Line::from(Span::styled(format!("  {msg}"), t.dim()))).block(block), list_area);
    } else {
        let tag_w = KindTag::ALL.iter().map(|k| i.t(&format!("kind_short.{}", k.key())).width()).max().unwrap_or(5) + 2;
        let items: Vec<ListItem> = visible
            .iter()
            .map(|inc| {
                let e = explain(inc);
                let when = inc.time.format("%m-%d %H:%M").to_string();
                let tag = pad(&format!(" {}", i.t(&format!("kind_short.{}", inc.kind.tag().key()))), tag_w);
                let used = 2 + when.width() + 1 + tag_w + 1;
                ListItem::new(Line::from(vec![
                    Span::styled(when, t.dim()),
                    Span::raw(" "),
                    Span::styled(tag, t.badge(inc.kind.severity())),
                    Span::raw(" "),
                    Span::styled(fit(&incident_title(i, inc, &e), inner_w.saturating_sub(used)), t.text()),
                ]))
            })
            .collect();
        let list = List::new(items).block(block).highlight_style(t.selected()).highlight_symbol(t.pointer());
        let mut state = ListState::default().with_selected(Some(app.event.min(visible.len() - 1)));
        f.render_stateful_widget(list, list_area, &mut state);
    }

    // Preview of the selected event.
    let block = panel(t, i.t("ui.details"), false);
    let inner = block.inner(detail_area);
    match app.selected_event() {
        Some(inc) => {
            let lines = detail_lines(app, t, inc, inner.width as usize, false);
            f.render_widget(Paragraph::new(lines).block(block), detail_area);
        }
        None => f.render_widget(block, detail_area),
    }
}

fn detail_lines(app: &App, t: &Theme, inc: &Incident, w: usize, full: bool) -> Vec<Line<'static>> {
    let i = &app.i18n;
    let e = explain(inc);
    let sev = inc.kind.severity();
    let mut lines = vec![
        Line::from(vec![
            Span::styled(format!(" {} ", sev_label(i, sev)), t.badge(sev)),
            Span::styled(format!("  {}", inc.time.format("%Y-%m-%d %H:%M:%S")), t.dim()),
        ]),
        Line::from(Span::styled(format!(" {}", fit(&i.msg(&e.title), w.saturating_sub(1))), t.sev(sev).add_modifier(Modifier::BOLD))),
        Line::raw(""),
    ];
    let sections = vec![(i.t("ui.what_happened"), vec![i.msg(&e.what)]), (i.t("ui.likely_cause"), vec![i.msg(&e.cause)])];
    lines.extend(explanation_lines(t, i, &sections, &e.steps, w));
    lines.push(Line::raw(""));
    let bar = if t.ascii { "- " } else { "▌ " };
    lines.push(Line::from(vec![Span::styled(bar.to_string(), t.dim()), Span::styled(upper(i.code(), &i.t("ui.technical")), t.dim().add_modifier(Modifier::BOLD))]));
    let label_w = e.facts.iter().map(|(k, _)| i.t(k).width()).max().unwrap_or(8).min(22);
    for (k, v) in &e.facts {
        let value_w = w.saturating_sub(label_w + 5);
        let parts = if full { wrap(v, value_w) } else { vec![fit(v, value_w)] };
        for (n, part) in parts.into_iter().enumerate() {
            let label = if n == 0 { pad(&i.t(k), label_w) } else { " ".repeat(label_w) };
            lines.push(Line::from(vec![
                Span::styled(format!("  {label}"), t.dim()),
                Span::styled(format!(" {} ", t.sep()), t.dim()),
                Span::styled(part, t.text()),
            ]));
        }
    }
    lines
}

fn centered(area: Rect, w: u16, h: u16) -> Rect {
    let w = w.min(area.width.saturating_sub(2));
    let h = h.min(area.height.saturating_sub(2));
    Rect { x: area.x + (area.width - w) / 2, y: area.y + (area.height - h) / 2, width: w, height: h }
}

fn draw_detail_modal(f: &mut Frame, app: &App, t: &Theme, inc: &Incident) {
    let area = f.area();
    let width = area.width.saturating_sub(8).min(110);
    let lines = detail_lines(app, t, inc, width.saturating_sub(2) as usize, true);
    // As tall as the content, but never taller than the screen.
    let r = centered(area, width, (lines.len() as u16 + 2).min(area.height.saturating_sub(4)));
    f.render_widget(Clear, r);
    let vis = app.visible();
    let pos = vis.iter().position(|v| v.id == inc.id).map(|p| p + 1).unwrap_or(0);
    let block = panel(t, format!("{} {pos}/{}", app.i18n.t("ui.details"), vis.len()), true);
    let inner = block.inner(r);
    let max_scroll = (lines.len() as u16).saturating_sub(inner.height);
    f.render_widget(Paragraph::new(lines).block(block).scroll((app.scroll.min(max_scroll), 0)), r);
}

fn draw_lang_modal(f: &mut Frame, app: &App, t: &Theme, sel: usize) {
    let r = centered(f.area(), 34, LANGS.len() as u16 + 2);
    f.render_widget(Clear, r);
    let items: Vec<ListItem> = LANGS
        .iter()
        .enumerate()
        .map(|(n, l)| {
            let mark = if n == app.i18n.current { t.dot() } else { " " };
            ListItem::new(Line::from(vec![Span::styled(format!(" {mark} "), t.accent()), Span::raw(format!("{:<12}", l.native)), Span::styled(format!(" {}", l.code), t.dim())]))
        })
        .collect();
    let list = List::new(items).block(panel(t, app.i18n.t("ui.language"), true)).highlight_style(t.selected()).highlight_symbol(t.pointer());
    let mut state = ListState::default().with_selected(Some(sel));
    f.render_stateful_widget(list, r, &mut state);
}

// ------------------------------------------------------------------- help

fn draw_help(f: &mut Frame, app: &App, t: &Theme, area: Rect) {
    let i = &app.i18n;
    let block = panel(t, i.t("tab.help"), true);
    let inner = block.inner(area);
    f.render_widget(block, area);
    let mut lines: Vec<Line> = Vec::new();
    for l in LOGO {
        lines.push(Line::from(Span::styled(format!("  {l}"), t.accent().add_modifier(Modifier::BOLD))));
    }
    lines.push(Line::from(Span::styled(format!("  v{}  ·  {}", env!("CARGO_PKG_VERSION"), i.t("app.tagline")), t.dim())));
    lines.push(Line::raw(""));
    let w = inner.width as usize;
    for l in wrap(&i.t("help.intro"), w.saturating_sub(4)) {
        lines.push(Line::from(format!("  {l}")));
    }
    lines.push(Line::raw(""));
    let up_down = if t.ascii { "Up/Down" } else { "↑ ↓" };
    let lr = if t.ascii { "Left/Right" } else { "← →" };
    let keys = [
        (up_down.to_string(), i.t("help.k_move")),
        ("Enter".into(), i.t("help.k_enter")),
        (lr.to_string(), i.t("help.k_filter")),
        ("/".into(), i.t("help.k_search")),
        ("Tab  1 2 3".into(), i.t("help.k_tab")),
        ("P".into(), i.t("help.k_period")),
        ("L".into(), i.t("help.k_lang")),
        ("E".into(), i.t("help.k_export")),
        ("C".into(), i.t("help.k_copy")),
        ("R".into(), i.t("help.k_reload")),
        ("Esc".into(), i.t("help.k_esc")),
        ("Q".into(), i.t("help.k_quit")),
    ];
    let bar = if t.ascii { "- " } else { "▌ " };
    lines.push(Line::from(vec![Span::styled(format!("  {bar}"), t.accent()), Span::styled(upper(i.code(), &i.t("help.keys")), t.heading())]));
    for (k, d) in keys {
        lines.push(Line::from(vec![Span::raw("    "), Span::styled(pad(&format!(" {k} "), 13), t.key()), Span::raw("  "), Span::raw(d)]));
    }
    lines.push(Line::raw(""));
    lines.push(Line::from(vec![Span::styled(format!("  {bar}"), t.accent()), Span::styled(upper(i.code(), &i.t("help.levels")), t.heading())]));
    for s in [Severity::Critical, Severity::Warning, Severity::Info] {
        let key = match s {
            Severity::Critical => "help.critical",
            Severity::Warning => "help.warning",
            Severity::Info => "help.info",
        };
        let badge = pad(&format!(" {}", sev_label(i, s)), 13);
        let text = wrap(&i.t(key), w.saturating_sub(22));
        for (n, l) in text.into_iter().enumerate() {
            if n == 0 {
                lines.push(Line::from(vec![Span::raw("    "), Span::styled(badge.clone(), t.badge(s)), Span::raw("  "), Span::raw(l)]));
            } else {
                lines.push(Line::from(vec![Span::raw(" ".repeat(19)), Span::raw(l)]));
            }
        }
    }
    lines.push(Line::raw(""));
    for l in wrap(&i.t("help.privacy"), w.saturating_sub(4)) {
        lines.push(Line::from(Span::styled(format!("  {l}"), t.dim())));
    }
    lines.push(Line::from(Span::styled(format!("  {}", env!("CARGO_PKG_REPOSITORY")), t.accent())));
    let max_scroll = (lines.len() as u16).saturating_sub(inner.height);
    f.render_widget(Paragraph::new(lines).scroll((app.scroll.min(max_scroll), 0)), inner);
}

// ----------------------------------------------------------------- splash

pub fn draw_splash(f: &mut Frame, t: &Theme, i: &I18n, tick: usize) {
    let area = f.area();
    let h = LOGO.len() as u16 + 4;
    let w = LOGO[0].len() as u16 + 4;
    let r = centered(area, w, h);
    let spin: &[&str] = if t.ascii { &["|", "/", "-", "\\"] } else { &["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"] };
    let mut lines: Vec<Line> = LOGO.iter().map(|l| Line::from(Span::styled(l.to_string(), t.accent().add_modifier(Modifier::BOLD)))).collect();
    lines.push(Line::raw(""));
    lines.push(Line::from(vec![Span::styled(format!("{} ", spin[tick % spin.len()]), t.accent()), Span::styled(i.t("ui.loading"), t.dim())]));
    f.render_widget(Paragraph::new(lines).alignment(ratatui::layout::Alignment::Center), r);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::Options;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    fn render(app: &App, w: u16, h: u16) -> String {
        let mut term = Terminal::new(TestBackend::new(w, h)).unwrap();
        term.draw(|f| draw(f, app)).unwrap();
        let buf = term.backend().buffer().clone();
        let mut s = String::new();
        for y in 0..h {
            for x in 0..w {
                s.push_str(buf[(x, y)].symbol());
            }
            s.push('\n');
        }
        s
    }

    fn app(lang: &str, ascii: bool) -> App {
        App::new(I18n::new(lang), crate::demo::collect(chrono::Local::now()), 30, Options { ascii, color: true })
    }

    #[test]
    fn renders_every_screen_size_and_language() {
        for l in LANGS {
            let mut a = app(l.code, false);
            for (w, h) in [(60, 18), (80, 24), (100, 30), (140, 40), (220, 60)] {
                for screen in [Screen::Overview, Screen::Events, Screen::Help] {
                    a.screen = screen;
                    a.modal = None;
                    let out = render(&a, w, h);
                    assert!(out.contains("WhyCrash"), "{} {w}x{h}", l.code);
                }
                a.screen = Screen::Events;
                a.modal = Some(Modal::Detail(a.visible()[0].id));
                render(&a, w, h);
                a.modal = Some(Modal::Lang(2));
                render(&a, w, h);
            }
        }
    }

    #[test]
    fn ascii_mode_is_7_bit() {
        let mut a = app("en", true);
        for screen in [Screen::Overview, Screen::Events, Screen::Help] {
            a.screen = screen;
            let out = render(&a, 120, 40);
            let bad: String = out.chars().filter(|c| !c.is_ascii() && *c != '…' && *c != '·').collect();
            assert!(bad.is_empty(), "{screen:?}: non-ASCII {bad:?}");
        }
    }

    #[test]
    fn tiny_terminal_shows_message() {
        let a = app("en", false);
        let out = render(&a, 40, 10);
        assert!(out.contains("60"));
    }

    #[test]
    fn overview_shows_key_facts() {
        let a = app("en", false);
        let out = render(&a, 140, 40);
        assert!(out.contains("VIDEO_T"), "{out}");
        assert!(out.contains("NVIDIA"), "{out}");
        assert!(out.contains("Stability"), "{out}");
    }

    #[test]
    fn fit_and_pad() {
        assert_eq!(fit("hello world", 6), "hello…");
        assert_eq!(fit("hi", 6), "hi");
        assert_eq!(pad("ab", 4), "ab  ");
        assert_eq!(fit("显卡驱动程序", 5).width(), 5);
    }
}

#[cfg(test)]
mod preview {
    //! `cargo test preview -- --ignored --nocapture` prints every screen.
    use super::*;
    use crate::app::Options;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    #[test]
    #[ignore]
    fn preview() {
        let w: u16 = std::env::var("W").ok().and_then(|v| v.parse().ok()).unwrap_or(120);
        let h: u16 = std::env::var("H").ok().and_then(|v| v.parse().ok()).unwrap_or(36);
        let lang = std::env::var("LANG_CODE").unwrap_or_else(|_| "en".into());
        let ascii = std::env::var("ASCII").is_ok();
        let mut app = App::new(I18n::new(&lang), crate::demo::collect(chrono::Local::now()), 30, Options { ascii, color: true });
        app.toast = None;
        let which = std::env::var("SCREENS").unwrap_or_else(|_| "overview,events,detail,help,lang".into());
        for s in which.split(',') {
            match s {
                "overview" => app.screen = Screen::Overview,
                "events" => app.screen = Screen::Events,
                "help" => app.screen = Screen::Help,
                "detail" => {
                    app.screen = Screen::Events;
                    app.event = 1;
                    app.modal = Some(Modal::Detail(app.visible()[1].id));
                }
                "lang" => app.modal = Some(Modal::Lang(1)),
                _ => {}
            }
            let mut term = Terminal::new(TestBackend::new(w, h)).unwrap();
            term.draw(|f| draw(f, &app)).unwrap();
            let buf = term.backend().buffer().clone();
            println!("===== {s} {w}x{h} {lang}");
            for y in 0..h {
                let mut line = String::new();
                let mut skip = 0;
                for x in 0..w {
                    if skip > 0 { skip -= 1; continue; }
                    let sym = buf[(x, y)].symbol();
                    skip = sym.width().saturating_sub(1);
                    line.push_str(sym);
                }
                println!("{line}");
            }
            app.modal = None;
        }
    }
}

#[cfg(test)]
mod export {
    //! `cargo test export_screens -- --ignored` renders real screens to
    //! `site/screens/*.html` (website) and `assets/*.svg` (README).
    use super::*;
    use crate::app::Options;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    use ratatui::buffer::Buffer;

    fn hex(c: Color, fg: bool) -> Option<&'static str> {
        Some(match c {
            Color::Reset => return None,
            Color::Black => "#0b0f14",
            Color::Red => "#d64545",
            Color::LightRed => "#ff6b6b",
            Color::Green => "#3fb950",
            Color::LightGreen => "#56d364",
            Color::Yellow => "#e3b341",
            Color::Blue => "#2f6fd6",
            Color::LightBlue => "#79b8ff",
            Color::Cyan => "#39c5cf",
            Color::DarkGray => "#6e7681",
            Color::White => "#f0f6fc",
            Color::Rgb(40, 60, 80) => "#283c50",
            Color::Rgb(20, 30, 45) => "#141e2d",
            _ => if fg { "#c9d1d9" } else { "#0d1117" },
        })
    }

    fn esc(s: &str) -> String {
        s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
    }

    /// A run of cells with the same style: (first column, cells, text, foreground, background, bold)
    type Run = (u16, u16, String, Option<&'static str>, Option<&'static str>, bool);

    fn runs(buf: &Buffer, y: u16) -> Vec<Run> {
        let mut out: Vec<Run> = Vec::new();
        let mut x = 0;
        while x < buf.area.width {
            let cell = &buf[(x, y)];
            let sym = cell.symbol();
            let w = sym.width().max(1) as u16;
            let fg = hex(cell.fg, true);
            let bg = hex(cell.bg, false);
            let bold = cell.modifier.contains(Modifier::BOLD);
            match out.last_mut() {
                Some(r) if r.3 == fg && r.4 == bg && r.5 == bold && w == 1 && r.2.chars().all(|c| c.width().unwrap_or(1) == 1) => {
                    r.1 += w;
                    r.2.push_str(sym);
                }
                _ => out.push((x, w, sym.to_string(), fg, bg, bold)),
            }
            x += w;
        }
        out
    }

    fn html(buf: &Buffer) -> String {
        let mut s = String::new();
        for y in 0..buf.area.height {
            for (_, _, text, fg, bg, bold) in runs(buf, y) {
                let mut style = String::new();
                if let Some(c) = fg { style.push_str(&format!("color:{c};")); }
                if let Some(c) = bg { style.push_str(&format!("background:{c};")); }
                if bold { style.push_str("font-weight:700;"); }
                // Wide (CJK) cells get a fixed two-column box so borders line up
                // whatever the fallback font's glyph width is.
                let class = if text.width() == 2 && text.chars().count() == 1 { " class=\"w\"" } else { "" };
                if style.is_empty() && class.is_empty() { s.push_str(&esc(&text)); } else { s.push_str(&format!("<span{class} style=\"{style}\">{}</span>", esc(&text))); }
            }
            s.push('\n');
        }
        s
    }

    fn svg(buf: &Buffer) -> String {
        let (cw, ch) = (8.4f32, 17.0f32);
        let (w, h) = (buf.area.width as f32 * cw + 24.0, buf.area.height as f32 * ch + 48.0);
        let mut s = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\">\n<rect width=\"100%\" height=\"100%\" rx=\"10\" fill=\"#0d1117\"/>\n<circle cx=\"20\" cy=\"16\" r=\"5\" fill=\"#ff5f56\"/><circle cx=\"38\" cy=\"16\" r=\"5\" fill=\"#ffbd2e\"/><circle cx=\"56\" cy=\"16\" r=\"5\" fill=\"#27c93f\"/>\n<g font-family=\"Cascadia Mono, Consolas, DejaVu Sans Mono, Menlo, monospace\" font-size=\"14\" xml:space=\"preserve\" style=\"white-space:pre\">\n");
        for y in 0..buf.area.height {
            let ty = 36.0 + y as f32 * ch;
            for (x, cells, text, fg, bg, bold) in runs(buf, y) {
                let tx = 12.0 + x as f32 * cw;
                if let Some(b) = bg {
                    s.push_str(&format!("<rect x=\"{tx}\" y=\"{}\" width=\"{}\" height=\"{ch}\" fill=\"{b}\"/>", ty - 2.0, cells as f32 * cw));
                }
                // Split into words and rules so each piece sits on its own
                // cell grid: fonts disagree on widths and SVG collapses spaces.
                let fill = fg.unwrap_or("#c9d1d9");
                let weight = if bold { " font-weight=\"700\"" } else { "" };
                let mut col = x;
                let mut seg = String::new();
                let mut seg_start = col;
                let mut seg_cells = 0u16;
                let flush = |s: &mut String, seg: &mut String, seg_start: u16, seg_cells: u16| {
                    if seg.is_empty() { return; }
                    let sx = 12.0 + seg_start as f32 * cw;
                    let (top, mid, bot) = (ty - 2.0, ty - 2.0 + ch / 2.0, ty - 2.0 + ch);
                    if seg.chars().all(|c| "─│┌┐└┘".contains(c)) {
                        // Box drawing as real lines, so borders join up in any font.
                        let line = |s: &mut String, x1: f32, y1: f32, x2: f32, y2: f32| {
                            s.push_str(&format!("<line x1=\"{x1}\" y1=\"{y1}\" x2=\"{x2}\" y2=\"{y2}\" stroke=\"{fill}\" stroke-width=\"1.2\"/>"));
                        };
                        let mut cx = sx;
                        let mut run_start: Option<f32> = None;
                        for c in seg.chars() {
                            let (l, r, m) = (cx, cx + cw, cx + cw / 2.0);
                            if c == '─' {
                                run_start.get_or_insert(l);
                            } else {
                                if let Some(a) = run_start.take() { line(s, a, mid, l, mid); }
                                match c {
                                    '│' => line(s, m, top, m, bot),
                                    '┌' => { line(s, m, mid, r, mid); line(s, m, mid, m, bot); }
                                    '┐' => { line(s, l, mid, m, mid); line(s, m, mid, m, bot); }
                                    '└' => { line(s, m, top, m, mid); line(s, m, mid, r, mid); }
                                    '┘' => { line(s, m, top, m, mid); line(s, l, mid, m, mid); }
                                    _ => {}
                                }
                            }
                            cx += cw;
                        }
                        if let Some(a) = run_start { line(s, a, mid, cx, mid); }
                        s.push('\n');
                    } else {
                        s.push_str(&format!("<text x=\"{sx}\" y=\"{}\" fill=\"{fill}\"{weight} textLength=\"{}\" lengthAdjust=\"spacingAndGlyphs\">{}</text>\n", ty + 11.0, seg_cells as f32 * cw, esc(seg)));
                    }
                    seg.clear();
                };
                for c in text.chars() {
                    let w = c.width().unwrap_or(1).max(1) as u16;
                    let is_box = |c: char| "─│┌┐└┘".contains(c);
                    if c == ' ' || (!seg.is_empty() && (seg.chars().last().is_some_and(is_box) != is_box(c))) {
                        flush(&mut s, &mut seg, seg_start, seg_cells);
                    }
                    if c != ' ' {
                        if seg.is_empty() {
                            seg_start = col;
                            seg_cells = 0;
                        }
                        seg.push(c);
                        seg_cells += w;
                    }
                    col += w;
                }
                flush(&mut s, &mut seg, seg_start, seg_cells);
                let _ = cells;
            }
        }
        s.push_str("</g>\n</svg>\n");
        s
    }

    fn render(app: &App, w: u16, h: u16) -> Buffer {
        let mut term = Terminal::new(TestBackend::new(w, h)).unwrap();
        term.draw(|f| draw(f, app)).unwrap();
        term.backend().buffer().clone()
    }

    #[test]
    #[ignore]
    /// `cargo test video_frames -- --ignored` drives the app with a key script
    /// and writes each step to `target/video/{lang}/` for the promo video.
    fn video_frames() {
        use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/video");
        let script: &[(&str, KeyCode, u32)] = &[
            ("", KeyCode::Null, 2600),
            ("↓", KeyCode::Down, 900),
            ("↓", KeyCode::Down, 900),
            ("↑", KeyCode::Up, 1400),
            ("Enter", KeyCode::Enter, 1700),
            ("↓", KeyCode::Down, 700),
            ("Enter", KeyCode::Enter, 3200),
            ("→", KeyCode::Right, 2200),
            ("Esc", KeyCode::Esc, 900),
            ("Esc", KeyCode::Esc, 1500),
            ("/", KeyCode::Char('/'), 500),
            ("c", KeyCode::Char('c'), 180),
            ("h", KeyCode::Char('h'), 180),
            ("r", KeyCode::Char('r'), 180),
            ("o", KeyCode::Char('o'), 180),
            ("m", KeyCode::Char('m'), 180),
            ("e", KeyCode::Char('e'), 900),
            ("Enter", KeyCode::Enter, 2000),
            ("Esc", KeyCode::Esc, 700),
            ("F", KeyCode::Char('f'), 1100),
            ("F", KeyCode::Char('f'), 1100),
            ("F", KeyCode::Char('f'), 1500),
            ("Esc", KeyCode::Esc, 700),
            ("1", KeyCode::Char('1'), 900),
            ("P", KeyCode::Char('p'), 1500),
            ("P", KeyCode::Char('p'), 2200),
            ("L", KeyCode::Char('l'), 1300),
            ("↓", KeyCode::Down, 500),
            ("Enter", KeyCode::Enter, 2400),
            ("?", KeyCode::Char('?'), 2600),
        ];
        for lang in ["en", "tr"] {
            let dir = root.join(lang);
            std::fs::create_dir_all(&dir).unwrap();
            let mut app = App::new(I18n::new(lang), crate::demo::collect(chrono::Local::now()), 30, Options { ascii: false, color: true });
            app.toast = None;
            let mut list = Vec::new();
            for (n, (label, code, hold)) in script.iter().enumerate() {
                if *code != KeyCode::Null {
                    app.on_key(KeyEvent::new(*code, KeyModifiers::NONE));
                }
                let file = format!("{n:03}.html");
                std::fs::write(dir.join(&file), html(&render(&app, 112, 34))).unwrap();
                list.push(serde_json::json!({ "file": file, "key": label, "hold": hold }));
            }
            std::fs::write(dir.join("frames.json"), serde_json::to_string_pretty(&list).unwrap()).unwrap();
        }
    }

    #[test]
    #[ignore]
    fn export_screens() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        std::fs::create_dir_all(root.join("site/screens")).unwrap();
        std::fs::create_dir_all(root.join("assets")).unwrap();
        let (w, h) = (112, 34);
        for l in LANGS {
            let mut app = App::new(I18n::new(l.code), crate::demo::collect(chrono::Local::now()), 30, Options { ascii: false, color: true });
            app.toast = None;
            for screen in ["overview", "events", "detail", "help"] {
                app.modal = None;
                match screen {
                    "overview" => app.screen = Screen::Overview,
                    "events" => app.screen = Screen::Events,
                    "help" => app.screen = Screen::Help,
                    _ => {
                        app.screen = Screen::Events;
                        app.event = 1;
                        app.modal = Some(Modal::Detail(app.visible()[1].id));
                    }
                }
                let buf = render(&app, w, h);
                std::fs::write(root.join(format!("site/screens/{}-{screen}.html", l.code)), html(&buf)).unwrap();
                if l.code == "en" || l.code == "tr" {
                    std::fs::write(root.join(format!("assets/{}-{screen}.svg", l.code)), svg(&buf)).unwrap();
                }
            }
            app.event = 0;
        }
    }
}

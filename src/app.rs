//! Interactive application state and keyboard handling.

use crate::analyze::{Analysis, analyze, explain};
use crate::i18n::{I18n, LANGS};
use crate::model::{Collected, Incident, KindTag};
use chrono::Local;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::time::{Duration, Instant};

pub const PERIODS: [u32; 4] = [7, 30, 90, 365];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Overview,
    Events,
    Help,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Modal {
    /// Full-screen details of one incident (by id).
    Detail(usize),
    /// Language picker with the highlighted row.
    Lang(usize),
}

pub struct Options {
    pub ascii: bool,
    pub color: bool,
}

pub struct App {
    pub i18n: I18n,
    pub data: Collected,
    pub all: Vec<Incident>,
    pub analysis: Analysis,
    pub period: usize,
    pub screen: Screen,
    pub finding: usize,
    pub event: usize,
    /// `None` = all kinds.
    pub filter: Option<KindTag>,
    /// Events limited to one finding: `(finding title, incident ids)`.
    pub related: Option<(String, Vec<usize>)>,
    pub search: String,
    pub searching: bool,
    pub scroll: u16,
    pub modal: Option<Modal>,
    pub toast: Option<(String, Instant)>,
    pub opts: Options,
    pub quit: bool,
    pub reload: bool,
}

impl App {
    pub fn new(i18n: I18n, data: Collected, days: u32, opts: Options) -> Self {
        let all = crate::classify::classify(&data.events, &data.dumps);
        let period = PERIODS.iter().position(|d| *d >= days).unwrap_or(PERIODS.len() - 1);
        let analysis = analyze(&all, PERIODS[period], Local::now());
        let mut app = App {
            i18n,
            data,
            all,
            analysis,
            period,
            screen: Screen::Overview,
            finding: 0,
            event: 0,
            filter: None,
            related: None,
            search: String::new(),
            searching: false,
            scroll: 0,
            modal: None,
            toast: None,
            opts,
            quit: false,
            reload: false,
        };
        if let Some(note) = app.data.notes.first().cloned() {
            let text = note.strip_prefix('!').map(str::to_string).unwrap_or_else(|| app.i18n.t(&note));
            app.notify(text);
        }
        app
    }

    pub fn notify(&mut self, s: impl Into<String>) {
        self.toast = Some((s.into(), Instant::now()));
    }

    pub fn toast_text(&self) -> Option<&str> {
        self.toast
            .as_ref()
            .filter(|(_, t)| t.elapsed() < Duration::from_secs(5))
            .map(|(s, _)| s.as_str())
    }

    fn reanalyze(&mut self) {
        self.analysis = analyze(&self.all, PERIODS[self.period], Local::now());
        self.finding = self.finding.min(self.analysis.findings.len().saturating_sub(1));
        self.related = None;
        self.event = 0;
        self.scroll = 0;
    }

    /// Text searched by `/`: title, app, module, driver, code.
    fn haystack(&self, inc: &Incident) -> String {
        let e = explain(inc);
        let mut s = self.i18n.msg(&e.title);
        for (_, v) in &e.facts {
            s.push(' ');
            s.push_str(v);
        }
        s.to_lowercase()
    }

    /// Incidents shown on the Events screen, after filters.
    pub fn visible(&self) -> Vec<&Incident> {
        let q = self.search.to_lowercase();
        self.analysis
            .incidents
            .iter()
            .filter(|i| self.filter.is_none_or(|f| i.kind.tag() == f))
            .filter(|i| self.related.as_ref().is_none_or(|(_, ids)| ids.contains(&i.id)))
            .filter(|i| q.is_empty() || self.haystack(i).contains(&q))
            .collect()
    }

    pub fn selected_event(&self) -> Option<&Incident> {
        self.visible().get(self.event).copied()
    }

    fn move_sel(sel: &mut usize, len: usize, delta: isize) {
        if len == 0 {
            *sel = 0;
            return;
        }
        let n = (*sel as isize + delta).clamp(0, len as isize - 1);
        *sel = n as usize;
    }

    fn cycle_filter(&mut self, forward: bool) {
        // Only kinds that actually occur, so every stop shows something.
        let mut opts: Vec<Option<KindTag>> = vec![None];
        opts.extend(KindTag::ALL.iter().filter(|t| self.analysis.count(**t) > 0).map(|t| Some(*t)));
        let pos = opts.iter().position(|o| *o == self.filter).unwrap_or(0) as isize;
        let n = opts.len() as isize;
        let next = if forward { (pos + 1) % n } else { (pos - 1 + n) % n };
        self.filter = opts[next as usize];
        self.event = 0;
        self.scroll = 0;
    }

    pub fn filter_options(&self) -> Vec<Option<KindTag>> {
        let mut opts: Vec<Option<KindTag>> = vec![None];
        opts.extend(KindTag::ALL.iter().filter(|t| self.analysis.count(**t) > 0).map(|t| Some(*t)));
        opts
    }

    pub fn report_text(&self) -> String {
        crate::report::text(&self.analysis, &self.data.system, &self.i18n)
    }

    fn export(&mut self) {
        let name = format!("WhyCrash-report-{}.txt", Local::now().format("%Y%m%d-%H%M%S"));
        let dir = std::env::var("USERPROFILE")
            .ok()
            .map(|p| std::path::PathBuf::from(p).join("Desktop"))
            .filter(|p| p.is_dir())
            .unwrap_or_else(|| std::env::current_dir().unwrap_or_default());
        let path = dir.join(name);
        // UTF-8 with BOM so Notepad on old Windows shows every language correctly.
        let body = format!("\u{feff}{}", self.report_text().replace('\n', "\r\n"));
        match std::fs::write(&path, body) {
            Ok(_) => self.notify(self.i18n.fmt("toast.saved", &[("path".into(), path.display().to_string())])),
            Err(e) => self.notify(format!("{}: {e}", self.i18n.t("toast.error"))),
        }
    }

    fn copy(&mut self) {
        let text = self.report_text();
        let res = arboard::Clipboard::new().and_then(|mut c| c.set_text(text));
        match res {
            Ok(_) => self.notify(self.i18n.t("toast.copied")),
            Err(e) => self.notify(format!("{}: {e}", self.i18n.t("toast.error"))),
        }
    }

    pub fn on_key(&mut self, k: KeyEvent) {
        if k.modifiers.contains(KeyModifiers::CONTROL) && matches!(k.code, KeyCode::Char('c') | KeyCode::Char('q')) {
            self.quit = true;
            return;
        }
        if let Some(m) = self.modal.clone() {
            self.on_modal_key(m, k);
            return;
        }
        if self.searching {
            match k.code {
                KeyCode::Esc => {
                    self.searching = false;
                    self.search.clear();
                }
                KeyCode::Enter | KeyCode::Down => self.searching = false,
                KeyCode::Backspace => {
                    self.search.pop();
                }
                KeyCode::Char(c) => self.search.push(c),
                _ => {}
            }
            self.event = 0;
            return;
        }
        match k.code {
            KeyCode::Char('q') | KeyCode::Char('Q') => self.quit = true,
            KeyCode::Tab => {
                self.screen = match self.screen {
                    Screen::Overview => Screen::Events,
                    Screen::Events => Screen::Help,
                    Screen::Help => Screen::Overview,
                };
                self.scroll = 0;
            }
            KeyCode::BackTab => {
                self.screen = match self.screen {
                    Screen::Overview => Screen::Help,
                    Screen::Events => Screen::Overview,
                    Screen::Help => Screen::Events,
                };
                self.scroll = 0;
            }
            KeyCode::Char('1') => self.screen = Screen::Overview,
            KeyCode::Char('2') => self.screen = Screen::Events,
            KeyCode::Char('3') | KeyCode::Char('?') | KeyCode::F(1) | KeyCode::Char('h') => self.screen = Screen::Help,
            KeyCode::Char('p') | KeyCode::Char('P') => {
                self.period = (self.period + 1) % PERIODS.len();
                self.reanalyze();
                self.notify(self.i18n.fmt("ui.period_days", &[("n".into(), PERIODS[self.period].to_string())]));
            }
            KeyCode::Char('l') | KeyCode::Char('L') => self.modal = Some(Modal::Lang(self.i18n.current)),
            KeyCode::Char('e') | KeyCode::Char('E') => self.export(),
            KeyCode::Char('c') | KeyCode::Char('C') => self.copy(),
            KeyCode::Char('r') | KeyCode::Char('R') if !self.data.system.demo => {
                self.reload = true;
            }
            _ => match self.screen {
                Screen::Overview => self.on_overview_key(k),
                Screen::Events => self.on_events_key(k),
                Screen::Help => {
                    if k.code == KeyCode::Esc {
                        self.screen = Screen::Overview;
                    }
                }
            },
        }
    }

    fn on_overview_key(&mut self, k: KeyEvent) {
        let len = self.analysis.findings.len();
        match k.code {
            KeyCode::Up | KeyCode::Char('k') => {
                Self::move_sel(&mut self.finding, len, -1);
                self.scroll = 0;
            }
            KeyCode::Down | KeyCode::Char('j') => {
                Self::move_sel(&mut self.finding, len, 1);
                self.scroll = 0;
            }
            KeyCode::Home | KeyCode::Char('g') => self.finding = 0,
            KeyCode::End | KeyCode::Char('G') => self.finding = len.saturating_sub(1),
            KeyCode::PageDown => self.scroll = self.scroll.saturating_add(5),
            KeyCode::PageUp => self.scroll = self.scroll.saturating_sub(5),
            KeyCode::Enter | KeyCode::Right => {
                if let Some(f) = self.analysis.findings.get(self.finding)
                    && !f.related.is_empty() {
                        self.related = Some((self.i18n.msg(&f.title), f.related.clone()));
                        self.filter = None;
                        self.search.clear();
                        self.event = 0;
                        self.screen = Screen::Events;
                    }
            }
            _ => {}
        }
    }

    fn on_events_key(&mut self, k: KeyEvent) {
        let len = self.visible().len();
        match k.code {
            KeyCode::Up | KeyCode::Char('k') => Self::move_sel(&mut self.event, len, -1),
            KeyCode::Down | KeyCode::Char('j') => Self::move_sel(&mut self.event, len, 1),
            KeyCode::PageUp => Self::move_sel(&mut self.event, len, -10),
            KeyCode::PageDown => Self::move_sel(&mut self.event, len, 10),
            KeyCode::Home | KeyCode::Char('g') => self.event = 0,
            KeyCode::End | KeyCode::Char('G') => self.event = len.saturating_sub(1),
            KeyCode::Left => self.cycle_filter(false),
            KeyCode::Right | KeyCode::Char('f') => self.cycle_filter(true),
            KeyCode::Char('/') => {
                self.searching = true;
            }
            KeyCode::Enter => {
                if let Some(i) = self.selected_event() {
                    self.modal = Some(Modal::Detail(i.id));
                    self.scroll = 0;
                }
            }
            KeyCode::Esc | KeyCode::Backspace => {
                if self.related.is_some() || !self.search.is_empty() || self.filter.is_some() {
                    self.related = None;
                    self.search.clear();
                    self.filter = None;
                    self.event = 0;
                } else {
                    self.screen = Screen::Overview;
                }
            }
            _ => {}
        }
    }

    fn on_modal_key(&mut self, m: Modal, k: KeyEvent) {
        match m {
            Modal::Detail(id) => match k.code {
                KeyCode::Esc | KeyCode::Enter | KeyCode::Char('q') | KeyCode::Backspace => {
                    self.modal = None;
                    self.scroll = 0;
                }
                KeyCode::Up | KeyCode::Char('k') => self.scroll = self.scroll.saturating_sub(1),
                KeyCode::Down | KeyCode::Char('j') => self.scroll = self.scroll.saturating_add(1),
                KeyCode::PageUp => self.scroll = self.scroll.saturating_sub(10),
                KeyCode::PageDown | KeyCode::Char(' ') => self.scroll = self.scroll.saturating_add(10),
                KeyCode::Home => self.scroll = 0,
                KeyCode::Left | KeyCode::Right => {
                    let vis: Vec<usize> = self.visible().iter().map(|i| i.id).collect();
                    if let Some(pos) = vis.iter().position(|v| *v == id) {
                        let next = if k.code == KeyCode::Left { pos.checked_sub(1) } else { Some(pos + 1).filter(|p| *p < vis.len()) };
                        if let Some(n) = next {
                            self.event = n;
                            self.modal = Some(Modal::Detail(vis[n]));
                            self.scroll = 0;
                        }
                    }
                }
                KeyCode::Char('c') | KeyCode::Char('C') => self.copy(),
                _ => {}
            },
            Modal::Lang(sel) => match k.code {
                KeyCode::Esc | KeyCode::Char('q') => self.modal = None,
                KeyCode::Up | KeyCode::Char('k') => self.modal = Some(Modal::Lang(sel.saturating_sub(1))),
                KeyCode::Down | KeyCode::Char('j') => self.modal = Some(Modal::Lang((sel + 1).min(LANGS.len() - 1))),
                KeyCode::Enter | KeyCode::Char(' ') => {
                    self.i18n.current = sel;
                    if let Some((_, ids)) = self.related.take() {
                        // Re-translate the finding title shown in the filter chip.
                        if let Some(f) = self.analysis.findings.iter().find(|f| f.related == ids) {
                            self.related = Some((self.i18n.msg(&f.title), ids));
                        }
                    }
                    self.modal = None;
                    // A toast in the old language would linger; confirm in the new one.
                    self.notify(format!("{}: {}", self.i18n.t("ui.language"), self.i18n.native()));
                }
                _ => {}
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::KeyEventKind;

    fn key(c: KeyCode) -> KeyEvent {
        KeyEvent { code: c, modifiers: KeyModifiers::NONE, kind: KeyEventKind::Press, state: crossterm::event::KeyEventState::NONE }
    }

    fn demo_app() -> App {
        App::new(I18n::new("en"), crate::demo::collect(Local::now()), 30, Options { ascii: false, color: true })
    }

    #[test]
    fn navigation_flow() {
        let mut app = demo_app();
        assert_eq!(app.screen, Screen::Overview);
        app.on_key(key(KeyCode::Down));
        assert_eq!(app.finding, 1);
        app.on_key(key(KeyCode::Up));
        app.on_key(key(KeyCode::Up));
        assert_eq!(app.finding, 0);
        // Enter on a finding opens its related events.
        app.on_key(key(KeyCode::Enter));
        assert_eq!(app.screen, Screen::Events);
        let n = app.visible().len();
        assert_eq!(n, app.analysis.findings[0].related.len());
        app.on_key(key(KeyCode::Enter));
        assert!(matches!(app.modal, Some(Modal::Detail(_))));
        app.on_key(key(KeyCode::Right));
        app.on_key(key(KeyCode::Esc));
        assert!(app.modal.is_none());
        // Esc clears the finding filter, a second Esc goes back.
        app.on_key(key(KeyCode::Esc));
        assert!(app.related.is_none());
        assert_eq!(app.visible().len(), app.analysis.incidents.len());
        app.on_key(key(KeyCode::Esc));
        assert_eq!(app.screen, Screen::Overview);
    }

    #[test]
    fn filters_search_period_language() {
        let mut app = demo_app();
        app.on_key(key(KeyCode::Char('2')));
        app.on_key(key(KeyCode::Right));
        assert_eq!(app.filter, Some(KindTag::Bsod));
        assert!(app.visible().iter().all(|i| i.kind.tag() == KindTag::Bsod));
        app.on_key(key(KeyCode::Left));
        assert_eq!(app.filter, None);
        app.on_key(key(KeyCode::Char('/')));
        for c in "starharbor".chars() {
            app.on_key(key(KeyCode::Char(c)));
        }
        app.on_key(key(KeyCode::Enter));
        assert!(!app.searching);
        assert_eq!(app.visible().len(), 4);
        let before = app.analysis.incidents.len();
        app.on_key(key(KeyCode::Char('p'))); // 30 -> 90 days
        assert_eq!(PERIODS[app.period], 90);
        assert!(app.analysis.incidents.len() > before);
        app.on_key(key(KeyCode::Char('l')));
        app.on_key(key(KeyCode::Down));
        app.on_key(key(KeyCode::Enter));
        assert_eq!(app.i18n.code(), "tr");
        app.on_key(key(KeyCode::Char('q')));
        assert!(app.quit);
    }
}

//! WhyCrash: finds out why your Windows PC crashed, in plain language.

mod analyze;
mod app;
mod classify;
mod collect;
mod demo;
mod dump;
mod i18n;
mod knowledge;
mod model;
mod parse;
mod report;
mod ui;

use clap::{Parser, Subcommand};
use crossterm::event::{self, Event, KeyEventKind};
use std::io::Write;
use std::sync::mpsc;
use std::time::Duration;

#[derive(Parser)]
#[command(name = "whycrash", version, about = "Find out why your Windows PC crashed: blue screens, sudden shutdowns, freezes and app crashes, explained in plain language.")]
struct Cli {
    /// Interface language (en, tr, de, es, fr, pt, ru, zh). Default: system language.
    #[arg(long, short, global = true)]
    lang: Option<String>,
    /// How many days to look back (7, 30, 90 or 365).
    #[arg(long, short, default_value_t = 30, global = true)]
    days: u32,
    /// Use built-in sample data instead of this PC's logs.
    #[arg(long, global = true)]
    demo: bool,
    /// Draw with plain ASCII characters (for old consoles and fonts).
    #[arg(long, global = true)]
    ascii: bool,
    /// Turn colors off (also honours the NO_COLOR environment variable).
    #[arg(long, global = true)]
    no_color: bool,
    #[command(subcommand)]
    cmd: Option<Cmd>,
}

#[derive(Subcommand)]
enum Cmd {
    /// Print a report instead of opening the interactive view.
    Report {
        /// Output JSON for scripts and support tools.
        #[arg(long)]
        json: bool,
        /// Write to a file instead of the console.
        #[arg(long, short)]
        out: Option<std::path::PathBuf>,
    },
    /// List the available languages.
    Langs,
}

fn load(demo: bool) -> Result<model::Collected, String> {
    if demo {
        return Ok(demo::collect(chrono::Local::now()));
    }
    collect::collect()
}

fn main() {
    let cli = Cli::parse();
    let mut i18n = i18n::I18n::new(&cli.lang.clone().unwrap_or_else(i18n::detect));
    if let Some(l) = &cli.lang
        && !i18n.set(l) {
            eprintln!("Unknown language '{l}'. Available: {}", i18n::LANGS.iter().map(|l| l.code).collect::<Vec<_>>().join(", "));
            std::process::exit(2);
        }
    // Outside Windows there are no event logs to read: show the demo.
    let demo = cli.demo || !cfg!(windows);
    if !cli.demo && demo && !matches!(cli.cmd, Some(Cmd::Langs)) {
        eprintln!("{}", i18n.t("ui.not_windows"));
    }

    match cli.cmd {
        Some(Cmd::Langs) => {
            for l in i18n::LANGS {
                println!("{}  {}", l.code, l.native);
            }
        }
        Some(Cmd::Report { json, out }) => {
            let data = match load(demo) {
                Ok(d) => d,
                Err(e) => {
                    eprintln!("{}: {e}", i18n.t("ui.read_error"));
                    std::process::exit(1);
                }
            };
            for n in &data.notes {
                eprintln!("note: {}", n.strip_prefix('!').map(str::to_string).unwrap_or_else(|| i18n.t(n)));
            }
            let incidents = classify::classify(&data.events, &data.dumps);
            let a = analyze::analyze(&incidents, cli.days.clamp(1, collect::MAX_DAYS), chrono::Local::now());
            let text = if json {
                serde_json::to_string_pretty(&report::json(&a, &data.system, &i18n)).unwrap()
            } else {
                report::text(&a, &data.system, &i18n)
            };
            match out {
                Some(p) => {
                    if let Err(e) = std::fs::write(&p, text) {
                        eprintln!("{}: {e}", p.display());
                        std::process::exit(1);
                    }
                }
                None => {
                    let mut stdout = std::io::stdout().lock();
                    let _ = stdout.write_all(text.as_bytes());
                }
            }
        }
        None => {
            let color = !cli.no_color && std::env::var_os("NO_COLOR").is_none();
            if let Err(e) = run_tui(i18n, demo, cli.days, cli.ascii, color) {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
    }
}

fn run_tui(i18n: i18n::I18n, demo: bool, days: u32, ascii: bool, color: bool) -> std::io::Result<()> {
    let mut terminal = ratatui::init();
    let theme = ui::Theme { color, ascii };
    let mut i18n = i18n;

    let result = (|| -> std::io::Result<()> {
        let mut first = true;
        let mut app: Option<app::App> = None;
        loop {
            // Read the logs in the background while the splash spins.
            let (tx, rx) = mpsc::channel();
            std::thread::spawn(move || {
                let _ = tx.send(load(demo));
            });
            let mut tick = 0usize;
            let data = loop {
                if let Ok(d) = rx.try_recv() {
                    break d;
                }
                terminal.draw(|f| ui::draw_splash(f, &theme, &i18n, tick))?;
                tick += 1;
                if event::poll(Duration::from_millis(80))?
                    && let Event::Key(k) = event::read()?
                        && k.kind == KeyEventKind::Press && matches!(k.code, event::KeyCode::Char('q') | event::KeyCode::Esc) {
                            return Ok(());
                        }
            };
            let data = match data {
                Ok(d) => d,
                Err(e) => {
                    ratatui::restore();
                    eprintln!("{}: {e}", i18n.t("ui.read_error"));
                    eprintln!("{}", i18n.t("ui.try_demo"));
                    std::process::exit(1);
                }
            };
            let mut a = match app.take() {
                Some(old) if !first => {
                    let mut a = app::App::new(old.i18n, data, app::PERIODS[old.period], app::Options { ascii, color });
                    a.screen = old.screen;
                    a.notify(a.i18n.t("toast.reloaded"));
                    a
                }
                _ => app::App::new(i18n, data, days, app::Options { ascii, color }),
            };
            first = false;
            loop {
                terminal.draw(|f| ui::draw(f, &a))?;
                if event::poll(Duration::from_millis(250))? {
                    match event::read()? {
                        // Windows reports both press and release: act on press only.
                        Event::Key(k) if k.kind != KeyEventKind::Release => a.on_key(k),
                        _ => {}
                    }
                }
                if a.quit {
                    return Ok(());
                }
                if a.reload {
                    a.reload = false;
                    break;
                }
            }
            // Keep the language for the splash while reloading.
            i18n = i18n::I18n::new(a.i18n.code());
            app = Some(a);
        }
    })();
    ratatui::restore();
    result
}

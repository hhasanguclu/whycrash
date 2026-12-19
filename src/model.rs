//! Core data types shared by the collector, the analyzer and the UI.

use chrono::{DateTime, Local};
use serde::Serialize;

/// One event-log record, reduced to the fields WhyCrash needs.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RawEvent {
    pub provider: String,
    pub event_id: u32,
    pub channel: String,
    pub computer: String,
    pub time: Option<DateTime<Local>>,
    /// `(Name attribute or element name, value)` in document order.
    pub data: Vec<(Option<String>, String)>,
}

impl RawEvent {
    /// Value of a named data field (case-insensitive).
    pub fn named(&self, name: &str) -> Option<&str> {
        self.data
            .iter()
            .find(|(n, _)| n.as_deref().is_some_and(|n| n.eq_ignore_ascii_case(name)))
            .map(|(_, v)| v.as_str())
    }

    /// Value by position, ignoring names.
    pub fn nth(&self, i: usize) -> Option<&str> {
        self.data.get(i).map(|(_, v)| v.as_str())
    }

    /// Named field, or the positional fallback used by older Windows builds.
    pub fn field(&self, name: &str, pos: usize) -> Option<&str> {
        self.named(name)
            .or_else(|| {
                if self.data.iter().all(|(n, _)| n.is_none()) {
                    self.nth(pos)
                } else {
                    None
                }
            })
            .map(str::trim)
            .filter(|s| !s.is_empty())
    }
}

/// A minidump file found on disk.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DumpInfo {
    pub path: String,
    pub size: u64,
    #[serde(skip)]
    pub modified: Option<DateTime<Local>>,
    pub bugcheck: Option<u32>,
    pub params: [u64; 4],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Info,
    Warning,
    Critical,
}

/// Broad cause family. Each one has its own set of repair steps.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Category {
    Gpu,
    Driver,
    Memory,
    Disk,
    Hardware,
    Power,
    System,
    App,
    Unknown,
}

impl Category {
    pub fn key(self) -> &'static str {
        match self {
            Category::Gpu => "gpu",
            Category::Driver => "driver",
            Category::Memory => "memory",
            Category::Disk => "disk",
            Category::Hardware => "hardware",
            Category::Power => "power",
            Category::System => "system",
            Category::App => "app",
            Category::Unknown => "unknown",
        }
    }
}

/// The kind of problem, used for filters and summary tiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum KindTag {
    Bsod,
    Shutdown,
    GpuReset,
    Hardware,
    Disk,
    AppCrash,
    AppHang,
}

impl KindTag {
    pub const ALL: [KindTag; 7] = [
        KindTag::Bsod,
        KindTag::Shutdown,
        KindTag::GpuReset,
        KindTag::Hardware,
        KindTag::Disk,
        KindTag::AppCrash,
        KindTag::AppHang,
    ];

    pub fn key(self) -> &'static str {
        match self {
            KindTag::Bsod => "bsod",
            KindTag::Shutdown => "shutdown",
            KindTag::GpuReset => "gpu_reset",
            KindTag::Hardware => "hardware",
            KindTag::Disk => "disk",
            KindTag::AppCrash => "app_crash",
            KindTag::AppHang => "app_hang",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Kind {
    /// Blue screen (bug check).
    Bsod {
        code: u32,
        params: [u64; 4],
        dump: Option<String>,
    },
    /// The PC turned off without a clean shutdown (Kernel-Power 41).
    Shutdown {
        /// The power button was held down: the PC was most likely frozen.
        forced: bool,
        sleeping: bool,
    },
    /// The display driver stopped responding and was restarted (TDR).
    GpuReset { driver: String },
    /// WHEA hardware error.
    Hardware {
        fatal: bool,
        /// `cpu`, `memory`, `pcie` or `unknown` (a locale key suffix).
        component: String,
        /// Device or CPU core, when the event names one.
        detail: String,
    },
    /// Disk or file-system error.
    Disk { device: String, event_id: u32 },
    AppCrash {
        app: String,
        version: String,
        module: String,
        exception: Option<u32>,
        path: String,
        dotnet: Option<String>,
    },
    AppHang { app: String, version: String },
}

impl Kind {
    pub fn tag(&self) -> KindTag {
        match self {
            Kind::Bsod { .. } => KindTag::Bsod,
            Kind::Shutdown { .. } => KindTag::Shutdown,
            Kind::GpuReset { .. } => KindTag::GpuReset,
            Kind::Hardware { .. } => KindTag::Hardware,
            Kind::Disk { .. } => KindTag::Disk,
            Kind::AppCrash { .. } => KindTag::AppCrash,
            Kind::AppHang { .. } => KindTag::AppHang,
        }
    }

    pub fn severity(&self) -> Severity {
        match self {
            Kind::Bsod { .. } | Kind::Shutdown { .. } => Severity::Critical,
            Kind::Hardware { fatal: true, .. } => Severity::Critical,
            Kind::Disk { event_id: 7 | 51 | 55, .. } => Severity::Critical,
            Kind::AppHang { .. } => Severity::Info,
            _ => Severity::Warning,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Incident {
    pub id: usize,
    #[serde(skip)]
    pub time: DateTime<Local>,
    pub kind: Kind,
    /// Provider and event id, e.g. `Microsoft-Windows-Kernel-Power/41`.
    pub source: String,
}

/// System facts shown in the header and the report.
#[derive(Debug, Clone, Default, Serialize)]
pub struct SystemInfo {
    pub computer: String,
    pub os: String,
    pub demo: bool,
}

/// Everything the collector produced.
#[derive(Debug, Clone, Default)]
pub struct Collected {
    pub events: Vec<RawEvent>,
    pub dumps: Vec<DumpInfo>,
    pub system: SystemInfo,
    /// Non-fatal problems (e.g. "minidump folder needs admin rights").
    pub notes: Vec<String>,
}

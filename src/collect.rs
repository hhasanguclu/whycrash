//! Reads the real Windows event logs and crash dump files.

use crate::model::Collected;

/// How far back the collector reads. The UI filters this in memory, so the
/// period can change without reading the logs again.
pub const MAX_DAYS: u32 = 365;

#[cfg(windows)]
pub fn collect() -> Result<Collected, String> {
    win::collect()
}

#[cfg(not(windows))]
pub fn collect() -> Result<Collected, String> {
    Err("not-windows".into())
}

#[cfg(windows)]
mod win {
    use super::MAX_DAYS;
    use crate::dump::parse_header;
    use crate::model::{Collected, DumpInfo, SystemInfo};
    use crate::parse::parse_events;
    use chrono::{DateTime, Local};
    use std::io::Read;
    use windows::Win32::System::EventLog::*;
    use windows::core::HSTRING;

    const MAX_PER_CHANNEL: usize = 4000;

    struct Handle(EVT_HANDLE);
    impl Drop for Handle {
        fn drop(&mut self) {
            unsafe {
                let _ = EvtClose(self.0);
            }
        }
    }

    fn render(ev: EVT_HANDLE, buf: &mut Vec<u16>) -> Option<String> {
        let mut used = 0u32;
        let mut count = 0u32;
        unsafe {
            let size = (buf.len() * 2) as u32;
            if EvtRender(None, ev, EvtRenderEventXml.0, size, Some(buf.as_mut_ptr().cast()), &mut used, &mut count).is_err() {
                // Buffer too small: grow to the size Windows asked for and retry.
                if (used as usize) <= buf.len() * 2 {
                    return None;
                }
                buf.resize(used as usize / 2 + 1, 0);
                let size = (buf.len() * 2) as u32;
                EvtRender(None, ev, EvtRenderEventXml.0, size, Some(buf.as_mut_ptr().cast()), &mut used, &mut count).ok()?;
            }
        }
        let n = (used as usize / 2).min(buf.len());
        let s = String::from_utf16_lossy(&buf[..n]);
        Some(s.trim_end_matches('\0').to_string())
    }

    fn query(channel: &str, xpath: &str) -> Result<String, String> {
        let flags = EvtQueryChannelPath.0 | EvtQueryReverseDirection.0;
        let h = unsafe { EvtQuery(None, &HSTRING::from(channel), &HSTRING::from(xpath), flags) }
            .map_err(|e| format!("{channel}: {e}"))?;
        let h = Handle(h);
        let mut xml = String::new();
        let mut buf = vec![0u16; 16 * 1024];
        let mut total = 0usize;
        'outer: loop {
            let mut events = [0isize; 64];
            let mut returned = 0u32;
            if unsafe { EvtNext(h.0, &mut events, 2000, 0, &mut returned) }.is_err() {
                break; // ERROR_NO_MORE_ITEMS or timeout
            }
            for raw in &events[..returned as usize] {
                let ev = Handle(EVT_HANDLE(*raw));
                if let Some(s) = render(ev.0, &mut buf) {
                    xml.push_str(&s);
                    xml.push('\n');
                }
                total += 1;
                if total >= MAX_PER_CHANNEL {
                    break 'outer;
                }
            }
        }
        Ok(xml)
    }

    fn system_info() -> SystemInfo {
        let computer = std::env::var("COMPUTERNAME").unwrap_or_default();
        let mut os = String::from("Windows");
        if let Ok(k) = winreg::RegKey::predef(winreg::enums::HKEY_LOCAL_MACHINE)
            .open_subkey("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion")
        {
            let get = |n: &str| k.get_value::<String, _>(n).unwrap_or_default();
            let build = get("CurrentBuild");
            let mut name = get("ProductName");
            // Windows 11 still reports "Windows 10" here.
            if build.parse::<u32>().unwrap_or(0) >= 22000 {
                name = name.replace("Windows 10", "Windows 11");
            }
            let display = get("DisplayVersion");
            os = format!("{name} {display} ({build})").split_whitespace().collect::<Vec<_>>().join(" ");
        }
        SystemInfo { computer, os, demo: false }
    }

    fn dumps(notes: &mut Vec<String>) -> Vec<DumpInfo> {
        let root = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into());
        let mut files = Vec::new();
        match std::fs::read_dir(format!("{root}\\Minidump")) {
            Ok(rd) => files.extend(rd.flatten().map(|e| e.path())),
            Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => notes.push("note.dump_admin".into()),
            Err(_) => {}
        }
        files.push(format!("{root}\\MEMORY.DMP").into());
        let mut out = Vec::new();
        let mut denied = false;
        for path in files {
            let Ok(meta) = std::fs::metadata(&path) else { continue };
            if !meta.is_file() {
                continue;
            }
            let modified: Option<DateTime<Local>> = meta.modified().ok().map(DateTime::from);
            let mut header = [0u8; 0x60];
            let parsed = match std::fs::File::open(&path) {
                Ok(mut f) => f.read_exact(&mut header).ok().and_then(|_| parse_header(&header)),
                Err(_) => {
                    denied = true;
                    None
                }
            };
            out.push(DumpInfo {
                path: path.display().to_string(),
                size: meta.len(),
                modified,
                bugcheck: parsed.map(|p| p.0),
                params: parsed.map(|p| p.1).unwrap_or_default(),
            });
        }
        if denied && !notes.iter().any(|n| n == "note.dump_admin") {
            notes.push("note.dump_admin".into());
        }
        out
    }

    pub fn collect() -> Result<Collected, String> {
        let ms = MAX_DAYS as u64 * 86_400_000;
        let time = format!("TimeCreated[timediff(@SystemTime) <= {ms}]");
        let sys_ids = [41, 1001, 4101, 1, 7, 17, 18, 19, 20, 47, 51, 55, 153]
            .iter()
            .map(|i| format!("EventID={i}"))
            .collect::<Vec<_>>()
            .join(" or ");
        let app_ids = "EventID=1000 or EventID=1002 or EventID=1026";
        let mut notes = Vec::new();
        let mut xml = String::new();
        let mut ok = 0;
        for (channel, ids) in [("System", sys_ids.as_str()), ("Application", app_ids)] {
            match query(channel, &format!("*[System[({ids}) and {time}]]")) {
                Ok(s) => {
                    xml.push_str(&s);
                    ok += 1;
                }
                Err(e) => notes.push(format!("!{e}")),
            }
        }
        if ok == 0 {
            return Err(notes.join("; "));
        }
        let dumps = dumps(&mut notes);
        Ok(Collected { events: parse_events(&xml), dumps, system: system_info(), notes })
    }
}

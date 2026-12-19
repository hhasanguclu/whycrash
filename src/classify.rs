//! Turns raw event-log records and dump files into incidents.

use crate::knowledge::{normalize_bugcheck, parse_code, parse_u64};
use crate::model::{DumpInfo, Incident, Kind, RawEvent};
use chrono::{DateTime, Duration, Local};

fn provider_is(ev: &RawEvent, names: &[&str]) -> bool {
    names.iter().any(|n| ev.provider.eq_ignore_ascii_case(n))
}

/// `0x00000116 (0xffffa001, 0xfffff802, 0x0, 0x0)` -> code and parameters.
pub fn parse_bugcheck_text(s: &str) -> Option<(u32, [u64; 4])> {
    let s = s.trim();
    let (code, rest) = match s.find('(') {
        Some(i) => (&s[..i], &s[i + 1..]),
        None => (s, ""),
    };
    let code = parse_code(code.trim().trim_end_matches(','), true)?;
    let mut params = [0u64; 4];
    for (i, p) in rest.trim_end_matches(')').split(',').take(4).enumerate() {
        params[i] = parse_u64(p);
    }
    Some((code, params))
}

fn classify_one(ev: &RawEvent) -> Option<Kind> {
    let id = ev.event_id;
    if id == 1001 && provider_is(ev, &["Microsoft-Windows-WER-SystemErrorReporting", "BugCheck"]) {
        let text = ev.field("param1", 0)?;
        let (code, params) = parse_bugcheck_text(text)?;
        let dump = ev.field("param2", 1).map(str::to_string);
        return Some(Kind::Bsod { code: normalize_bugcheck(code), params, dump });
    }
    if id == 41 && provider_is(ev, &["Microsoft-Windows-Kernel-Power"]) {
        let code = ev.named("BugcheckCode").and_then(|c| parse_code(c, false)).unwrap_or(0);
        if code != 0 {
            let mut params = [0u64; 4];
            for (i, p) in params.iter_mut().enumerate() {
                *p = ev.named(&format!("BugcheckParameter{}", i + 1)).map(parse_u64).unwrap_or(0);
            }
            return Some(Kind::Bsod { code: normalize_bugcheck(code), params, dump: None });
        }
        let nonzero = |name: &str| ev.named(name).map(|v| parse_u64(v) != 0).unwrap_or(false);
        return Some(Kind::Shutdown {
            forced: nonzero("PowerButtonTimestamp"),
            sleeping: nonzero("SleepInProgress"),
        });
    }
    if id == 4101 && provider_is(ev, &["Display"]) {
        let driver = ev.field("Driver", 0).unwrap_or("").to_string();
        return Some(Kind::GpuReset { driver });
    }
    if provider_is(ev, &["Microsoft-Windows-WHEA-Logger"]) {
        let fatal = matches!(id, 1 | 18 | 20);
        let component = match id {
            17 => "pcie",
            47 => "memory",
            18 | 19 => "cpu",
            _ => {
                let t = ev.named("ErrorType").unwrap_or("").to_ascii_lowercase();
                if t.contains("memory") { "memory" } else if t.contains("pci") { "pcie" } else if t.contains("cache") || t.contains("bus") { "cpu" } else { "unknown" }
            }
        };
        let detail = ev
            .named("DeviceName")
            .map(str::to_string)
            .or_else(|| ev.named("ApicId").map(|a| format!("APIC {a}")))
            .unwrap_or_default();
        return Some(Kind::Hardware { fatal, component: component.to_string(), detail });
    }
    if provider_is(ev, &["disk"]) && matches!(id, 7 | 51 | 153) {
        let device = ev.field("DeviceName", 0).unwrap_or("").to_string();
        return Some(Kind::Disk { device, event_id: id });
    }
    if provider_is(ev, &["Ntfs", "Microsoft-Windows-Ntfs"]) && id == 55 {
        let device = ev.named("DriveName").or_else(|| ev.nth(0)).unwrap_or("").to_string();
        return Some(Kind::Disk { device, event_id: id });
    }
    if id == 1000 && provider_is(ev, &["Application Error"]) {
        let app = ev.field("AppName", 0)?.to_string();
        return Some(Kind::AppCrash {
            version: ev.field("AppVersion", 1).unwrap_or("").to_string(),
            module: ev.field("ModuleName", 3).unwrap_or("").to_string(),
            exception: ev.field("ExceptionCode", 6).and_then(|c| parse_code(c, true)),
            path: ev.field("AppPath", 10).unwrap_or("").to_string(),
            app,
            dotnet: None,
        });
    }
    if id == 1002 && provider_is(ev, &["Application Hang"]) {
        return Some(Kind::AppHang {
            app: ev.field("AppName", 0)?.to_string(),
            version: ev.field("AppVersion", 1).unwrap_or("").to_string(),
        });
    }
    if id == 1026 && provider_is(ev, &[".NET Runtime"]) {
        let text = ev.nth(0)?;
        let line = |prefix: &str| {
            text.lines()
                .find_map(|l| l.trim().strip_prefix(prefix).map(|v| v.trim().to_string()))
        };
        let app = line("Application:")?;
        let exc = line("Exception Info:").map(|e| e.split([':', ' ']).next().unwrap_or("").to_string());
        return Some(Kind::AppCrash {
            app,
            version: String::new(),
            module: "clr.dll".into(),
            exception: Some(0xE0434352),
            path: String::new(),
            dotnet: exc.filter(|e| !e.is_empty()),
        });
    }
    None
}

fn near(a: DateTime<Local>, b: DateTime<Local>, minutes: i64) -> bool {
    (a - b).abs() <= Duration::minutes(minutes)
}

/// Build the incident list (newest first) from events and dumps.
pub fn classify(events: &[RawEvent], dumps: &[DumpInfo]) -> Vec<Incident> {
    let mut list: Vec<Incident> = Vec::new();
    let mut sorted: Vec<&RawEvent> = events.iter().filter(|e| e.time.is_some()).collect();
    sorted.sort_by_key(|e| e.time);

    for ev in sorted {
        let Some(kind) = classify_one(ev) else { continue };
        let time = ev.time.unwrap();
        let source = format!("{}/{}", ev.provider, ev.event_id);

        // Merge duplicates that Windows writes for the same crash.
        match &kind {
            Kind::Bsod { code, params, dump } => {
                // Kernel-Power 41 and WER 1001 both describe one blue screen.
                if let Some(prev) = list.iter_mut().rev().find(|i| {
                    near(i.time, time, 20)
                        && matches!(&i.kind, Kind::Bsod { code: c, .. } if c == code)
                }) {
                    if let Kind::Bsod { dump: d, params: p, .. } = &mut prev.kind {
                        if d.is_none() {
                            d.clone_from(dump);
                        }
                        if p.iter().all(|v| *v == 0) {
                            *p = *params;
                        }
                    }
                    continue;
                }
            }
            Kind::AppCrash { app, dotnet: Some(exc), .. } => {
                if let Some(prev) = list.iter_mut().rev().find(|i| {
                    near(i.time, time, 2)
                        && matches!(&i.kind, Kind::AppCrash { app: a, .. } if a.eq_ignore_ascii_case(app))
                }) {
                    if let Kind::AppCrash { dotnet, .. } = &mut prev.kind {
                        *dotnet = Some(exc.clone());
                    }
                    continue;
                }
            }
            Kind::AppCrash { app, dotnet: None, .. } => {
                // A .NET 1026 written just before the 1000 record.
                if let Some(prev) = list.iter_mut().rev().find(|i| {
                    near(i.time, time, 2)
                        && matches!(&i.kind, Kind::AppCrash { app: a, path, .. } if a.eq_ignore_ascii_case(app) && path.is_empty())
                }) {
                    let dotnet = match &prev.kind {
                        Kind::AppCrash { dotnet, .. } => dotnet.clone(),
                        _ => None,
                    };
                    prev.kind = kind.clone();
                    if let Kind::AppCrash { dotnet: d, .. } = &mut prev.kind {
                        *d = dotnet;
                    }
                    continue;
                }
            }
            _ => {}
        }
        list.push(Incident { id: 0, time, kind, source });
    }

    // Attach dump files to blue screens, or add blue screens that only a dump remembers.
    for dump in dumps {
        let already = list.iter().any(|i| {
            matches!(&i.kind, Kind::Bsod { dump: Some(d), .. } if d.eq_ignore_ascii_case(&dump.path))
        });
        if already {
            continue;
        }
        let Some(code) = dump.bugcheck.map(normalize_bugcheck) else { continue };
        let Some(mtime) = dump.modified else { continue };
        if let Some(inc) = list.iter_mut().find(|i| {
            near(i.time, mtime, 120)
                && matches!(&i.kind, Kind::Bsod { code: c, dump: None, .. } if *c == code)
        }) {
            if let Kind::Bsod { dump: d, .. } = &mut inc.kind {
                *d = Some(dump.path.clone());
            }
            continue;
        }
        list.push(Incident {
            id: 0,
            time: mtime,
            kind: Kind::Bsod { code, params: dump.params, dump: Some(dump.path.clone()) },
            source: "Minidump".into(),
        });
    }

    list.sort_by_key(|i| std::cmp::Reverse(i.time));
    for (i, inc) in list.iter_mut().enumerate() {
        inc.id = i;
    }
    list
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse::parse_events;

    fn ev(provider: &str, id: u32, time: &str, data: &[(&str, &str)]) -> RawEvent {
        RawEvent {
            provider: provider.into(),
            event_id: id,
            time: crate::parse::parse_time(time),
            data: data
                .iter()
                .map(|(n, v)| (if n.is_empty() { None } else { Some(n.to_string()) }, v.to_string()))
                .collect(),
            ..Default::default()
        }
    }

    #[test]
    fn bugcheck_text() {
        let (c, p) = parse_bugcheck_text("0x00000116 (0xffffa50b2c2e4010, 0xfffff8047a3a1234, 0x0000000000000000, 0x000000000000000d)").unwrap();
        assert_eq!(c, 0x116);
        assert_eq!(p[0], 0xffffa50b2c2e4010);
        assert_eq!(p[3], 0xd);
        assert_eq!(parse_bugcheck_text("0x0000001e").unwrap().0, 0x1e);
    }

    #[test]
    fn merges_kernel_power_and_wer_for_one_bsod() {
        let events = vec![
            ev("Microsoft-Windows-Kernel-Power", 41, "2024-12-18T19:42:00Z", &[("BugcheckCode", "278"), ("BugcheckParameter1", "0xffffa50b2c2e4010"), ("PowerButtonTimestamp", "0")]),
            ev("Microsoft-Windows-WER-SystemErrorReporting", 1001, "2024-12-18T19:43:10Z", &[("param1", "0x00000116 (0xffffa50b2c2e4010, 0x1, 0x0, 0xd)"), ("param2", "C:\\Windows\\Minidump\\121824-9000-01.dmp")]),
        ];
        let list = classify(&events, &[]);
        assert_eq!(list.len(), 1);
        match &list[0].kind {
            Kind::Bsod { code, dump, .. } => {
                assert_eq!(*code, 0x116);
                assert_eq!(dump.as_deref(), Some("C:\\Windows\\Minidump\\121824-9000-01.dmp"));
            }
            k => panic!("{k:?}"),
        }
    }

    #[test]
    fn shutdown_variants() {
        let events = vec![
            ev("Microsoft-Windows-Kernel-Power", 41, "2024-12-10T10:00:00Z", &[("BugcheckCode", "0"), ("PowerButtonTimestamp", "133780000000000000"), ("SleepInProgress", "0")]),
            ev("Microsoft-Windows-Kernel-Power", 41, "2024-12-11T10:00:00Z", &[("BugcheckCode", "0"), ("PowerButtonTimestamp", "0"), ("SleepInProgress", "0")]),
        ];
        let list = classify(&events, &[]);
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].kind, Kind::Shutdown { forced: false, sleeping: false });
        assert_eq!(list[1].kind, Kind::Shutdown { forced: true, sleeping: false });
        assert_eq!(list[0].id, 0);
    }

    #[test]
    fn app_crash_positional_and_named() {
        let old = ev("Application Error", 1000, "2024-12-12T10:00:00Z", &[("", "game.exe"), ("", "1.2.3"), ("", "5f0"), ("", "nvwgf2umx.dll"), ("", "31.0"), ("", "x"), ("", "c0000005"), ("", "0x1"), ("", "0x1"), ("", "0x1"), ("", "C:\\Games\\game.exe")]);
        let new = ev("Application Error", 1000, "2024-12-13T10:00:00Z", &[("AppName", "chrome.exe"), ("AppVersion", "131"), ("ModuleName", "ntdll.dll"), ("ExceptionCode", "c0000374")]);
        let list = classify(&[old, new], &[]);
        match &list[1].kind {
            Kind::AppCrash { app, module, exception, path, .. } => {
                assert_eq!(app, "game.exe");
                assert_eq!(module, "nvwgf2umx.dll");
                assert_eq!(*exception, Some(0xC0000005));
                assert_eq!(path, "C:\\Games\\game.exe");
            }
            k => panic!("{k:?}"),
        }
        assert!(matches!(&list[0].kind, Kind::AppCrash { exception: Some(0xC0000374), .. }));
    }

    #[test]
    fn dotnet_merges_into_app_error() {
        let a = ev(".NET Runtime", 1026, "2024-12-12T10:00:00Z", &[("", "Application: tool.exe\nFramework Version: v4.0.30319\nDescription: The process was terminated due to an unhandled exception.\nException Info: System.IO.FileNotFoundException\n   at Foo")]);
        let b = ev("Application Error", 1000, "2024-12-12T10:00:01Z", &[("AppName", "tool.exe"), ("ModuleName", "KERNELBASE.dll"), ("ExceptionCode", "e0434352"), ("AppPath", "C:\\tool.exe")]);
        let list = classify(&[a, b], &[]);
        assert_eq!(list.len(), 1);
        match &list[0].kind {
            Kind::AppCrash { dotnet, module, .. } => {
                assert_eq!(dotnet.as_deref(), Some("System.IO.FileNotFoundException"));
                assert_eq!(module, "KERNELBASE.dll");
            }
            k => panic!("{k:?}"),
        }
    }

    #[test]
    fn dump_without_event_becomes_bsod() {
        let d = DumpInfo {
            path: "C:\\Windows\\Minidump\\a.dmp".into(),
            size: 1,
            modified: crate::parse::parse_time("2024-12-01T08:00:00Z"),
            bugcheck: Some(0x1000007E),
            params: [0; 4],
        };
        let list = classify(&[], &[d]);
        assert!(matches!(list[0].kind, Kind::Bsod { code: 0x7E, .. }));
    }

    #[test]
    fn display_whea_disk() {
        let xml = "<Event><System><Provider Name='Display'/><EventID>4101</EventID><TimeCreated SystemTime='2024-12-01T08:00:00Z'/></System><EventData><Data>nvlddmkm</Data><Data></Data></EventData></Event>\
<Event><System><Provider Name='Microsoft-Windows-WHEA-Logger'/><EventID>19</EventID><TimeCreated SystemTime='2024-12-01T08:01:00Z'/></System><EventData><Data Name='ErrorSource'>1</Data><Data Name='ApicId'>4</Data></EventData></Event>\
<Event><System><Provider Name='disk'/><EventID>7</EventID><TimeCreated SystemTime='2024-12-01T08:02:00Z'/></System><EventData><Data>\\Device\\Harddisk1\\DR1</Data><Binary>00</Binary></EventData></Event>";
        let list = classify(&parse_events(xml), &[]);
        assert_eq!(list.len(), 3);
        assert_eq!(list[2].kind, Kind::GpuReset { driver: "nvlddmkm".into() });
        assert_eq!(list[1].kind, Kind::Hardware { fatal: false, component: "cpu".into(), detail: "APIC 4".into() });
        assert_eq!(list[0].kind, Kind::Disk { device: "\\Device\\Harddisk1\\DR1".into(), event_id: 7 });
    }
}

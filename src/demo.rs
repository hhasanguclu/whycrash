//! Realistic sample data. It goes through the same XML parser and
//! classifier as real logs, so `--demo` exercises the whole pipeline.

use crate::model::{Collected, DumpInfo, SystemInfo};
use crate::parse::parse_events;
use chrono::{DateTime, Duration, Local, Utc};

fn at(now: DateTime<Local>, days: i64, hours: i64, mins: i64) -> DateTime<Local> {
    now - Duration::days(days) - Duration::hours(hours) - Duration::minutes(mins)
}

fn event(provider: &str, id: u32, channel: &str, t: DateTime<Local>, data: &str) -> String {
    let ts = t.with_timezone(&Utc).format("%Y-%m-%dT%H:%M:%S%.6fZ");
    format!(
        "<Event xmlns='http://schemas.microsoft.com/win/2004/08/events/event'><System><Provider Name='{provider}'/><EventID>{id}</EventID><Level>2</Level><TimeCreated SystemTime='{ts}'/><Channel>{channel}</Channel><Computer>DEMO-PC</Computer></System><EventData>{data}</EventData></Event>\n"
    )
}

fn named(pairs: &[(&str, &str)]) -> String {
    pairs.iter().map(|(n, v)| format!("<Data Name='{n}'>{v}</Data>")).collect()
}

fn unnamed(values: &[&str]) -> String {
    values.iter().map(|v| format!("<Data>{v}</Data>")).collect()
}

fn bsod(xml: &mut String, dumps: &mut Vec<DumpInfo>, t: DateTime<Local>, code: u32, p1: u64, file: Option<&str>) {
    xml.push_str(&event(
        "Microsoft-Windows-Kernel-Power",
        41,
        "System",
        t + Duration::minutes(1),
        &named(&[
            ("BugcheckCode", &code.to_string()),
            ("BugcheckParameter1", &format!("0x{p1:x}")),
            ("BugcheckParameter2", "0xfffff8047a3a1234"),
            ("BugcheckParameter3", "0x0"),
            ("BugcheckParameter4", "0xd"),
            ("SleepInProgress", "0"),
            ("PowerButtonTimestamp", "0"),
        ]),
    ));
    let path = file.map(|f| format!("C:\\Windows\\Minidump\\{f}"));
    xml.push_str(&event(
        "Microsoft-Windows-WER-SystemErrorReporting",
        1001,
        "System",
        t + Duration::minutes(2),
        &named(&[
            ("param1", &format!("0x{code:08x} (0x{p1:016x}, 0xfffff8047a3a1234, 0x0000000000000000, 0x000000000000000d)")),
            ("param2", path.as_deref().unwrap_or("")),
            ("param3", "121824-9000-01"),
        ]),
    ));
    if let Some(path) = path {
        dumps.push(DumpInfo { path, size: 2_457_600, modified: Some(t + Duration::minutes(1)), bugcheck: Some(code), params: [p1, 0, 0, 0xd] });
    }
}

fn app_crash(xml: &mut String, t: DateTime<Local>, app: &str, ver: &str, module: &str, exc: &str, path: &str) {
    xml.push_str(&event(
        "Application Error",
        1000,
        "Application",
        t,
        &named(&[
            ("AppName", app),
            ("AppVersion", ver),
            ("AppTimeStamp", "6740f1a2"),
            ("ModuleName", module),
            ("ModuleVersion", "10.0.26100.2454"),
            ("ModuleTimeStamp", "a1b2c3d4"),
            ("ExceptionCode", exc),
            ("FaultingOffset", "0x00000000000a1b2c"),
            ("ProcessId", "0x2f1c"),
            ("ProcessCreationTime", "0x1db4f00aa11bb22"),
            ("AppPath", path),
            ("ModulePath", module),
        ]),
    ));
}

pub fn collect(now: DateTime<Local>) -> Collected {
    let mut xml = String::new();
    let mut dumps = Vec::new();

    // A graphics driver problem: TDR resets that escalate to blue screens.
    for (d, h) in [(1, 3), (4, 6), (9, 2), (12, 5), (20, 1)] {
        xml.push_str(&event("Display", 4101, "System", at(now, d, h, 30), &unnamed(&["nvlddmkm", ""])));
    }
    bsod(&mut xml, &mut dumps, at(now, 1, 2, 0), 0x116, 0xffffa50b2c2e4010, Some("121824-9000-01.dmp"));
    bsod(&mut xml, &mut dumps, at(now, 6, 4, 10), 0x116, 0xffffa50b2c1f1010, Some("121324-8812-01.dmp"));
    bsod(&mut xml, &mut dumps, at(now, 15, 8, 45), 0x116, 0xffffa50b2bee3010, None);
    // A one-off network driver blue screen.
    bsod(&mut xml, &mut dumps, at(now, 22, 3, 0), 0xD1, 0x28, Some("112724-7344-01.dmp"));

    // A game crashing inside the NVIDIA user-mode driver.
    for (d, h) in [(0, 5), (3, 1), (7, 9), (11, 3)] {
        app_crash(&mut xml, at(now, d, h, 12), "StarHarbor.exe", "1.4.2.0", "nvwgf2umx.dll", "c0000005", "C:\\Games\\StarHarbor\\StarHarbor.exe");
    }
    // A .NET app failing on a missing file (two records per crash).
    for (d, h) in [(2, 2), (8, 4)] {
        let t = at(now, d, h, 0);
        xml.push_str(&event(".NET Runtime", 1026, "Application", t, &unnamed(&["Application: PhotoMagic.exe\nFramework Version: v4.0.30319\nDescription: The process was terminated due to an unhandled exception.\nException Info: System.IO.FileNotFoundException\n   at PhotoMagic.Library.Load()"])));
        app_crash(&mut xml, t + Duration::seconds(1), "PhotoMagic.exe", "3.2.0.0", "KERNELBASE.dll", "e0434352", "C:\\Program Files\\PhotoMagic\\PhotoMagic.exe");
    }
    // Old Windows 10 style record with unnamed fields.
    xml.push_str(&event("Application Error", 1000, "Application", at(now, 5, 7, 0), &unnamed(&["chrome.exe", "131.0.6778.86", "6740f1a2", "ntdll.dll", "10.0.26100.2454", "a1b2c3d4", "c0000374", "0x0000000000106a59", "0x3a10", "0x1db4f00aa11bb22", "C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe", "C:\\WINDOWS\\SYSTEM32\\ntdll.dll"])));

    // Explorer freezing.
    for (d, h) in [(2, 6), (10, 1), (13, 8)] {
        xml.push_str(&event("Application Hang", 1002, "Application", at(now, d, h, 40), &unnamed(&["explorer.exe", "10.0.26100.2454", "1a2c", "01db4f00aa11bb22", "4294967295", "C:\\Windows\\explorer.exe"])));
    }

    // Frozen PC switched off with the power button, and one real power cut.
    for (d, h, button) in [(5, 3, "133788123450000000"), (17, 0, "133781123450000000"), (25, 6, "0")] {
        xml.push_str(&event("Microsoft-Windows-Kernel-Power", 41, "System", at(now, d, h, 5), &named(&[("BugcheckCode", "0"), ("BugcheckParameter1", "0x0"), ("SleepInProgress", "0"), ("PowerButtonTimestamp", button)])));
    }

    // Corrected CPU errors and a disk that needed retries.
    for d in [3, 14] {
        xml.push_str(&event("Microsoft-Windows-WHEA-Logger", 19, "System", at(now, d, 2, 0), &named(&[("ErrorSource", "1"), ("ApicId", "6"), ("MCABank", "2"), ("ErrorType", "Cache Hierarchy Error")])));
    }
    for d in [8, 19] {
        xml.push_str(&event("disk", 153, "System", at(now, d, 1, 0), &unnamed(&["\\Device\\Harddisk1\\DR1", "0x1d4c0"])));
    }

    // Older history, visible with the 90 and 365 day views.
    bsod(&mut xml, &mut dumps, at(now, 64, 2, 0), 0x1A, 0x41792, Some("101524-6022-01.dmp"));
    app_crash(&mut xml, at(now, 45, 3, 0), "StarHarbor.exe", "1.3.9.0", "nvwgf2umx.dll", "c0000005", "C:\\Games\\StarHarbor\\StarHarbor.exe");
    app_crash(&mut xml, at(now, 130, 3, 0), "OldTool.exe", "0.9", "MSVCP140.dll", "c0000409", "C:\\Tools\\OldTool.exe");

    // A dump whose event log entry is gone (log was cleared).
    dumps.push(DumpInfo { path: "C:\\Windows\\Minidump\\080224-5110-01.dmp".into(), size: 1_843_200, modified: Some(at(now, 140, 0, 0)), bugcheck: Some(0x50), params: [0xfffff80000001000, 0, 0, 2] });

    Collected {
        events: parse_events(&xml),
        dumps,
        system: SystemInfo { computer: "DEMO-PC".into(), os: "Windows 11 Pro 24H2 (26100)".into(), demo: true },
        notes: Vec::new(),
    }
}

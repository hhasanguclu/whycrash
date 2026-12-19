//! Parses event XML as produced by `EvtRender(EvtRenderEventXml)` or
//! `wevtutil qe ... /f:xml`. A string may hold one or many `<Event>` elements.

use crate::model::RawEvent;
use chrono::{DateTime, Local};
use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};

fn attr(e: &BytesStart, name: &str) -> Option<String> {
    e.attributes().flatten().find_map(|a| {
        if a.key.local_name().as_ref() == name {
            a.normalized_value(quick_xml::XmlVersion::Implicit1_0).ok().map(|v| v.into_owned())
        } else {
            None
        }
    })
}

fn entity(name: &str) -> Option<char> {
    Some(match name {
        "amp" => '&',
        "lt" => '<',
        "gt" => '>',
        "quot" => '"',
        "apos" => '\'',
        _ => return None,
    })
}

pub fn parse_time(s: &str) -> Option<DateTime<Local>> {
    DateTime::parse_from_rfc3339(s.trim())
        .ok()
        .map(|t| t.with_timezone(&Local))
}

#[derive(PartialEq)]
enum Section {
    System,
    Data,
    Other,
}

/// Parse every `<Event>` in `xml`. Malformed events are skipped, never fatal.
pub fn parse_events(xml: &str) -> Vec<RawEvent> {
    let mut reader = Reader::from_str(xml);
    let mut out = Vec::new();
    let mut cur: Option<RawEvent> = None;
    let mut section = Section::Other;
    // Element stack inside the current event (local names).
    let mut stack: Vec<String> = Vec::new();
    let mut text = String::new();
    let mut data_name: Option<String> = None;
    // Depth of the EventData/UserData element in `stack`.
    let mut data_depth = 0usize;
    let mut leaf = false;

    // On a read error, drop the half-read event and stop: the rest is unreliable.
    while let Ok(ev) = reader.read_event() {
        match ev {
            Event::Start(e) => {
                let name = e.local_name().as_ref().to_string();
                if name == "Event" && stack.is_empty() {
                    cur = Some(RawEvent::default());
                    stack.push(name);
                    continue;
                }
                if cur.is_none() {
                    continue;
                }
                handle_attrs(&e, &name, cur.as_mut().unwrap(), &section);
                match name.as_str() {
                    "System" if stack.len() == 1 => section = Section::System,
                    "EventData" | "UserData" if stack.len() == 1 => {
                        section = Section::Data;
                        data_depth = 2;
                    }
                    _ => {}
                }
                if section == Section::Data && stack.len() >= data_depth {
                    data_name = attr(&e, "Name").or_else(|| {
                        if name == "Data" { None } else { Some(name.clone()) }
                    });
                }
                text.clear();
                leaf = true;
                stack.push(name);
            }
            Event::Empty(e) => {
                let name = e.local_name().as_ref().to_string();
                if let Some(ev) = cur.as_mut() {
                    handle_attrs(&e, &name, ev, &section);
                    if section == Section::Data && name == "Data" && stack.len() >= data_depth {
                        ev.data.push((attr(&e, "Name"), String::new()));
                    }
                }
            }
            Event::Text(t) => {
                if cur.is_some() {
                    text.push_str(&t.xml_content(quick_xml::XmlVersion::Implicit1_0));
                }
            }
            Event::CData(t) => {
                if cur.is_some() {
                    text.push_str(&t.into_inner());
                }
            }
            Event::GeneralRef(r) => {
                if cur.is_some() {
                    if let Ok(Some(c)) = r.resolve_char_ref() {
                        text.push(c);
                    } else if let Some(c) = entity(&r.into_inner()) {
                        text.push(c);
                    }
                }
            }
            Event::End(_) => {
                let Some(name) = stack.pop() else { continue };
                let Some(ev) = cur.as_mut() else { continue };
                if stack.is_empty() {
                    if name == "Event" {
                        out.push(cur.take().unwrap());
                    }
                    section = Section::Other;
                    continue;
                }
                match section {
                    Section::System if leaf => match name.as_str() {
                        "EventID" => ev.event_id = text.trim().parse().unwrap_or(0),
                        "Channel" => ev.channel = text.trim().to_string(),
                        "Computer" => ev.computer = text.trim().to_string(),
                        _ => {}
                    },
                    // <Binary> holds raw bytes nobody can read: skip it.
                    Section::Data if leaf && stack.len() >= data_depth && name != "Binary" => {
                        ev.data.push((data_name.take(), text.trim().to_string()));
                    }
                    _ => {}
                }
                if stack.len() == 1 {
                    section = Section::Other;
                }
                text.clear();
                leaf = false;
            }
            Event::Eof => break,
            _ => {}
        }
    }
    out
}

fn handle_attrs(e: &BytesStart, name: &str, ev: &mut RawEvent, section: &Section) {
    if *section != Section::System {
        return;
    }
    match name {
        "Provider" => {
            if let Some(p) = attr(e, "Name").or_else(|| attr(e, "EventSourceName")) {
                ev.provider = p;
            }
        }
        "TimeCreated" => ev.time = attr(e, "SystemTime").and_then(|t| parse_time(&t)),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const KP41: &str = r#"<Event xmlns='http://schemas.microsoft.com/win/2004/08/events/event'><System><Provider Name='Microsoft-Windows-Kernel-Power' Guid='{331c3b3a-2005-44c2-ac5e-77220c37d6b4}'/><EventID>41</EventID><Version>8</Version><Level>1</Level><TimeCreated SystemTime='2024-12-18T19:41:12.1234567Z'/><Channel>System</Channel><Computer>DESKTOP-AB12</Computer><Security UserID='S-1-5-18'/></System><EventData><Data Name='BugcheckCode'>278</Data><Data Name='BugcheckParameter1'>0xffffe00123456010</Data><Data Name='SleepInProgress'>0</Data><Data Name='PowerButtonTimestamp'>0</Data></EventData></Event>"#;

    #[test]
    fn parses_system_and_named_data() {
        let ev = &parse_events(KP41)[0];
        assert_eq!(ev.provider, "Microsoft-Windows-Kernel-Power");
        assert_eq!(ev.event_id, 41);
        assert_eq!(ev.channel, "System");
        assert_eq!(ev.computer, "DESKTOP-AB12");
        assert!(ev.time.is_some());
        assert_eq!(ev.named("bugcheckcode"), Some("278"));
        assert_eq!(ev.named("SleepInProgress"), Some("0"));
    }

    #[test]
    fn parses_many_events_unnamed_data_and_entities() {
        let xml = format!(
            "{KP41}\r\n<Event xmlns='x'><System><Provider Name='Application Error'/><EventID Qualifiers='0'>1000</EventID><TimeCreated SystemTime='2024-12-18T10:00:00.000Z'/><Channel>Application</Channel></System><EventData><Data>Tom &amp; Jerry.exe</Data><Data>1.0</Data><Data></Data><Binary>00</Binary></EventData></Event>"
        );
        let evs = parse_events(&xml);
        assert_eq!(evs.len(), 2);
        let app = &evs[1];
        assert_eq!(app.event_id, 1000);
        assert_eq!(app.nth(0), Some("Tom & Jerry.exe"));
        assert_eq!(app.nth(1), Some("1.0"));
        assert_eq!(app.field("AppName", 0), Some("Tom & Jerry.exe"));
        assert_eq!(app.data.len(), 3); // <Binary> is dropped
    }

    #[test]
    fn parses_user_data_leaves() {
        let xml = "<Event><System><Provider Name='P'/><EventID>5</EventID></System><UserData><Foo xmlns='y'><Bar>1</Bar><Baz>two</Baz></Foo></UserData></Event>";
        let ev = &parse_events(xml)[0];
        assert_eq!(ev.named("Bar"), Some("1"));
        assert_eq!(ev.named("Baz"), Some("two"));
    }

    #[test]
    fn garbage_is_not_fatal() {
        assert!(parse_events("not xml <<<").is_empty());
        assert!(parse_events("").is_empty());
    }
}

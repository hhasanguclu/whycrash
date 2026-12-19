//! Translations. Every language is a TOML file in `locales/`, compiled into
//! the binary. Missing keys fall back to English, so a partial translation
//! never shows a blank.

use std::collections::HashMap;

pub struct LangDef {
    pub code: &'static str,
    pub native: &'static str,
    src: &'static str,
}

pub const LANGS: &[LangDef] = &[
    LangDef { code: "en", native: "English", src: include_str!("../locales/en.toml") },
    LangDef { code: "tr", native: "Türkçe", src: include_str!("../locales/tr.toml") },
    LangDef { code: "de", native: "Deutsch", src: include_str!("../locales/de.toml") },
    LangDef { code: "es", native: "Español", src: include_str!("../locales/es.toml") },
    LangDef { code: "fr", native: "Français", src: include_str!("../locales/fr.toml") },
    LangDef { code: "pt", native: "Português", src: include_str!("../locales/pt.toml") },
    LangDef { code: "ru", native: "Русский", src: include_str!("../locales/ru.toml") },
    LangDef { code: "zh", native: "简体中文", src: include_str!("../locales/zh.toml") },
];

#[derive(Debug, Clone)]
pub enum Entry {
    Text(String),
    List(Vec<String>),
}

fn flatten(prefix: &str, v: &toml::Value, out: &mut HashMap<String, Entry>) {
    match v {
        toml::Value::Table(t) => {
            for (k, v) in t {
                let key = if prefix.is_empty() { k.clone() } else { format!("{prefix}.{k}") };
                flatten(&key, v, out);
            }
        }
        toml::Value::Array(a) => {
            out.insert(
                prefix.to_string(),
                Entry::List(a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect()),
            );
        }
        toml::Value::String(s) => {
            out.insert(prefix.to_string(), Entry::Text(s.clone()));
        }
        other => {
            out.insert(prefix.to_string(), Entry::Text(other.to_string()));
        }
    }
}

pub fn load_table(src: &str) -> Result<HashMap<String, Entry>, toml::de::Error> {
    let v: toml::Value = toml::from_str(src)?;
    let mut out = HashMap::new();
    flatten("", &v, &mut out);
    Ok(out)
}

/// A translatable message: a key plus `{name}` arguments.
#[derive(Debug, Clone, PartialEq)]
pub struct Msg {
    pub key: String,
    pub args: Vec<(String, String)>,
}

impl Msg {
    pub fn new(key: impl Into<String>) -> Self {
        Msg { key: key.into(), args: Vec::new() }
    }
    pub fn arg(mut self, name: &str, value: impl ToString) -> Self {
        self.args.push((name.to_string(), value.to_string()));
        self
    }
}

pub struct I18n {
    tables: Vec<HashMap<String, Entry>>,
    pub current: usize,
}

impl I18n {
    pub fn new(lang: &str) -> Self {
        let tables = LANGS
            .iter()
            .map(|l| load_table(l.src).unwrap_or_else(|e| panic!("locales/{}.toml: {e}", l.code)))
            .collect();
        let mut me = I18n { tables, current: 0 };
        me.set(lang);
        me
    }

    /// Select a language by code (`tr`, `pt-BR`, `zh_CN` ...). Unknown codes keep English.
    pub fn set(&mut self, code: &str) -> bool {
        let base = code.split(['-', '_', '.']).next().unwrap_or("").to_ascii_lowercase();
        if let Some(i) = LANGS.iter().position(|l| l.code == base) {
            self.current = i;
            true
        } else {
            false
        }
    }

    pub fn code(&self) -> &'static str {
        LANGS[self.current].code
    }

    pub fn native(&self) -> &'static str {
        LANGS[self.current].native
    }

    fn get(&self, key: &str) -> Option<&Entry> {
        self.tables[self.current].get(key).or_else(|| self.tables[0].get(key))
    }

    #[cfg(test)]
    pub fn has(&self, key: &str) -> bool {
        self.get(key).is_some()
    }

    pub fn t(&self, key: &str) -> String {
        match self.get(key) {
            Some(Entry::Text(s)) => s.clone(),
            Some(Entry::List(l)) => l.join(" "),
            None => key.to_string(),
        }
    }

    pub fn list(&self, key: &str) -> Vec<String> {
        match self.get(key) {
            Some(Entry::List(l)) => l.clone(),
            Some(Entry::Text(s)) => vec![s.clone()],
            None => Vec::new(),
        }
    }

    pub fn fmt(&self, key: &str, args: &[(String, String)]) -> String {
        let mut s = self.t(key);
        for (k, v) in args {
            // An argument starting with '@' is itself a locale key.
            let v = match v.strip_prefix('@') {
                Some(key) => self.t(key),
                None => v.clone(),
            };
            s = s.replace(&format!("{{{k}}}"), &v);
        }
        s
    }

    pub fn msg(&self, m: &Msg) -> String {
        self.fmt(&m.key, &m.args)
    }
}

/// Best guess of the user's language, from the OS.
pub fn detect() -> String {
    sys_locale::get_locale().unwrap_or_else(|| "en".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn placeholders(s: &str) -> Vec<String> {
        let mut v: Vec<String> = s
            .split('{')
            .skip(1)
            .filter_map(|p| p.split_once('}').map(|(a, _)| a.to_string()))
            .collect();
        v.sort();
        v
    }

    /// Every language must translate every English key, keep the same
    /// placeholders, and keep lists the same shape.
    #[test]
    fn all_locales_complete() {
        let en = load_table(LANGS[0].src).unwrap();
        let mut problems = Vec::new();
        for lang in &LANGS[1..] {
            let t = load_table(lang.src).unwrap_or_else(|e| panic!("{}: {e}", lang.code));
            for (k, v) in &en {
                match (v, t.get(k)) {
                    (_, None) => problems.push(format!("{}: missing {k}", lang.code)),
                    (Entry::Text(a), Some(Entry::Text(b))) => {
                        if placeholders(a) != placeholders(b) {
                            problems.push(format!("{}: placeholders differ in {k}", lang.code));
                        }
                    }
                    (Entry::List(_), Some(Entry::List(b))) if b.is_empty() => {
                        problems.push(format!("{}: empty list {k}", lang.code))
                    }
                    (Entry::List(_), Some(Entry::List(_))) => {}
                    _ => problems.push(format!("{}: type differs for {k}", lang.code)),
                }
            }
            for k in t.keys() {
                if !en.contains_key(k) {
                    problems.push(format!("{}: unknown key {k}", lang.code));
                }
            }
        }
        assert!(problems.is_empty(), "{}", problems.join("\n"));
    }

    #[test]
    fn selects_and_falls_back() {
        let mut i = I18n::new("pt-BR");
        assert_eq!(i.code(), "pt");
        assert!(!i.set("xx"));
        assert_eq!(i.code(), "pt");
        i.set("tr_TR.UTF-8");
        assert_eq!(i.code(), "tr");
        assert_eq!(i.t("no.such.key"), "no.such.key");
        let m = Msg::new("ui.events_count").arg("n", 3);
        assert!(i.msg(&m).contains('3'));
    }

    #[test]
    fn every_bugcheck_and_exception_has_text() {
        let en = load_table(LANGS[0].src).unwrap();
        for b in crate::knowledge::BUGCHECKS {
            let k = crate::knowledge::bugcheck_key(b.code);
            assert!(en.contains_key(&k), "missing {k}");
        }
        for e in crate::knowledge::EXCEPTIONS {
            let k = crate::knowledge::exception_key(e.code);
            assert!(en.contains_key(&k), "missing {k}");
        }
    }
}

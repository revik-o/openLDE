use std::collections::HashMap;

pub(crate) type IniSection = HashMap<String, String>;

pub(crate) struct IniDocument {
    sections: HashMap<String, IniSection>,
}

impl IniDocument {
    pub(crate) fn parse(text: &str) -> Self {
        let mut sections = HashMap::<String, IniSection>::new();
        text.lines()
            .map(str::trim)
            .filter(|line| !line.starts_with('#') && !line.starts_with(';'))
            .fold(String::new(), |current, line| {
                record_line(&mut sections, current, line)
            });
        Self { sections }
    }

    pub(crate) fn section(&self, name: &str) -> Option<&IniSection> {
        self.sections.get(name)
    }
}

fn record_line(sections: &mut HashMap<String, IniSection>, current: String, line: &str) -> String {
    if let Some(name) = section_name(line) {
        sections.entry(name.to_owned()).or_default();
        return name.to_owned();
    }
    if let Some((key, value)) = line.split_once('=') {
        sections
            .entry(current.clone())
            .or_default()
            .insert(key.trim().to_owned(), value.trim().to_owned());
    }
    current
}

fn section_name(line: &str) -> Option<&str> {
    line.strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
}

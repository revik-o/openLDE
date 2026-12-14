pub struct ConnectorChanges {
    pub appeared: Vec<String>,
    pub disappeared: Vec<String>,
}

#[must_use]
pub fn connector_changes(lit: &[String], connected: &[String]) -> ConnectorChanges {
    ConnectorChanges {
        appeared: names_missing_from(connected, lit),
        disappeared: names_missing_from(lit, connected),
    }
}

fn names_missing_from(names: &[String], others: &[String]) -> Vec<String> {
    names
        .iter()
        .filter(|name| !others.contains(name))
        .cloned()
        .collect()
}

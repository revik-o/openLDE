use openlde_window_management::{WindowIdentifier, WindowList, WindowRecord};

pub fn record(identifier: u64) -> WindowRecord {
    WindowRecord::builder()
        .identifier(WindowIdentifier::new(identifier))
        .title("Terminal")
        .application_identifier("org.gnome.Console")
        .build()
}

pub fn list_with_windows(numbers: &[u64]) -> WindowList {
    let mut list = WindowList::default();
    numbers
        .iter()
        .copied()
        .for_each(|number| list.add(record(number)));
    list
}

pub fn stacked_identifiers(list: &WindowList) -> Vec<WindowIdentifier> {
    list.bottom_to_top()
        .map(|window| window.identifier)
        .collect()
}

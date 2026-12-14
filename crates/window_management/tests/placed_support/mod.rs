use openlde_window_management::{Rectangle, WindowIdentifier, WindowList};

use crate::support::list_with_windows;

pub fn list_with_geometries(geometries: &[Rectangle]) -> WindowList {
    let numbers: Vec<u64> = (1..).take(geometries.len()).collect();
    let mut list = list_with_windows(&numbers);
    numbers
        .into_iter()
        .zip(geometries)
        .for_each(|(number, &geometry)| {
            list.set_geometry(WindowIdentifier::new(number), geometry);
        });
    list
}

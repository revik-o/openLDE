use std::collections::HashMap;

use crate::Locale;

pub(crate) fn localized_lookup<'map, Value>(
    map: &'map HashMap<String, Value>,
    key: &str,
    locale: &Locale,
) -> Option<&'map Value> {
    locale
        .candidates()
        .iter()
        .find_map(|candidate| map.get(&format!("{key}[{candidate}]")))
        .or_else(|| map.get(key))
}

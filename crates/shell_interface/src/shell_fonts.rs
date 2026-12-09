use std::sync::Arc;

use cosmic_text::FontSystem;
use cosmic_text::fontdb::{Database, Source};

pub(crate) const FONT_FAMILY: &str = "Noto Sans";

const FONT_LOCALE: &str = "en-US";
const BUNDLED_FACES: [&[u8]; 2] = [
    include_bytes!("../../../assets/fonts/noto-sans/NotoSans-Regular.ttf"),
    include_bytes!("../../../assets/fonts/noto-sans/NotoSans-Medium.ttf"),
];

pub(crate) fn bundled_font_system() -> FontSystem {
    let mut database = Database::new();
    BUNDLED_FACES.into_iter().for_each(|face| {
        database.load_font_source(Source::Binary(Arc::new(face)));
    });
    FontSystem::new_with_locale_and_db(FONT_LOCALE.to_owned(), database)
}

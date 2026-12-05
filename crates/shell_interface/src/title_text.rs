use bon::Builder;
use cosmic_text::{
    Align, Attrs, Buffer, Color, Family, FontSystem, Metrics, Shaping, SwashCache, Weight, Wrap,
};
use openlde_theme::TitleBarTokens;

use crate::shell_fonts::FONT_FAMILY;

const ELLIPSIS: char = '…';
const FLAT_CAPITAL: &str = "H";
const FIRST_MEASURED_CHARACTERS: usize = 256;

#[derive(Builder)]
pub(crate) struct TitleText {
    tokens: TitleBarTokens,
    width: f32,
    font_system: FontSystem,
}

impl TitleText {
    pub(crate) fn font_system(&mut self) -> &mut FontSystem {
        &mut self.font_system
    }

    pub(crate) fn capital_centring_shift(&mut self, cache: &mut SwashCache) -> i32 {
        let mut capital = self.shape(FLAT_CAPITAL);
        let mut inked: Option<(i32, i32)> = None;
        let opaque = Color::rgb(0, 0, 0);
        capital.draw(&mut self.font_system, cache, opaque, |_, row, _, _, ink| {
            if ink.a() > 0 {
                let (first, last) = inked.unwrap_or((row, row));
                inked = Some((first.min(row), last.max(row)));
            }
        });
        let height = i32::try_from(self.tokens.height()).unwrap_or(i32::MAX);
        inked.map_or(0, |(first, last)| {
            let below = height.saturating_sub(last.saturating_add(1));
            below.saturating_sub(first).div_euclid(2)
        })
    }

    pub(crate) fn fitted(&mut self, title: &str) -> Option<Buffer> {
        let line: String = title.chars().map(on_one_line).collect();
        let mut measured = FIRST_MEASURED_CHARACTERS;
        loop {
            let end = line.char_indices().nth(measured).map(|(start, _)| start);
            let beginning = end.and_then(|end| line.get(..end)).unwrap_or(&line);
            let shaped = self.shape(beginning);
            if !self.fits(&shaped) {
                return self.elided(beginning);
            }
            if end.is_none() {
                return Some(shaped);
            }
            measured = measured.saturating_mul(2);
        }
    }

    fn elided(&mut self, line: &str) -> Option<Buffer> {
        let cuts: Vec<usize> = line.char_indices().map(|(start, _)| start).collect();
        let fitting = cuts.partition_point(|cut| {
            let candidate = self.shape_cut(line, *cut);
            self.fits(&candidate)
        });
        let cut = cuts.get(fitting.checked_sub(1)?)?;
        Some(self.shape_cut(line, *cut))
    }

    fn shape_cut(&mut self, line: &str, cut: usize) -> Buffer {
        let mut shortened: String = line.get(..cut).unwrap_or_default().to_owned();
        shortened.push(ELLIPSIS);
        self.shape(&shortened)
    }

    fn shape(&mut self, line: &str) -> Buffer {
        let height = f32::from(u16::try_from(self.tokens.height()).unwrap_or(u16::MAX));
        let metrics = Metrics::new(self.tokens.title_font_size(), height);
        let attributes = Attrs::new()
            .family(Family::Name(FONT_FAMILY))
            .weight(Weight(self.tokens.title_font_weight()));
        let mut buffer = Buffer::new(&mut self.font_system, metrics);
        buffer.set_wrap(Wrap::None);
        buffer.set_size(Some(self.width), Some(height));
        buffer.set_text(line, &attributes, Shaping::Advanced, Some(Align::Center));
        buffer.shape_until_scroll(&mut self.font_system, false);
        buffer
    }

    fn fits(&self, buffer: &Buffer) -> bool {
        buffer.layout_runs().all(|run| run.line_w <= self.width)
    }
}

fn on_one_line(character: char) -> char {
    if character.is_control() || matches!(character, '\u{2028}' | '\u{2029}') {
        ' '
    } else {
        character
    }
}

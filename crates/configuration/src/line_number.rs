pub(crate) fn line_number(text: &str, offset: usize) -> usize {
    text.get(..offset)
        .map_or(1, |preceding| preceding.matches('\n').count() + 1)
}

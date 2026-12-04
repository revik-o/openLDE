use crate::source_file::SourceFile;
use crate::violation::Violation;

pub const MAXIMUM_LINES: usize = 300;

pub fn check_file_length(source: &SourceFile) -> Vec<Violation> {
    let line_count = source.text().lines().count();
    (line_count > MAXIMUM_LINES)
        .then(|| {
            Violation::builder()
                .path(source.relative_path())
                .line(MAXIMUM_LINES + 1)
                .rule("file-length")
                .message(format!(
                    "file has {line_count} lines, the limit is {MAXIMUM_LINES}: split it by responsibility"
                ))
                .build()
        })
        .into_iter()
        .collect()
}

use std::path::Path;

use openlde_end_to_end_testing::{ComparisonOutcome, ImageBuffer, ImageComparison};
use openlde_shell_interface::ShellImage;

pub fn assert_matches_approved(painted: &ShellImage, name: &str) {
    let approved = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/snapshots")
        .join(format!("{name}.png"));
    let output_directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join("title_bar_snapshot");
    assert!(
        approved.is_file(),
        "the approved image is missing, create {}; with any PNG at that path this test writes the painted image to {}/{name}.actual.png",
        approved.display(),
        output_directory.display()
    );
    let comparison = ImageComparison::builder()
        .channel_tolerance(2)
        .maximum_differing_pixels(0)
        .output_directory(output_directory)
        .build();
    let outcome =
        ImageBuffer::from_rgba(painted.width(), painted.height(), painted.rgba().to_vec())
            .and_then(|actual| comparison.compare_with_file(&actual, &approved));
    assert!(
        matches!(outcome, Ok(ComparisonOutcome::Match)),
        "the painted title bar must match {}: {outcome:?}",
        approved.display()
    );
}

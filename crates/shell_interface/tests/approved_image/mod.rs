use std::path::Path;

use openlde_end_to_end_testing::{
    ComparisonOutcome, ImageBuffer, ImageComparison, runtime_directory,
};
use openlde_shell_interface::ShellImage;

pub fn assert_matches_approved(painted: &ShellImage, name: &str) {
    let approved = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/snapshots")
        .join(format!("{name}.png"));
    let scratch = runtime_directory(&format!("openlde-snapshot-{name}-"));
    assert!(
        scratch.is_ok(),
        "no temporary directory for the painted image: {scratch:?}"
    );
    let Ok(scratch) = scratch else {
        return;
    };
    assert!(
        approved.is_file(),
        "the approved image is missing, create {}; with any PNG at that path a failing comparison keeps the painted image in a temporary directory it names",
        approved.display()
    );
    let comparison = ImageComparison::builder()
        .channel_tolerance(2)
        .maximum_differing_pixels(0)
        .output_directory(scratch.path().to_path_buf())
        .build();
    let outcome =
        ImageBuffer::from_rgba(painted.width(), painted.height(), painted.rgba().to_vec())
            .and_then(|actual| comparison.compare_with_file(&actual, &approved));
    assert!(
        matches!(outcome, Ok(ComparisonOutcome::Match)),
        "the painted title bar must match {}: {outcome:?}; the painted image is kept in {}",
        approved.display(),
        scratch.keep().display()
    );
}

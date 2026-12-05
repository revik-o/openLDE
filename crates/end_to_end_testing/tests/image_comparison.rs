use std::fs::{File, create_dir_all, remove_dir_all};
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::process::id as process_identifier;

use openlde_end_to_end_testing::{
    ComparisonOutcome, ImageBuffer, ImageComparison, ImageComparisonError, Rectangle,
};
use png::{BitDepth, ColorType, Decoder, Encoder};

const MARKED_PIXEL: [u8; 4] = [255, 0, 255, 255];

type PngHeader = (u32, u32, ColorType);
type DecodedPng = (PngHeader, Vec<u8>);

#[test]
fn identical_images_match() {
    let expected = ImageBuffer::from_rgba(1, 1, vec![21, 129, 98, 255]).unwrap();
    let comparison = ImageComparison::builder().build();
    assert_eq!(
        comparison.compare(&expected, &expected),
        ComparisonOutcome::Match
    );
}

#[test]
fn small_difference_within_tolerance_matches() {
    let actual = ImageBuffer::from_rgba(1, 1, vec![20, 12, 8, 254]).unwrap();
    let approved = ImageBuffer::from_rgba(1, 1, vec![22, 12, 8, 255]).unwrap();
    let comparison = ImageComparison::builder().channel_tolerance(2).build();
    assert_eq!(
        comparison.compare(&actual, &approved),
        ComparisonOutcome::Match
    );
}

#[test]
fn different_images_report_the_differing_region() {
    let actual = ImageBuffer::from_rgba(
        3,
        2,
        vec![
            0, 0, 0, 255, 4, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 251,
        ],
    )
    .unwrap();
    let approved = ImageBuffer::from_rgba(3, 2, [0, 0, 0, 255].repeat(6)).unwrap();
    let comparison = ImageComparison::builder()
        .maximum_differing_pixels(1)
        .build();
    let differing_region = Rectangle::builder().x(1).y(0).width(2).height(2).build();
    assert_eq!(
        comparison.compare(&actual, &approved),
        ComparisonOutcome::Mismatch {
            differing_region,
            differing_pixels: 2
        }
    );
    let comparison = ImageComparison::builder()
        .maximum_differing_pixels(2)
        .build();
    assert_eq!(
        comparison.compare(&actual, &approved),
        ComparisonOutcome::Match
    );
}

fn artifact_directory(test_name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target")
        .join(format!("{test_name}-{}", process_identifier()))
}

#[test]
fn mismatch_saves_pngs_and_preserves_the_approved_file() {
    let root = artifact_directory("snapshot-artifact-test");
    let outputs = root.join("output");
    create_dir_all(&root).unwrap();
    let approved = root.join("title.bar.png");
    write_approved_png(&approved, (1, 1, ColorType::Rgb), &[9, 8, 7]).unwrap();
    let approved_pixels = ImageBuffer::from_rgba(1, 1, vec![9, 8, 7, 255]).unwrap();
    let actual = ImageBuffer::from_rgba(1, 1, vec![0, 1, 2, 255]).unwrap();
    let comparison = ImageComparison::builder()
        .output_directory(outputs.clone())
        .build();
    assert_eq!(
        comparison
            .compare_with_file(&approved_pixels, &approved)
            .unwrap(),
        ComparisonOutcome::Match
    );
    assert!(!outputs.exists());
    assert!(matches!(
        comparison.compare_with_file(&actual, &approved).unwrap(),
        ComparisonOutcome::Mismatch { .. }
    ));
    for suffix in ["actual", "difference"] {
        let artifact = outputs.join(format!("title.bar.{suffix}.png"));
        assert_eq!(
            decode_artifact(&artifact).unwrap().0,
            (1, 1, ColorType::Rgba)
        );
    }
    assert_eq!(
        comparison
            .compare_with_file(&approved_pixels, &approved)
            .unwrap(),
        ComparisonOutcome::Match
    );
    remove_dir_all(root).unwrap();
}

#[test]
fn mismatch_artifacts_hold_the_rendered_pixels_and_mark_only_changed_pixels() {
    let rendered = [
        [10, 20, 30, 255],
        [200, 90, 80, 255],
        [41, 50, 60, 254],
        [70, 80, 90, 128],
        [1, 2, 3, 255],
        [100, 110, 120, 255],
    ];
    let mut approved = rendered;
    approved[1] = [20, 90, 80, 255];
    approved[2] = [40, 50, 60, 255];
    approved[3] = [70, 80, 90, 255];
    let actual = ImageBuffer::from_rgba(3, 2, rendered.concat()).unwrap();
    let (actual_artifact, difference_artifact) = mismatch_artifacts(
        "snapshot-content-test",
        &actual,
        ((3, 2, ColorType::Rgba), approved.as_flattened()),
    )
    .unwrap();
    assert_eq!(
        actual_artifact,
        ((3, 2, ColorType::Rgba), rendered.concat())
    );
    assert_eq!(difference_artifact.0, (3, 2, ColorType::Rgba));
    assert_eq!(
        marked_pixels(&difference_artifact.1),
        [false, true, false, true, false, false]
    );
}

#[test]
fn difference_image_marks_the_region_only_the_approved_image_covers() {
    let matching = [21, 129, 98, 255];
    let actual = ImageBuffer::from_rgba(1, 1, matching.to_vec()).unwrap();
    let (_, difference_artifact) = mismatch_artifacts(
        "snapshot-approved-region-test",
        &actual,
        ((2, 2, ColorType::Rgba), &matching.repeat(4)),
    )
    .unwrap();
    assert_eq!(
        difference_artifact.0,
        (2, 2, ColorType::Rgba),
        "the difference image must cover the whole approved image"
    );
    assert_eq!(
        marked_pixels(&difference_artifact.1),
        [false, true, true, true],
        "only the pixels outside the actual image must be marked"
    );
}

fn mismatch_artifacts(
    test_name: &str,
    actual: &ImageBuffer,
    (header, approved_pixels): (PngHeader, &[u8]),
) -> Result<(DecodedPng, DecodedPng), ImageComparisonError> {
    let root = artifact_directory(test_name);
    create_dir_all(&root)?;
    let approved = root.join("approved.png");
    write_approved_png(&approved, header, approved_pixels)?;
    let comparison = ImageComparison::builder()
        .channel_tolerance(2)
        .output_directory(root.clone())
        .build();
    comparison.compare_with_file(actual, &approved)?;
    let artifacts = (
        decode_artifact(&root.join("approved.actual.png"))?,
        decode_artifact(&root.join("approved.difference.png"))?,
    );
    remove_dir_all(root)?;
    Ok(artifacts)
}

fn marked_pixels(rgba_bytes: &[u8]) -> Vec<bool> {
    let (pixels, _) = rgba_bytes.as_chunks::<4>();
    pixels.iter().map(|pixel| *pixel == MARKED_PIXEL).collect()
}

fn write_approved_png(
    approved: &Path,
    (width, height, colour_type): PngHeader,
    pixels: &[u8],
) -> Result<(), ImageComparisonError> {
    let mut encoder = Encoder::new(File::create(approved)?, width, height);
    encoder.set_color(colour_type);
    encoder.set_depth(BitDepth::Eight);
    let mut writer = encoder.write_header()?;
    writer.write_image_data(pixels)?;
    writer.finish()?;
    Ok(())
}

fn decode_artifact(artifact: &Path) -> Result<DecodedPng, ImageComparisonError> {
    let mut reader = Decoder::new(BufReader::new(File::open(artifact)?)).read_info()?;
    let size = reader
        .output_buffer_size()
        .ok_or(ImageComparisonError::InvalidPixels)?;
    let mut bytes = vec![0; size];
    let output = reader.next_frame(&mut bytes)?;
    bytes.truncate(output.buffer_size());
    Ok(((output.width, output.height, output.color_type), bytes))
}

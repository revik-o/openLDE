use openlde_end_to_end_testing::{Colour, SharedMemoryBuffer};

#[test]
fn buffer_is_filled_with_the_requested_colour() {
    let colour = Colour::opaque(12, 34, 56);

    let buffer = SharedMemoryBuffer::builder()
        .width(64)
        .height(48)
        .colour(colour)
        .build()
        .unwrap();

    let first_wrong_pixel = (0..48)
        .flat_map(|y| (0..64).map(move |x| (x, y)))
        .find(|&(x, y)| buffer.pixel_at(x, y) != Some(colour));
    assert_eq!(
        first_wrong_pixel, None,
        "every pixel of the 64 by 48 buffer must have the requested colour"
    );
}

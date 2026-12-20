use openlde_compositor::CapturedFrame;
use wayland_client::protocol::wl_shm::Format;

type Difference = (u32, u32, Option<[u8; 4]>, [u8; 4]);

pub fn first_difference(frame: &CapturedFrame, bytes: &[u8], format: Format) -> Option<Difference> {
    let (words, _) = bytes.as_chunks::<4>();
    let positions = (0..frame.height()).flat_map(|y| (0..frame.width()).map(move |x| (x, y)));
    words.iter().zip(positions).find_map(|(word, (x, y))| {
        let expected = frame.pixel_at(x, y);
        let [blue, green, red, alpha] = *word;
        let shown_alpha = match format {
            Format::Argb8888 => alpha,
            _ => expected.map_or(alpha, |[_, _, _, rendered]| rendered),
        };
        let actual = [red, green, blue, shown_alpha];
        (expected != Some(actual)).then_some((x, y, expected, actual))
    })
}

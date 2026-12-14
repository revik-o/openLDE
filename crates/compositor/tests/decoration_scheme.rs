mod support;
mod temporary_compositor;

use openlde_end_to_end_testing::{Colour, DecorationPreference, TestClient, WindowRequest};
use openlde_theme::{Colour as ThemeColour, ColourScheme, TitleBarTokens};

use support::start_compositor;

const WINDOW_WIDTH: u32 = 200;
const TITLE_BAR_HEIGHT: u32 = 28;

fn colour_channels(colour: ThemeColour) -> [u8; 4] {
    [colour.red(), colour.green(), colour.blue(), colour.alpha()]
}

fn scheme_background(scheme: ColourScheme) -> [u8; 4] {
    colour_channels(TitleBarTokens::for_scheme(scheme).background())
}

#[test]
fn server_side_title_bar_is_dark_by_default() {
    let running = start_compositor("decoration_scheme_dark").expect("start headless compositor");
    let mut client = TestClient::connect(running.socket_path()).expect("connect client");
    let request = WindowRequest::builder()
        .title("Dark")
        .application_identifier("org.openlde.DecorationScheme")
        .width(200)
        .height(120)
        .colour(Colour::opaque(32, 96, 160))
        .decoration(DecorationPreference::ServerSide)
        .build();
    let _window = client
        .open_window(&request)
        .expect("open the server-side window");
    let identifier = running
        .window_list_snapshot()
        .expect("read the window list")
        .into_iter()
        .find_map(|record| (record.title == "Dark").then_some(record.identifier))
        .expect("the window is listed");
    let content = running
        .window_geometry(identifier)
        .expect("read the geometry")
        .expect("the window has a geometry");
    let capture = running.render_frame().expect("render a frame");

    let left = content.x.cast_unsigned();
    let top = content.y.cast_unsigned() - TITLE_BAR_HEIGHT;
    let band: Vec<[u8; 4]> = (top..top + TITLE_BAR_HEIGHT)
        .flat_map(|y| (left..left + WINDOW_WIDTH).map(move |x| (x, y)))
        .filter_map(|(x, y)| capture.pixel_at(x, y))
        .collect();
    let dark = scheme_background(ColourScheme::Dark);
    let light = scheme_background(ColourScheme::Light);
    let dark_pixels = band.iter().filter(|colour| **colour == dark).count();
    let light_pixels = band.iter().filter(|colour| **colour == light).count();
    assert_eq!(
        (dark_pixels > band.len() / 2, light_pixels),
        (true, 0),
        "the {TITLE_BAR_HEIGHT} px bar of a server-side window must be filled with the dark background {dark:?}, found {dark_pixels} dark and {light_pixels} light pixels of {}",
        band.len()
    );
}

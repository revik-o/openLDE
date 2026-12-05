use openlde_end_to_end_testing::{Colour, WindowRequest};

#[test]
fn window_request_keeps_size_title_and_colour() {
    let colour = Colour::opaque(0, 128, 255);
    let request = WindowRequest::builder()
        .title("Terminal")
        .application_identifier("org.openlde.test")
        .width(320)
        .height(240)
        .colour(colour)
        .build();

    assert_eq!(
        (
            request.title(),
            request.application_identifier(),
            request.width(),
            request.height(),
            request.colour()
        ),
        ("Terminal", "org.openlde.test", 320, 240, colour),
        "window request must retain its title, application identifier, size and colour"
    );
}

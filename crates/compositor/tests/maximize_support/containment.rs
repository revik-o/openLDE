use openlde_window_management::Rectangle;

pub fn lies_inside(frame: Rectangle, container: Rectangle) -> bool {
    [
        ((frame.x, frame.width), (container.x, container.width)),
        ((frame.y, frame.height), (container.y, container.height)),
    ]
    .into_iter()
    .all(|((start, length), (origin, extent))| start >= origin && start + length <= origin + extent)
}

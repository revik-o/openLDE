#[derive(Debug, PartialEq, Eq)]
pub enum Announcement {
    Name(String),
    Geometry(i32, i32),
    LogicalPosition(i32, i32),
    Done,
}

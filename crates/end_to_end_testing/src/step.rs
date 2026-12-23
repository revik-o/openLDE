use std::path::PathBuf;

use crate::expected_value::ExpectedValue;

#[derive(Clone, Debug, PartialEq)]
pub enum Step {
    Launch {
        application: String,
    },
    Wait {
        duration_milliseconds: u64,
    },
    Capture {
        name: String,
        expect_reference: Option<PathBuf>,
    },
    Signal {
        application: String,
        signal: String,
    },
    Expect {
        property: String,
        equals: ExpectedValue,
        within_milliseconds: Option<u64>,
    },
    TypeText {
        text: String,
    },
    Key {
        chord: String,
    },
    TouchpadSwipe {
        fingers: u8,
        delta_x: f64,
        delta_y: f64,
        duration_milliseconds: u64,
        release: bool,
    },
}

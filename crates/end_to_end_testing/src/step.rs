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
    },
}

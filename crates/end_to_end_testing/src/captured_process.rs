use std::io::Result as InputOutputResult;
use std::process::{Child, Command, Stdio};

use crate::standard_error_tail::StandardErrorTail;

#[derive(Debug)]
pub struct CapturedProcess {
    child: Child,
    standard_error: Option<StandardErrorTail>,
}

impl CapturedProcess {
    pub fn start(command: &mut Command) -> InputOutputResult<Self> {
        let mut child = command.stderr(Stdio::piped()).spawn()?;
        let standard_error = child.stderr.take().map(StandardErrorTail::drain);
        Ok(Self {
            child,
            standard_error,
        })
    }

    pub fn child(&mut self) -> &mut Child {
        &mut self.child
    }
}

impl Drop for CapturedProcess {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let tail = self.standard_error.as_ref().map(StandardErrorTail::text);
        if let Some(text) = tail.filter(|text| !text.is_empty()) {
            eprintln!("standard error of process {}:\n{text}", self.child.id());
        }
    }
}

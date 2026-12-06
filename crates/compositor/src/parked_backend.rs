use std::any::Any;
use std::cell::RefCell;

use crate::CompositorError;

thread_local! {
    static WAITING: RefCell<Option<Box<dyn Any>>> = const { RefCell::new(None) };
}

pub(crate) struct ParkedBackend;

impl ParkedBackend {
    pub(crate) fn park<Backend: 'static>(backend: Backend) -> Self {
        WAITING.set(Some(Box::new(backend)));
        Self
    }

    pub(crate) fn unpark<Backend: 'static>() -> Result<Backend, CompositorError> {
        WAITING
            .take()
            .and_then(|waiting| waiting.downcast::<Backend>().ok())
            .map(|backend| *backend)
            .ok_or(CompositorError::Unavailable)
    }
}

impl Drop for ParkedBackend {
    fn drop(&mut self) {
        drop(WAITING.try_with(RefCell::take));
    }
}

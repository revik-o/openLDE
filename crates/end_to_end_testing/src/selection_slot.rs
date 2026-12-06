use std::sync::{Arc, Mutex, PoisonError};

use crate::offered::Offered;

#[derive(Debug)]
pub(crate) struct SelectionSlot<Offer> {
    current: Arc<Mutex<Option<Offer>>>,
}

impl<Offer> Clone for SelectionSlot<Offer> {
    fn clone(&self) -> Self {
        Self {
            current: Arc::clone(&self.current),
        }
    }
}

impl<Offer> Default for SelectionSlot<Offer> {
    fn default() -> Self {
        Self {
            current: Arc::new(Mutex::new(None)),
        }
    }
}

impl<Offer: Offered> SelectionSlot<Offer> {
    pub(crate) fn replace(&self, offer: Option<Offer>) {
        *self.current.lock().unwrap_or_else(PoisonError::into_inner) = offer;
    }

    pub(crate) fn current(&self) -> Option<Offer> {
        self.current
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    pub(crate) fn mime_types(&self) -> Vec<String> {
        self.current()
            .map(|offer| offer.mime_types())
            .unwrap_or_default()
    }
}

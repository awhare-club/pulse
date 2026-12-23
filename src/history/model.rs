//! The runs kept on this PC, which one is open, and the two-step clear.

use super::{Run, store};

pub struct History {
    pub runs: Vec<Run>,
    pub open: Option<String>,
    pub confirming: bool,
    pub error: Option<String>,
}

impl History {
    pub fn load() -> History {
        History { runs: store::list(), open: None, confirming: false, error: None }
    }

    pub fn reload(&mut self) {
        self.runs = store::list();
    }

    /// The open run, or the newest when none is picked.
    pub fn current(&self) -> Option<&Run> {
        self.open.as_ref().and_then(|id| self.runs.iter().find(|r| &r.id == id)).or(self.runs.first())
    }

    /// First call asks for confirmation; the second clears.
    pub fn clear(&mut self) {
        if !self.confirming {
            self.confirming = true;
            return;
        }
        self.confirming = false;
        match store::clear() {
            Ok(()) => {
                self.runs.clear();
                self.open = None;
            }
            Err(message) => self.error = Some(message),
        }
    }
}

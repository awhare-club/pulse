//! The link as the screens see it: the open session, a connect in progress, and the settings.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use super::library;
use super::session::Session;
use super::settings::LinkSettings;

pub struct Link {
    pub session: Option<Arc<Session>>,
    pub device: String,
    pub library: Option<PathBuf>,
    pub error: Option<String>,
    connecting: Option<Receiver<Result<Session, String>>>,
}

impl Link {
    #[cfg(test)]
    pub fn offline(library: Option<PathBuf>) -> Link {
        Link { session: None, device: "fpga".into(), library, error: None, connecting: None }
    }

    pub fn load() -> Link {
        let settings = LinkSettings::load();
        Link {
            session: None,
            library: library::find(settings.library.as_deref()),
            device: settings.device,
            error: None,
            connecting: None,
        }
    }

    pub fn is_connecting(&self) -> bool {
        self.connecting.is_some()
    }

    /// Opens the device on its own thread; MemProcFS can take seconds to initialise.
    pub fn connect(&mut self, ctx: &egui::Context) {
        let device = self.device.trim().to_owned();
        let Some(folder) = self.library.clone() else {
            self.error = Some("Choose the folder that holds vmm.dll first.".into());
            return;
        };
        if device.is_empty() {
            self.error = Some("Type a device, such as fpga.".into());
            return;
        }
        if self.connecting.is_some() {
            return;
        }
        self.save();
        self.error = None;
        let (send, receive) = channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = send.send(Session::open(&folder, &device));
            ctx.request_repaint();
        });
        self.connecting = Some(receive);
    }

    pub fn poll(&mut self) {
        let Some(receive) = &self.connecting else {
            return;
        };
        match receive.try_recv() {
            Ok(Ok(session)) => self.session = Some(Arc::new(session)),
            Ok(Err(message)) => self.error = Some(message),
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => self.error = Some("Connecting stopped unexpectedly.".into()),
        }
        self.connecting = None;
    }

    /// Call after any running test has stopped; dropping the session closes MemProcFS.
    pub fn disconnect(&mut self) {
        self.session = None;
    }

    pub fn choose_library(&mut self) {
        match library::choose() {
            Some(Ok(folder)) => {
                self.library = Some(folder);
                self.error = None;
                self.save();
            }
            Some(Err(message)) => self.error = Some(message),
            None => {}
        }
    }

    fn save(&self) {
        LinkSettings { library: self.library.clone(), device: self.device.clone() }.save();
    }
}

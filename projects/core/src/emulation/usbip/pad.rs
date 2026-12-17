//! A virtual pad as the real pad's thread sees it: starts our USB/IP server for one device,
//! attaches it to Windows through usbip-win2, hands it input reports and takes back what
//! games send.

use std::net::Ipv4Addr;
use std::sync::{Arc, Mutex, mpsc};
use std::thread::JoinHandle;

use tokio::runtime::Handle;
use tokio::sync::watch;

use super::attach::{DOWNLOAD, Usbip};
use super::dualsense::VirtualDualSense;
use super::dualshock4::VirtualDualShock4;
use super::gadget::Gadget;
use super::xbox360::VirtualXbox360;
use super::{BUSID, HapticsTap, ToPad, server};
use crate::emulation::GameFeedback;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PadState {
    Attaching,
    Attached(u32),
    Failed(String),
}

/// What comes back from the device, which depends on what it is.
enum Back {
    /// A wired DualSense: the game's reports and feature reads go to the real pad, its
    /// haptic audio to the tap.
    DualSense { requests: mpsc::Receiver<ToPad>, tap: HapticsTap },
    /// An Xbox 360 pad or a DualShock 4: rumble, light and player slot.
    Feedback(watch::Receiver<GameFeedback>),
}

pub struct UsbipPad {
    input: watch::Sender<Vec<u8>>,
    back: Back,
    server: tokio::task::JoinHandle<()>,
    state: Arc<Mutex<PadState>>,
    attacher: Option<JoinHandle<()>>,
    usbip: Arc<Usbip>,
}

impl UsbipPad {
    pub fn xbox360(runtime: &Handle) -> Result<Self, String> {
        let (tx, rx) = watch::channel(GameFeedback::default());
        Self::start(runtime, VirtualXbox360::new(tx), Back::Feedback(rx), &super::xbox360::idle_report())
    }

    pub fn dualshock4(runtime: &Handle) -> Result<Self, String> {
        let (tx, rx) = watch::channel(GameFeedback::default());
        Self::start(runtime, VirtualDualShock4::new(tx), Back::Feedback(rx), &super::dualshock4::idle_report())
    }

    pub fn dualsense(runtime: &Handle) -> Result<Self, String> {
        let (to_pad, requests) = mpsc::channel();
        let tap: HapticsTap = Arc::new(Mutex::new(None));
        let gadget = VirtualDualSense::new(to_pad, tap.clone());
        Self::start(runtime, gadget, Back::DualSense { requests, tap }, &[0u8; 64])
    }

    fn start<G: Gadget>(runtime: &Handle, gadget: G, back: Back, idle: &[u8]) -> Result<Self, String> {
        let usbip = Arc::new(Usbip::detect().ok_or_else(|| format!("usbip-win2 is needed: {DOWNLOAD}"))?);
        let listener = std::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).map_err(|e| e.to_string())?;
        listener.set_nonblocking(true).map_err(|e| e.to_string())?;
        let port = listener.local_addr().map_err(|e| e.to_string())?.port();
        let listener = {
            let _entered = runtime.enter();
            tokio::net::TcpListener::from_std(listener).map_err(|e| e.to_string())?
        };
        let (input, input_rx) = watch::channel(idle.to_vec());
        let server = runtime.spawn(server::serve(listener, gadget, input_rx));

        // Attaching takes a moment; the controller's thread keeps running meanwhile.
        let state = Arc::new(Mutex::new(PadState::Attaching));
        let attacher = {
            let (state, usbip) = (state.clone(), usbip.clone());
            std::thread::Builder::new()
                .name("usbip-attach".into())
                .spawn(move || {
                    let next = match usbip.attach(port, BUSID) {
                        Ok(n) => {
                            tracing::info!(port = n, "virtual pad attached");
                            PadState::Attached(n)
                        }
                        Err(why) => {
                            tracing::warn!(%why, "virtual pad not attached");
                            PadState::Failed(why)
                        }
                    };
                    *state.lock().expect("pad state") = next;
                })
                .map_err(|e| e.to_string())?
        };
        Ok(Self { input, back, server, state, attacher: Some(attacher), usbip })
    }

    /// Hands the virtual pad its next input report.
    pub fn send_input(&self, report: &[u8]) {
        self.input.send_replace(report.to_vec());
    }

    /// What games asked of a wired DualSense since the last look.
    pub fn requests(&self) -> Option<mpsc::TryIter<'_, ToPad>> {
        match &self.back {
            Back::DualSense { requests, .. } => Some(requests.try_iter()),
            Back::Feedback(_) => None,
        }
    }

    /// Where a wired DualSense's haptic audio goes.
    pub fn tap(&self) -> Option<HapticsTap> {
        match &self.back {
            Back::DualSense { tap, .. } => Some(tap.clone()),
            Back::Feedback(_) => None,
        }
    }

    /// Rumble, light and player slot from the game (Xbox 360 and DualShock 4).
    pub fn feedback(&self) -> GameFeedback {
        match &self.back {
            Back::Feedback(rx) => *rx.borrow(),
            Back::DualSense { .. } => GameFeedback::default(),
        }
    }

    pub fn state(&self) -> PadState {
        self.state.lock().expect("pad state").clone()
    }
}

impl Drop for UsbipPad {
    fn drop(&mut self) {
        if let Some(attacher) = self.attacher.take() {
            let _ = attacher.join();
        }
        if let PadState::Attached(port) = self.state() {
            self.usbip.detach(port);
        }
        self.server.abort();
    }
}

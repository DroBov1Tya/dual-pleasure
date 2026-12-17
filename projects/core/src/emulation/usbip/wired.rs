//! The real pad's side of a virtual wired DualSense: starts the server, attaches it to
//! Windows, hands it input reports and takes what games send back.

use std::net::Ipv4Addr;
use std::sync::{Arc, Mutex, mpsc};
use std::thread::JoinHandle;

use tokio::runtime::Handle;
use tokio::sync::watch;

use super::attach::{DOWNLOAD, Usbip};
use super::dualsense::{BUSID, VirtualDualSense};
use super::{HapticsTap, ToPad, server};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WiredState {
    Attaching,
    Attached(u32),
    Failed(String),
}

pub struct WiredPad {
    input: watch::Sender<Vec<u8>>,
    requests: mpsc::Receiver<ToPad>,
    tap: HapticsTap,
    server: tokio::task::JoinHandle<()>,
    state: Arc<Mutex<WiredState>>,
    attacher: Option<JoinHandle<()>>,
    usbip: Arc<Usbip>,
}

impl WiredPad {
    pub fn start(runtime: &Handle) -> Result<Self, String> {
        let usbip = Arc::new(Usbip::detect().ok_or_else(|| format!("нужен драйвер usbip-win2: {DOWNLOAD}"))?);
        let listener = std::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).map_err(|e| e.to_string())?;
        listener.set_nonblocking(true).map_err(|e| e.to_string())?;
        let port = listener.local_addr().map_err(|e| e.to_string())?.port();
        let listener = {
            let _entered = runtime.enter();
            tokio::net::TcpListener::from_std(listener).map_err(|e| e.to_string())?
        };

        let (input, input_rx) = watch::channel(vec![0u8; 64]);
        let (to_pad, requests) = mpsc::channel();
        let tap: HapticsTap = Arc::new(Mutex::new(None));
        let gadget = VirtualDualSense::new(to_pad, tap.clone());
        let server = runtime.spawn(server::serve(listener, gadget, input_rx));

        // Attaching takes a moment; the controller's thread keeps running meanwhile.
        let state = Arc::new(Mutex::new(WiredState::Attaching));
        let attacher = {
            let (state, usbip) = (state.clone(), usbip.clone());
            std::thread::Builder::new()
                .name("usbip-attach".into())
                .spawn(move || {
                    let next = match usbip.attach(port, BUSID) {
                        Ok(n) => {
                            tracing::info!(port = n, "virtual wired DualSense attached");
                            WiredState::Attached(n)
                        }
                        Err(why) => {
                            tracing::warn!(%why, "virtual wired DualSense not attached");
                            WiredState::Failed(why)
                        }
                    };
                    *state.lock().expect("wired state") = next;
                })
                .map_err(|e| e.to_string())?
        };
        Ok(Self { input, requests, tap, server, state, attacher: Some(attacher), usbip })
    }

    /// Hands the virtual pad a USB input report.
    pub fn send_input(&self, report: &[u8]) {
        self.input.send_replace(report.to_vec());
    }

    /// What games asked of the pad since the last look.
    pub fn requests(&self) -> mpsc::TryIter<'_, ToPad> {
        self.requests.try_iter()
    }

    pub fn tap(&self) -> HapticsTap {
        self.tap.clone()
    }

    pub fn state(&self) -> WiredState {
        self.state.lock().expect("wired state").clone()
    }
}

impl Drop for WiredPad {
    fn drop(&mut self) {
        if let Some(attacher) = self.attacher.take() {
            let _ = attacher.join();
        }
        if let WiredState::Attached(port) = self.state() {
            self.usbip.detach(port);
        }
        self.server.abort();
    }
}

use std::mem;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;

use dp_protocol::feedback::Color;
use windows_sys::Win32::Foundation::{ERROR_INVALID_PARAMETER, HANDLE};
use windows_sys::Win32::System::IO::{CancelIoEx, OVERLAPPED};

use super::ioctl::{self, Event};
use crate::emulation::bus::{Bus as SharedBus, BusError, Notification, TargetKind, XGamepad};

const XBOX360: (u16, u16) = (0x045E, 0x028E);
const DUALSHOCK4: (u16, u16) = (0x054C, 0x05C4);

/// The notification request a listener thread keeps in flight. Owned by the target, which
/// outlives the thread, so the target can cancel it.
struct Pending {
    overlapped: OVERLAPPED,
    event: Event,
}

pub struct Target {
    bus: Arc<SharedBus>,
    serial: u32,
    event: Event,
    kind: TargetKind,
    ds4_extended: bool,
    stop: Arc<AtomicBool>,
    pending: Box<Pending>,
    listener: Option<JoinHandle<()>>,
}

impl Target {
    pub fn plug(
        bus: Arc<SharedBus>,
        kind: TargetKind,
        on_notification: Box<dyn FnMut(Notification) + Send>,
    ) -> Result<Self, BusError> {
        let handle = bus.inner.handle;
        let event = Event::new();
        let (target_type, (vendor, product)) = match kind {
            TargetKind::Xbox360 => (ioctl::TARGET_XBOX360, XBOX360),
            TargetKind::DualShock4 => (ioctl::TARGET_DUALSHOCK4, DUALSHOCK4),
        };
        let mut plugin = ioctl::PluginTarget {
            size: mem::size_of::<ioctl::PluginTarget>() as u32,
            serial: 1,
            target_type,
            vendor,
            product,
        };
        // The bus takes the first free serial number; try them in turn.
        while unsafe { ioctl::call(handle, event.0, ioctl::PLUGIN_TARGET, &mut plugin, false) }.is_err() {
            plugin.serial += 1;
            if plugin.serial >= u16::MAX as u32 {
                return Err(BusError::NoFreeSlot);
            }
        }
        let serial = plugin.serial;

        let mut wait = ioctl::SerialOnly { size: 8, serial };
        if let Err(err) = unsafe { ioctl::call(handle, event.0, ioctl::WAIT_DEVICE_READY, &mut wait, false) } {
            // Buses before 1.17 lack this call; anything else is real.
            if err != ERROR_INVALID_PARAMETER {
                tracing::warn!(err, "virtual pad did not report ready");
            }
        }

        let mut pending = Box::new(Pending { overlapped: unsafe { mem::zeroed() }, event: Event::new() });
        pending.overlapped.hEvent = pending.event.0;
        let stop = Arc::new(AtomicBool::new(false));
        let listener = spawn_listener(
            bus.clone(),
            kind,
            serial,
            &mut pending.overlapped as *mut OVERLAPPED as usize,
            stop.clone(),
            on_notification,
        );
        tracing::info!(?kind, serial, "virtual pad plugged in");
        Ok(Self { bus, serial, event, kind, ds4_extended: true, stop, pending, listener: Some(listener) })
    }

    fn handle(&self) -> HANDLE {
        self.bus.inner.handle
    }

    pub fn submit_xbox(&mut self, report: &XGamepad) -> Result<(), BusError> {
        let mut req = ioctl::XusbSubmit { size: mem::size_of::<ioctl::XusbSubmit>() as u32, serial: self.serial, report: *report };
        unsafe { ioctl::call(self.handle(), self.event.0, ioctl::XUSB_SUBMIT_REPORT, &mut req, false) }
            .map_err(BusError::Call)
    }

    pub fn submit_ds4(&mut self, report: &[u8; 63]) -> Result<(), BusError> {
        if self.ds4_extended {
            let mut req = ioctl::Ds4SubmitEx {
                size: mem::size_of::<ioctl::Ds4SubmitEx>() as u32,
                serial: self.serial,
                report: *report,
            };
            match unsafe { ioctl::call(self.handle(), self.event.0, ioctl::DS4_SUBMIT_REPORT, &mut req, false) } {
                Ok(()) => return Ok(()),
                Err(err) => {
                    tracing::warn!(err, "bus refused the extended DS4 report; gyro and touchpad will not pass through");
                    self.ds4_extended = false;
                }
            }
        }
        let mut req = ioctl::Ds4Submit {
            size: mem::size_of::<ioctl::Ds4Submit>() as u32,
            serial: self.serial,
            report: [report[0], report[1], report[2], report[3]],
            buttons: u16::from_le_bytes([report[4], report[5]]),
            special: report[6] & 0x03,
            trigger_l: report[7],
            trigger_r: report[8],
        };
        unsafe { ioctl::call(self.handle(), self.event.0, ioctl::DS4_SUBMIT_REPORT, &mut req, false) }
            .map_err(BusError::Call)
    }

    pub fn user_index(&mut self) -> Option<u32> {
        if self.kind != TargetKind::Xbox360 {
            return None;
        }
        let mut req = ioctl::XusbUserIndex { size: 12, serial: self.serial, user_index: 0 };
        unsafe { ioctl::call(self.handle(), self.event.0, ioctl::XUSB_GET_USER_INDEX, &mut req, true) }
            .ok()
            .map(|()| req.user_index)
    }
}

impl Drop for Target {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        let mut unplug = ioctl::SerialOnly { size: 8, serial: self.serial };
        if let Err(err) = unsafe { ioctl::call(self.handle(), self.event.0, ioctl::UNPLUG_TARGET, &mut unplug, false) } {
            tracing::warn!(err, serial = self.serial, "virtual pad did not unplug");
        }
        unsafe { CancelIoEx(self.handle(), &self.pending.overlapped) };
        if let Some(listener) = self.listener.take() {
            let _ = listener.join();
        }
        tracing::info!(serial = self.serial, "virtual pad unplugged");
    }
}

/// Keeps one notification request in flight and reports each answer.
fn spawn_listener(
    bus: Arc<SharedBus>,
    kind: TargetKind,
    serial: u32,
    overlapped: usize,
    stop: Arc<AtomicBool>,
    mut on_notification: Box<dyn FnMut(Notification) + Send>,
) -> JoinHandle<()> {
    std::thread::Builder::new()
        .name(format!("vigem-notify-{serial}"))
        .spawn(move || {
            let handle = bus.inner.handle;
            let overlapped = overlapped as *mut OVERLAPPED;
            while !stop.load(Ordering::SeqCst) {
                let result = match kind {
                    TargetKind::Xbox360 => {
                        let mut req = ioctl::XusbNotification {
                            size: mem::size_of::<ioctl::XusbNotification>() as u32,
                            serial,
                            large_motor: 0,
                            small_motor: 0,
                            led_number: 0,
                        };
                        unsafe { ioctl::call_with(handle, overlapped, ioctl::XUSB_REQUEST_NOTIFICATION, &mut req, true) }
                            .map(|()| Notification { large_motor: req.large_motor, small_motor: req.small_motor, light: None })
                    }
                    TargetKind::DualShock4 => {
                        let mut req = ioctl::Ds4Notification {
                            size: mem::size_of::<ioctl::Ds4Notification>() as u32,
                            serial,
                            small_motor: 0,
                            large_motor: 0,
                            red: 0,
                            green: 0,
                            blue: 0,
                        };
                        unsafe { ioctl::call_with(handle, overlapped, ioctl::DS4_REQUEST_NOTIFICATION, &mut req, true) }
                            .map(|()| Notification {
                                large_motor: req.large_motor,
                                small_motor: req.small_motor,
                                light: Some(Color::new(req.red, req.green, req.blue)),
                            })
                    }
                };
                match result {
                    Ok(n) => on_notification(n),
                    // The target is gone or the request was cancelled.
                    Err(_) => break,
                }
            }
        })
        .expect("spawning a notification thread")
}

//! The bus's control codes and request layouts, and one way to call them.

use std::ffi::c_void;
use std::{mem, ptr};

use windows_sys::Win32::Foundation::{
    CloseHandle, ERROR_IO_PENDING, GetLastError, HANDLE, TRUE,
};
use windows_sys::Win32::System::IO::{DeviceIoControl, GetOverlappedResult, OVERLAPPED};
use windows_sys::Win32::System::Threading::CreateEventW;

pub const PLUGIN_TARGET: u32 = 0x2AA004;
pub const UNPLUG_TARGET: u32 = 0x2AA008;
pub const CHECK_VERSION: u32 = 0x2AA00C;
pub const WAIT_DEVICE_READY: u32 = 0x2AA010;
pub const XUSB_REQUEST_NOTIFICATION: u32 = 0x2AE804;
pub const XUSB_SUBMIT_REPORT: u32 = 0x2AA808;
pub const DS4_SUBMIT_REPORT: u32 = 0x2AA80C;
/// Write access only, though the bus answers in the output buffer.
pub const DS4_REQUEST_NOTIFICATION: u32 = 0x2AA810;
pub const XUSB_GET_USER_INDEX: u32 = 0x2AE81C;

pub const TARGET_XBOX360: i32 = 0;
pub const TARGET_DUALSHOCK4: i32 = 2;


#[repr(C)]
pub struct CheckVersion {
    pub size: u32,
    pub version: u32,
}

#[repr(C)]
pub struct PluginTarget {
    pub size: u32,
    pub serial: u32,
    pub target_type: i32,
    pub vendor: u16,
    pub product: u16,
}

/// Unplug and wait-ready share this shape.
#[repr(C)]
pub struct SerialOnly {
    pub size: u32,
    pub serial: u32,
}

#[repr(C)]
pub struct XusbSubmit {
    pub size: u32,
    pub serial: u32,
    pub report: crate::emulation::mapping::xbox::XGamepad,
}

#[repr(C)]
pub struct XusbNotification {
    pub size: u32,
    pub serial: u32,
    pub large_motor: u8,
    pub small_motor: u8,
    pub led_number: u8,
}

#[repr(C)]
pub struct XusbUserIndex {
    pub size: u32,
    pub serial: u32,
    pub user_index: u32,
}

/// The basic DS4 report: sticks, buttons, triggers.
#[repr(C)]
pub struct Ds4Submit {
    pub size: u32,
    pub serial: u32,
    pub report: [u8; 4],
    pub buttons: u16,
    pub special: u8,
    pub trigger_l: u8,
    pub trigger_r: u8,
}

/// The extended DS4 report, packed as the bus declares it: the whole 63-byte input report.
#[repr(C, packed)]
pub struct Ds4SubmitEx {
    pub size: u32,
    pub serial: u32,
    pub report: [u8; 63],
}

#[repr(C)]
pub struct Ds4Notification {
    pub size: u32,
    pub serial: u32,
    pub small_motor: u8,
    pub large_motor: u8,
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}

/// A Win32 event, closed when dropped.
pub struct Event(pub HANDLE);

impl Event {
    pub fn new() -> Self {
        Self(unsafe { CreateEventW(ptr::null(), 0, 0, ptr::null()) })
    }
}

impl Drop for Event {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.0) };
    }
}

// SAFETY: an event handle may be used from any thread.
unsafe impl Send for Event {}
unsafe impl Sync for Event {}

/// Sends `data` to the bus and waits for the answer. With `read_back` the bus writes its
/// answer into `data`.
///
/// # Safety
/// `device` must be an open overlapped handle to the bus and `event` a valid event.
pub unsafe fn call<T>(
    device: HANDLE,
    event: HANDLE,
    code: u32,
    data: &mut T,
    read_back: bool,
) -> Result<(), u32> {
    unsafe {
        let mut overlapped: OVERLAPPED = mem::zeroed();
        overlapped.hEvent = event;
        call_with(device, &mut overlapped, code, data, read_back)
    }
}

/// As [`call`], with a caller-owned `OVERLAPPED` so another thread may cancel it.
///
/// # Safety
/// As [`call`]; `overlapped` must stay in place until this returns.
pub unsafe fn call_with<T>(
    device: HANDLE,
    overlapped: *mut OVERLAPPED,
    code: u32,
    data: &mut T,
    read_back: bool,
) -> Result<(), u32> {
    unsafe {
        let size = mem::size_of::<T>() as u32;
        let buffer = data as *mut T as *mut c_void;
        let mut transferred = 0u32;
        let started = DeviceIoControl(
            device,
            code,
            buffer,
            size,
            if read_back { buffer } else { ptr::null_mut() },
            if read_back { size } else { 0 },
            &mut transferred,
            overlapped,
        );
        if started == 0 {
            let err = GetLastError();
            if err != ERROR_IO_PENDING {
                return Err(err);
            }
        }
        if GetOverlappedResult(device, overlapped, &mut transferred, TRUE) == 0 {
            return Err(GetLastError());
        }
        Ok(())
    }
}

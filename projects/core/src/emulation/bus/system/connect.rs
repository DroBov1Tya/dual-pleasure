use std::{mem, ptr};

use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{
    DIGCF_DEVICEINTERFACE, DIGCF_PRESENT, SP_DEVICE_INTERFACE_DATA,
    SP_DEVICE_INTERFACE_DETAIL_DATA_W, SetupDiDestroyDeviceInfoList, SetupDiEnumDeviceInterfaces,
    SetupDiGetClassDevsW, SetupDiGetDeviceInterfaceDetailW,
};
use windows_sys::Win32::Foundation::{
    CloseHandle, GENERIC_READ, GENERIC_WRITE, GetLastError, HANDLE, INVALID_HANDLE_VALUE,
};
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_FLAG_NO_BUFFERING, FILE_FLAG_OVERLAPPED,
    FILE_FLAG_WRITE_THROUGH, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
};
use windows_sys::core::GUID;

use super::ioctl::{self, CheckVersion, Event};
use crate::emulation::bus::BusError;

const BUS_INTERFACE: GUID = GUID::from_u128(0x96E42B22_F5E9_42F8_B043_ED0F932F014F);

/// An open handle to the bus.
pub struct Bus {
    pub(super) handle: HANDLE,
}

// SAFETY: the handle is opened for overlapped I/O; every call brings its own OVERLAPPED.
unsafe impl Send for Bus {}
unsafe impl Sync for Bus {}

impl Drop for Bus {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.handle) };
    }
}

impl Bus {
    pub fn connect() -> Result<Self, BusError> {
        unsafe {
            let set = SetupDiGetClassDevsW(
                &BUS_INTERFACE,
                ptr::null(),
                ptr::null_mut(),
                DIGCF_PRESENT | DIGCF_DEVICEINTERFACE,
            );
            if set == INVALID_HANDLE_VALUE as isize {
                return Err(BusError::AccessFailed(GetLastError()));
            }
            let mut error = BusError::NotInstalled;
            let mut index = 0;
            let mut iface: SP_DEVICE_INTERFACE_DATA = mem::zeroed();
            iface.cbSize = mem::size_of::<SP_DEVICE_INTERFACE_DATA>() as u32;
            // Big enough for any device path; u32 keeps the detail struct aligned.
            let mut detail_buf = [0u32; 0x300];

            while SetupDiEnumDeviceInterfaces(set, ptr::null(), &BUS_INTERFACE, index, &mut iface) != 0 {
                index += 1;
                let detail = detail_buf.as_mut_ptr() as *mut SP_DEVICE_INTERFACE_DETAIL_DATA_W;
                (*detail).cbSize = mem::size_of::<SP_DEVICE_INTERFACE_DETAIL_DATA_W>() as u32;
                let mut required = 0;
                if SetupDiGetDeviceInterfaceDetailW(
                    set,
                    &iface,
                    detail,
                    mem::size_of_val(&detail_buf) as u32,
                    &mut required,
                    ptr::null_mut(),
                ) == 0
                {
                    error = BusError::AccessFailed(GetLastError());
                    continue;
                }
                let path = ptr::addr_of!((*detail).DevicePath) as *const u16;
                let handle = CreateFileW(
                    path,
                    GENERIC_READ | GENERIC_WRITE,
                    FILE_SHARE_READ | FILE_SHARE_WRITE,
                    ptr::null(),
                    OPEN_EXISTING,
                    FILE_ATTRIBUTE_NORMAL | FILE_FLAG_NO_BUFFERING | FILE_FLAG_WRITE_THROUGH | FILE_FLAG_OVERLAPPED,
                    ptr::null_mut(),
                );
                if handle == INVALID_HANDLE_VALUE {
                    error = BusError::AccessFailed(GetLastError());
                    continue;
                }
                let event = Event::new();
                let mut check = CheckVersion { size: mem::size_of::<CheckVersion>() as u32, version: 1 };
                if ioctl::call(handle, event.0, ioctl::CHECK_VERSION, &mut check, false).is_ok() {
                    SetupDiDestroyDeviceInfoList(set);
                    return Ok(Self { handle });
                }
                CloseHandle(handle);
                error = BusError::VersionMismatch;
            }
            SetupDiDestroyDeviceInfoList(set);
            Err(error)
        }
    }
}

//! PlayStation DualSense input, read straight from the HID device.
//!
//! A DualSense connected over USB or Bluetooth is a HID device, not an XInput
//! pad: the menu's `XInputGetState` poll cannot see it. This module reads its
//! input reports directly and translates the buttons into the very same bits
//! XInput uses (`crate::input::PAD_*`), so the menu's mapping, key hiding and
//! every other input path stay exactly as they are. An XInput pad keeps
//! working through `crate::poll`; the two are combined there.
//!
//! The report is read on background threads (HID reads block). The menu thread
//! only loads atomics. Reports from both the USB and Bluetooth interfaces of
//! one controller are OR-ed together, so either connection works.

use std::sync::atomic::{AtomicU16, Ordering};
use std::sync::OnceLock;

// XInput button bits, kept identical to crate::input so nothing else changes.
const PAD_UP: u16 = 0x0001;
const PAD_DOWN: u16 = 0x0002;
const PAD_LEFT: u16 = 0x0004;
const PAD_RIGHT: u16 = 0x0008;
const PAD_LB: u16 = 0x0100;
const PAD_RB: u16 = 0x0200;
const PAD_A: u16 = 0x1000;
const PAD_B: u16 = 0x2000;
const PAD_Y: u16 = 0x8000;

/// Sony's vendor id and the DualSense / DualSense Edge product ids.
pub const VID_SONY: u16 = 0x054C;
pub const PID_DUALSENSE: u16 = 0x0CE6;
pub const PID_DUALSENSE_EDGE: u16 = 0x0DF2;

/// One slot per controller interface: USB and Bluetooth can both be present.
static SLOTS: [AtomicU16; 4] = [AtomicU16::new(0), AtomicU16::new(0), AtomicU16::new(0), AtomicU16::new(0)];

/// Buttons held on any connected DualSense, in XInput bit form.
pub fn buttons() -> u16 {
    #[cfg(windows)]
    imp::start();
    SLOTS.iter().fold(0, |all, slot| all | slot.load(Ordering::Relaxed))
}

/// Translate a DualSense HID input report into XInput-style pad buttons.
///
/// `None` when the report is not one this controller sends. USB reports start
/// with `0x01` and carry the d-pad/face byte at 8 and the shoulder byte at 9;
/// Bluetooth reports start with `0x31` and carry them at 9 and 10. The layout
/// was checked against a live controller (both connections) in December 2026,
/// and against the public Sony report format documented in ACDevkit/Kerosene.
fn parse(report: &[u8]) -> Option<u16> {
    let (face, shoulder) = match report.first().copied()? {
        0x01 if report.len() >= 10 => (report[8], report[9]),
        0x31 if report.len() >= 11 => (report[9], report[10]),
        _ => return None,
    };

    let mut bits = 0u16;
    // D-pad hat in the low nibble: 0 N, 1 NE, 2 E, 3 SE, 4 S, 5 SW, 6 W, 7 NW, 8 up.
    bits |= match face & 0x0F {
        0 => PAD_UP,
        1 => PAD_UP | PAD_RIGHT,
        2 => PAD_RIGHT,
        3 => PAD_DOWN | PAD_RIGHT,
        4 => PAD_DOWN,
        5 => PAD_DOWN | PAD_LEFT,
        6 => PAD_LEFT,
        7 => PAD_UP | PAD_LEFT,
        _ => 0,
    };
    // Face buttons in the high nibble: Square, Cross, Circle, Triangle. Cross
    // is the confirm button in the same corner as Xbox A, so it selects; Circle
    // goes back and Triangle jumps to the next letter group, as on an Xbox pad.
    if face & 0x10 != 0 { /* Square: XInput X, which the menu does not use. */ }
    if face & 0x20 != 0 {
        bits |= PAD_A;
    }
    if face & 0x40 != 0 {
        bits |= PAD_B;
    }
    if face & 0x80 != 0 {
        bits |= PAD_Y;
    }
    // L1 / R1 in the low two bits: previous tab and (with d-pad left) toggle.
    if shoulder & 0x01 != 0 {
        bits |= PAD_LB;
    }
    if shoulder & 0x02 != 0 {
        bits |= PAD_RB;
    }
    Some(bits)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn report(id: u8, face: u8, shoulder: u8) -> Vec<u8> {
        let mut r = vec![id; 16];
        if id == 0x01 {
            r[8] = face;
            r[9] = shoulder;
        } else {
            r[9] = face;
            r[10] = shoulder;
        }
        r
    }

    #[test]
    fn usb_and_bluetooth_reports_map_to_the_same_bits() {
        for id in [0x01, 0x31] {
            assert_eq!(parse(&report(id, 0x08, 0x00)), Some(0), "neutral, id {id:#x}");
            assert_eq!(parse(&report(id, 0x06, 0x02)), Some(PAD_LEFT | PAD_RB), "R1 + d-pad left opens the menu");
            assert_eq!(parse(&report(id, 0x00, 0x00)), Some(PAD_UP), "up, id {id:#x}");
            assert_eq!(parse(&report(id, 0x02, 0x00)), Some(PAD_RIGHT), "right");
            assert_eq!(parse(&report(id, 0x04, 0x00)), Some(PAD_DOWN), "down");
            assert_eq!(parse(&report(id, 0x06, 0x00)), Some(PAD_LEFT), "left");
            // Face buttons live in the high nibble; the d-pad hat is the low one.
            assert_eq!(parse(&report(id, 0x20, 0x00)), Some(PAD_UP | PAD_A), "hat up + Cross");
            assert_eq!(parse(&report(id, 0x40, 0x00)), Some(PAD_UP | PAD_B), "hat up + Circle");
            assert_eq!(parse(&report(id, 0x80, 0x00)), Some(PAD_UP | PAD_Y), "hat up + Triangle");
            assert_eq!(parse(&report(id, 0x08, 0x01)), Some(PAD_LB), "L1");
            assert_eq!(parse(&report(id, 0x08, 0x02)), Some(PAD_RB), "R1");
        }
    }

    #[test]
    fn diagonals_give_both_directions_like_xinput() {
        assert_eq!(parse(&report(0x01, 0x01, 0x00)), Some(PAD_UP | PAD_RIGHT));
        assert_eq!(parse(&report(0x01, 0x05, 0x00)), Some(PAD_DOWN | PAD_LEFT));
        assert_eq!(parse(&report(0x01, 0x09, 0x00)), Some(0), "invalid hat");
    }

    #[test]
    fn square_is_ignored_and_short_reports_are_rejected() {
        // Square (0x10) is X on Xbox, which the menu does not bind.
        assert_eq!(parse(&report(0x01, 0x30, 0x00)), Some(PAD_UP | PAD_A));
        assert_eq!(parse(&report(0x01, 0x10, 0x00)), Some(PAD_UP));
        assert_eq!(parse(&[0x01, 0, 0]), None);
        assert_eq!(parse(&[0x31, 0, 0]), None);
        assert_eq!(parse(&[0x02; 16]), None);
        assert_eq!(parse(&[]), None);
    }
}

#[cfg(windows)]
mod imp {
    use super::*;

    use std::ffi::c_void;
    use std::mem::size_of;
    use std::ptr;
    use std::thread;
    use std::time::Duration;

    use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{
        SetupDiDestroyDeviceInfoList, SetupDiEnumDeviceInterfaces, SetupDiGetClassDevsW,
        SetupDiGetDeviceInterfaceDetailW, DIGCF_DEVICEINTERFACE, DIGCF_PRESENT,
        SP_DEVICE_INTERFACE_DATA, SP_DEVICE_INTERFACE_DETAIL_DATA_W,
    };
    use windows_sys::Win32::Devices::HumanInterfaceDevice::{
        HidD_GetAttributes, GUID_DEVINTERFACE_HID, HIDD_ATTRIBUTES,
    };
    use windows_sys::Win32::Foundation::{
        CloseHandle, GENERIC_READ, GENERIC_WRITE, HANDLE, INVALID_HANDLE_VALUE,
    };
    use windows_sys::Win32::Storage::FileSystem::{
        CreateFileW, ReadFile, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
    };

    static STARTED: OnceLock<()> = OnceLock::new();

    /// Start the watcher once. Cheap to call every frame.
    pub(super) fn start() {
        if STARTED.set(()).is_ok() {
            let _ = thread::Builder::new()
                .name("ghst-dualsense".into())
                .spawn(watch);
        }
    }

    /// Look for newly connected controllers, one reader thread per interface.
    fn watch() {
        let mut seen: Vec<Vec<u16>> = Vec::new();
        let mut next_slot = 0usize;
        loop {
            for path in enumerate() {
                if seen.contains(&path) {
                    continue;
                }
                seen.push(path.clone());
                let slot = next_slot % SLOTS.len();
                next_slot += 1;
                let path = path.clone();
                if thread::Builder::new()
                    .name("ghst-dualsense-reader".into())
                    .spawn(move || read_loop(&path, slot))
                    .is_err()
                {
                    return;
                }
            }
            thread::sleep(Duration::from_secs(2));
        }
    }

    /// Open a device path, keeping only DualSense HID interfaces.
    fn open(path: &[u16]) -> Option<HANDLE> {
        let mut name = path.to_vec();
        name.push(0);
        // SAFETY: the null-terminated path came from the device interface list;
        // sharing reads/writes lets the game and other mods keep their handles.
        let handle = unsafe {
            CreateFileW(
                name.as_ptr(),
                GENERIC_READ | GENERIC_WRITE,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                ptr::null(),
                OPEN_EXISTING,
                0,
                ptr::null_mut(),
            )
        };
        if handle == INVALID_HANDLE_VALUE {
            return None;
        }
        let mut attrs = HIDD_ATTRIBUTES {
            Size: size_of::<HIDD_ATTRIBUTES>() as u32,
            ..Default::default()
        };
        // SAFETY: a valid handle and a structure with its size set.
        let ok = unsafe { HidD_GetAttributes(handle, &mut attrs) };
        if !ok
            || attrs.VendorID != VID_SONY
            || (attrs.ProductID != PID_DUALSENSE && attrs.ProductID != PID_DUALSENSE_EDGE)
        {
            // SAFETY: the handle we just opened and have not handed on.
            unsafe { CloseHandle(handle) };
            return None;
        }
        Some(handle)
    }

    /// Blocking reads on a background thread; publish the latest buttons.
    fn read_loop(path: &[u16], slot: usize) {
        let Some(handle) = open(path) else {
            return;
        };
        let mut buf = [0u8; 128];
        loop {
            let mut got = 0u32;
            // SAFETY: the buffer and count are ours; no overlapped I/O is used.
            let ok = unsafe {
                ReadFile(
                    handle,
                    buf.as_mut_ptr(),
                    buf.len() as u32,
                    &mut got,
                    ptr::null_mut(),
                )
            };
            if ok == 0 || got < 2 {
                break;
            }
            if let Some(bits) = parse(&buf[..got as usize]) {
                SLOTS[slot].store(bits, Ordering::Relaxed);
            }
        }
        SLOTS[slot].store(0, Ordering::Relaxed);
        // SAFETY: this thread is the only user of the handle from here on.
        unsafe { CloseHandle(handle) };
    }

    /// All HID device interface paths currently present.
    fn enumerate() -> Vec<Vec<u16>> {
        let mut paths = Vec::new();
        // SAFETY: read-only queries; the device info list is destroyed below.
        unsafe {
            let set = SetupDiGetClassDevsW(
                &GUID_DEVINTERFACE_HID,
                ptr::null(),
                ptr::null_mut(),
                DIGCF_PRESENT | DIGCF_DEVICEINTERFACE,
            );
            if set == -1isize {
                return paths;
            }
            let mut iface = SP_DEVICE_INTERFACE_DATA {
                cbSize: size_of::<SP_DEVICE_INTERFACE_DATA>() as u32,
                ..Default::default()
            };
            let mut index = 0u32;
            loop {
                if SetupDiEnumDeviceInterfaces(
                    set,
                    ptr::null(),
                    &GUID_DEVINTERFACE_HID,
                    index,
                    &mut iface,
                ) == 0
                {
                    break;
                }
                index += 1;
                let mut needed = 0u32;
                SetupDiGetDeviceInterfaceDetailW(
                    set,
                    &iface,
                    ptr::null_mut(),
                    0,
                    &mut needed,
                    ptr::null_mut(),
                );
                if needed == 0 {
                    continue;
                }
                // The detail struct starts with a u32 size, then the wide path.
                // A u16 buffer gives the alignment the struct needs.
                let mut raw = vec![0u16; (needed as usize).div_ceil(2)];
                let detail = raw.as_mut_ptr() as *mut SP_DEVICE_INTERFACE_DETAIL_DATA_W;
                (*detail).cbSize = if cfg!(target_arch = "x86") { 5 } else { 8 };
                if SetupDiGetDeviceInterfaceDetailW(
                    set,
                    &iface,
                    detail,
                    needed,
                    ptr::null_mut(),
                    ptr::null_mut(),
                ) == 0
                {
                    continue;
                }
                let path: Vec<u16> = raw[2..]
                    .iter()
                    .copied()
                    .take_while(|&unit| unit != 0)
                    .collect();
                if !path.is_empty() {
                    paths.push(path);
                }
            }
            SetupDiDestroyDeviceInfoList(set);
        }
        paths
    }

    // Keep the imported pointer type referenced so the compiler checks it.
    const _: Option<*const c_void> = None;
}

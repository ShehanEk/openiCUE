//! Sleep and wake notifications from Windows, handed to the draw loop.
//!
//! Windows calls `on_power` on its own thread. On sleep, if the user turned on
//! "Turn off lights during sleep", it asks the loop for black and waits briefly
//! until the loop has written it, because the PC sleeps soon after the callback
//! returns. On wake it tells the loop to redraw everything.
use std::ffi::c_void;
use std::sync::atomic::{AtomicU8, Ordering};
use std::time::{Duration, Instant};
use windows_sys::Win32::System::Power::{
    PowerRegisterSuspendResumeNotification, PowerUnregisterSuspendResumeNotification,
    DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    DEVICE_NOTIFY_CALLBACK, PBT_APMRESUMEAUTOMATIC, PBT_APMRESUMESUSPEND, PBT_APMSUSPEND,
};

/// What the draw loop should do next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Power {
    /// Draw as usual.
    Awake,
    /// Write black to every stick now, then call `dark`.
    GoDark,
    /// Black is written: draw nothing until the PC wakes.
    Dark,
    /// The PC just woke: redraw every stick, and expect a few failed writes.
    Woke,
}

const AWAKE: u8 = 0;
const GO_DARK: u8 = 1;
const DARK: u8 = 2;
const WOKE: u8 = 3;

static STATE: AtomicU8 = AtomicU8::new(AWAKE);

/// How long the sleep callback waits for black. The loop checks every frame
/// (100 ms) and black takes a few ms per stick; Windows allows about 2 s.
const DARK_WAIT: Duration = Duration::from_millis(1500);
const DARK_POLL: Duration = Duration::from_millis(10);

/// The loop's next step. Reading `Woke` resets it to `Awake`.
pub fn next() -> Power {
    match STATE.load(Ordering::Acquire) {
        GO_DARK => Power::GoDark,
        DARK => Power::Dark,
        WOKE => {
            // A sleep that starts meanwhile wins, so only reset WOKE itself.
            let _ = STATE.compare_exchange(WOKE, AWAKE, Ordering::AcqRel, Ordering::Acquire);
            Power::Woke
        }
        _ => Power::Awake,
    }
}

/// Tells the sleep callback that black is written.
pub fn dark() {
    let _ = STATE.compare_exchange(GO_DARK, DARK, Ordering::AcqRel, Ordering::Acquire);
}

unsafe extern "system" fn on_power(_context: *const c_void, kind: u32, _setting: *const c_void) -> u32 {
    match kind {
        PBT_APMSUSPEND if openicue_core::system::load_sleep_off() => {
            STATE.store(GO_DARK, Ordering::Release);
            let deadline = Instant::now() + DARK_WAIT;
            while STATE.load(Ordering::Acquire) == GO_DARK && Instant::now() < deadline {
                std::thread::sleep(DARK_POLL);
            }
        }
        // Both can arrive for one wake; the second is harmless.
        PBT_APMRESUMEAUTOMATIC | PBT_APMRESUMESUSPEND => STATE.store(WOKE, Ordering::Release),
        _ => {}
    }
    0
}

/// Keeps the notifications coming until dropped.
pub struct Registration {
    handle: *mut c_void,
    // Windows reads these while registered, so they live as long as the handle.
    _params: Box<DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS>,
}

/// `None` if Windows refuses; the engine then just draws without sleep handling.
pub fn register() -> Option<Registration> {
    let params = Box::new(DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS { Callback: Some(on_power), Context: std::ptr::null_mut() });
    let mut handle: *mut c_void = std::ptr::null_mut();
    // SAFETY: `params` is boxed and kept in the Registration, so it outlives
    // the registration; `handle` is a valid out pointer.
    let error = unsafe {
        PowerRegisterSuspendResumeNotification(DEVICE_NOTIFY_CALLBACK, (&*params as *const DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS).cast_mut().cast(), &mut handle)
    };
    (error == 0 && !handle.is_null()).then_some(Registration { handle, _params: params })
}

impl Drop for Registration {
    fn drop(&mut self) {
        // SAFETY: `handle` came from a successful registration and is unregistered once.
        unsafe { PowerUnregisterSuspendResumeNotification(self.handle as isize) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One test drives the shared state through a whole sleep, so tests
    /// running in parallel never see each other's state.
    #[test]
    fn a_sleep_and_wake_cycle() {
        assert_eq!(next(), Power::Awake);
        dark();
        assert_eq!(next(), Power::Awake, "dark without a request changes nothing");

        STATE.store(GO_DARK, Ordering::Release);
        assert_eq!(next(), Power::GoDark);
        assert_eq!(next(), Power::GoDark, "stays until black is written");
        dark();
        assert_eq!(next(), Power::Dark);

        STATE.store(WOKE, Ordering::Release);
        assert_eq!(next(), Power::Woke);
        assert_eq!(next(), Power::Awake, "Woke is reported once");
    }
}

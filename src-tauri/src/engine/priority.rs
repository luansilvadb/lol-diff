//! While a recommendation is worked out this process gives way to whatever else wants the
//! processor: the game first of all. The pages are drawn by processes of their own, which keep
//! theirs. It is set for the whole process because new threads do not inherit a thread's priority,
//! and the simulator starts its own.

#[cfg(windows)]
fn set(low: bool) {
    use windows_sys::Win32::System::Threading::{
        GetCurrentProcess, SetPriorityClass, BELOW_NORMAL_PRIORITY_CLASS, NORMAL_PRIORITY_CLASS,
    };
    let class = if low { BELOW_NORMAL_PRIORITY_CLASS } else { NORMAL_PRIORITY_CLASS };
    // SAFETY: the pseudo-handle of this process is always valid, and nothing is written.
    unsafe { SetPriorityClass(GetCurrentProcess(), class) };
}

#[cfg(not(windows))]
fn set(_: bool) {}

/// Low priority for as long as it is held.
pub struct GiveWay(());

impl GiveWay {
    pub fn now() -> Self {
        set(true);
        GiveWay(())
    }
}

impl Drop for GiveWay {
    fn drop(&mut self) {
        set(false);
    }
}

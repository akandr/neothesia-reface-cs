//! Playing a MIDI keyboard does not count as user activity, so the display would go to sleep in
//! the middle of a song.

#[cfg(target_os = "macos")]
mod imp {
    use objc2::{rc::Retained, runtime::ProtocolObject};
    use objc2_foundation::{NSActivityOptions, NSObjectProtocol, NSProcessInfo, NSString};

    /// Keeps the display on until dropped
    pub struct KeepAwake(Retained<ProtocolObject<dyn NSObjectProtocol>>);

    impl KeepAwake {
        pub fn new() -> Self {
            let options =
                NSActivityOptions::UserInitiated | NSActivityOptions::IdleDisplaySleepDisabled;
            let reason = NSString::from_str("Playing a song");
            Self(NSProcessInfo::processInfo().beginActivityWithOptions_reason(options, &reason))
        }
    }

    impl Drop for KeepAwake {
        fn drop(&mut self) {
            // SAFETY: It is the token we got from `beginActivityWithOptions_reason`
            unsafe { NSProcessInfo::processInfo().endActivity(&self.0) };
        }
    }
}

#[cfg(not(target_os = "macos"))]
mod imp {
    pub struct KeepAwake;

    impl KeepAwake {
        pub fn new() -> Self {
            Self
        }
    }
}

pub use imp::KeepAwake;

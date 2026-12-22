//! Operating-system specifics.

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use self::windows::{SystemWifi, claim_single_instance, show_error};

#[cfg(all(target_os = "macos", not(feature = "demo")))]
mod macos;
#[cfg(all(target_os = "macos", not(feature = "demo")))]
pub use macos::{SystemWifi, claim_single_instance, request_permission, show_error};

#[cfg(not(any(windows, all(target_os = "macos", not(feature = "demo")))))]
mod demo;
#[cfg(not(any(windows, all(target_os = "macos", not(feature = "demo")))))]
pub use demo::{SystemWifi, claim_single_instance, show_error};

//! Operating-system specifics.

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use self::windows::{SystemWifi, claim_single_instance, show_error};

#[cfg(not(windows))]
mod demo;
#[cfg(not(windows))]
pub use demo::{SystemWifi, claim_single_instance, show_error};

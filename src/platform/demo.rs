//! Simulated Wi-Fi so the tray can be developed off Windows. Never touches a radio.

use crate::switcher::Wifi;
use std::sync::Mutex;

static CURRENT: Mutex<Option<String>> = Mutex::new(None);

pub struct SystemWifi;

impl Wifi for SystemWifi {
    fn profiles(&self) -> Result<Vec<String>, String> {
        Ok(["Demo", "Demo-dev", "Demo-guest"].map(String::from).into())
    }
    fn current(&self) -> Result<Option<String>, String> {
        Ok(CURRENT.lock().unwrap().clone())
    }
    fn connect(&self, profile: &str) -> Result<(), String> {
        *CURRENT.lock().unwrap() = Some(profile.into());
        Ok(())
    }
}

pub fn claim_single_instance() -> bool {
    true
}

pub fn show_error(message: &str) {
    eprintln!("{message}");
}

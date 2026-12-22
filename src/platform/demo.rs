//! Simulated Wi-Fi for working on the tray. Never touches a radio.

use crate::switcher::Wifi;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// How long a joined network takes to become usable.
const ADDRESS_DELAY: Duration = Duration::from_secs(4);

static CURRENT: Mutex<Option<String>> = Mutex::new(None);
static JOINED_AT: Mutex<Option<Instant>> = Mutex::new(None);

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
        *JOINED_AT.lock().unwrap() = Some(Instant::now());
        Ok(())
    }
    fn ready(&self) -> bool {
        JOINED_AT
            .lock()
            .unwrap()
            .is_none_or(|joined| joined.elapsed() >= ADDRESS_DELAY)
    }
}

pub fn claim_single_instance() -> bool {
    true
}

pub fn show_error(message: &str) {
    eprintln!("{message}");
}

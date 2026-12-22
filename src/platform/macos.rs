//! macOS backend: `networksetup` joins with the saved login, CoreWLAN reads
//! the current network.

use crate::networksetup::{has_address, join, preferred_networks, wifi_device};
use crate::switcher::Wifi;
use objc2::rc::Retained;
use objc2_core_location::{CLAuthorizationStatus, CLLocationManager};
use objc2_core_wlan::{CWInterface, CWWiFiClient};
use objc2_foundation::NSString;
use std::fs::File;
use std::process::Command;
use std::thread::sleep;
use std::time::Duration;

const JOIN_TRIES: u32 = 4;
const AFTER_SCAN: Duration = Duration::from_millis(500);

pub struct SystemWifi;

impl Wifi for SystemWifi {
    fn profiles(&self) -> Result<Vec<String>, String> {
        let output = networksetup(&["-listpreferredwirelessnetworks", &device()?])?;
        Ok(preferred_networks(&output))
    }

    /// macOS hides the name unless this app may use Location Services.
    fn current(&self) -> Result<Option<String>, String> {
        let interface = interface()?;
        // SAFETY: plain property reads.
        unsafe {
            if !interface.powerOn() {
                return Ok(None);
            }
            match interface.ssid() {
                Some(name) => Ok(Some(name.to_string())),
                None if location_allowed() => Ok(None),
                None => Err(
                    "Allow Wi-Fi Swap in System Settings > Privacy & Security > \
                             Location Services to show the current network."
                        .into(),
                ),
            }
        }
    }

    fn connect(&self, profile: &str) -> Result<(), String> {
        let interface = interface()?;
        // SAFETY: plain property read.
        if !unsafe { interface.powerOn() } {
            return Err("Wi-Fi is turned off.".into());
        }
        let device = device()?;
        join(
            || networksetup(&["-setairportnetwork", &device, profile]),
            || {
                // Only refreshes the system's list, so a failed scan is harmless.
                let name = NSString::from_str(profile);
                // SAFETY: the name outlives this blocking call.
                let _ = unsafe { interface.scanForNetworksWithName_error(Some(&name)) };
                sleep(AFTER_SCAN);
            },
            JOIN_TRIES,
        )
    }

    /// If the check itself fails, trust the join rather than wait forever.
    fn ready(&self) -> bool {
        let nwi = Command::new("/usr/sbin/scutil").arg("--nwi").output();
        match (nwi, device()) {
            (Ok(nwi), Ok(device)) => has_address(&String::from_utf8_lossy(&nwi.stdout), &device),
            _ => true,
        }
    }
}

fn interface() -> Result<Retained<CWInterface>, String> {
    // SAFETY: the shared client may be used from any thread.
    unsafe { CWWiFiClient::sharedWiFiClient().interface() }
        .ok_or_else(|| "No Wi-Fi adapter was found.".into())
}

fn device() -> Result<String, String> {
    wifi_device(&networksetup(&["-listallhardwareports"])?)
        .map(String::from)
        .ok_or_else(|| "No Wi-Fi adapter was found.".into())
}

fn networksetup(args: &[&str]) -> Result<String, String> {
    let output = Command::new("/usr/sbin/networksetup")
        .args(args)
        .output()
        .map_err(|why| format!("Could not run networksetup: {why}"))?;
    let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(&output.stderr));
    if !output.status.success() && text.trim().is_empty() {
        return Err(format!("networksetup failed ({}).", output.status));
    }
    Ok(text)
}

fn location_allowed() -> bool {
    // SAFETY: reads this app's own permission.
    let status = unsafe { CLLocationManager::new().authorizationStatus() };
    status == CLAuthorizationStatus::AuthorizedAlways
        || status == CLAuthorizationStatus::AuthorizedWhenInUse
}

/// Keeps the location prompt alive.
pub struct Permission {
    _manager: Retained<CLLocationManager>,
}

/// Asks once for the access macOS needs to name networks. Call on the main thread.
pub fn request_permission() -> Permission {
    // SAFETY: the main thread runs the event loop, which the prompt needs.
    let manager = unsafe { CLLocationManager::new() };
    unsafe { manager.requestWhenInUseAuthorization() };
    Permission { _manager: manager }
}

/// False when another copy is already running. The lock lasts until exit.
pub fn claim_single_instance() -> bool {
    let Ok(file) = File::create(std::env::temp_dir().join("dev.onad.wifi-swap.lock")) else {
        return true;
    };
    let claimed = !matches!(file.try_lock(), Err(std::fs::TryLockError::WouldBlock));
    std::mem::forget(file);
    claimed
}

/// Blocks until dismissed, so call it off the UI thread.
pub fn show_error(message: &str) {
    let script = "on run argv\n\
                  activate\n\
                  display alert \"Wi-Fi Swap\" message (item 1 of argv) as warning\n\
                  end run";
    let _ = Command::new("/usr/bin/osascript")
        .args(["-e", script, "--", message])
        .output();
}

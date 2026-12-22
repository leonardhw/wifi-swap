//! Windows Native Wi-Fi backend.

use crate::switcher::Wifi;
use std::ffi::c_void;
use std::ptr::null_mut;
use windows::Networking::Connectivity::{NetworkConnectivityLevel, NetworkInformation};
use windows::Win32::Foundation::{
    ERROR_ACCESS_DENIED, ERROR_ALREADY_EXISTS, ERROR_INVALID_STATE, ERROR_NOT_FOUND,
    ERROR_SERVICE_NOT_ACTIVE, GetLastError, HANDLE, WIN32_ERROR,
};
use windows::Win32::NetworkManagement::WiFi::*;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::WindowsAndMessaging::{
    MB_ICONWARNING, MB_OK, MB_SETFOREGROUND, MB_TOPMOST, MessageBoxW,
};
use windows::core::{GUID, HSTRING, PCWSTR, w};

pub struct SystemWifi;

impl Wifi for SystemWifi {
    fn profiles(&self) -> Result<Vec<String>, String> {
        let client = Client::open()?;
        client.profiles(&client.interface()?.InterfaceGuid)
    }

    /// Prefers the SSID from Windows Runtime, which needs no location access.
    /// The Native Wi-Fi query does need it on newer Windows 11, so it is only
    /// used when a profile's name differs from its SSID.
    fn current(&self) -> Result<Option<String>, String> {
        let client = Client::open()?;
        let interface = client.interface()?;
        if interface.isState != wlan_interface_state_connected {
            return Ok(None);
        }
        let ssid = connected_ssid();
        if let Some(ssid) = &ssid
            && client.profiles(&interface.InterfaceGuid)?.contains(ssid)
        {
            return Ok(Some(ssid.clone()));
        }
        match client.connected_profile(&interface.InterfaceGuid) {
            Ok(name) => Ok(Some(name)),
            Err(why) => ssid.map(Some).ok_or(why),
        }
    }

    fn connect(&self, profile: &str) -> Result<(), String> {
        let client = Client::open()?;
        let guid = client.interface()?.InterfaceGuid;
        let name = HSTRING::from(profile);
        let request = WLAN_CONNECTION_PARAMETERS {
            wlanConnectionMode: wlan_connection_mode_profile,
            strProfile: PCWSTR(name.as_ptr()),
            pDot11Ssid: null_mut(),
            pDesiredBssidList: null_mut(),
            dot11BssType: dot11_BSS_type_any,
            dwFlags: 0,
        };
        // SAFETY: every pointer outlives the call.
        check(unsafe { WlanConnect(client.0, &guid, &request, None) })
    }
}

fn connected_ssid() -> Option<String> {
    let profiles = NetworkInformation::GetConnectionProfiles().ok()?;
    profiles.into_iter().find_map(|profile| {
        let connected = profile.IsWlanConnectionProfile().ok()?
            && profile.GetNetworkConnectivityLevel().ok()? != NetworkConnectivityLevel::None;
        if !connected {
            return None;
        }
        let details = profile.WlanConnectionProfileDetails().ok()?;
        let ssid = details.GetConnectedSsid().ok()?.to_string_lossy();
        (!ssid.is_empty()).then_some(ssid)
    })
}

/// An open Native Wi-Fi session, closed on drop.
struct Client(HANDLE);

impl Client {
    fn open() -> Result<Self, String> {
        let (mut version, mut handle) = (0, HANDLE::default());
        // SAFETY: both out-pointers are valid.
        check(unsafe { WlanOpenHandle(WLAN_API_VERSION_2_0, None, &mut version, &mut handle) })?;
        Ok(Self(handle))
    }

    /// The first Wi-Fi adapter.
    fn interface(&self) -> Result<WLAN_INTERFACE_INFO, String> {
        let mut list = WlanMemory::<WLAN_INTERFACE_INFO_LIST>(null_mut());
        // SAFETY: on success `list` holds `dwNumberOfItems` contiguous entries.
        unsafe {
            check(WlanEnumInterfaces(self.0, None, &mut list.0))?;
            if (*list.0).dwNumberOfItems == 0 {
                return Err("No Wi-Fi adapter was found.".into());
            }
            Ok((&raw const (*list.0).InterfaceInfo)
                .cast::<WLAN_INTERFACE_INFO>()
                .read())
        }
    }

    fn profiles(&self, interface: &GUID) -> Result<Vec<String>, String> {
        let mut list = WlanMemory::<WLAN_PROFILE_INFO_LIST>(null_mut());
        // SAFETY: as above; the raw pointer keeps access to the whole allocation.
        unsafe {
            check(WlanGetProfileList(self.0, interface, None, &mut list.0))?;
            let first = (&raw const (*list.0).ProfileInfo).cast::<WLAN_PROFILE_INFO>();
            Ok((0..(*list.0).dwNumberOfItems as usize)
                .map(|i| from_wide(&(*first.add(i)).strProfileName))
                .collect())
        }
    }

    fn connected_profile(&self, interface: &GUID) -> Result<String, String> {
        let mut data = WlanMemory::<c_void>(null_mut());
        let mut size = 0;
        // SAFETY: this opcode returns a WLAN_CONNECTION_ATTRIBUTES on success.
        unsafe {
            check(WlanQueryInterface(
                self.0,
                interface,
                wlan_intf_opcode_current_connection,
                None,
                &mut size,
                &mut data.0,
                None,
            ))?;
            let attributes = data.0.cast::<WLAN_CONNECTION_ATTRIBUTES>();
            Ok(from_wide(&(*attributes).strProfileName))
        }
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        // SAFETY: the handle came from WlanOpenHandle and is closed once.
        unsafe { WlanCloseHandle(self.0, None) };
    }
}

/// Memory allocated by the WLAN API, freed on drop.
struct WlanMemory<T>(*mut T);

impl<T> Drop for WlanMemory<T> {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: allocated by the WLAN API and freed once.
            unsafe { WlanFreeMemory(self.0.cast()) };
        }
    }
}

fn from_wide(buffer: &[u16]) -> String {
    let end = buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len());
    String::from_utf16_lossy(&buffer[..end])
}

fn check(code: u32) -> Result<(), String> {
    match WIN32_ERROR(code) {
        WIN32_ERROR(0) => Ok(()),
        ERROR_ACCESS_DENIED => Err(
            "Windows denied access. Check Settings > Privacy & security > \
             Location, or your company's policy."
                .into(),
        ),
        ERROR_NOT_FOUND => Err("That network is no longer saved in Windows.".into()),
        ERROR_SERVICE_NOT_ACTIVE => Err("The Windows Wi-Fi service is not running.".into()),
        ERROR_INVALID_STATE => Err("The Wi-Fi adapter is off or not ready.".into()),
        other => Err(format!(
            "{} (error {code})",
            other.to_hresult().message().trim()
        )),
    }
}

/// False when another copy is already running. The mutex lasts until exit.
pub fn claim_single_instance() -> bool {
    // SAFETY: the name is a static string; GetLastError is read straight after.
    unsafe {
        let mutex = CreateMutexW(None, true, w!("Local\\dev.onad.wifi-swap"));
        !(mutex.is_ok() && GetLastError() == ERROR_ALREADY_EXISTS)
    }
}

/// Blocks until dismissed, so call it off the UI thread.
pub fn show_error(message: &str) {
    let text = HSTRING::from(message);
    let style = MB_OK | MB_ICONWARNING | MB_SETFOREGROUND | MB_TOPMOST;
    // SAFETY: both strings outlive the call.
    unsafe { MessageBoxW(None, &text, w!("Wi-Fi Swap"), style) };
}

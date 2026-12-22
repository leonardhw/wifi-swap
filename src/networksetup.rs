//! Understands macOS's `networksetup`, which joins saved networks by name.

/// The device behind the Wi-Fi port, such as `en0`.
pub fn wifi_device(ports: &str) -> Option<&str> {
    let mut lines = ports.lines();
    lines.find(|line| *line == "Hardware Port: Wi-Fi")?;
    lines.next()?.strip_prefix("Device: ")
}

/// Network names are tab-indented below a heading.
pub fn preferred_networks(output: &str) -> Vec<String> {
    output
        .lines()
        .filter_map(|line| line.strip_prefix('\t'))
        .map(String::from)
        .collect()
}

/// Joins a network, rescanning while macOS says it cannot find it.
/// `networksetup` prints nothing on success and can exit 0 on failure, so the
/// output decides.
pub fn join(
    attempt: impl Fn() -> Result<String, String>,
    rescan: impl Fn(),
    tries: u32,
) -> Result<(), String> {
    let mut output = String::new();
    for tried in 0..tries {
        if tried > 0 {
            rescan();
        }
        output = attempt()?.trim().to_owned();
        if output.is_empty() {
            return Ok(());
        }
        if !output.starts_with("Could not find network") {
            break;
        }
    }
    Err(output)
}

/// Whether `scutil --nwi` lists a usable address for the device.
pub fn has_address(nwi: &str, device: &str) -> bool {
    let mut current = "";
    nwi.lines().any(|line| {
        let Some((key, value)) = line.split_once(" : ") else {
            return false;
        };
        match key.trim() {
            "address" => current == device && !value.trim().starts_with("169.254."),
            "reach" => false,
            name => {
                current = name;
                false
            }
        }
    })
}

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use wifi_swap::networksetup::{join, preferred_networks, wifi_device};

const NOT_FOUND: &str = "Could not find network Office-dev.\n";

/// Runs `join` against scripted replies; returns the result, joins and rescans.
fn run(replies: &[&str], tries: u32) -> (Result<(), String>, usize, u32) {
    let replies: RefCell<VecDeque<String>> =
        RefCell::new(replies.iter().map(|r| r.to_string()).collect());
    let total = replies.borrow().len();
    let rescans = Cell::new(0);
    let result = join(
        || Ok(replies.borrow_mut().pop_front().expect("unexpected join")),
        || rescans.set(rescans.get() + 1),
        tries,
    );
    let joins = total - replies.borrow().len();
    (result, joins, rescans.get())
}

#[test]
fn finds_the_wifi_device_among_other_ports() {
    let output = "\nHardware Port: Ethernet\nDevice: en0\nEthernet Address: 00:00:00:00:00:00\n\n\
                  Hardware Port: Wi-Fi\nDevice: en1\nEthernet Address: 00:00:00:00:00:01\n";
    assert_eq!(wifi_device(output), Some("en1"));
}

#[test]
fn finds_no_device_without_a_wifi_port() {
    assert_eq!(wifi_device("Hardware Port: Ethernet\nDevice: en0\n"), None);
}

#[test]
fn lists_preferred_networks_without_the_heading() {
    let output = "Preferred networks on en0:\n\tOffice\n\tOffice-dev\n\tGuest - 5G\n";
    assert_eq!(
        preferred_networks(output),
        ["Office", "Office-dev", "Guest - 5G"]
    );
}

#[test]
fn keeps_spaces_that_belong_to_a_network_name() {
    let output = "Preferred networks on en0:\n\t Office \n";
    assert_eq!(preferred_networks(output), [" Office "]);
}

#[test]
fn no_output_means_joined() {
    assert_eq!(run(&[""], 4), (Ok(()), 1, 0));
}

#[test]
fn rescans_and_retries_when_the_network_is_not_found() {
    assert_eq!(run(&[NOT_FOUND, NOT_FOUND, ""], 4), (Ok(()), 3, 2));
}

#[test]
fn gives_up_when_the_network_is_never_found() {
    let (result, joins, _) = run(&[NOT_FOUND, NOT_FOUND], 2);
    assert_eq!(result, Err("Could not find network Office-dev.".into()));
    assert_eq!(joins, 2);
}

#[test]
fn does_not_retry_other_failures() {
    let failure = "Failed to join network Office-dev.\nError: -3900\n";
    let (result, joins, rescans) = run(&[failure], 4);
    assert_eq!(
        result,
        Err("Failed to join network Office-dev.\nError: -3900".into())
    );
    assert_eq!((joins, rescans), (1, 0));
}

const NWI: &str = "Network information

IPv4 network interface information
     en0 : flags      : 0x7 (IPv4,IPv6,DNS)
           address    : 192.0.2.10
           reach      : 0x00000002 (Reachable)

   REACH : flags 0x00000002 (Reachable)

IPv6 network interface information
     en7 : flags      : 0x7 (IPv4,IPv6,DNS)
           address    : 2001:db8::10
           reach      : 0x00000002 (Reachable)

Network interfaces: en0 en7 en1
";

#[test]
fn a_device_with_an_ipv4_or_ipv6_address_is_usable() {
    assert!(wifi_swap::networksetup::has_address(NWI, "en0"));
    assert!(wifi_swap::networksetup::has_address(NWI, "en7"));
}

#[test]
fn a_device_without_an_address_is_not_usable() {
    assert!(!wifi_swap::networksetup::has_address(NWI, "en1"));
    assert!(!wifi_swap::networksetup::has_address("", "en0"));
}

#[test]
fn a_self_assigned_address_is_not_usable() {
    let nwi = NWI.replace("192.0.2.10", "169.254.3.4");
    assert!(!wifi_swap::networksetup::has_address(&nwi, "en0"));
}

use std::cell::RefCell;
use std::collections::VecDeque;
use std::time::Duration;
use wifi_swap::switcher::{Policy, Status, SwitchError, Wifi, next_target, status, switch_to};

/// Scripted Wi-Fi: each `connect` pops an outcome; `current` reports the result.
struct FakeWifi {
    current: RefCell<Option<String>>,
    outcomes: RefCell<VecDeque<Outcome>>,
    connects: RefCell<Vec<String>>,
}

enum Outcome {
    Joins,
    AcceptedButNeverJoins,
    Rejected(&'static str),
}

impl FakeWifi {
    fn new(current: Option<&str>, outcomes: Vec<Outcome>) -> Self {
        Self {
            current: RefCell::new(current.map(str::to_owned)),
            outcomes: RefCell::new(outcomes.into()),
            connects: RefCell::default(),
        }
    }
}

impl Wifi for FakeWifi {
    fn profiles(&self) -> Result<Vec<String>, String> {
        Ok(vec!["Office".into(), "Office-dev".into()])
    }
    fn current(&self) -> Result<Option<String>, String> {
        Ok(self.current.borrow().clone())
    }
    fn connect(&self, profile: &str) -> Result<(), String> {
        self.connects.borrow_mut().push(profile.into());
        match self
            .outcomes
            .borrow_mut()
            .pop_front()
            .expect("unexpected connect")
        {
            Outcome::Joins => {
                *self.current.borrow_mut() = Some(profile.into());
                Ok(())
            }
            Outcome::AcceptedButNeverJoins => Ok(()),
            Outcome::Rejected(why) => Err(why.into()),
        }
    }
}

const FAST: Policy = Policy {
    attempts: 2,
    polls_per_attempt: 3,
    poll_interval: Duration::ZERO,
};

fn pair() -> Option<(&'static str, &'static str)> {
    Some(("Office", "Office-dev"))
}

#[test]
fn swaps_from_a_to_b() {
    assert_eq!(next_target(pair(), Some("Office")), Some("Office-dev"));
}

#[test]
fn swaps_from_b_to_a() {
    assert_eq!(next_target(pair(), Some("Office-dev")), Some("Office"));
}

#[test]
fn goes_to_a_from_any_other_network() {
    assert_eq!(next_target(pair(), Some("Home")), Some("Office"));
}

#[test]
fn goes_to_a_when_disconnected() {
    assert_eq!(next_target(pair(), None), Some("Office"));
}

#[test]
fn has_no_target_until_a_pair_is_chosen() {
    assert_eq!(next_target(None, Some("Office")), None);
}

#[test]
fn succeeds_once_the_network_is_joined() {
    let wifi = FakeWifi::new(Some("Office"), vec![Outcome::Joins]);
    assert_eq!(switch_to(&wifi, "Office-dev", FAST), Ok(()));
    assert_eq!(wifi.connects.borrow().len(), 1);
}

#[test]
fn retries_when_the_first_request_is_rejected() {
    let wifi = FakeWifi::new(
        Some("Office"),
        vec![Outcome::Rejected("busy"), Outcome::Joins],
    );
    assert_eq!(switch_to(&wifi, "Office-dev", FAST), Ok(()));
    assert_eq!(wifi.connects.borrow().len(), 2);
}

#[test]
fn retries_when_accepted_but_never_joined() {
    let wifi = FakeWifi::new(
        Some("Office"),
        vec![Outcome::AcceptedButNeverJoins, Outcome::Joins],
    );
    assert_eq!(switch_to(&wifi, "Office-dev", FAST), Ok(()));
    assert_eq!(wifi.connects.borrow().len(), 2);
}

#[test]
fn reports_a_timeout_after_the_last_attempt() {
    let wifi = FakeWifi::new(
        Some("Office"),
        vec![
            Outcome::AcceptedButNeverJoins,
            Outcome::AcceptedButNeverJoins,
        ],
    );
    assert_eq!(
        switch_to(&wifi, "Office-dev", FAST),
        Err(SwitchError::TimedOut)
    );
}

#[test]
fn reports_the_system_error_when_every_attempt_is_rejected() {
    let wifi = FakeWifi::new(
        None,
        vec![Outcome::Rejected("busy"), Outcome::Rejected("no radio")],
    );
    assert_eq!(
        switch_to(&wifi, "Office", FAST),
        Err(SwitchError::Rejected("no radio".into()))
    );
}

#[test]
fn does_not_reconnect_when_already_on_the_target() {
    let wifi = FakeWifi::new(Some("Office"), vec![]);
    assert_eq!(switch_to(&wifi, "Office", FAST), Ok(()));
    assert!(wifi.connects.borrow().is_empty());
}

/// Windows 11 refuses to name the current network when location access is off.
struct BlindWifi(RefCell<u32>);

impl Wifi for BlindWifi {
    fn profiles(&self) -> Result<Vec<String>, String> {
        Ok(vec![])
    }
    fn current(&self) -> Result<Option<String>, String> {
        Err("location is off".into())
    }
    fn connect(&self, _: &str) -> Result<(), String> {
        *self.0.borrow_mut() += 1;
        Ok(())
    }
}

#[test]
fn still_connects_once_when_the_current_network_is_unreadable() {
    let wifi = BlindWifi(RefCell::new(0));
    assert_eq!(
        switch_to(&wifi, "Office", FAST),
        Err(SwitchError::Unverified("location is off".into()))
    );
    assert_eq!(*wifi.0.borrow(), 1);
}

#[test]
fn status_names_the_slot_in_use() {
    assert_eq!(status(pair(), Some("Office")), Status::A);
    assert_eq!(status(pair(), Some("Office-dev")), Status::B);
    assert_eq!(status(pair(), Some("Home")), Status::Other);
    assert_eq!(status(None, Some("Office")), Status::Other);
    assert_eq!(status(pair(), None), Status::Disconnected);
}

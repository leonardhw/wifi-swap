//! Platform-independent swap logic.

use std::thread::sleep;
use std::time::Duration;

/// What the app needs from the operating system. Only saved profiles are used,
/// so passwords never pass through here.
pub trait Wifi {
    fn profiles(&self) -> Result<Vec<String>, String>;
    /// The connected profile, or `None` when disconnected.
    fn current(&self) -> Result<Option<String>, String>;
    /// Request a connection. `Ok` means accepted, not joined.
    fn connect(&self, profile: &str) -> Result<(), String>;
}

#[derive(Clone, Copy)]
pub struct Policy {
    pub attempts: u32,
    pub polls_per_attempt: u32,
    pub poll_interval: Duration,
}

impl Default for Policy {
    /// Two attempts of 10 seconds: enterprise sign-in can take several seconds.
    fn default() -> Self {
        Self {
            attempts: 2,
            polls_per_attempt: 20,
            poll_interval: Duration::from_millis(500),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SwitchError {
    /// The system refused every attempt.
    Rejected(String),
    /// Accepted, but the network was never joined.
    TimedOut,
    /// Accepted, but the system won't say which network is in use.
    Unverified(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    A,
    B,
    Other,
    Disconnected,
}

pub fn status(pair: Option<(&str, &str)>, current: Option<&str>) -> Status {
    match (pair, current) {
        (_, None) => Status::Disconnected,
        (Some((a, _)), Some(now)) if now == a => Status::A,
        (Some((_, b)), Some(now)) if now == b => Status::B,
        _ => Status::Other,
    }
}

/// The network a swap should go to: B when on A, otherwise A.
pub fn next_target<'a>(pair: Option<(&'a str, &'a str)>, current: Option<&str>) -> Option<&'a str> {
    pair.map(|(a, b)| if current == Some(a) { b } else { a })
}

/// Connect to `target` and wait until it is really joined, retrying if needed.
pub fn switch_to(wifi: &dyn Wifi, target: &str, policy: Policy) -> Result<(), SwitchError> {
    let joined = || wifi.current().map(|now| now.as_deref() == Some(target));
    if joined() == Ok(true) {
        return Ok(());
    }
    let mut last_error = SwitchError::TimedOut;
    for _ in 0..policy.attempts {
        if let Err(why) = wifi.connect(target) {
            last_error = SwitchError::Rejected(why);
            sleep(policy.poll_interval);
            continue;
        }
        last_error = SwitchError::TimedOut;
        for _ in 0..policy.polls_per_attempt {
            sleep(policy.poll_interval);
            match joined() {
                Ok(true) => return Ok(()),
                Ok(false) => {}
                Err(why) => return Err(SwitchError::Unverified(why)),
            }
        }
    }
    Err(last_error)
}

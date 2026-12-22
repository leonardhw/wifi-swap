//! Menu commands and their string ids.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Swap,
    Connect(String),
    SetA(String),
    SetB(String),
    ToggleAutostart,
    Quit,
}

impl Command {
    pub fn id(&self) -> String {
        match self {
            Self::Swap => "swap".into(),
            Self::Connect(name) => format!("connect:{name}"),
            Self::SetA(name) => format!("a:{name}"),
            Self::SetB(name) => format!("b:{name}"),
            Self::ToggleAutostart => "autostart".into(),
            Self::Quit => "quit".into(),
        }
    }

    pub fn parse(id: &str) -> Option<Self> {
        Some(match id.split_once(':') {
            Some(("connect", name)) => Self::Connect(name.into()),
            Some(("a", name)) => Self::SetA(name.into()),
            Some(("b", name)) => Self::SetB(name.into()),
            _ => match id {
                "swap" => Self::Swap,
                "autostart" => Self::ToggleAutostart,
                "quit" => Self::Quit,
                _ => return None,
            },
        })
    }
}

/// Menus treat a single `&` as a keyboard-shortcut marker.
pub fn label(name: &str) -> String {
    name.replace('&', "&&")
}

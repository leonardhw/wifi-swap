use wifi_swap::menu::{Command, label};

#[test]
fn commands_survive_the_trip_through_a_menu_id() {
    for command in [
        Command::Swap,
        Command::Connect("Office: 5G".into()),
        Command::SetA("Office".into()),
        Command::SetB("Office-dev".into()),
        Command::ToggleAutostart,
        Command::Quit,
    ] {
        assert_eq!(Command::parse(&command.id()), Some(command));
    }
}

#[test]
fn unknown_ids_are_ignored() {
    assert_eq!(Command::parse("nonsense"), None);
}

#[test]
fn ampersands_in_network_names_are_shown_literally() {
    assert_eq!(label("R&D"), "R&&D");
}

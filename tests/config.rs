use std::path::PathBuf;
use wifi_swap::config::Config;

fn temp_file(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("wifi-swap-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir.join("nested").join("config.json")
}

#[test]
fn missing_file_loads_defaults() {
    let config = Config::load(&temp_file("missing")).unwrap();
    assert_eq!(config.pair(), None);
    assert_eq!(config.hotkey, "Ctrl+Alt+KeyW");
}

#[test]
fn saved_config_round_trips() {
    let path = temp_file("roundtrip");
    let mut config = Config::default();
    config.set_a("Office");
    config.set_b("Kantor \u{2013} dev");
    config.save(&path).unwrap();
    assert_eq!(Config::load(&path).unwrap(), config);
}

#[test]
fn corrupt_file_is_an_error_not_silently_reset() {
    let path = temp_file("corrupt");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, "{oops").unwrap();
    assert!(Config::load(&path).is_err());
}

#[test]
fn pair_needs_both_networks() {
    let mut config = Config::default();
    config.set_a("Office");
    assert_eq!(config.pair(), None);
    config.set_b("Office-dev");
    assert_eq!(config.pair(), Some(("Office", "Office-dev")));
}

#[test]
fn choosing_the_other_slots_network_exchanges_them() {
    let mut config = Config::default();
    config.set_a("Office");
    config.set_b("Office-dev");
    config.set_a("Office-dev");
    assert_eq!(config.pair(), Some(("Office-dev", "Office")));
}

#[test]
fn both_slots_never_hold_the_same_network() {
    let mut config = Config::default();
    config.set_a("Office");
    config.set_b("Office");
    assert_eq!(config.pair(), None);
}

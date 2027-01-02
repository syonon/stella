use stella_core::{ServerSettings, SettingsError};

#[test]
fn keeps_the_entered_japanese_session_name() {
    let name = " 夜の島・探索隊 ";
    let settings = ServerSettings::from_input(name, "7777").unwrap();

    assert_eq!(settings.session_name(), name);
    assert_eq!(settings.game_port().get(), 7777);
}

#[test]
fn accepts_both_port_boundaries_with_surrounding_whitespace() {
    for (port, expected) in [(" 1 ", 1), (" 65535 ", 65535)] {
        let settings = ServerSettings::from_input("夜の島", port).unwrap();
        assert_eq!(settings.game_port().get(), expected);
    }
}

#[test]
fn rejects_a_blank_session_name() {
    assert_eq!(
        ServerSettings::from_input("　", "7777"),
        Err(SettingsError::EmptySessionName),
    );
}

#[test]
fn rejects_ports_outside_the_valid_range() {
    for port in ["0", "65536"] {
        assert_eq!(
            ServerSettings::from_input("夜の島", port),
            Err(SettingsError::InvalidGamePort),
        );
    }
}

pub mod mock_logs;

use std::num::NonZeroU16;

#[derive(Debug, PartialEq, Eq)]
pub struct ServerSettings {
    pub session_name: String,
    pub game_port: NonZeroU16,
}

#[derive(Debug, PartialEq, Eq)]
pub enum SettingsError {
    EmptySessionName,
    InvalidGamePort,
}

impl ServerSettings {
    pub fn from_input(session_name: &str, game_port: &str) -> Result<Self, SettingsError> {
        if session_name.trim().is_empty() {
            return Err(SettingsError::EmptySessionName);
        }

        let game_port = game_port
            .trim()
            .parse()
            .map_err(|_| SettingsError::InvalidGamePort)?;

        Ok(Self {
            session_name: session_name.to_owned(),
            game_port,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_entered_japanese_session_name() {
        let name = " 夜の島・探索隊 ";
        let settings = ServerSettings::from_input(name, "7777").unwrap();

        assert_eq!(settings.session_name, name);
        assert_eq!(settings.game_port.get(), 7777);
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
}

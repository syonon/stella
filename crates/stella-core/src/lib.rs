pub mod recent_logs;

use std::num::NonZeroU16;

/// Validated server settings created with [`ServerSettings::from_input`].
///
/// ```compile_fail,E0451
/// use std::num::NonZeroU16;
/// use stella_core::ServerSettings;
///
/// let _ = ServerSettings {
///     session_name: String::new(),
///     game_port: NonZeroU16::MIN,
/// };
/// ```
///
/// ```compile_fail,E0616
/// use stella_core::ServerSettings;
///
/// let mut settings = ServerSettings::from_input("Stella", "7777").unwrap();
/// settings.session_name.clear();
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct ServerSettings {
    session_name: String,
    game_port: NonZeroU16,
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

    pub fn session_name(&self) -> &str {
        &self.session_name
    }

    pub fn game_port(&self) -> NonZeroU16 {
        self.game_port
    }
}

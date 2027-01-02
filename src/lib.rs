use std::{path::PathBuf, time::Duration};

pub mod assets;
pub mod overview;
pub mod settings;
pub mod ui;

mod samples;

use samples::sample_servers;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Page {
    #[default]
    Overview,
    Server,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ServerId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServerStatus {
    Running { uptime: Duration },
    Stopped,
    RunningError,
    StoppedError,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Map {
    TheIsland,
    Ragnarok,
    ScorchedEarth,
    Aberration,
    TheCenter,
    Other(String),
}

impl Map {
    pub fn name(&self) -> &str {
        match self {
            Self::TheIsland => "The Island",
            Self::Ragnarok => "Ragnarok",
            Self::ScorchedEarth => "Scorched Earth",
            Self::Aberration => "Aberration",
            Self::TheCenter => "The Center",
            Self::Other(name) => name,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct ServerSettings {
    pub player_password: Option<String>,
    pub admin_password: Option<String>,
    pub max_players: u16,
    pub game_port: u16,
    pub rcon_port: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Participation {
    Known { current: u16, capacity: u16 },
    Unknown,
    Offline,
}

#[derive(Debug, Clone)]
pub struct Server {
    pub id: ServerId,
    pub session_name: String,
    pub cluster_name: Option<String>,
    pub status: ServerStatus,
    pub map: Map,
    pub participation: Participation,
    pub last_save: Option<String>,
    pub last_backup: Option<String>,
    pub memory_gb: Option<f32>,
    pub folder_gb: Option<f32>,
    pub location: PathBuf,
    pub favorite: bool,
    pub settings: ServerSettings,
}

#[derive(Debug, Default)]
pub struct AppState {
    servers: Vec<Server>,
    settings_edits: settings::SettingsEdits,
    page: Page,
    selected_server_id: Option<ServerId>,
    memory_usage_percent: Option<u8>,
}

impl AppState {
    pub fn empty() -> Self {
        Self::default()
    }

    pub fn sample() -> Self {
        Self {
            servers: sample_servers(),
            settings_edits: settings::SettingsEdits::sample(),
            selected_server_id: Some(samples::ISLAND_ID),
            memory_usage_percent: Some(72),
            ..Self::default()
        }
    }

    pub fn page(&self) -> Page {
        self.page
    }

    pub fn navigate(&mut self, page: Page) {
        self.page = page;
    }

    pub fn servers(&self) -> &[Server] {
        &self.servers
    }

    pub fn selected_server_id(&self) -> Option<ServerId> {
        self.selected_server_id
    }

    pub fn selected_server(&self) -> Option<&Server> {
        self.servers
            .iter()
            .find(|server| Some(server.id) == self.selected_server_id)
    }

    pub fn select_server(&mut self, id: ServerId) -> bool {
        if !self.servers.iter().any(|server| server.id == id) {
            return false;
        }
        self.selected_server_id = Some(id);
        true
    }

    pub fn toggle_favorite(&mut self, id: ServerId) -> bool {
        let Some(server) = self.servers.iter_mut().find(|server| server.id == id) else {
            return false;
        };
        server.favorite = !server.favorite;
        true
    }

    pub fn running_count(&self) -> usize {
        self.servers
            .iter()
            .filter(|server| matches!(server.status, ServerStatus::Running { .. }))
            .count()
    }

    pub fn memory_usage_percent(&self) -> Option<u8> {
        self.memory_usage_percent
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_changes_keep_the_server_selected() {
        let mut state = AppState::sample();
        let id = state.servers()[3].id;
        assert!(state.select_server(id));

        for page in [Page::Server, Page::Settings, Page::Overview, Page::Server] {
            state.navigate(page);
            assert_eq!(state.page(), page);
            assert_eq!(state.selected_server_id(), Some(id));
        }

        assert!(!state.select_server(ServerId(0)));
        assert_eq!(state.selected_server().map(|server| server.id), Some(id));
    }

    #[test]
    fn empty_and_sample_data_match_the_overview_counts() {
        let empty = AppState::empty();
        assert_eq!(empty.servers().len(), 0);
        assert_eq!(empty.running_count(), 0);
        assert_eq!(empty.selected_server_id(), None);

        let sample = AppState::sample();
        assert_eq!(sample.servers().len(), 8);
        assert_eq!(sample.running_count(), 2);
        assert_eq!(
            sample
                .selected_server()
                .map(|server| server.session_name.as_str()),
            Some("島・はじまり")
        );
    }
}

use std::collections::HashMap;

use serde::Deserialize;

use crate::{AppState, Server, ServerId, ServerStatus};

#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq)]
pub enum SettingKey {
    SessionName,
    ServerPassword,
    ServerAdminPassword,
    WinLiveMaxPlayers,
    Port,
    #[serde(rename = "RCONPort")]
    RconPort,
    #[serde(rename = "XPMultiplier")]
    XpMultiplier,
    HarvestAmountMultiplier,
    ResourcesRespawnPeriodMultiplier,
    TamingSpeedMultiplier,
    MatingIntervalMultiplier,
    LayEggIntervalMultiplier,
    EggHatchSpeedMultiplier,
    BabyMatureSpeedMultiplier,
    BabyCuddleIntervalMultiplier,
    DayTimeSpeedScale,
    NightTimeSpeedScale,
}

impl SettingKey {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::SessionName => "SessionName",
            Self::ServerPassword => "ServerPassword",
            Self::ServerAdminPassword => "ServerAdminPassword",
            Self::WinLiveMaxPlayers => "WinLiveMaxPlayers",
            Self::Port => "Port",
            Self::RconPort => "RCONPort",
            Self::XpMultiplier => "XPMultiplier",
            Self::HarvestAmountMultiplier => "HarvestAmountMultiplier",
            Self::ResourcesRespawnPeriodMultiplier => "ResourcesRespawnPeriodMultiplier",
            Self::TamingSpeedMultiplier => "TamingSpeedMultiplier",
            Self::MatingIntervalMultiplier => "MatingIntervalMultiplier",
            Self::LayEggIntervalMultiplier => "LayEggIntervalMultiplier",
            Self::EggHatchSpeedMultiplier => "EggHatchSpeedMultiplier",
            Self::BabyMatureSpeedMultiplier => "BabyMatureSpeedMultiplier",
            Self::BabyCuddleIntervalMultiplier => "BabyCuddleIntervalMultiplier",
            Self::DayTimeSpeedScale => "DayTimeSpeedScale",
            Self::NightTimeSpeedScale => "NightTimeSpeedScale",
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
pub enum SettingGroup {
    Basic,
    Rates,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
pub enum SettingDestination {
    GameUserSettings,
    Game,
    Launch,
}

impl SettingDestination {
    pub fn label(self) -> &'static str {
        match self {
            Self::GameUserSettings => "GameUserSettings.ini",
            Self::Game => "Game.ini",
            Self::Launch => "起動構成",
        }
    }
}

#[derive(Deserialize)]
#[serde(tag = "kind")]
enum InputKind {
    Text { required: bool },
    Password,
    Integer { min: u16, max: u16 },
    Rate,
}

#[derive(Deserialize)]
pub struct SettingDefinition {
    pub key: SettingKey,
    pub name: String,
    pub group: SettingGroup,
    pub destination: SettingDestination,
    pub default: Option<String>,
    #[serde(flatten)]
    input: InputKind,
}

impl SettingDefinition {
    pub fn matches(&self, query: &str) -> bool {
        let query = query.trim().to_lowercase();
        self.name.to_lowercase().contains(&query)
            || self.key.as_str().to_ascii_lowercase().contains(&query)
    }

    pub fn is_password(&self) -> bool {
        matches!(self.input, InputKind::Password)
    }

    pub fn validate(&self, input: &str) -> Result<(), &'static str> {
        self.parse(input).map(|_| ())
    }

    fn parse(&self, input: &str) -> Result<SettingValue, &'static str> {
        match self.input {
            InputKind::Text { required: true } if input.trim().is_empty() => {
                Err("値を入力してください")
            }
            InputKind::Text { .. } | InputKind::Password => {
                if input.chars().any(char::is_control) {
                    Err("改行や制御文字は入力できません")
                } else {
                    Ok(SettingValue::Text(input.to_owned()))
                }
            }
            InputKind::Integer { min, max } => input
                .trim()
                .parse::<u16>()
                .ok()
                .filter(|value| (min..=max).contains(value))
                .map(SettingValue::Integer)
                .ok_or("有効な範囲の整数を入力してください"),
            InputKind::Rate => input
                .trim()
                .parse::<f64>()
                .ok()
                .filter(|value| value.is_finite() && *value > 0.)
                .map(SettingValue::Rate)
                .ok_or("0より大きい有限の数値を入力してください"),
        }
    }
}

#[derive(Deserialize)]
pub struct SettingsDictionary {
    settings: Vec<SettingDefinition>,
}

impl SettingsDictionary {
    pub fn load() -> Result<Self, toml::de::Error> {
        toml::from_str(include_str!("../assets/settings-ja.toml"))
    }

    pub fn settings(&self) -> &[SettingDefinition] {
        &self.settings
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum SettingsTarget {
    Common,
    Server(ServerId),
}

#[derive(Clone, PartialEq)]
enum SettingValue {
    Text(String),
    Integer(u16),
    Rate(f64),
}

impl SettingValue {
    fn display(&self) -> String {
        match self {
            Self::Text(text) => text.clone(),
            Self::Integer(value) => value.to_string(),
            Self::Rate(value) => format!("{value:?}"),
        }
    }

    fn preview(&self, definition: &SettingDefinition) -> String {
        if definition.is_password() {
            match self {
                Self::Text(value) if value.is_empty() => "未設定".into(),
                _ => "••••••••".into(),
            }
        } else {
            self.display()
        }
    }
}

#[derive(Clone, PartialEq)]
struct DraftValue {
    input: String,
    parsed: Result<SettingValue, &'static str>,
}

type Draft = HashMap<SettingKey, DraftValue>;

#[derive(Default)]
pub(crate) struct SettingsEdits {
    common_rates: HashMap<SettingKey, f64>,
    server_rates: HashMap<ServerId, HashMap<SettingKey, f64>>,
    drafts: HashMap<SettingsTarget, Draft>,
}

impl std::fmt::Debug for SettingsEdits {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SettingsEdits")
            .field("common_rates", &self.common_rates)
            .field("server_rates", &self.server_rates)
            .finish_non_exhaustive()
    }
}

impl SettingsEdits {
    pub(crate) fn sample() -> Self {
        Self {
            server_rates: HashMap::from([(
                ServerId(5),
                HashMap::from([(SettingKey::HarvestAmountMultiplier, 5.)]),
            )]),
            ..Self::default()
        }
    }

    fn rate(&self, target: SettingsTarget, key: SettingKey, default: f64) -> f64 {
        let rates = match target {
            SettingsTarget::Common => Some(&self.common_rates),
            SettingsTarget::Server(id) => self.server_rates.get(&id),
        };

        rates
            .and_then(|rates| rates.get(&key).copied())
            .unwrap_or(default)
    }

    fn save_rate(&mut self, target: SettingsTarget, key: SettingKey, value: f64, default: f64) {
        let rates = match target {
            SettingsTarget::Common => &mut self.common_rates,
            SettingsTarget::Server(id) => self.server_rates.entry(id).or_default(),
        };
        if value == default {
            rates.remove(&key);
        } else {
            rates.insert(key, value);
        }
    }

    fn remove_draft_value(&mut self, target: SettingsTarget, key: SettingKey) {
        if let Some(draft) = self.drafts.get_mut(&target) {
            draft.remove(&key);
            if draft.is_empty() {
                self.drafts.remove(&target);
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PreviewSelection {
    Required,
    Selected,
    Unselected,
    Unavailable,
}

pub struct SettingPreviewChange {
    pub key: SettingKey,
    pub name: String,
    pub destination: SettingDestination,
    pub before: String,
    pub after: String,
}

pub struct SettingsPreviewTarget {
    pub target: SettingsTarget,
    pub name: String,
    pub selection: PreviewSelection,
    pub changes: Vec<SettingPreviewChange>,
}

struct SavedChange {
    key: SettingKey,
    before: SettingValue,
    after: SettingValue,
    default_rate: Option<f64>,
}

pub struct SettingsSavePlan {
    target: SettingsTarget,
    draft: Draft,
    targets: Vec<SettingsPreviewTarget>,
    changes: Vec<Vec<SavedChange>>,
}

impl SettingsSavePlan {
    pub fn targets(&self) -> &[SettingsPreviewTarget] {
        &self.targets
    }

    pub fn set_selected(&mut self, id: ServerId, selected: bool) -> bool {
        let Some(target) = self
            .targets
            .iter_mut()
            .find(|target| target.target == SettingsTarget::Server(id))
        else {
            return false;
        };
        if !matches!(
            target.selection,
            PreviewSelection::Selected | PreviewSelection::Unselected
        ) {
            return false;
        }
        target.selection = if selected {
            PreviewSelection::Selected
        } else {
            PreviewSelection::Unselected
        };
        true
    }
}

impl AppState {
    pub fn settings_editable(&self, target: SettingsTarget) -> bool {
        match target {
            SettingsTarget::Common => true,
            SettingsTarget::Server(id) => self
                .servers
                .iter()
                .any(|server| server.id == id && server.status == ServerStatus::Stopped),
        }
    }

    fn saved_value(
        &self,
        target: SettingsTarget,
        key: SettingKey,
        default_rate: Option<f64>,
    ) -> Option<SettingValue> {
        if let SettingsTarget::Server(id) = target {
            let server = self.servers.iter().find(|server| server.id == id)?;
            if let Some(value) = server.basic_setting(key) {
                return Some(value);
            }
        }
        default_rate
            .map(|default| SettingValue::Rate(self.settings_edits.rate(target, key, default)))
    }

    pub fn saved_setting_value(
        &self,
        target: SettingsTarget,
        definition: &SettingDefinition,
    ) -> Option<String> {
        self.saved_value(target, definition.key, definition.default_rate())
            .map(|value| value.display())
    }

    pub fn setting_value(
        &self,
        target: SettingsTarget,
        definition: &SettingDefinition,
    ) -> Option<String> {
        self.settings_edits
            .drafts
            .get(&target)
            .and_then(|draft| draft.get(&definition.key))
            .map(|value| value.input.clone())
            .or_else(|| self.saved_setting_value(target, definition))
    }

    pub fn setting_changed(&self, target: SettingsTarget, definition: &SettingDefinition) -> bool {
        self.settings_edits
            .drafts
            .get(&target)
            .is_some_and(|draft| draft.contains_key(&definition.key))
    }

    pub fn settings_dirty(&self, target: SettingsTarget) -> bool {
        self.settings_edits.drafts.contains_key(&target)
    }

    pub fn settings_differs(&self, id: ServerId) -> bool {
        let edits = &self.settings_edits;
        edits
            .server_rates
            .get(&id)
            .map_or(!edits.common_rates.is_empty(), |rates| {
                rates != &edits.common_rates
            })
    }

    pub fn setting_differs_from_common(
        &self,
        id: ServerId,
        definition: &SettingDefinition,
    ) -> bool {
        let Some(common) = self.saved_value(
            SettingsTarget::Common,
            definition.key,
            definition.default_rate(),
        ) else {
            return false;
        };
        let target = SettingsTarget::Server(id);
        if let Some(draft) = self
            .settings_edits
            .drafts
            .get(&target)
            .and_then(|draft| draft.get(&definition.key))
        {
            return draft.parsed.as_ref() != Ok(&common);
        }
        self.saved_value(target, definition.key, definition.default_rate())
            .is_some_and(|saved| saved != common)
    }

    pub fn set_setting(
        &mut self,
        target: SettingsTarget,
        definition: &SettingDefinition,
        input: String,
    ) -> bool {
        if !self.settings_editable(target) {
            return false;
        }
        let Some(saved) = self.saved_value(target, definition.key, definition.default_rate())
        else {
            return false;
        };
        let parsed = definition.parse(&input);
        if parsed.as_ref() == Ok(&saved) {
            self.settings_edits
                .remove_draft_value(target, definition.key);
        } else {
            self.settings_edits
                .drafts
                .entry(target)
                .or_default()
                .insert(definition.key, DraftValue { input, parsed });
        }
        true
    }

    pub fn reset_setting_to_common(
        &mut self,
        id: ServerId,
        definition: &SettingDefinition,
    ) -> bool {
        self.saved_setting_value(SettingsTarget::Common, definition)
            .is_some_and(|common| self.set_setting(SettingsTarget::Server(id), definition, common))
    }

    pub fn discard_settings(&mut self, target: SettingsTarget) -> bool {
        self.can_save_settings(target) && self.settings_edits.drafts.remove(&target).is_some()
    }

    pub fn can_save_settings(&self, target: SettingsTarget) -> bool {
        self.settings_editable(target)
            && self
                .settings_edits
                .drafts
                .get(&target)
                .is_some_and(|draft| draft.values().all(|value| value.parsed.is_ok()))
    }

    pub fn plan_settings_save(
        &self,
        target: SettingsTarget,
        dictionary: &SettingsDictionary,
    ) -> Option<SettingsSavePlan> {
        if !self.can_save_settings(target) {
            return None;
        }
        let draft = self.settings_edits.drafts.get(&target)?.clone();
        let mut plan = SettingsSavePlan {
            target,
            draft,
            targets: Vec::new(),
            changes: Vec::new(),
        };
        match target {
            SettingsTarget::Common => {
                self.add_save_target(
                    &mut plan,
                    target,
                    "共通設定".into(),
                    PreviewSelection::Required,
                    dictionary,
                );
                for server in self.servers() {
                    let target = SettingsTarget::Server(server.id);
                    let selection = if !self.settings_editable(target) {
                        PreviewSelection::Unavailable
                    } else if self.settings_differs(server.id) {
                        PreviewSelection::Unselected
                    } else {
                        PreviewSelection::Selected
                    };
                    self.add_save_target(
                        &mut plan,
                        target,
                        server.session_name.clone(),
                        selection,
                        dictionary,
                    );
                }
            }
            SettingsTarget::Server(id) => {
                let server = self.servers().iter().find(|server| server.id == id)?;
                self.add_save_target(
                    &mut plan,
                    target,
                    server.session_name.clone(),
                    PreviewSelection::Required,
                    dictionary,
                );
            }
        }
        Some(plan)
    }

    fn add_save_target(
        &self,
        plan: &mut SettingsSavePlan,
        target: SettingsTarget,
        name: String,
        selection: PreviewSelection,
        dictionary: &SettingsDictionary,
    ) {
        let mut preview = SettingsPreviewTarget {
            target,
            name,
            selection,
            changes: Vec::new(),
        };
        let mut changes = Vec::new();
        for definition in dictionary.settings() {
            let key = definition.key;
            let Some(after) = plan
                .draft
                .get(&key)
                .and_then(|draft| draft.parsed.as_ref().ok())
            else {
                continue;
            };
            let default_rate = definition.default_rate();
            let Some(before) = self.saved_value(target, key, default_rate) else {
                continue;
            };
            if before == *after {
                continue;
            }
            preview.changes.push(SettingPreviewChange {
                key,
                name: definition.name.clone(),
                destination: definition.destination,
                before: before.preview(definition),
                after: after.preview(definition),
            });
            changes.push(SavedChange {
                key,
                before,
                after: after.clone(),
                default_rate,
            });
        }
        plan.targets.push(preview);
        plan.changes.push(changes);
    }

    pub fn save_settings(&mut self, plan: SettingsSavePlan) -> bool {
        if self.settings_edits.drafts.get(&plan.target) != Some(&plan.draft) {
            return false;
        }

        let selected = plan
            .targets
            .iter()
            .zip(plan.changes.iter())
            .filter(|(target, _)| {
                matches!(
                    target.selection,
                    PreviewSelection::Required | PreviewSelection::Selected
                )
            });
        if !selected.clone().all(|(target, changes)| {
            self.settings_editable(target.target)
                && changes.iter().all(|change| {
                    self.saved_value(target.target, change.key, change.default_rate)
                        .as_ref()
                        == Some(&change.before)
                })
        }) {
            return false;
        }

        for (target, changes) in selected {
            for change in changes {
                self.apply_setting(target.target, change);
            }
        }
        self.settings_edits.drafts.remove(&plan.target);
        true
    }

    fn apply_setting(&mut self, target: SettingsTarget, change: &SavedChange) {
        if let (SettingValue::Rate(value), Some(default)) = (&change.after, change.default_rate) {
            self.settings_edits
                .save_rate(target, change.key, *value, default);
        } else if let SettingsTarget::Server(id) = target
            && let Some(server) = self.servers.iter_mut().find(|server| server.id == id)
        {
            server.save_basic_setting(change.key, &change.after);
        }

        if self
            .settings_edits
            .drafts
            .get(&target)
            .and_then(|draft| draft.get(&change.key))
            .is_some_and(|draft| draft.parsed.as_ref() == Ok(&change.after))
        {
            self.settings_edits.remove_draft_value(target, change.key);
        }
    }
}

impl SettingDefinition {
    fn default_rate(&self) -> Option<f64> {
        match self.parse(self.default.as_deref()?).ok()? {
            SettingValue::Rate(rate) => Some(rate),
            _ => None,
        }
    }
}

impl Server {
    fn basic_setting(&self, key: SettingKey) -> Option<SettingValue> {
        use SettingKey::*;

        Some(match key {
            SessionName => SettingValue::Text(self.session_name.clone()),
            ServerPassword => {
                SettingValue::Text(self.settings.player_password.clone().unwrap_or_default())
            }
            ServerAdminPassword => {
                SettingValue::Text(self.settings.admin_password.clone().unwrap_or_default())
            }
            WinLiveMaxPlayers => SettingValue::Integer(self.settings.max_players),
            Port => SettingValue::Integer(self.settings.game_port),
            RconPort => SettingValue::Integer(self.settings.rcon_port),
            _ => return None,
        })
    }

    fn save_basic_setting(&mut self, key: SettingKey, value: &SettingValue) {
        use SettingKey::*;

        match (key, value) {
            (SessionName, SettingValue::Text(name)) => self.session_name.clone_from(name),
            (ServerPassword, SettingValue::Text(password)) => {
                self.settings.player_password = (!password.is_empty()).then(|| password.clone());
            }
            (ServerAdminPassword, SettingValue::Text(password)) => {
                self.settings.admin_password = (!password.is_empty()).then(|| password.clone());
            }
            (WinLiveMaxPlayers, SettingValue::Integer(players)) => {
                self.settings.max_players = *players;
                if let crate::Participation::Known { capacity, .. } = &mut self.participation {
                    *capacity = *players;
                }
            }
            (Port, SettingValue::Integer(port)) => self.settings.game_port = *port,
            (RconPort, SettingValue::Integer(port)) => self.settings.rcon_port = *port,
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests;

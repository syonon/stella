use super::*;

fn definition(dictionary: &SettingsDictionary, key: SettingKey) -> &SettingDefinition {
    dictionary
        .settings()
        .iter()
        .find(|definition| definition.key == key)
        .unwrap()
}

#[test]
fn embedded_dictionary_lists_the_basic_settings_and_rates() {
    let dictionary = SettingsDictionary::load().unwrap();
    let basic = dictionary
        .settings()
        .iter()
        .filter(|definition| definition.group == SettingGroup::Basic)
        .map(|definition| definition.key.as_str())
        .collect::<Vec<_>>();
    assert_eq!(
        basic,
        [
            "SessionName",
            "ServerPassword",
            "ServerAdminPassword",
            "WinLiveMaxPlayers",
            "Port",
            "RCONPort"
        ]
    );

    let rates = dictionary
        .settings()
        .iter()
        .filter(|definition| definition.group == SettingGroup::Rates)
        .collect::<Vec<_>>();
    assert_eq!(
        rates
            .iter()
            .map(|definition| definition.key.as_str())
            .collect::<Vec<_>>(),
        [
            "XPMultiplier",
            "HarvestAmountMultiplier",
            "ResourcesRespawnPeriodMultiplier",
            "TamingSpeedMultiplier",
            "MatingIntervalMultiplier",
            "LayEggIntervalMultiplier",
            "EggHatchSpeedMultiplier",
            "BabyMatureSpeedMultiplier",
            "BabyCuddleIntervalMultiplier",
            "DayTimeSpeedScale",
            "NightTimeSpeedScale",
        ]
    );
    assert!(
        rates
            .iter()
            .all(|rate| rate.default.as_deref() == Some("1.0") && rate.validate("1.0").is_ok())
    );
    let harvest = definition(&dictionary, SettingKey::HarvestAmountMultiplier);
    assert!(harvest.matches(" 採取 ") && harvest.matches("amountMULTI"));
    assert!(!harvest.matches("参加"));
    assert_eq!(harvest.destination.label(), "GameUserSettings.ini");
    assert_eq!(
        definition(&dictionary, SettingKey::BabyMatureSpeedMultiplier)
            .destination
            .label(),
        "Game.ini"
    );
    assert_eq!(
        definition(&dictionary, SettingKey::Port)
            .destination
            .label(),
        "起動構成"
    );
}

#[test]
fn invalid_inputs_disable_save_and_discard_across_tabs() {
    let dictionary = SettingsDictionary::load().unwrap();
    let name = definition(&dictionary, SettingKey::SessionName);
    let port = definition(&dictionary, SettingKey::Port);
    let experience = definition(&dictionary, SettingKey::XpMultiplier);
    let secret = definition(&dictionary, SettingKey::ServerAdminPassword);
    assert!(name.validate("島・はじまり").is_ok());
    assert!(name.validate(" \t ").is_err());
    assert!(secret.validate("").is_ok());
    assert!(secret.validate("abc\nxyz").is_err());
    for invalid in ["", "65536", "0", "65535.0", "-1"] {
        assert!(port.validate(invalid).is_err(), "{invalid}");
    }
    assert!(port.validate("65535").is_ok());
    for invalid in ["", "0", "-1", "NaN", "inf", "1e999"] {
        assert!(experience.validate(invalid).is_err(), "{invalid}");
    }
    assert!(experience.validate("0.5").is_ok());

    let mut state = AppState::sample();
    let stopped = SettingsTarget::Server(ServerId(4));
    assert!(!state.can_save_settings(stopped));
    assert!(state.set_setting(stopped, experience, "1".into()));
    assert!(!state.settings_dirty(stopped));
    assert!(state.set_setting(stopped, name, "安全な名前".into()));
    assert!(state.set_setting(stopped, port, "0".into()));
    assert!(state.settings_dirty(stopped));
    assert!(!state.can_save_settings(stopped));
    assert!(!state.discard_settings(stopped));
    assert!(state.plan_settings_save(stopped, &dictionary).is_none());
    assert!(state.set_setting(stopped, port, "7778".into()));
    assert!(state.discard_settings(stopped));
    assert_eq!(
        state.setting_value(stopped, name).as_deref(),
        Some("センター・建築用")
    );
    assert!(!state.settings_dirty(stopped));
}

#[test]
fn differences_are_based_on_saved_common_values_and_can_be_reset() {
    let dictionary = SettingsDictionary::load().unwrap();
    let experience = definition(&dictionary, SettingKey::XpMultiplier);
    let harvest = definition(&dictionary, SettingKey::HarvestAmountMultiplier);
    let mut state = AppState::sample();
    assert!(state.settings_differs(ServerId(5)));
    assert!(state.setting_differs_from_common(ServerId(5), harvest));

    let server = ServerId(6);
    let target = SettingsTarget::Server(server);
    let common = SettingsTarget::Common;
    assert!(!state.settings_differs(server));
    assert!(state.set_setting(target, experience, "2.0".into()));
    let initial_plan = state.plan_settings_save(target, &dictionary).unwrap();
    assert!(state.save_settings(initial_plan));

    assert!(state.settings_differs(server));
    assert!(state.setting_differs_from_common(server, experience));
    assert!(state.set_setting(common, experience, "3.0".into()));
    assert!(state.reset_setting_to_common(server, experience));
    assert_eq!(
        state.setting_value(target, experience).as_deref(),
        Some("1.0")
    );
    assert!(!state.setting_differs_from_common(server, experience));
    assert!(state.settings_dirty(target));
    assert!(state.settings_differs(server));
    let plan = state.plan_settings_save(target, &dictionary).unwrap();
    assert!(state.save_settings(plan));
    assert!(!state.settings_differs(server));
    assert!(!state.settings_dirty(target));
    assert!(state.settings_dirty(common));
}

#[test]
fn server_preview_masks_both_passwords_and_applies_the_plan() {
    let dictionary = SettingsDictionary::load().unwrap();
    let password = definition(&dictionary, SettingKey::ServerPassword);
    let admin = definition(&dictionary, SettingKey::ServerAdminPassword);
    let name = definition(&dictionary, SettingKey::SessionName);
    let mut state = AppState::sample();
    let server = ServerId(4);
    let target = SettingsTarget::Server(server);
    for (definition, value) in [(password, "old-player"), (admin, "old-admin")] {
        assert!(state.set_setting(target, definition, value.into()));
    }
    let plan = state.plan_settings_save(target, &dictionary).unwrap();
    assert!(state.save_settings(plan));

    for (definition, value) in [
        (password, "new-player"),
        (admin, "new-admin"),
        (name, "新サーバー"),
    ] {
        assert!(state.set_setting(target, definition, value.into()));
    }
    let plan = state.plan_settings_save(target, &dictionary).unwrap();
    let [entry] = plan.targets() else {
        panic!("個別設定は1台だけが対象")
    };
    assert_eq!(entry.target, target);
    assert_eq!(entry.selection, PreviewSelection::Required);
    assert_eq!(entry.name, "センター・建築用");
    let [session_name, player_password, admin_password] = entry.changes.as_slice() else {
        panic!("変更した3項目だけが対象")
    };
    assert_eq!(
        (&*session_name.before, &*session_name.after),
        ("センター・建築用", "新サーバー")
    );
    for change in [player_password, admin_password] {
        assert_eq!((&*change.before, &*change.after), ("••••••••", "••••••••"));
        assert_eq!(change.destination, SettingDestination::GameUserSettings);
    }
    assert_eq!(player_password.key, SettingKey::ServerPassword);
    assert_eq!(admin_password.key, SettingKey::ServerAdminPassword);

    assert!(state.save_settings(plan));
    assert!(state.select_server(server));
    let saved = state.selected_server().unwrap();
    assert_eq!(saved.session_name, "新サーバー");
    assert_eq!(
        saved.settings.player_password.as_deref(),
        Some("new-player")
    );
    assert_eq!(saved.settings.admin_password.as_deref(), Some("new-admin"));
    assert!(!state.settings_dirty(target));
}

#[test]
fn common_save_applies_only_changed_keys_to_the_selected_stopped_servers() {
    let dictionary = SettingsDictionary::load().unwrap();
    let experience = definition(&dictionary, SettingKey::XpMultiplier);
    let taming = definition(&dictionary, SettingKey::TamingSpeedMultiplier);
    let mut state = AppState::sample();
    let common = SettingsTarget::Common;
    let server = |id| SettingsTarget::Server(ServerId(id));
    assert!(state.set_setting(server(6), taming, "4".into()));
    let plan = state.plan_settings_save(server(6), &dictionary).unwrap();
    assert!(state.save_settings(plan));
    assert!(state.set_setting(server(4), taming, "5".into()));

    assert!(state.set_setting(common, experience, "3".into()));
    let mut plan = state.plan_settings_save(common, &dictionary).unwrap();
    let selection = |id| {
        plan.targets()
            .iter()
            .find(|entry| entry.target == server(id))
            .unwrap()
            .selection
    };
    assert_eq!(selection(4), PreviewSelection::Selected);
    assert_eq!(selection(6), PreviewSelection::Unselected);
    assert_eq!(selection(3), PreviewSelection::Unavailable);
    assert_eq!(selection(2), PreviewSelection::Unavailable);
    assert_eq!(selection(1), PreviewSelection::Unavailable);
    assert!(!plan.set_selected(ServerId(3), true));
    assert!(plan.set_selected(ServerId(6), true));
    assert!(plan.set_selected(ServerId(7), false));
    assert!(plan.set_selected(ServerId(8), false));

    assert!(state.save_settings(plan));
    for (target, expected) in [
        (common, "3.0"),
        (server(4), "3.0"),
        (server(6), "3.0"),
        (server(3), "1.0"),
        (server(7), "1.0"),
    ] {
        assert_eq!(
            state.saved_setting_value(target, experience).as_deref(),
            Some(expected)
        );
    }
    assert_eq!(
        state.saved_setting_value(server(6), taming).as_deref(),
        Some("4.0")
    );
    assert_eq!(state.setting_value(server(4), taming).as_deref(), Some("5"));
    assert!(state.settings_dirty(server(4)));
    assert!(!state.settings_dirty(common));
    assert!(!state.settings_differs(ServerId(4)));
    assert!(state.settings_differs(ServerId(6)));
    assert!(state.settings_differs(ServerId(3)));
}

#[test]
fn save_rechecks_server_status_after_preview() {
    let dictionary = SettingsDictionary::load().unwrap();
    let experience = definition(&dictionary, SettingKey::XpMultiplier);
    let mut state = AppState::sample();
    let id = ServerId(4);
    let target = SettingsTarget::Server(id);
    assert!(state.set_setting(target, experience, "2".into()));
    let plan = state.plan_settings_save(target, &dictionary).unwrap();
    state
        .servers
        .iter_mut()
        .find(|server| server.id == id)
        .unwrap()
        .status = ServerStatus::StoppedError;

    assert!(!state.settings_editable(target));
    assert!(!state.set_setting(target, experience, "3".into()));
    assert!(!state.reset_setting_to_common(id, experience));
    assert!(!state.discard_settings(target));
    assert!(!state.save_settings(plan));
    assert_eq!(
        state.saved_setting_value(target, experience).as_deref(),
        Some("1.0")
    );
    assert!(state.settings_dirty(target));
}

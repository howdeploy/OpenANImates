#![cfg(feature = "chat")]

use openanimates::profile::Profile;

#[test]
fn old_profile_is_unlimited_and_saved_caps_round_trip() {
    let old: Profile = serde_json::from_str("{}").unwrap();
    assert_eq!(old.max_fps, 0);
    for fps in [0, 30, 60, 90, 120, 144, 160, 240] {
        let mut profile = old.clone();
        profile.max_fps = fps;
        let json = serde_json::to_value(&profile).unwrap();
        assert_eq!(json["max_fps"], fps);
        let loaded: Profile = serde_json::from_value(json).unwrap();
        assert_eq!(loaded.max_fps, fps);
    }
}

#[test]
fn unlimited_can_override_a_portable_profile_cap() {
    let dir = tempfile::tempdir().unwrap();
    let portable = dir.path().join("openanimates-profile.json");
    let user = dir.path().join("profile.json");
    std::fs::write(&portable, r#"{"max_fps":60}"#).unwrap();
    std::fs::write(&user, r#"{"max_fps":0}"#).unwrap();
    let loaded = Profile::layers(Some(&portable), Some(&user), None).unwrap();
    assert_eq!(loaded.max_fps, 0);
}

#![cfg(feature="chat")]
use openanimates::profile::Profile;

#[test]
fn old_profile_is_centered_and_offsets_round_trip() {
    let mut profile: Profile = serde_json::from_str("{}").unwrap();
    assert_eq!(profile.desktop_offset,[0.;2]);
    profile.desktop_offset=[-0.25,0.5];
    let saved=serde_json::to_string(&profile).unwrap();
    let loaded:Profile=serde_json::from_str(&saved).unwrap();
    assert_eq!(loaded.desktop_offset,profile.desktop_offset);
}

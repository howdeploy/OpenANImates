//! Suggested bindings are immutable after the action set is attached.
use super::{actions::Controls, xr};
use std::io::Write;

pub(super) const HANDS: [&str; 2] = ["/user/hand/left", "/user/hand/right"];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Sensors {
    None,
    Touch,
    Plus,
}

#[derive(Clone, Copy)]
struct Profile {
    sensors: Sensors,
    path: &'static str,
    trigger: &'static str,
    squeeze: Option<&'static str>,
    stick: Option<&'static str>,
    // Primary and secondary buttons per hand.
    buttons: Option<[[&'static str; 2]; 2]>,
    menu: [bool; 2],
}

const PROFILES: [Profile; 4] = [
    Profile {
        sensors: Sensors::Touch,
        path: "/interaction_profiles/oculus/touch_controller",
        trigger: "trigger/value",
        squeeze: Some("squeeze/value"),
        stick: Some("thumbstick"),
        buttons: Some([["x", "y"], ["a", "b"]]),
        menu: [true, false],
    },
    Profile {
        sensors: Sensors::None,
        path: "/interaction_profiles/khr/simple_controller",
        trigger: "select/click",
        squeeze: None,
        stick: None,
        buttons: None,
        menu: [true; 2],
    },
    Profile {
        sensors: Sensors::None,
        path: "/interaction_profiles/valve/index_controller",
        trigger: "trigger/value",
        squeeze: Some("squeeze/value"),
        stick: Some("thumbstick"),
        buttons: Some([["a", "b"]; 2]),
        menu: [false; 2],
    },
    Profile {
        sensors: Sensors::None,
        path: "/interaction_profiles/htc/vive_controller",
        trigger: "trigger/value",
        squeeze: Some("squeeze/click"),
        stick: Some("trackpad"),
        buttons: None,
        menu: [true; 2],
    },
];

// XR_META_touch_controller_plus extends the standard Oculus Touch paths.
const TOUCH_PLUS: Profile = Profile {
    path: "/interaction_profiles/meta/touch_controller_plus",
    sensors: Sensors::Plus,
    ..PROFILES[0]
};

#[derive(Debug, PartialEq, Eq)]
enum Control {
    Grip,
    Aim,
    Haptic(usize),
    Trigger,
    Squeeze,
    Stick,
    StickClick,
    Primary,
    Secondary,
    Menu,
    PrimaryTouch,
    SecondaryTouch,
    TriggerTouch,
    StickTouch,
    RestTouch,
    ThumbNear,
    IndexNear,
    IndexCurl,
}

impl Profile {
    fn paths(&self, mut bind: impl FnMut(Control, String) -> xr::Result<()>) -> xr::Result<()> {
        use Control::*;
        for (i, hand) in HANDS.iter().enumerate() {
            bind(Haptic(i), format!("{hand}/output/haptic"))?;
            let mut input =
                |action, component: &str| bind(action, format!("{hand}/input/{component}"));
            input(Grip, "grip/pose")?;
            input(Aim, "aim/pose")?;
            // OpenXR converts boolean sources to 0/1 for float actions.
            input(Trigger, self.trigger)?;
            if let Some(squeeze) = self.squeeze {
                input(Squeeze, squeeze)?;
            }
            if let Some(stick) = self.stick {
                input(Stick, stick)?;
                input(StickClick, &format!("{stick}/click"))?;
            }
            if let Some(buttons) = self.buttons {
                let [primary, secondary] = buttons[i];
                input(Primary, &format!("{primary}/click"))?;
                input(Secondary, &format!("{secondary}/click"))?;
                if self.sensors != Sensors::None {
                    input(PrimaryTouch, &format!("{primary}/touch"))?;
                    input(SecondaryTouch, &format!("{secondary}/touch"))?;
                    input(TriggerTouch, "trigger/touch")?;
                    input(StickTouch, "thumbstick/touch")?;
                    input(RestTouch, "thumbrest/touch")?;
                }
                if self.sensors == Sensors::Plus {
                    input(ThumbNear, "thumb_meta/proximity_meta")?;
                    input(IndexNear, "trigger/proximity_meta")?;
                    input(IndexCurl, "trigger/curl_meta")?;
                }
            }
            if self.menu[i] {
                input(Menu, "menu/click")?;
            }
        }
        Ok(())
    }

    fn suggest(&self, instance: &xr::Instance, c: &Controls) -> xr::Result<()> {
        use Control::*;
        let mut bindings = Vec::new();
        let plus = || {
            c.plus
                .as_ref()
                .ok_or(xr::sys::Result::ERROR_PATH_UNSUPPORTED)
        };
        self.paths(|control, path| {
            let path = instance.string_to_path(&path)?;
            bindings.push(match control {
                Grip => xr::Binding::new(&c.grip, path),
                Aim => xr::Binding::new(&c.aim, path),
                Haptic(i) => xr::Binding::new(&c.haptic[i], path),
                Trigger => xr::Binding::new(&c.trigger, path),
                Squeeze => xr::Binding::new(&c.squeeze, path),
                Stick => xr::Binding::new(&c.stick, path),
                StickClick => xr::Binding::new(&c.stick_click, path),
                Primary => xr::Binding::new(&c.primary, path),
                Secondary => xr::Binding::new(&c.secondary, path),
                Menu => xr::Binding::new(&c.menu, path),
                PrimaryTouch => xr::Binding::new(&c.primary_touch, path),
                SecondaryTouch => xr::Binding::new(&c.secondary_touch, path),
                TriggerTouch => xr::Binding::new(&c.trigger_touch, path),
                StickTouch => xr::Binding::new(&c.stick_touch, path),
                RestTouch => xr::Binding::new(&c.rest_touch, path),
                ThumbNear => xr::Binding::new(&plus()?.thumb_near, path),
                IndexNear => xr::Binding::new(&plus()?.index_near, path),
                IndexCurl => xr::Binding::new(&plus()?.index_curl, path),
            });
            Ok(())
        })?;
        instance
            .suggest_interaction_profile_bindings(instance.string_to_path(self.path)?, &bindings)
    }
}

pub(super) fn suggest(instance: &xr::Instance, controls: &Controls) -> xr::Result<()> {
    try_profiles(controls.plus.is_some(), |profile| {
        profile.suggest(instance, controls)?;
        if std::env::var("OPENANIMATES_XR_TRACE_TOUCH").as_deref() == Ok("1") {
            let _ = writeln!(
                std::io::stderr(),
                "OpenXR: accepted {} sensors={:?}",
                profile.path,
                profile.sensors
            );
        }
        Ok(())
    })
}

fn try_profiles(plus: bool, mut bind: impl FnMut(&Profile) -> xr::Result<()>) -> xr::Result<()> {
    let mut accepted = false;
    for mut profile in PROFILES.into_iter().chain(plus.then_some(TOUCH_PLUS)) {
        // Retry only unsupported paths. Some bridges omit capacitive inputs.
        let mut result = bind(&profile);
        while result == Err(xr::sys::Result::ERROR_PATH_UNSUPPORTED) {
            profile.sensors = match profile.sensors {
                Sensors::Plus => Sensors::Touch,
                Sensors::Touch => Sensors::None,
                Sensors::None => break,
            };
            result = bind(&profile);
        }
        match result {
            Ok(()) => accepted = true,
            Err(xr::sys::Result::ERROR_PATH_UNSUPPORTED) => {
                let _ = writeln!(
                    std::io::stderr(),
                    "OpenXR: unsupported bindings for {}",
                    profile.path
                );
            }
            Err(error) => return Err(error),
        }
    }
    accepted
        .then_some(())
        .ok_or(xr::sys::Result::ERROR_PATH_UNSUPPORTED)
}

#[cfg(test)]
mod tests {
    use super::*;
    use xr::sys::Result as Error;

    #[test]
    fn only_supported_buttons_and_axes_per_hand() {
        use Control::*;
        assert_eq!(
            PROFILES.each_ref().map(|p| p.path),
            [
                "/interaction_profiles/oculus/touch_controller",
                "/interaction_profiles/khr/simple_controller",
                "/interaction_profiles/valve/index_controller",
                "/interaction_profiles/htc/vive_controller",
            ]
        );
        let [touch, simple, index, vive] = PROFILES.each_ref().map(|p| {
            let mut paths = std::collections::HashMap::new();
            p.paths(|action, path| {
                assert!(paths.insert(path, action).is_none());
                Ok(())
            })
            .unwrap();
            paths
        });
        assert_eq!(touch.len(), 29);
        assert_eq!(simple.len(), 10);
        assert_eq!(index.len(), 18);
        assert_eq!(vive.len(), 16);
        assert_eq!(touch["/user/hand/left/input/menu/click"], Menu);
        assert!(!touch.contains_key("/user/hand/right/input/menu/click"));
        for (i, side, a, b) in [(0, "left", "x", "y"), (1, "right", "a", "b")] {
            let hand = format!("/user/hand/{side}");
            for paths in [&touch, &simple, &index, &vive] {
                assert_eq!(paths[&format!("{hand}/output/haptic")], Haptic(i));
                assert_eq!(paths[&format!("{hand}/input/grip/pose")], Grip);
                assert_eq!(paths[&format!("{hand}/input/aim/pose")], Aim);
            }
            let key = |s: &str| format!("{hand}/input/{s}");
            assert_eq!(touch[&key(&format!("{a}/touch"))], PrimaryTouch);
            assert_eq!(touch[&key(&format!("{b}/touch"))], SecondaryTouch);
            assert_eq!(touch[&key("thumbrest/touch")], RestTouch);
            assert_eq!(touch[&key("thumbstick/touch")], StickTouch);
            assert_eq!(touch[&key("trigger/touch")], TriggerTouch);
            assert_eq!(simple[&key("select/click")], Trigger);
            assert_eq!(simple[&key("menu/click")], Menu);
            assert_eq!(touch[&key(&format!("{a}/click"))], Primary);
            assert_eq!(touch[&key(&format!("{b}/click"))], Secondary);
            for paths in [&touch, &index] {
                assert_eq!(paths[&key("thumbstick")], Stick);
                assert_eq!(paths[&key("thumbstick/click")], StickClick);
                assert_eq!(paths[&key("trigger/value")], Trigger);
                assert_eq!(paths[&key("squeeze/value")], Squeeze);
            }
            assert_eq!(index[&key("a/click")], Primary);
            assert_eq!(index[&key("b/click")], Secondary);
            assert!(!index.contains_key(&key("menu/click")));
            assert_eq!(vive[&key("trigger/value")], Trigger);
            assert_eq!(vive[&key("menu/click")], Menu);
            assert_eq!(vive[&key("trackpad")], Stick);
            assert_eq!(vive[&key("trackpad/click")], StickClick);
            assert_eq!(vive[&key("squeeze/click")], Squeeze);
        }
    }

    #[test]
    fn plus_is_optional_and_unsupported_sensors_keep_basic_controls() {
        use Control::*;
        let mut seen = Vec::new();
        try_profiles(true, |p| {
            let mut paths = std::collections::HashMap::new();
            p.paths(|control, path| {
                assert!(paths.insert(path, control).is_none());
                Ok(())
            })?;
            if p.path == "/interaction_profiles/meta/touch_controller_plus" {
                seen.push(p.sensors);
                for hand in HANDS {
                    let key = |s: &str| format!("{hand}/input/{s}");
                    assert_eq!(paths[&key("trigger/value")], Trigger);
                    assert_eq!(
                        paths.contains_key(&key("trigger/touch")),
                        p.sensors != Sensors::None
                    );
                    if p.sensors == Sensors::Plus {
                        assert_eq!(paths[&key("thumb_meta/proximity_meta")], ThumbNear);
                        assert_eq!(paths[&key("trigger/proximity_meta")], IndexNear);
                        assert_eq!(paths[&key("trigger/curl_meta")], IndexCurl);
                    } else {
                        assert!(!paths.contains_key(&key("trigger/curl_meta")));
                    }
                }
            }
            if p.sensors == Sensors::None {
                Ok(())
            } else {
                Err(Error::ERROR_PATH_UNSUPPORTED)
            }
        })
        .unwrap();
        assert_eq!(seen, [Sensors::Plus, Sensors::Touch, Sensors::None]);
    }

    #[test]
    fn unsupported_profiles_do_not_mask_other_errors() {
        assert_eq!(
            try_profiles(false, |_| Err(Error::ERROR_PATH_UNSUPPORTED)),
            Err(Error::ERROR_PATH_UNSUPPORTED)
        );
        let mut seen = Vec::new();
        try_profiles(false, |p| {
            seen.push(p.path);
            if p.path == "/interaction_profiles/khr/simple_controller" {
                Ok(())
            } else {
                Err(Error::ERROR_PATH_UNSUPPORTED)
            }
        })
        .unwrap();
        assert_eq!(
            seen,
            [
                PROFILES[0].path,
                PROFILES[0].path,
                PROFILES[1].path,
                PROFILES[2].path,
                PROFILES[3].path
            ]
        );
        let mut calls = 0;
        let result = try_profiles(false, |_| {
            calls += 1;
            if calls == 2 {
                Err(Error::ERROR_RUNTIME_FAILURE)
            } else {
                Ok(())
            }
        });
        assert_eq!(result, Err(Error::ERROR_RUNTIME_FAILURE));
        assert_eq!(calls, 2);
    }
}

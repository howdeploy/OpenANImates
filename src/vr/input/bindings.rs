//! Suggested bindings are immutable after the action set is attached.
use super::{actions::Controls, xr};
use std::io::Write;

pub(super) const HANDS: [&str; 2] = ["/user/hand/left", "/user/hand/right"];

struct Profile {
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
        path: "/interaction_profiles/oculus/touch_controller",
        trigger: "trigger/value",
        squeeze: Some("squeeze/value"),
        stick: Some("thumbstick"),
        buttons: Some([["x", "y"], ["a", "b"]]),
        menu: [true, false],
    },
    Profile {
        path: "/interaction_profiles/khr/simple_controller",
        trigger: "select/click",
        squeeze: None,
        stick: None,
        buttons: None,
        menu: [true; 2],
    },
    Profile {
        path: "/interaction_profiles/valve/index_controller",
        trigger: "trigger/value",
        squeeze: Some("squeeze/value"),
        stick: Some("thumbstick"),
        buttons: Some([["a", "b"]; 2]),
        menu: [false; 2],
    },
    Profile {
        path: "/interaction_profiles/htc/vive_controller",
        trigger: "trigger/value",
        squeeze: Some("squeeze/click"),
        stick: Some("trackpad"),
        buttons: None,
        menu: [true; 2],
    },
];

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
            });
            Ok(())
        })?;
        instance
            .suggest_interaction_profile_bindings(instance.string_to_path(self.path)?, &bindings)
    }
}

pub(super) fn suggest(instance: &xr::Instance, controls: &Controls) -> xr::Result<()> {
    try_profiles(|profile| profile.suggest(instance, controls))
}

fn try_profiles(mut bind: impl FnMut(&Profile) -> xr::Result<()>) -> xr::Result<()> {
    let mut accepted = false;
    for profile in &PROFILES {
        match bind(profile) {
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
        assert_eq!(touch.len(), 19);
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
    fn unsupported_profiles_do_not_mask_other_errors() {
        assert_eq!(
            try_profiles(|_| Err(Error::ERROR_PATH_UNSUPPORTED)),
            Err(Error::ERROR_PATH_UNSUPPORTED)
        );
        let mut seen = Vec::new();
        try_profiles(|p| {
            seen.push(p.path);
            if p.path == "/interaction_profiles/khr/simple_controller" {
                Ok(())
            } else {
                Err(Error::ERROR_PATH_UNSUPPORTED)
            }
        })
        .unwrap();
        assert_eq!(seen.len(), 4);
        let mut calls = 0;
        let result = try_profiles(|_| {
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

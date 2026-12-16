//! Controller bindings, state sampling and haptics.
use super::{egui, pose, xr, Input, Pad, Result, Session};
pub(super) struct Actions {
    set: xr::ActionSet,
    hands: [xr::Path; 2],
    grip: [xr::Space; 2],
    aim: [xr::Space; 2],
    stick: xr::Action<xr::Vector2f>,
    squeeze: xr::Action<f32>,
    trigger: xr::Action<f32>,
    index_touch: xr::Action<bool>,
    thumb_touch: xr::Action<bool>,
    menu: xr::Action<bool>,
    cancel: xr::Action<bool>,
    talk: xr::Action<bool>,
    settings: xr::Action<bool>,
    accept: xr::Action<bool>,
    buzz: xr::Action<xr::Haptic>,
}

impl Actions {
    pub(super) fn new(instance: &xr::Instance, session: &Session) -> Result<Self> {
        let set = instance.create_action_set("room", "Room", 0)?;
        let path = |s: &str| instance.string_to_path(s);
        let hands = [path("/user/hand/left")?, path("/user/hand/right")?];
        let grip = set.create_action::<xr::Posef>("hand", "Hand", &hands)?;
        let aim = set.create_action::<xr::Posef>("aim", "Pointer", &hands)?;
        let stick = set.create_action("stick", "Move or turn", &hands)?;
        let squeeze = set.create_action("grab", "Grab", &hands)?;
        let trigger = set.create_action("press", "Select", &hands)?;
        let index_touch = set.create_action("index_contact", "Index contact", &hands)?;
        let thumb_touch = set.create_action("thumb_contact", "Thumb contact", &hands)?;
        let menu = set.create_action("wheel", "Actions", &[])?;
        let cancel = set.create_action("back", "Cancel", &[])?;
        let talk = set.create_action("talk", "Push to talk", &[])?;
        let settings = set.create_action("settings", "Settings", &[])?;
        let accept = set.create_action("accept", "Select widget", &[])?;
        let buzz = set.create_action("feedback", "Contact", &hands)?;
        let mut bindings = vec![
            xr::Binding::new(&settings, path("/user/hand/left/input/y/click")?),
            xr::Binding::new(&accept, path("/user/hand/right/input/thumbstick/click")?),
            xr::Binding::new(&accept, path("/user/hand/left/input/thumbstick/click")?),
            xr::Binding::new(&talk, path("/user/hand/right/input/a/click")?),
            xr::Binding::new(&menu, path("/user/hand/left/input/x/click")?),
            xr::Binding::new(&cancel, path("/user/hand/right/input/b/click")?),
        ];
        for hand in ["left", "right"] {
            let bind = |suffix: &str| path(&format!("/user/hand/{hand}/{suffix}"));
            bindings.extend([
                xr::Binding::new(&grip, bind("input/grip/pose")?),
                xr::Binding::new(&aim, bind("input/aim/pose")?),
                xr::Binding::new(&stick, bind("input/thumbstick")?),
                xr::Binding::new(&squeeze, bind("input/squeeze/value")?),
                xr::Binding::new(&trigger, bind("input/trigger/value")?),
                xr::Binding::new(&index_touch, bind("input/trigger/touch")?),
                xr::Binding::new(&thumb_touch, bind("input/thumbstick/touch")?),
                xr::Binding::new(&thumb_touch, bind("input/thumbrest/touch")?),
                xr::Binding::new(&buzz, bind("output/haptic")?),
            ]);
            for button in if hand == "left" {
                ["x", "y"]
            } else {
                ["a", "b"]
            } {
                bindings.push(xr::Binding::new(
                    &thumb_touch,
                    bind(&format!("input/{button}/touch"))?,
                ));
            }
        }
        instance.suggest_interaction_profile_bindings(
            path("/interaction_profiles/oculus/touch_controller")?,
            &bindings,
        )?;
        session.attach_action_sets(&[&set])?;
        let spaces = |a: &xr::Action<xr::Posef>| -> xr::Result<_> {
            Ok([
                a.create_space(session, hands[0], xr::Posef::IDENTITY)?,
                a.create_space(session, hands[1], xr::Posef::IDENTITY)?,
            ])
        };
        Ok(Self {
            set,
            hands,
            grip: spaces(&grip)?,
            aim: spaces(&aim)?,
            stick,
            squeeze,
            trigger,
            index_touch,
            thumb_touch,
            menu,
            cancel,
            talk,
            settings,
            accept,
            buzz,
        })
    }

    pub(super) fn read(
        &self,
        session: &Session,
        base: &xr::Space,
        time: xr::Time,
    ) -> xr::Result<Input> {
        session.sync_actions(&[(&self.set).into()])?;
        let locate = |s: &xr::Space| -> xr::Result<_> {
            let at = s.locate(base, time)?;
            use xr::SpaceLocationFlags as F;
            Ok(at
                .location_flags
                .contains(F::POSITION_VALID | F::ORIENTATION_VALID)
                .then(|| pose(at.pose)))
        };
        let mut input = Input::default();
        for (i, &p) in self.hands.iter().enumerate() {
            let v = self.stick.state(session, p)?.current_state;
            let trigger = self.trigger.state(session, p)?.current_state;
            input.pads[i] = Pad {
                middle: false,
                joints: None,
                grip: locate(&self.grip[i])?,
                aim: locate(&self.aim[i])?,
                stick: egui::vec2(v.x, v.y),
                grab: self.squeeze.state(session, p)?.current_state,
                press: trigger > 0.6,
                trigger,
                index_touch: self.index_touch.state(session, p)?.current_state,
                thumb_touch: self.thumb_touch.state(session, p)?.current_state,
            };
        }
        input.menu = self.menu.state(session, xr::Path::NULL)?.current_state;
        input.cancel = self.cancel.state(session, xr::Path::NULL)?.current_state;
        let talk = self.talk.state(session, xr::Path::NULL)?;
        input.talk = talk.is_active.then_some(talk.current_state);
        input.settings = self.settings.state(session, xr::Path::NULL)?.current_state;
        input.accept = self.accept.state(session, xr::Path::NULL)?.current_state;
        Ok(input)
    }
}

impl Actions {
    pub(super) fn pulse(&self, session: &Session, i: usize) {
        let _ = self.buzz.apply_feedback(
            session,
            self.hands[i],
            &xr::HapticVibration::new()
                .duration(xr::Duration::from_nanos(28_000_000))
                .amplitude(0.35),
        );
    }
}

//! Session-owned actions. The worker syncs once before reading either hand.
use super::{bindings, pose, xr, Hand, Session, Touch};
use glam::{Mat4, Vec2};

pub(super) struct Actions {
    hands: [Spaces; 2],
    controls: Controls,
    set: xr::ActionSet,
}

pub(super) struct Controls {
    pub(super) grip: xr::Action<xr::Posef>,
    pub(super) aim: xr::Action<xr::Posef>,
    pub(super) trigger: xr::Action<f32>,
    pub(super) squeeze: xr::Action<f32>,
    pub(super) stick: xr::Action<xr::Vector2f>,
    pub(super) stick_click: xr::Action<bool>,
    pub(super) primary: xr::Action<bool>,
    pub(super) secondary: xr::Action<bool>,
    pub(super) menu: xr::Action<bool>,
    pub(super) primary_touch: xr::Action<bool>,
    pub(super) secondary_touch: xr::Action<bool>,
    pub(super) stick_touch: xr::Action<bool>,
    pub(super) rest_touch: xr::Action<bool>,
    pub(super) trigger_touch: xr::Action<bool>,
    pub(super) plus: Option<Plus>,

    pub(super) haptic: [xr::Action<xr::Haptic>; 2],
}

pub(super) struct Plus {
    pub(super) thumb_near: xr::Action<bool>,
    pub(super) index_near: xr::Action<bool>,
    pub(super) index_curl: xr::Action<f32>,
}

struct Spaces {
    path: xr::Path,
    grip: xr::Space,
    aim: xr::Space,
}

impl Actions {
    pub(super) fn new(session: &Session) -> xr::Result<Option<Self>> {
        let instance = session.instance();
        let [left, right] = bindings::HANDS.map(|name| instance.string_to_path(name));
        let paths = [left?, right?];
        let set = instance.create_action_set("controllers", "Controllers", 0)?;
        let controls = Controls {
            grip: set.create_action("grip", "Grip pose", &paths)?,
            aim: set.create_action("aim", "Aim pose", &paths)?,
            trigger: set.create_action("trigger", "Trigger", &paths)?,
            squeeze: set.create_action("squeeze", "Squeeze", &paths)?,
            stick: set.create_action("stick", "Stick or trackpad", &paths)?,
            stick_click: set.create_action("stick_click", "Stick or trackpad click", &paths)?,
            primary: set.create_action("primary", "Primary button", &paths)?,
            secondary: set.create_action("secondary", "Secondary button", &paths)?,
            menu: set.create_action("menu", "Menu", &paths)?,
            primary_touch: set.create_action("primary_touch", "Primary button touch", &paths)?,
            secondary_touch: set.create_action(
                "secondary_touch",
                "Secondary button touch",
                &paths,
            )?,
            stick_touch: set.create_action("stick_touch", "Thumbstick touch", &paths)?,
            rest_touch: set.create_action("rest_touch", "Thumb rest touch", &paths)?,
            trigger_touch: set.create_action("trigger_touch", "Trigger touch", &paths)?,
            plus: if instance.exts().meta_touch_controller_plus.is_some() {
                Some(Plus {
                    thumb_near: set.create_action("thumb_near", "Thumb proximity", &paths)?,
                    index_near: set.create_action("index_near", "Trigger proximity", &paths)?,
                    index_curl: set.create_action("index_curl", "Index finger curl", &paths)?,
                })
            } else {
                None
            },
            // A new event can cancel an unfinished pulse on the same action.
            haptic: [
                set.create_action("left_haptic", "Left haptic feedback", &paths[..1])?,
                set.create_action("right_haptic", "Right haptic feedback", &paths[1..])?,
            ],
        };
        match bindings::suggest(instance, &controls) {
            // No supported profile. Preserve head-only rendering without attaching a set.
            Err(xr::sys::Result::ERROR_PATH_UNSUPPORTED) => return Ok(None),
            result => result?,
        }
        session.attach_action_sets(&[&set])?;
        let spaces = |path| -> xr::Result<Spaces> {
            Ok(Spaces {
                path,
                grip: controls
                    .grip
                    .create_space(session, path, xr::Posef::IDENTITY)?,
                aim: controls
                    .aim
                    .create_space(session, path, xr::Posef::IDENTITY)?,
            })
        };
        Ok(Some(Self {
            hands: [spaces(paths[0])?, spaces(paths[1])?],
            controls,
            set,
        }))
    }

    pub(super) fn sync(&self, session: &Session) -> xr::Result<()> {
        session.sync_actions(&[(&self.set).into()])
    }

    pub(super) fn profiles(&self, session: &Session) -> xr::Result<[xr::Path; 2]> {
        let [left, right] = &self.hands;
        Ok([
            session.current_interaction_profile(left.path)?,
            session.current_interaction_profile(right.path)?,
        ])
    }

    pub(super) fn sample(
        &self,
        session: &Session,
        base: &xr::Space,
        time: xr::Time,
    ) -> xr::Result<[Hand; 2]> {
        let c = &self.controls;
        let sample = |hand: &Spaces| -> xr::Result<Hand> {
            let path = hand.path;
            let locate =
                |action: &xr::Action<xr::Posef>, space: &xr::Space| -> xr::Result<Option<Mat4>> {
                    if action.is_active(session, path)? {
                        Ok(pose(space.locate(base, time)?))
                    } else {
                        Ok(None)
                    }
                };
            let mut touch = Touch {
                primary: read(&c.primary_touch, session, path)?,
                secondary: read(&c.secondary_touch, session, path)?,
                stick: read(&c.stick_touch, session, path)?,
                rest: read(&c.rest_touch, session, path)?,
                trigger: read(&c.trigger_touch, session, path)?,
                ..Default::default()
            };
            if let Some(plus) = &c.plus {
                touch.thumb_near = read(&plus.thumb_near, session, path)?;
                touch.index_near = read(&plus.index_near, session, path)?;
                touch.index_curl = read(&plus.index_curl, session, path)?;
            }
            Ok(Hand {
                touch,
                joints: None,
                grip: locate(&c.grip, &hand.grip)?,
                aim: locate(&c.aim, &hand.aim)?,
                trigger: read(&c.trigger, session, path)?,
                squeeze: read(&c.squeeze, session, path)?,
                stick: read(&c.stick, session, path)?.map(|v| Vec2::new(v.x, v.y)),
                stick_profile: None,
                stick_click: read(&c.stick_click, session, path)?,
                primary: read(&c.primary, session, path)?,
                secondary: read(&c.secondary, session, path)?,
                menu: read(&c.menu, session, path)?,
            })
        };
        Ok([sample(&self.hands[0])?, sample(&self.hands[1])?])
    }

    pub(super) fn pulse(&self, session: &Session, index: usize) -> xr::Result<()> {
        let hand = self
            .hands
            .get(index)
            .ok_or(xr::sys::Result::ERROR_PATH_INVALID)?;
        let vibration = xr::HapticVibration::new()
            .duration(xr::Duration::from_nanos(35_000_000))
            .frequency(xr::FREQUENCY_UNSPECIFIED)
            .amplitude(0.35);
        self.controls.haptic[index].apply_feedback(session, hand.path, &vibration)
    }
}

fn read<T: xr::ActionInput>(
    action: &xr::Action<T>,
    session: &Session,
    path: xr::Path,
) -> xr::Result<Option<T>> {
    let state = action.state(session, path)?;
    Ok(state.is_active.then_some(state.current_state))
}

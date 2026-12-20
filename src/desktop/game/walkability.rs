//! Shared floor plan. The XR worker only receives the frame's CPU volumes.
use super::{home, Object, Vec3, WINDOW};

#[derive(Clone, Copy)]
pub(super) enum Walker {
    Desktop {
        carrying: bool,
    },
    #[cfg(all(windows, feature = "vr"))]
    Vr,
    #[cfg(all(windows, feature = "vr"))]
    Return,
}

#[cfg(all(windows, feature = "vr"))]
pub(super) struct Obstacles(pub(super) Box<[(Object, Vec3, Vec3)]>);

#[cfg(all(windows, feature = "vr"))]
pub(super) fn is_clear(point: Vec3, volumes: impl Iterator<Item = (Object, Vec3, Vec3)>) -> bool {
    permits(point, point, volumes, Walker::Vr)
}

// VR movement submits one axis at a time, at most 8 cm per step.
pub(super) fn permits(
    from: Vec3,
    to: Vec3,
    mut volumes: impl Iterator<Item = (Object, Vec3, Vec3)>,
    walker: Walker,
) -> bool {
    use Object::*;
    let desktop = matches!(walker, Walker::Desktop { .. });
    #[cfg(all(windows, feature = "vr"))]
    let returning = matches!(walker, Walker::Return);
    #[cfg(not(all(windows, feature = "vr")))]
    let returning = false;
    if !home::inside(to.x, to.z) && (!returning || home::inside(from.x, from.z)) {
        return false;
    }
    let stationary = from == to;
    let mut overlap = false;
    let mut improved = false;
    let clear = volumes.all(|(obj, center, half)| {
        // Signed distance to the nearest XZ face. Curtains use a fixed
        // clearance even when their individual pleats are moving.
        let distance = |p: Vec3| match obj {
            Curtain => (p.x + 2.56).max((p.z - WINDOW.z).abs() - 1.24),
            HallCurtain => (9.26 - p.z).max((p.x - 1.23).abs() - 2.69),
            _ => {
                let d = (p - center).abs() - half;
                d.x.max(d.z) - 0.2
            }
        };
        match obj {
            Resident if matches!(walker, Walker::Desktop { carrying: true }) => return true,
            Lamp | Speaker | CeilingSwitch | Light(_) | Mug | Monitor(_) => return true,
            _ => {}
        }
        let next = distance(to);
        if stationary {
            return next > 0.;
        }
        if desktop {
            return next > 0. || (obj == Resident && next > distance(from));
        }
        // Physical movement or a sliding door can leave the headset inside
        // multiple clearances. Allow escape along one face without deepening
        // another overlap, even in a corner. Reject crossing through a centre.
        let prev = distance(from);
        // A retreat is constrained by the rig to a short segment toward
        // a revalidated free position. It may leave existing overlaps.
        if returning {
            return prev <= 0. || next > 0.;
        }
        if prev > 0. {
            return next > 0.;
        }
        overlap = true;
        improved |= next > prev;
        let axis = match obj {
            Curtain => Vec3::new(from.x, from.y, WINDOW.z),
            HallCurtain => Vec3::new(1.23, from.y, from.z),
            _ => center,
        };
        // Each candidate is axis-aligned. The closest point on that segment
        // is where a step through the middle would deepen the overlap.
        let nearest = axis.clamp(from.min(to), from.max(to));
        next >= prev && distance(nearest) >= prev
    });
    clear && (!overlap || improved)
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::vec3;

    #[test]
    fn both_sliding_doors_follow_the_panel_not_the_target_state() {
        for (i, p) in [vec3(0., 0., 3.), vec3(4., 0., 5.46)]
            .into_iter()
            .enumerate()
        {
            for (travel, expected) in [(0., false), (0.5, false), (1., true)] {
                #[cfg(all(windows, feature = "vr"))]
                {
                    let panel = home::door(i, travel);
                    let axis = if i == 0 { Vec3::Z } else { Vec3::X };
                    assert_eq!(is_clear(p, std::iter::once(panel)), expected);
                    assert_eq!(
                        permits(p - axis * 0.04, p, std::iter::once(panel), Walker::Vr),
                        expected
                    );
                }
                assert_eq!(
                    permits(
                        p,
                        p,
                        std::iter::once(home::door(i, travel)),
                        Walker::Desktop { carrying: false }
                    ),
                    expected
                );
            }
        }
    }

    #[test]
    fn desktop_clearance_and_carry_exceptions() {
        let step = |obj, carrying, x| {
            permits(
                Vec3::ZERO,
                Vec3::X * x,
                std::iter::once((obj, Vec3::ZERO, Vec3::ONE)),
                Walker::Desktop { carrying },
            )
        };
        assert!(!step(Object::Solid, false, 0.1));
        assert!(step(Object::Resident, false, 0.1));
        assert!(!step(Object::Resident, false, 0.));
        assert!(step(Object::Resident, true, 0.));
        assert!(step(Object::Mug, false, 0.));
        assert!(!step(Object::Mug, false, 8.));
    }

    #[cfg(all(windows, feature = "vr"))]
    #[test]
    fn return_cannot_enter_a_new_obstacle() {
        let step = |x| {
            permits(
                Vec3::X * x,
                Vec3::X * (x - 0.04),
                std::iter::once((Object::Solid, Vec3::ZERO, Vec3::ONE)),
                Walker::Return,
            )
        };
        assert!(!step(1.22));
        assert!(step(1.1));
    }

    #[cfg(all(windows, feature = "vr"))]
    #[test]
    fn corner_allows_sliding_out_of_both_walls() {
        let home = home::Home::default();
        let p = vec3(2.8, 1.6, -2.8);
        let q = p - Vec3::X * 0.04;
        assert!(permits(p, q, home.volumes(), Walker::Vr));
        assert!(permits(q, q + Vec3::Z * 0.04, home.volumes(), Walker::Vr));
        assert!(!permits(p, p + Vec3::X * 0.04, home.volumes(), Walker::Vr));
    }

    #[cfg(all(windows, feature = "vr"))]
    #[test]
    fn vr_can_back_out_of_furniture_but_not_push_through() {
        let step = |x| {
            permits(
                Vec3::X,
                Vec3::X * x,
                std::iter::once((Object::Solid, Vec3::ZERO, Vec3::ONE)),
                Walker::Vr,
            )
        };
        assert!(step(1.05));
        assert!(!step(0.95));
        assert!(!step(1.));
        assert!(!permits(
            Vec3::X * -0.01,
            Vec3::X * 0.04,
            std::iter::once((Object::Solid, Vec3::ZERO, Vec3::ONE)),
            Walker::Vr
        ));
    }
}

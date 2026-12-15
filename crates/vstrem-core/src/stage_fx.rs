//! Pure autonomous Stage FX alerts (particles & animated stage objects) with strict TTL & budget.

use glam::Vec3;
use vstrem_domain::{RngState, StageFxInstance, StageFxKind, StageFxState};
use vstrem_tokens::LabColor;

const CONFETTI_GRAVITY_M_S2: f32 = -1.5;

/// Parameters describing a new Stage FX alert instance to spawn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StageFxSpawn {
    /// Visual effect category.
    pub kind: StageFxKind,
    /// Effect tint in CIELAB `L*a*b*`.
    pub tint: LabColor,
    /// Time-to-live in milliseconds.
    pub ttl_ms: u32,
}

/// Spawns a deterministic Stage FX instance if `ttl_ms > 0`, enforcing `max_entities`.
pub fn spawn(fx: &mut StageFxState, rng: &mut RngState, spec: StageFxSpawn) {
    if spec.ttl_ms == 0 || fx.max_entities == 0 {
        return;
    }
    let cap = usize::from(fx.max_entities);
    if fx.active.len() >= cap {
        fx.active.remove(0);
    }
    let rx = rng.next_unit_f32().mul_add(2.0, -1.0);
    let rz = rng.next_unit_f32().mul_add(2.0, -1.0);
    let (position, velocity) = match spec.kind {
        StageFxKind::Confetti => (Vec3::new(rx * 0.5, 2.2, rz * 0.5), Vec3::new(rx, 0.8, rz)),
        StageFxKind::FloatingEmote => (Vec3::new(rx * 0.6, 1.0, 0.0), Vec3::new(0.0, 0.6, 0.0)),
        StageFxKind::SpotlightSweep => (Vec3::new(0.0, 2.5, 0.0), Vec3::new(rx * 0.4, 0.0, 0.0)),
        StageFxKind::Sparkles => (Vec3::new(rx, 1.4, rz), Vec3::new(0.0, 0.25, 0.0)),
        StageFxKind::AnimatedProp => (Vec3::new(rx * 0.4, 1.2, 0.2), Vec3::ZERO),
    };

    let id = fx.next_id;
    fx.next_id = fx.next_id.wrapping_add(1);
    fx.active.push(StageFxInstance {
        id,
        kind: spec.kind,
        position,
        velocity,
        tint: spec.tint,
        ttl_ms: spec.ttl_ms,
    });
}

/// Clears all active Stage FX instances immediately.
pub fn clear(fx: &mut StageFxState) {
    fx.active.clear();
}

/// Integrates active Stage FX motion and purges instances whose `ttl_ms` reaches zero.
pub fn tick(fx: &mut StageFxState, seconds: f32, elapsed_ms: u32) {
    if !seconds.is_finite() || seconds < 0.0 {
        return;
    }
    let dt = seconds.min(10.0);
    for inst in &mut fx.active {
        if inst.kind == StageFxKind::Confetti {
            inst.velocity.y = CONFETTI_GRAVITY_M_S2.mul_add(dt, inst.velocity.y);
        }
        inst.position += inst.velocity * dt;
        inst.ttl_ms = inst.ttl_ms.saturating_sub(elapsed_ms);
    }
    fx.active.retain(|inst| inst.ttl_ms > 0);
}

#[cfg(test)]
mod tests {
    use vstrem_domain::{RngState, StageFxKind, StageFxState};
    use vstrem_tokens::{LabColor, TokenError};

    use super::{StageFxSpawn, clear, spawn, tick};

    fn assert_kind_kinematics(last: &vstrem_domain::StageFxInstance, rx: f32, rz: f32) {
        match last.kind {
            StageFxKind::Confetti => {
                let ex = rx * 0.5;
                let ez = rz * 0.5;
                assert!((last.position.x - ex).abs() < 1e-5);
                assert!((last.position.z - ez).abs() < 1e-5);
            }
            StageFxKind::FloatingEmote => {
                let ex = rx * 0.6;
                assert!((last.position.x - ex).abs() < 1e-5);
            }
            StageFxKind::SpotlightSweep => {
                let evx = rx * 0.4;
                assert!((last.velocity.x - evx).abs() < 1e-5);
            }
            StageFxKind::Sparkles => assert!((last.position.x - rx).abs() < 1e-5),
            StageFxKind::AnimatedProp => {
                let ex = rx * 0.4;
                assert!((last.position.x - ex).abs() < 1e-5);
            }
        }
    }

    #[test]
    fn spawn_sets_exact_initial_kinematics_and_ignores_zero_ttl() -> Result<(), TokenError> {
        let mut fx = StageFxState {
            active: Vec::new(),
            max_entities: 8,
            next_id: 1,
        };
        let mut rng = RngState::new(3);
        let mut rng_ref = rng;
        let tint = LabColor::new(70.0, -20.0, 30.0)?;
        spawn(
            &mut fx,
            &mut rng,
            StageFxSpawn {
                kind: StageFxKind::Confetti,
                tint,
                ttl_ms: 0,
            },
        );
        assert_eq!(fx.active.len(), 0);
        for kind in [
            StageFxKind::Confetti,
            StageFxKind::FloatingEmote,
            StageFxKind::SpotlightSweep,
            StageFxKind::Sparkles,
            StageFxKind::AnimatedProp,
        ] {
            let rx = rng_ref.next_unit_f32().mul_add(2.0, -1.0);
            let rz = rng_ref.next_unit_f32().mul_add(2.0, -1.0);
            spawn(
                &mut fx,
                &mut rng,
                StageFxSpawn {
                    kind,
                    tint,
                    ttl_ms: 1000,
                },
            );
            if let Some(last) = fx.active.last() {
                assert_kind_kinematics(last, rx, rz);
            }
        }
        Ok(())
    }

    #[test]
    fn tick_applies_confetti_gravity_guards_dt_and_purges_ttl() -> Result<(), TokenError> {
        let mut fx = StageFxState {
            active: Vec::new(),
            max_entities: 1,
            next_id: 1,
        };
        let mut rng = RngState::new(5);
        let tint = LabColor::new(70.0, -20.0, 30.0)?;
        spawn(
            &mut fx,
            &mut rng,
            StageFxSpawn {
                kind: StageFxKind::Confetti,
                tint,
                ttl_ms: 600,
            },
        );
        tick(&mut fx, f32::NAN, 100);
        tick(&mut fx, -1.0, 100);
        assert_eq!(fx.active[0].ttl_ms, 600);

        tick(&mut fx, 0.0, 100);
        assert_eq!(fx.active[0].ttl_ms, 500);

        let y0 = fx.active[0].position.y;
        tick(&mut fx, 0.4, 400);
        // vy = 0.8 - 1.5*0.4 = 0.2, y = y0 + 0.2*0.4 = y0 + 0.08
        assert!((fx.active[0].velocity.y - 0.2).abs() < 1e-5);
        assert!((fx.active[0].position.y - (y0 + 0.08)).abs() < 1e-5);

        tick(&mut fx, 0.1, 100);
        assert_eq!(fx.active.len(), 0);

        spawn(
            &mut fx,
            &mut rng,
            StageFxSpawn {
                kind: StageFxKind::Sparkles,
                tint,
                ttl_ms: 500,
            },
        );
        assert_eq!(fx.active.len(), 1);
        clear(&mut fx);
        assert_eq!(fx.active.len(), 0);
        Ok(())
    }
}

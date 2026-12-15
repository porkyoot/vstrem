//! Pure CIELAB studio lighting: screen-color smoothing, 3-point rig, and timed flashes.

use vstrem_domain::{LightingState, ScreenColorSync, TimedFlash};
use vstrem_tokens::LabColor;

use super::physics::smooth_lab;

const SCREEN_SYNC_HALF_LIFE_MS: f32 = 250.0;
const MAX_ACTIVE_FLASHES: usize = 16;

/// Manually updates the global CIELAB ambient light color.
pub const fn set_ambient_light(lighting: &mut LightingState, color: LabColor) {
    lighting.ambient_color = color;
}

/// Records the latest CPU-sampled screen-dominant CIELAB color.
pub const fn set_screen_sample(lighting: &mut LightingState, sample: LabColor) {
    lighting.screen_target_color = sample;
}

/// Switches screen-dominant color synchronization mode.
pub const fn set_screen_sync(lighting: &mut LightingState, sync: ScreenColorSync) {
    lighting.screen_sync = sync;
}

/// Enqueues a temporized CIELAB flash pulse within the bounded flash budget.
pub fn trigger_flash(lighting: &mut LightingState, flash: TimedFlash) {
    if flash.remaining_ms == 0 || flash.duration_ms == 0 {
        return;
    }
    if lighting.active_flashes.len() >= MAX_ACTIVE_FLASHES {
        lighting.active_flashes.remove(0);
    }
    lighting.active_flashes.push(flash);
}

fn ms_to_f32(ms: u32) -> f32 {
    f32::from(u16::try_from(ms.min(u32::from(u16::MAX))).unwrap_or(u16::MAX))
}

/// Advances CIELAB screen-color adaptation and decrements/purges expired timed flashes.
pub fn tick(lighting: &mut LightingState, dt_ms: u32, reduced_motion: bool) {
    if let ScreenColorSync::Active { blend } = lighting.screen_sync {
        let target = mix_lab(
            lighting.ambient_color,
            lighting.screen_target_color,
            blend.get(),
        );
        lighting.ambient_color = if reduced_motion {
            target
        } else {
            smooth_lab(
                lighting.ambient_color,
                target,
                ms_to_f32(dt_ms),
                SCREEN_SYNC_HALF_LIFE_MS,
            )
        };
    }

    for flash in &mut lighting.active_flashes {
        flash.remaining_ms = flash.remaining_ms.saturating_sub(dt_ms);
    }
    lighting
        .active_flashes
        .retain(|flash| flash.remaining_ms > 0);
}

/// Computes the effective CIELAB ambient color including all currently active timed flashes.
#[must_use]
pub fn effective_ambient(lighting: &LightingState) -> LabColor {
    let mut color = lighting.ambient_color;
    for flash in &lighting.active_flashes {
        if flash.duration_ms > 0 {
            let progress =
                (ms_to_f32(flash.remaining_ms) / ms_to_f32(flash.duration_ms)).clamp(0.0, 1.0);
            let weight = (progress * flash.intensity.get()).clamp(0.0, 1.0);
            color = mix_lab(color, flash.color, weight);
        }
    }
    color
}

fn mix_lab(lhs: LabColor, rhs: LabColor, t: f32) -> LabColor {
    let alpha = t.clamp(0.0, 1.0);
    let l = (rhs.l() - lhs.l())
        .mul_add(alpha, lhs.l())
        .clamp(0.0, 100.0);
    let a = (rhs.a() - lhs.a()).mul_add(alpha, lhs.a());
    let b = (rhs.b() - lhs.b()).mul_add(alpha, lhs.b());
    LabColor::new(l, a, b).unwrap_or(lhs)
}

#[cfg(test)]
mod tests {
    use vstrem_domain::{LightingState, ScreenColorSync, TimedFlash, UnitFloat};
    use vstrem_tokens::{LabColor, TokenError};

    use super::{
        effective_ambient, set_ambient_light, set_screen_sample, set_screen_sync, tick,
        trigger_flash,
    };

    #[test]
    fn screen_sync_smooths_in_cielab() -> Result<(), TokenError> {
        let mut light = LightingState::default();
        let base = LabColor::new(20.0, -10.0, 10.0)?;
        let cyan = LabColor::new(60.0, 30.0, 50.0)?;
        set_ambient_light(&mut light, base);
        set_screen_sample(&mut light, cyan);
        set_screen_sync(
            &mut light,
            ScreenColorSync::Active {
                blend: UnitFloat::ONE,
            },
        );
        tick(&mut light, 250, false);
        assert!((light.ambient_color.l() - 40.0).abs() < 1e-3);
        assert!((light.ambient_color.a() - 10.0).abs() < 1e-3);
        assert!((light.ambient_color.b() - 30.0).abs() < 1e-3);
        Ok(())
    }

    #[test]
    fn flashes_blend_expire_and_ignore_zero_duration() -> Result<(), TokenError> {
        let mut light = LightingState::default();
        set_ambient_light(&mut light, LabColor::new(40.0, 10.0, 30.0)?);
        let flash_color = LabColor::new(80.0, 50.0, 70.0)?;
        trigger_flash(
            &mut light,
            TimedFlash {
                color: flash_color,
                intensity: UnitFloat::ONE,
                remaining_ms: 0,
                duration_ms: 100,
            },
        );
        assert_eq!(light.active_flashes.len(), 0);
        trigger_flash(
            &mut light,
            TimedFlash {
                color: flash_color,
                intensity: UnitFloat::clamped(0.5),
                remaining_ms: 100,
                duration_ms: 200,
            },
        );
        let eff = effective_ambient(&light);
        assert!((eff.l() - 50.0).abs() < 1e-2);
        assert!((eff.a() - 20.0).abs() < 1e-2);
        assert!((eff.b() - 40.0).abs() < 1e-2);
        tick(&mut light, 50, false);
        assert_eq!(light.active_flashes.len(), 1);
        tick(&mut light, 50, false);
        assert_eq!(light.active_flashes.len(), 0);
        light.active_flashes.push(TimedFlash {
            color: flash_color,
            intensity: UnitFloat::ONE,
            remaining_ms: 50,
            duration_ms: 0,
        });
        assert_eq!(effective_ambient(&light), light.ambient_color);
        Ok(())
    }
}

//! Presentation-only smooth camera rig with roll flip, damped impact shake, and obstruction clamping.
//! Strictly outside simulation: never modifies checkpoints, aim vectors, or hit resolution.
#[cfg(feature = "pbr")]
use aero_presentation::PlayerCamera;
#[cfg(feature = "pbr")]
use aero_simulation::adventure::{AdventureEvent, AdventureObject};

#[cfg(feature = "pbr")]
const ROOM_MIN: [f32; 3] = [-3.72, 0.08, -5.92];
#[cfg(feature = "pbr")]
const ROOM_MAX: [f32; 3] = [3.72, 3.12, 0.42];
#[cfg(feature = "pbr")]
const OBSTACLE_PAD: f32 = 0.08;

#[cfg(feature = "pbr")]
fn normalize3(v: [f32; 3], fallback: [f32; 3]) -> [f32; 3] {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if len > 1e-5 && len.is_finite() {
        [v[0] / len, v[1] / len, v[2] / len]
    } else {
        fallback
    }
}

#[cfg(feature = "pbr")]
fn wrap_angle(mut a: f32) -> f32 {
    while a > std::f32::consts::PI {
        a -= std::f32::consts::TAU;
    }
    while a < -std::f32::consts::PI {
        a += std::f32::consts::TAU;
    }
    a
}

#[cfg(feature = "pbr")]
fn clamp_inside_room(mut eye: [f32; 3], objects: &[AdventureObject]) -> [f32; 3] {
    for i in 0..3 {
        eye[i] = eye[i].clamp(ROOM_MIN[i], ROOM_MAX[i]);
    }
    for o in objects {
        if !o.active || !o.solid {
            continue;
        }
        let cx = o.center[0] as f32 / 1000.;
        let cy = o.center[1] as f32 / 1000.;
        let cz = o.center[2] as f32 / 1000.;
        let hx = o.half[0] as f32 / 1000. + OBSTACLE_PAD;
        let hy = o.half[1] as f32 / 1000. + OBSTACLE_PAD;
        let hz = o.half[2] as f32 / 1000. + OBSTACLE_PAD;
        let dx = eye[0] - cx;
        let dy = eye[1] - cy;
        let dz = eye[2] - cz;
        if dx.abs() < hx && dy.abs() < hy && dz.abs() < hz {
            let px = hx - dx.abs();
            let py = hy - dy.abs();
            let pz = hz - dz.abs();
            if px <= py && px <= pz {
                eye[0] = cx + if dx >= 0. { hx } else { -hx };
            } else if pz <= py {
                eye[2] = cz + if dz >= 0. { hz } else { -hz };
            } else {
                eye[1] = cy + if dy >= 0. { hy } else { -hy };
            }
        }
    }
    for i in 0..3 {
        eye[i] = eye[i].clamp(ROOM_MIN[i], ROOM_MAX[i]);
    }
    eye
}

#[cfg(feature = "pbr")]
#[derive(Debug, Default)]
pub struct CameraRig {
    initialized: bool,
    last_area: String,
    eye: [f32; 3],
    yaw: f32,
    pitch: f32,
    fov: f32,
    flip_blend: f32,
    shake_ticks: u8,
    shake_amp: f32,
    shake_sign: f32,
}

#[cfg(feature = "pbr")]
impl CameraRig {
    fn decompose(cam: &PlayerCamera) -> (f32, f32) {
        let dx = cam.target[0] - cam.eye[0];
        let dy = cam.target[1] - cam.eye[1];
        let dz = cam.target[2] - cam.eye[2];
        let horiz = (dx * dx + dz * dz).sqrt().max(1e-4);
        let yaw = dx.atan2(-dz);
        let pitch = dy.atan2(horiz);
        (yaw, pitch)
    }

    pub fn reset(&mut self, base: &PlayerCamera, area: &str, upside_down: bool) {
        let (yaw, pitch) = Self::decompose(base);
        self.initialized = true;
        self.last_area = area.into();
        self.eye = base.eye;
        self.yaw = yaw;
        self.pitch = pitch;
        self.fov = base.fov_deg;
        self.flip_blend = if upside_down { 1.0 } else { 0.0 };
        self.shake_ticks = 0;
        self.shake_amp = 0.0;
        self.shake_sign = 1.0;
    }

    pub fn observe_events(
        &mut self,
        events: &[AdventureEvent],
        reduced_motion: bool,
        flash_intensity: u8,
    ) {
        if reduced_motion || flash_intensity == 0 {
            self.shake_ticks = 0;
            self.shake_amp = 0.0;
            return;
        }
        let scale = f32::from(flash_intensity.min(100)) / 100.0;
        for ev in events {
            match ev.kind.as_str() {
                "hit" | "hurt" => {
                    self.shake_ticks = 10;
                    self.shake_amp = 0.055 * scale;
                    self.shake_sign = -self.shake_sign;
                }
                "enter" | "retry" => {
                    self.shake_ticks = 0;
                    self.shake_amp = 0.0;
                }
                _ => {}
            }
        }
    }

    pub fn tick_shake(&mut self) {
        if self.shake_ticks > 0 {
            self.shake_ticks -= 1;
            self.shake_sign = -self.shake_sign;
            if self.shake_ticks == 0 {
                self.shake_amp = 0.0;
            }
        }
    }

    pub fn update(
        &mut self,
        base: &PlayerCamera,
        area: &str,
        upside_down: bool,
        objects: &[AdventureObject],
        dt_secs: f32,
        reduced_motion: bool,
    ) -> PlayerCamera {
        let reset_now = !self.initialized || self.last_area != area;
        if reset_now {
            self.reset(base, area, upside_down);
        }
        let (target_yaw, target_pitch) = Self::decompose(base);
        let target_flip = if upside_down { 1.0 } else { 0.0 };
        if reduced_motion || reset_now {
            self.eye = base.eye;
            self.yaw = target_yaw;
            self.pitch = target_pitch;
            self.fov = base.fov_deg;
            self.flip_blend = target_flip;
            self.shake_ticks = 0;
            self.shake_amp = 0.0;
        } else {
            let dt = if dt_secs.is_finite() && dt_secs > 0. {
                dt_secs.min(0.1)
            } else {
                1. / 60.
            };
            let alpha = 1.0 - (-dt * 16.0).exp();
            let roll_alpha = 1.0 - (-dt * 9.0).exp();
            for i in 0..3 {
                self.eye[i] += (base.eye[i] - self.eye[i]) * alpha;
            }
            self.yaw = wrap_angle(self.yaw + wrap_angle(target_yaw - self.yaw) * alpha);
            self.pitch += (target_pitch - self.pitch) * alpha;
            self.fov += (base.fov_deg - self.fov) * alpha;
            self.flip_blend += (target_flip - self.flip_blend) * roll_alpha;
        }

        let (sy, cy) = self.yaw.sin_cos();
        let (sp, cp) = self.pitch.sin_cos();
        let forward = normalize3([sy * cp, sp, -cy * cp], [0., 0., -1.]);
        let right = [cy, 0., sy];
        let roll = self.flip_blend * std::f32::consts::PI;
        let (sr, cr) = roll.sin_cos();
        let up = normalize3([sr * right[0], cr, sr * right[2]], [0., 1., 0.]);

        let mut eye = self.eye;
        if !reduced_motion && self.shake_ticks > 0 {
            let decay = f32::from(self.shake_ticks) / 10.0;
            let mag = self.shake_amp * decay * self.shake_sign;
            eye[0] += right[0] * mag;
            eye[1] += up[1] * mag * 0.65;
            eye[2] += right[2] * mag;
        }
        eye = clamp_inside_room(eye, objects);
        let target = [
            eye[0] + forward[0],
            eye[1] + forward[1],
            eye[2] + forward[2],
        ];
        PlayerCamera {
            eye,
            target,
            fov_deg: self.fov.clamp(15., 120.),
            up,
        }
    }
}

#[cfg(all(test, feature = "pbr"))]
mod tests {
    use super::*;
    use aero_simulation::adventure::Adventure;

    #[test]
    fn rig_smooths_yaw_and_flips_up_vector_while_reduced_snaps() {
        let mut rig = CameraRig::default();
        let start = PlayerCamera::new([0., 1.5, 0.], [0., 1.43, -1.], 68.);
        let c0 = rig.update(&start, "dream-lab", false, &[], 1. / 60., false);
        assert!((c0.up[1] - 1.0).abs() < 1e-4);

        let turned = PlayerCamera::new([0., 1.5, 0.], [1., 1.43, 0.], 68.);
        let mid = rig.update(&turned, "dream-lab", true, &[], 1. / 60., false);
        assert!(mid.target[0] > 0.05 && mid.target[0] < 0.95);
        assert!(mid.up[1] < 0.99 && mid.up[1] > -0.99);
        let mid_up_len: f32 = mid.up.iter().map(|v| v * v).sum();
        assert!((mid_up_len - 1.0).abs() < 1e-3);

        for _ in 0..120 {
            rig.update(&turned, "dream-lab", true, &[], 1. / 60., false);
        }
        let settled = rig.update(&turned, "dream-lab", true, &[], 1. / 60., false);
        assert!(settled.up[1] < -0.99);
        assert!(settled.target[0] > 0.98);

        rig.observe_events(
            &[AdventureEvent {
                tick: 10,
                ordinal: 0,
                kind: "hurt".into(),
                subject: "slam".into(),
                value: 2,
            }],
            true,
            100,
        );
        let snapped = rig.update(&start, "dream-lab", false, &[], 1. / 60., true);
        assert!((snapped.up[1] - 1.0).abs() < 1e-4);
        assert!((snapped.eye[0] - start.eye[0]).abs() < 1e-5);
    }

    #[test]
    fn rig_clamps_obstruction_resets_across_areas_and_never_mutates_world() {
        let a = Adventure::new();
        let before = a.checkpoint();
        let obstacle = AdventureObject {
            id: "desk".into(),
            kind: "desk".into(),
            center: [0, 600, -2200],
            half: [650, 600, 450],
            tint_rgb: [125, 97, 76],
            active: true,
            solid: true,
        };
        let mut rig = CameraRig::default();
        let inside = PlayerCamera::new([0., 0.8, -2.2], [0., 0.8, -3.2], 68.);
        let out = rig.update(&inside, "dream-lab", false, &[obstacle], 1. / 60., false);
        let outside_x = out.eye[0].abs() >= 0.72;
        let outside_y = (out.eye[1] - 0.6).abs() >= 0.67;
        let outside_z = (out.eye[2] + 2.2).abs() >= 0.52;
        assert!(
            outside_x || outside_y || outside_z,
            "eye remained inside desk: {:?}",
            out.eye
        );

        let oob = PlayerCamera::new([-9.0, 5.0, -9.0], [-9.0, 5.0, -10.0], 68.);
        let clamped = rig.update(&oob, "deep-end", false, &[], 1. / 60., true);
        assert!(clamped.eye[0] >= ROOM_MIN[0] && clamped.eye[0] <= ROOM_MAX[0]);
        assert!(clamped.eye[1] >= ROOM_MIN[1] && clamped.eye[1] <= ROOM_MAX[1]);
        assert!(clamped.eye[2] >= ROOM_MIN[2] && clamped.eye[2] <= ROOM_MAX[2]);

        let new_room = PlayerCamera::new([0., 1.5, 0.], [0., 1.43, -1.], 68.);
        let entered = rig.update(&new_room, "lullaby", false, &[], 1. / 60., false);
        assert!((entered.eye[0] - 0.).abs() < 1e-5);
        assert!((entered.eye[2] - 0.).abs() < 1e-5);

        rig.observe_events(
            &[AdventureEvent {
                tick: 1,
                ordinal: 0,
                kind: "hit".into(),
                subject: "lullaby-heart".into(),
                value: 26,
            }],
            false,
            0,
        );
        let zero_shake = rig.update(&new_room, "lullaby", false, &[], 1. / 60., false);
        assert!((zero_shake.eye[0] - 0.).abs() < 1e-5);
        rig.observe_events(
            &[AdventureEvent {
                tick: 2,
                ordinal: 0,
                kind: "hit".into(),
                subject: "lullaby-heart".into(),
                value: 22,
            }],
            false,
            100,
        );
        let with_shake = rig.update(&new_room, "lullaby", false, &[], 1. / 60., false);
        assert!(with_shake.eye[0].abs() > 0.01);
        assert_eq!(a.checkpoint(), before);
    }
}

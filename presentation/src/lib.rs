//! Presentation consumes completed snapshots. It cannot drive the simulation clock or grant input privileges.
#[cfg(all(feature = "pbr", target_os = "linux"))]
pub mod pbr;
pub mod sound;
#[cfg(all(feature = "desktop", target_os = "linux"))]
pub mod window;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FrameTag {
    pub session: String,
    pub build: String,
    pub content: String,
    pub rule: String,
    pub shader: String,
    pub camera: String,
    pub generation: u64,
    pub tick: u64,
    pub frame: u64,
}
impl FrameTag {
    pub fn validate(&self) -> Result<(), String> {
        if [
            &self.session,
            &self.build,
            &self.content,
            &self.rule,
            &self.shader,
            &self.camera,
        ]
        .iter()
        .any(|s| s.trim().is_empty())
        {
            return Err("K4: missing immutable frame identity".into());
        }
        Ok(())
    }
}
#[derive(Clone, Debug)]
pub struct Shape {
    pub id: String,
    pub center: [f32; 3],
    pub size: [f32; 3],
    pub rotation: [f32; 4],
    pub color: [u8; 3],
    pub material: Material,
    pub roughness: Option<f32>,
    pub mesh: MeshKind,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Material {
    Matte,
    Tile,
    Metal,
    Glow,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MeshKind {
    Lamp(u8),
    Stack(u8),
    Ring,
    Bell,
    Spindle,
    Crescent,
    Bevel,
    Box,
    Sphere,
}
impl Shape {
    pub fn cube(
        id: &str,
        center: [f32; 3],
        size: [f32; 3],
        color: [u8; 3],
        material: Material,
    ) -> Self {
        Self {
            id: id.into(),
            center,
            size,
            rotation: [0., 0., 0., 1.],
            color,
            material,
            roughness: None,
            mesh: MeshKind::Box,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LightingMood {
    BrightAero,
    WornLab,
    Dreamlike,
}
#[derive(Clone, Copy, Debug)]
pub struct LightingPreset {
    pub mood: LightingMood,
    pub ambient_intensity: f32,
    pub ambient_color: [u8; 3],
    pub sun_intensity: f32,
    pub sun_color: [u8; 3],
    pub sun_dir: [f32; 3],
    pub rim_intensity: f32,
    pub rim_color: [u8; 3],
    pub rim_dir: [f32; 3],
}
pub fn lighting_for_zone(zone: i32) -> LightingPreset {
    match zone {
        0 => LightingPreset {
            mood: LightingMood::BrightAero,
            ambient_intensity: 0.72,
            ambient_color: [222, 245, 242],
            sun_intensity: 2.15,
            sun_color: [255, 250, 232],
            sun_dir: [-0.52, -1.0, -0.68],
            rim_intensity: 0.65,
            rim_color: [118, 224, 218],
            rim_dir: [0.6, -0.35, 0.72],
        },
        1 => LightingPreset {
            mood: LightingMood::WornLab,
            ambient_intensity: 0.58,
            ambient_color: [208, 212, 235],
            sun_intensity: 1.75,
            sun_color: [242, 232, 248],
            sun_dir: [-0.45, -1.0, -0.55],
            rim_intensity: 0.75,
            rim_color: [128, 231, 198],
            rim_dir: [0.7, -0.4, 0.58],
        },
        2 => LightingPreset {
            mood: LightingMood::BrightAero,
            ambient_intensity: 0.66,
            ambient_color: [232, 224, 236],
            sun_intensity: 2.0,
            sun_color: [255, 224, 184],
            sun_dir: [-0.62, -0.82, -0.62],
            rim_intensity: 0.52,
            rim_color: [176, 186, 238],
            rim_dir: [0.55, -0.25, 0.8],
        },
        3 => LightingPreset {
            mood: LightingMood::Dreamlike,
            ambient_intensity: 0.64,
            ambient_color: [226, 206, 238],
            sun_intensity: 1.9,
            sun_color: [255, 220, 235],
            sun_dir: [-0.48, -1.0, -0.68],
            rim_intensity: 0.72,
            rim_color: [148, 242, 216],
            rim_dir: [0.62, -0.3, 0.65],
        },
        4 => LightingPreset {
            mood: LightingMood::WornLab,
            ambient_intensity: 0.52,
            ambient_color: [190, 210, 232],
            sun_intensity: 1.85,
            sun_color: [226, 242, 255],
            sun_dir: [-0.5, -1.0, -0.7],
            rim_intensity: 0.88,
            rim_color: [244, 152, 192],
            rim_dir: [0.65, -0.32, 0.68],
        },
        _ => LightingPreset {
            mood: LightingMood::Dreamlike,
            ambient_intensity: 0.62,
            ambient_color: [228, 212, 224],
            sun_intensity: 2.05,
            sun_color: [255, 228, 198],
            sun_dir: [-0.58, -0.88, -0.66],
            rim_intensity: 0.62,
            rim_color: [164, 198, 232],
            rim_dir: [0.58, -0.3, 0.75],
        },
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct RoomVisualState {
    pub valves_turned: u8,
    pub memories_collected: u8,
    pub toy_mask: u8,
    pub arcade_progress: u8,
    pub flip_pending: bool,
    pub desk_scattered: bool,
    pub stamp_earned: bool,
    pub stride_phase: f32,
    pub tune_age: Option<u16>,
    pub hitstop_active: bool,
    pub flash_intensity: u8,
}
#[derive(Clone, Debug)]
pub struct PlayerCamera {
    pub eye: [f32; 3],
    pub target: [f32; 3],
    pub fov_deg: f32,
    pub up: [f32; 3],
}
impl PlayerCamera {
    pub fn new(eye: [f32; 3], target: [f32; 3], fov_deg: f32) -> Self {
        Self {
            eye,
            target,
            fov_deg,
            up: [0., 1., 0.],
        }
    }
}
#[derive(Clone, Debug)]
pub struct SceneView {
    pub tag: FrameTag,
    pub camera: PlayerCamera,
    pub sky: [f32; 3],
    pub shapes: Vec<Shape>,
    pub prompt: Option<String>,
}
impl SceneView {
    pub fn validate(&self) -> Result<(), String> {
        self.tag.validate()?;
        let c = &self.camera;
        let v = [
            c.target[0] - c.eye[0],
            c.target[1] - c.eye[1],
            c.target[2] - c.eye[2],
        ];
        let up_len2: f32 = c.up.iter().map(|x| x * x).sum();
        if c.eye
            .iter()
            .chain(&c.target)
            .chain(&c.up)
            .any(|x| !x.is_finite())
            || !(15.0..=120.0).contains(&c.fov_deg)
            || v[0] * v[0] + v[2] * v[2] < 1e-8
            || !(0.25..=4.0).contains(&up_len2)
        {
            return Err("K4 invalid/degenerate camera".into());
        }
        if self.sky.iter().any(|s| !(0.0..=1.).contains(s)) {
            return Err("K4 invalid sky color".into());
        }
        let mut ids = std::collections::BTreeSet::new();
        for s in &self.shapes {
            if s.roughness.is_some_and(|r| !(0.0..=1.).contains(&r))
                || s.id.is_empty()
                || !ids.insert(&s.id)
                || s.center.iter().any(|x| !x.is_finite())
                || s.size.iter().any(|x| !x.is_finite() || *x <= 0.)
                || s.rotation.iter().any(|x| !x.is_finite())
                || (s.rotation.iter().map(|x| x * x).sum::<f32>() - 1.).abs() > 0.0001
            {
                return Err(format!("K4 invalid shape {}", s.id));
            }
        }
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CaptureOrigin {
    Offscreen,
    SubmittedToWindow,
}
#[derive(Clone, Debug)]
pub struct Capture {
    pub tag: FrameTag,
    pub origin: CaptureOrigin,
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<[u8; 4]>,
    pub renderer: String,
    pub depth_center: f32,
}
impl Capture {
    pub fn require(&self, expected: &FrameTag) -> Result<(), String> {
        expected.validate()?;
        if self.tag != *expected {
            return Err("K4 stale or mismatched frame identity".into());
        }
        let n = self
            .width
            .checked_mul(self.height)
            .ok_or("invalid raster")?;
        if n == 0 || self.pixels.len() != n as usize {
            return Err("K4 incomplete readback".into());
        }
        Ok(())
    }
    pub fn ppm(&self) -> Vec<u8> {
        let mut b = format!("P6\n{} {}\n255\n", self.width, self.height).into_bytes();
        for p in &self.pixels {
            b.extend_from_slice(&p[..3]);
        }
        b
    }
    pub fn crop(
        &self,
        expected: &FrameTag,
        x: u32,
        y: u32,
        w: u32,
        h: u32,
    ) -> Result<Vec<[u8; 4]>, String> {
        self.require(expected)?;
        if w == 0
            || h == 0
            || w > self.width
            || h > self.height
            || x > self.width - w
            || y > self.height - h
        {
            return Err("crop outside readback".into());
        }
        let mut out = Vec::with_capacity((w * h) as usize);
        for j in y..y + h {
            let a = (j * self.width + x) as usize;
            out.extend_from_slice(&self.pixels[a..a + w as usize]);
        }
        Ok(out)
    }
}
pub fn g0_probe() -> Result<(), String> {
    aero_contracts::g0_probe()?;
    let tag = example_tag();
    let invalid = Capture {
        tag: tag.clone(),
        origin: CaptureOrigin::Offscreen,
        width: 1,
        height: 1,
        pixels: vec![],
        renderer: "none".into(),
        depth_center: 1.,
    };
    if invalid.require(&tag).is_ok() {
        return Err("headless pixel claim accepted".into());
    }
    Ok(())
}
pub fn example_tag() -> FrameTag {
    FrameTag {
        session: "fixture".into(),
        build: "provisional".into(),
        content: "original-fixture.1".into(),
        rule: "fixed".into(),
        shader: "pbr.1".into(),
        camera: "player".into(),
        generation: 1,
        tick: 0,
        frame: 1,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stale_identical_pixels_fail() {
        let tag = example_tag();
        let c = Capture {
            tag: tag.clone(),
            origin: CaptureOrigin::Offscreen,
            width: 1,
            height: 1,
            pixels: vec![[66, 0, 0, 255]],
            renderer: "fixture".into(),
            depth_center: 0.5,
        };
        assert!(c.require(&tag).is_ok());
        let mut next = tag;
        next.generation += 1;
        assert!(c.require(&next).is_err());
        assert!(c.crop(&c.tag, u32::MAX, 0, 1, 1).is_err());
        assert!(g0_probe().is_ok());
    }
}
#[cfg(all(feature = "pbr", target_os = "linux"))]
mod hud;
#[cfg(all(feature = "pbr", target_os = "linux"))]
pub use hud::{combat_panel, HeartPhase, Style as HudStyle};

pub mod atelier;
pub use atelier::decorate_lobby;
mod chapters;
pub use chapters::decorate_adventure;

pub use chapters::adventure_feedback;
pub use chapters::{
    add_scatter, add_scatter_with_motion, adventure_feedback_ex, apply_chair_roughness,
    decorate_room_state,
};

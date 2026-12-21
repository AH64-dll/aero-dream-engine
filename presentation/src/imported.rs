//! B -> C data adapter: bounded already-cooked indexed geometry/animation poses and original RGBA atlas.
//! Source parsing and licensing belong to Content; callers bind the cooked digest into FrameTag.content.
use crate::{Material, MeshKind, Shape};
use three_d as t;
pub struct ImportedArt {
    pub lamp_poses: Vec<Vec<[f32; 3]>>,
    pub lamp_normals: Vec<[f32; 3]>,
    pub lamp_indices: Vec<u32>,
    pub lamp_albedo_linear: [f32; 4],
    pub lamp_roughness: f32,
    pub lamp_metallic: f32,
    pub width: u32,
    pub height: u32,
    pub layers: Vec<Vec<[u8; 4]>>,
    pub step_m: f32,
    pub half_m: [f32; 3],
}
impl ImportedArt {
    pub fn validate(&self) -> Result<(), String> {
        let n = self.lamp_normals.len();
        if !(3..=8192).contains(&n)
            || self.lamp_poses.is_empty()
            || self.lamp_poses.len() > 120
            || n * self.lamp_poses.len() > 300000
            || self.lamp_indices.len() < 3
            || !self.lamp_indices.len().is_multiple_of(3)
            || self.lamp_indices.len() > 131072
            || self.lamp_indices.iter().any(|v| *v as usize >= n)
            || self.lamp_normals.iter().flatten().any(|x| !x.is_finite())
            || self.lamp_normals.iter().any(|n| {
                let d = n.iter().map(|x| x * x).sum::<f32>();
                !(0.98..1.02).contains(&d)
            })
            || self.lamp_poses.iter().any(|p| {
                p.len() != n
                    || p.iter()
                        .flatten()
                        .any(|x| !x.is_finite() || x.abs() > 1000.)
            })
            || self
                .lamp_albedo_linear
                .iter()
                .any(|x| !(0.0..=1.).contains(x))
            || !(0.0..=1.).contains(&self.lamp_roughness)
            || !(0.0..=1.).contains(&self.lamp_metallic)
        {
            return Err("K4 invalid cooked lamp mesh/clip".into());
        }
        if self.layers.is_empty()
            || self.layers.len() > 32
            || self.width == 0
            || self.width > 64
            || self.height == 0
            || self.height > 64
            || self.half_m.iter().any(|x| !x.is_finite() || *x <= 0.)
            || !self.step_m.is_finite()
            || self.step_m <= 0.
            || self.layers.iter().any(|p| {
                p.len() != (self.width * self.height) as usize
                    || p.iter().any(|v| v[3] != 0 && v[3] != 255)
            })
        {
            return Err("K4 invalid or unsupported alpha atlas".into());
        }
        Ok(())
    }
    fn tint(&self) -> [u8; 3] {
        let mut rgb = [0; 3];
        for (v, x) in rgb.iter_mut().zip(self.lamp_albedo_linear) {
            let srgb = if x <= 0.0031308 {
                12.92 * x
            } else {
                1.055 * x.powf(1. / 2.4) - 0.055
            };
            *v = (srgb * 255.).round() as u8;
        }
        rgb
    }
    pub(super) fn extras(&self, zone: i32, phase: u64, reduced: bool) -> Vec<Shape> {
        let mut out = vec![];
        if zone == 0 || zone == 1 {
            let f = if reduced {
                0
            } else {
                (phase % self.lamp_poses.len() as u64) as u8
            };
            let mut s = Shape::cube(
                "valley.signal-lamp",
                [
                    if zone == 0 { 1.85 } else { -1.2 },
                    0.08,
                    if zone == 0 { -3.18 } else { -2.25 },
                ],
                [2.; 3],
                self.tint(),
                Material::Metal,
            );
            s.mesh = MeshKind::Lamp(f);
            s.roughness = Some(self.lamp_roughness);
            out.push(s);
        }
        if zone == 0 || zone == 2 {
            let t = if reduced {
                0.
            } else {
                (phase % 3600) as f32 / 60.
            };
            for (plant, x, z) in [(0, -1.43, -1.58), (1, 2.16, -4.1), (2, -2.52, -4.3)] {
                for i in 0..self.layers.len() {
                    let sway = (i as f32) * 0.011 * (1.3 * t + plant as f32).sin();
                    let mut s = Shape::cube(
                        &format!("garden.stack.{plant}.{i}"),
                        [x + sway, i as f32 * self.step_m + 0.025, z],
                        [2.; 3],
                        [255; 3],
                        Material::Matte,
                    );
                    s.mesh = MeshKind::Stack(i as u8);
                    out.push(s);
                }
            }
        }
        out
    }
    pub(super) fn lamp(&self, i: usize) -> t::CpuMesh {
        t::CpuMesh {
            positions: t::Positions::F32(
                self.lamp_poses[i]
                    .iter()
                    .map(|v| t::vec3(v[0], v[1], v[2]))
                    .collect(),
            ),
            indices: t::Indices::U32(self.lamp_indices.clone()),
            normals: Some(
                self.lamp_normals
                    .iter()
                    .map(|v| t::vec3(v[0], v[1], v[2]))
                    .collect(),
            ),
            ..Default::default()
        }
    }
    pub(super) fn garden(&self, i: usize) -> t::CpuMesh {
        let mut pos = vec![];
        let mut colors = vec![];
        let mut normals = vec![];
        let mut idx = vec![];
        let sx = self.half_m[0] * 2. / self.width as f32;
        let sz = self.half_m[2] * 2. / self.height as f32;
        for (k, pixel) in self.layers[i].iter().enumerate() {
            if pixel[3] == 0 {
                continue;
            }
            let x = (k as u32 % self.width) as f32 * sx - self.half_m[0];
            let z = (k as u32 / self.width) as f32 * sz - self.half_m[2];
            let j = pos.len() as u32;
            for v in [(x, z), (x, z + sz), (x + sx, z + sz), (x + sx, z)] {
                pos.push(t::vec3(v.0, 0., v.1));
                normals.push(t::vec3(0., 1., 0.));
                colors.push(t::Srgba::new(pixel[0], pixel[1], pixel[2], 255));
            }
            idx.extend([j, j + 1, j + 2, j, j + 2, j + 3]);
        }
        t::CpuMesh {
            positions: t::Positions::F32(pos),
            normals: Some(normals),
            colors: Some(colors),
            indices: t::Indices::U32(idx),
            ..Default::default()
        }
    }
}

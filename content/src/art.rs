//! Original, deliberately limited imported art profile; not a general runtime glTF decoder.
use serde::Deserialize;
use std::collections::BTreeMap;
const SOURCE: &[u8] = include_bytes!("../../fixtures/content/cooked/sceneart.json");
#[derive(Deserialize, Debug, Clone)]
pub struct Lamp {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub indices: Vec<u32>,
    pub joints: Vec<[u16; 4]>,
    pub weights: Vec<[f32; 4]>,
    pub joint_parents: Vec<Option<u16>>,
    pub joint_names: Vec<String>,
    pub inverse_bind_identity: bool,
    pub clip_name: String,
    pub clip_seconds: f32,
    pub key_times: Vec<f32>,
    pub key_translations: Vec<[f32; 3]>,
    pub albedo_linear: [f32; 4],
    pub roughness: f32,
    pub metallic: f32,
}
#[derive(Deserialize, Debug, Clone)]
pub struct Stack {
    pub width: u32,
    pub height: u32,
    pub layers: Vec<Vec<[u8; 4]>>,
    pub step_m: f32,
    pub half_m: [f32; 3],
}
#[derive(Deserialize, Debug, Clone)]
pub struct Poi {
    pub id: String,
    pub position: [f32; 3],
}
#[derive(Deserialize, Debug, Clone)]
pub struct CellSpec {
    pub id: String,
    pub priority: i32,
    pub center: [f32; 3],
    pub half: [f32; 3],
    pub poi: Poi,
    pub files: Vec<String>,
}
#[derive(Deserialize, Debug, Clone)]
pub struct Valley {
    pub schema: u32,
    pub id: String,
    pub water_y: f32,
    pub cells: Vec<CellSpec>,
    pub axis: String,
    pub forward: String,
    pub units: String,
}
#[derive(Deserialize, Debug, Clone)]
pub struct Neighborhood {
    pub schema: u32,
    pub axis: String,
    pub units: String,
    pub visible_only: bool,
    pub id: String,
    pub mechanics_source: String,
    pub resolve_by_area: String,
    pub ambient_tint: [f32; 3],
    pub signs: Vec<String>,
}
#[derive(Deserialize, Debug, Clone)]
pub struct ArtPack {
    pub schema: u32,
    pub sources: BTreeMap<String, String>,
    pub lamp: Lamp,
    pub stack: Stack,
    pub valley: Valley,
    pub neighborhood: Neighborhood,
}
impl Lamp {
    /// Looping source times, piecewise-linear joint translation. The accepted fixture has
    /// two identity-inverse-bind joints and no rotation; other rigs are refused by import.
    pub fn pose_positions(&self, t_seconds: f32) -> Result<Vec<[f32; 3]>, String> {
        if !t_seconds.is_finite()
            || self.clip_seconds <= 0.
            || self.key_times.len() < 2
            || self.key_times.len() != self.key_translations.len()
            || self.positions.len() != self.joints.len()
            || self.positions.len() != self.weights.len()
        {
            return Err("invalid rig or playback time".into());
        }
        let t = t_seconds.rem_euclid(self.clip_seconds);
        let end = self
            .key_times
            .partition_point(|v| *v <= t)
            .clamp(1, self.key_times.len() - 1);
        let start = end - 1;
        let a = (t - self.key_times[start]) / (self.key_times[end] - self.key_times[start]);
        let mut offset = [0.; 3];
        for (k, v) in offset.iter_mut().enumerate() {
            *v = self.key_translations[start][k]
                + a * (self.key_translations[end][k] - self.key_translations[start][k]);
        }
        let mut out = self.positions.clone();
        for (i, p) in out.iter_mut().enumerate() {
            let mut weight = 0.;
            for (&j, &w) in self.joints[i].iter().zip(&self.weights[i]) {
                match j {
                    0 => {}
                    1 => weight += w,
                    _ => return Err("invalid joint index".into()),
                }
            }
            for k in 0..3 {
                p[k] += offset[k] * weight;
            }
        }
        Ok(out)
    }
}
/// Compiled bytes for the original, reproducible demonstration; not a signing key.
pub fn bundled_art_bytes() -> &'static [u8] {
    SOURCE
}
pub fn original_art() -> Result<ArtPack, String> {
    decode_art(bundled_art_bytes())
}
/// Decode a local cooked payload. The caller independently pins its expected SHA-256.
/// This supported profile is small: indexed triangles, 2-joint translate animation,
/// labelled RHS -Z metres, discrete RGBA8 stack and named residency cells.
pub fn decode_art(bytes: &[u8]) -> Result<ArtPack, String> {
    if bytes.len() > 2 * 1024 * 1024 {
        return Err("cooked scene art exceeds 2 MiB".into());
    }
    let a: ArtPack = serde_json::from_slice(bytes).map_err(|e| format!("cooked scene art: {e}"))?;
    let l = &a.lamp;
    let s = &a.stack;
    let n = l.positions.len();
    let v_ok = |v: &f32| v.is_finite() && v.abs() <= 1000.;
    let color = |v: &f32| (0.0..=1.0).contains(v);
    if a.schema != 1
        || !(3..=8192).contains(&n)
        || l.normals.len() != n
        || l.joints.len() != n
        || l.weights.len() != n
        || !l.positions.iter().flatten().all(v_ok)
        || !l
            .normals
            .iter()
            .all(|v| (0.98..1.02).contains(&v.iter().map(|x| x * x).sum::<f32>()))
        || !l.inverse_bind_identity
        || l.joint_parents != [None, Some(0)]
        || l.joint_names.len() != 2
        || l.joint_names[0] == l.joint_names[1]
        || l.joint_names.iter().any(|v| v.is_empty() || v.len() > 96)
        || !(3..=131072).contains(&l.indices.len())
        || !l.indices.len().is_multiple_of(3)
        || l.indices.iter().any(|&i| i as usize >= n)
        || l.joints.iter().flatten().any(|&j| j > 1)
        || !l
            .weights
            .iter()
            .all(|w| w.iter().all(color) && (w.iter().sum::<f32>() - 1.).abs() < 1e-5)
        || l.clip_name.is_empty()
        || l.clip_name.len() > 96
        || !(0.001..=3600.).contains(&l.clip_seconds)
        || !(2..=2048).contains(&l.key_times.len())
        || l.key_times.len() != l.key_translations.len()
        || l.key_times.first() != Some(&0.)
        || l.key_times.last() != Some(&l.clip_seconds)
        || !l.key_times.windows(2).all(|v| v[0] < v[1])
        || !l.key_translations.iter().flatten().all(v_ok)
        || !l.albedo_linear.iter().all(color)
        || !color(&l.roughness)
        || !color(&l.metallic)
        || !(1..=32).contains(&s.layers.len())
        || !(1..=64).contains(&s.width)
        || !(1..=64).contains(&s.height)
        || !(0.0001..=100.).contains(&s.step_m)
        || !s.half_m.iter().all(|v| *v > 0. && v_ok(v))
        || !s.layers.iter().all(|z| {
            z.len() == (s.width * s.height) as usize && z.iter().all(|p| p[3] == 0 || p[3] == 255)
        })
    {
        return Err("unsupported cooked mesh/atlas".into());
    }
    let v = &a.valley;
    let nb = &a.neighborhood;
    let mut ids = std::collections::BTreeSet::new();
    let mut pois = std::collections::BTreeSet::new();
    let name = |x: &str| {
        !x.is_empty()
            && x.len() <= 96
            && x != "."
            && x != ".."
            && x.bytes()
                .all(|v| v.is_ascii_alphanumeric() || b".-_".contains(&v))
    };
    if v.schema != 1
        || v.id != "valley"
        || v.axis != "Y"
        || v.forward != "-Z"
        || v.units != "m"
        || !v_ok(&v.water_y)
        || nb.schema != 1
        || nb.axis != "Y"
        || nb.units != "m"
        || !nb.visible_only
        || nb.id != "neighborhood"
        || nb.resolve_by_area != "neighborhood"
        || nb.mechanics_source != "fixtures/gameplay/adventure/rooms.csv"
        || !nb.ambient_tint.iter().all(color)
        || nb.signs.len() > 128
        || nb.signs.iter().any(|s| s.is_empty() || s.len() > 128)
        || a.sources.is_empty()
        || a.sources.len() > 128
        || !a.sources.iter().all(|(k, v)| {
            name(k)
                && v.len() == 64
                && v.bytes()
                    .all(|x| x.is_ascii_digit() || matches!(x, b'a'..=b'f'))
        })
        || v.cells.is_empty()
        || v.cells.len() > 128
        || !v.cells.iter().all(|c| {
            name(&c.id)
                && ids.insert(c.id.as_str())
                && name(&c.poi.id)
                && pois.insert(c.poi.id.as_str())
                && c.half.iter().all(|v| *v > 0. && v_ok(v))
                && c.center.iter().all(v_ok)
                && c.poi.position.iter().all(v_ok)
                && (0..3).all(|i| (c.poi.position[i] - c.center[i]).abs() <= c.half[i])
                && !c.files.is_empty()
                && c.files.len() <= 128
                && c.files.iter().all(|f| a.sources.contains_key(f))
                && c.files
                    .iter()
                    .collect::<std::collections::BTreeSet<_>>()
                    .len()
                    == c.files.len()
        })
    {
        return Err("invalid spatial cell, basis or provenance".into());
    }
    l.pose_positions(0.)?;
    Ok(a)
}
#[test]
fn local_bounded_decode_and_negative() {
    assert!(decode_art(&vec![0; 2 * 1024 * 1024 + 1]).is_err());
    let mut j: serde_json::Value = serde_json::from_slice(bundled_art_bytes()).unwrap();
    for (ptr, value) in [
        ("/stack/width", serde_json::json!(4294967295u32)),
        ("/lamp/key_times/1", serde_json::json!(0.0)),
        ("/lamp/weights/0/0", serde_json::json!(0.33)),
        ("/stack/layers/0/0/3", serde_json::json!(128)),
        ("/valley/schema", serde_json::json!(2)),
        ("/neighborhood/axis", serde_json::json!("Z")),
        ("/neighborhood/visible_only", serde_json::json!(false)),
        ("/valley/cells/1/poi/position/2", serde_json::json!(190.0)),
        ("/valley/cells/0/files/0", serde_json::json!("absent.glb")),
    ] {
        let save = j.pointer(ptr).unwrap().clone();
        *j.pointer_mut(ptr).unwrap() = value;
        assert!(
            decode_art(&serde_json::to_vec(&j).unwrap()).is_err(),
            "{ptr}"
        );
        *j.pointer_mut(ptr).unwrap() = save;
    }
    // A completely empty slice is valid: sparse artwork must not invent visible texels.
    for pixel in j["stack"]["layers"][0].as_array_mut().unwrap() {
        pixel[3] = serde_json::json!(0);
    }
    assert!(decode_art(&serde_json::to_vec(&j).unwrap()).is_ok());
}
#[test]
fn actual_asset_values() {
    let a = original_art().unwrap();
    let l = &a.lamp;
    assert_eq!(
        (l.positions.len(), l.indices.len(), l.joint_names.len()),
        (24, 108, 2)
    );
    assert_eq!(l.clip_seconds, 1.);
    assert_eq!((l.roughness, l.metallic), (0.25, 0.12));
    let peak = l.pose_positions(0.5).unwrap();
    let rest = l.pose_positions(1.).unwrap();
    for (i, (p, b)) in peak.iter().zip(&rest).enumerate() {
        let y = if i < 12 { 0.0 } else { 0.19 };
        assert!((p[1] - b[1] - y).abs() < 1e-6);
        assert_eq!((p[0], p[2]), (b[0], b[2]));
    }
    assert!(rest[19][0] < 0. && rest[19][2] < 0.);
    assert_eq!(a.stack.layers.len(), 4);
    let counts: Vec<_> = a
        .stack
        .layers
        .iter()
        .map(|l| l.iter().filter(|v| v[3] == 255).count())
        .collect();
    assert!(counts.windows(2).all(|w| w[0] > w[1]));
    assert!(l.pose_positions(f32::NAN).is_err());
    assert_eq!(a.valley.cells.len(), 2);
}

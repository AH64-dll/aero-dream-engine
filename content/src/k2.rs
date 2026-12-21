//! Content-addressed, versioned K2 payloads, distinct from authors' files and mutable staged state.
use super::{problem, Manifest, Problem};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

const COOK_SCHEMA: &str = "aero-k2-object-v1";
pub fn sha256(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Object {
    pub id: String,
    pub digest: String,
    pub bytes: Vec<u8>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CookPlan {
    pub content_digest: String,
    pub objects: BTreeMap<String, Object>,
}
impl CookPlan {
    pub fn from_manifest(m: &Manifest) -> Result<Self, Problem> {
        let mut objects: BTreeMap<String, Object> = BTreeMap::new();
        for id in m.order()? {
            let r = m.get(&id).expect("validated key");
            let mut encoded = format!("{COOK_SCHEMA}\n{}\n", r.encode());
            for dep in &r.deps {
                encoded.push_str(&format!("{}\t{}\n", dep, objects[dep].digest));
            }
            let bytes = encoded.into_bytes();
            let digest = sha256(&bytes);
            objects.insert(id.clone(), Object { id, digest, bytes });
        }
        let mut bundle = String::from("aero-k2-manifest-v1\n");
        for (id, o) in &objects {
            bundle.push_str(&format!("{id}\t{}\n", o.digest));
        }
        Ok(Self {
            content_digest: sha256(bundle.as_bytes()),
            objects,
        })
    }
    pub fn verify(&self, m: &Manifest) -> Result<(), Problem> {
        let good = Self::from_manifest(m)?;
        if self != &good {
            return Err(problem(
                "invalid-artifact",
                0,
                "",
                "artifact",
                "scheme, index or payload differs from validated source",
            ));
        }
        Ok(())
    }
}

/// Explicit adapter: render consumers use full dimensions and 8-bit sRGB,
/// physics consumers use metres and half extents. Neither must silently infer units.
#[derive(Debug, Clone, PartialEq)]
pub struct BoxGeometry {
    pub id: String,
    pub transform_id: String,
    pub center: [f32; 3],
    pub half: [f32; 3],
    pub rotation_xyzw: [f32; 4],
}
impl BoxGeometry {
    pub fn full_size(&self) -> [f32; 3] {
        self.half.map(|h| h * 2.)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct Surface {
    pub id: String,
    pub albedo_linear: [f32; 3],
    pub albedo_srgb: [u8; 3],
    pub roughness: f32,
}
impl Manifest {
    pub fn box_geometry(&self, id: &str) -> Result<BoxGeometry, Problem> {
        use super::Kind;
        let b = self
            .get(id)
            .ok_or_else(|| problem("unknown-id", 0, id, "id", "not in manifest"))?;
        if !matches!(b.kind, Kind::Prop | Kind::Collider) {
            return Err(b.err("not-a-box", "kind", "expected prop or collider"));
        }
        let t = self.reference(b, "transform", Kind::Transform)?;
        Ok(BoxGeometry {
            id: id.into(),
            transform_id: t.id.clone(),
            center: t.vector("position")?,
            half: b.vector("half")?,
            rotation_xyzw: t.vector("rotation")?,
        })
    }
    pub fn surface(&self, id: &str) -> Result<Surface, Problem> {
        let m = self
            .get(id)
            .ok_or_else(|| problem("unknown-id", 0, id, "id", "not in manifest"))?;
        if m.kind != super::Kind::Material {
            return Err(m.err("not-a-material", "kind", "expected material"));
        }
        let rgb = m.vector::<3>("albedo")?;
        let conv = |l: f32| {
            let s = if l <= 0.0031308 {
                12.92 * l
            } else {
                1.055 * l.powf(1. / 2.4) - 0.055
            };
            (255. * s).round() as u8
        };
        Ok(Surface {
            id: id.into(),
            albedo_linear: rgb,
            albedo_srgb: rgb.map(conv),
            roughness: m.float("roughness")?,
        })
    }
}

//! B's held authoring changes on the original six-area game: code never enters simulation
//! state directly. The normal runtime gets a full validated profile or retains its old one.
use super::{k2::sha256, problem, Problem};
use serde::{Deserialize, Serialize};
pub const DECOR_SOURCE: &str = include_str!("../../fixtures/content/src/held-decor.json");
const ROOMS: &str = include_str!("../../fixtures/gameplay/adventure/rooms.csv");
pub const BASE: &str = include_str!("../../fixtures/content/src/scene-profile.json");
pub const LOCATOR: &str = "fixtures/content/src/scene-profile.json";
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    schema: u32,
    drain_target: String,
    use_radius_mm: i32,
    street_cutoff_m: f32,
    broken_chair: bool,
    #[serde(default = "default_chair_roughness")]
    chair_roughness: f32,
}
#[derive(Clone, Copy, Debug)]
pub struct Decor {
    pub id: &'static str,
    pub center: [f32; 3],
    pub size: [f32; 3],
    pub srgb: [u8; 3],
}
fn bad(code: &'static str, field: &str, detail: &str) -> Problem {
    let mut e = problem(code, 1, "adventure.scene-profile", field, detail);
    e.source = Some(LOCATOR.into());
    e
}
fn default_chair_roughness() -> f32 {
    0.25
}
impl Default for Profile {
    fn default() -> Self {
        Self::parse(BASE).expect("compiled scene profile invalid")
    }
}
impl Profile {
    pub fn parse(src: &str) -> Result<Self, Problem> {
        if src.len() > 4096 {
            return Err(bad("too-large", "profile", "4 KiB maximum"));
        }
        let p: Self = serde_json::from_str(src)
            .map_err(|e| bad("invalid-schema", "profile", &e.to_string()))?;
        p.check()?;
        Ok(p)
    }
    fn check(&self) -> Result<(), Problem> {
        if !(0.0..=1.0).contains(&self.chair_roughness) {
            return Err(bad("out-of-range", "chair_roughness", "finite [0,1]"));
        }
        if self.schema != 1 {
            return Err(bad("wrong-version", "schema", "expected schema 1"));
        }
        let known = ROOMS.lines().skip(1).any(|row| {
            let mut s = row.split(',');
            s.next() == Some("deep-end")
                && s.next() == Some(&self.drain_target)
                && s.next() == Some("portal")
        });
        if !known {
            return Err(bad(
                "missing-reference",
                "drain_target",
                &format!(
                    "unresolved deep-end portal '{}'; original profile retained",
                    self.drain_target
                ),
            ));
        }
        if !(100..=1400).contains(&self.use_radius_mm) {
            return Err(bad("out-of-range", "use_radius_mm", "[100,1400] mm"));
        }
        if !self.street_cutoff_m.is_finite() || !(0.25..=200.).contains(&self.street_cutoff_m) {
            return Err(bad(
                "out-of-range",
                "street_cutoff_m",
                "finite [0.25,200] metres",
            ));
        }
        Ok(())
    }
    pub fn stage(&self, edits: &[(&str, &str)]) -> Result<Self, Problem> {
        if edits.is_empty() || edits.len() > 5 {
            return Err(bad("batch-size", "edits", "expected 1..5 edits"));
        }
        let mut p = self.clone();
        let mut seen = std::collections::BTreeSet::new();
        for &(field, value) in edits {
            if !seen.insert(field) {
                return Err(bad("duplicate-edit", field, "changed twice"));
            }
            match field {
                "chair_roughness" => {
                    p.chair_roughness = value
                        .parse()
                        .map_err(|_| bad("invalid-number", field, "finite [0,1]"))?
                }
                "drain_target" => p.drain_target = value.into(),
                "use_radius_mm" => {
                    p.use_radius_mm = value
                        .parse()
                        .map_err(|_| bad("invalid-number", field, "integer mm"))?
                }
                "street_cutoff_m" => {
                    p.street_cutoff_m = value
                        .parse()
                        .map_err(|_| bad("invalid-number", field, "finite metres"))?
                }
                "broken_chair" => {
                    p.broken_chair = value
                        .parse()
                        .map_err(|_| bad("invalid-value", field, "true or false"))?
                }
                _ => return Err(bad("unknown-field", field, "not an authored profile field")),
            }
        }
        p.check()?;
        Ok(p)
    }
    pub fn digest(&self) -> String {
        sha256(serde_json::to_string(self).expect("validated").as_bytes())
    }
    pub fn chair_roughness(&self) -> f32 {
        self.chair_roughness
    }
    pub fn drain_target(&self) -> &str {
        &self.drain_target
    }
    pub fn use_radius_mm(&self) -> i32 {
        self.use_radius_mm
    }
    pub fn draws(&self, area: &str, id: &str, center: [f32; 3], eye: [f32; 3]) -> bool {
        area != "neighborhood"
            || id != "street-hours"
            || center
                .into_iter()
                .zip(eye)
                .map(|(v, e)| (v - e) * (v - e))
                .sum::<f32>()
                <= self.street_cutoff_m.powi(2)
    }
    pub fn decor(&self, area: &str) -> Vec<Decor> {
        let shared = held_decor();
        match area {
            "neighborhood" => shared.neighborhood.clone(),
            "broken-sky" => {
                let mut v = shared.broken_sky.clone();
                if self.broken_chair {
                    v.extend_from_slice(&shared.secondary_chair);
                }
                v
            }
            _ => vec![],
        }
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DecorSource {
    schema: u32,
    neighborhood: Vec<OwnedDecor>,
    broken_sky: Vec<OwnedDecor>,
    secondary_chair: Vec<OwnedDecor>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OwnedDecor {
    id: String,
    center: [f32; 3],
    size: [f32; 3],
    srgb: [u8; 3],
}
struct HeldDecor {
    neighborhood: Vec<Decor>,
    broken_sky: Vec<Decor>,
    secondary_chair: Vec<Decor>,
}
fn held_decor() -> &'static HeldDecor {
    static DECODED: std::sync::OnceLock<DecorSource> = std::sync::OnceLock::new();
    static AUTHORED: std::sync::OnceLock<HeldDecor> = std::sync::OnceLock::new();
    AUTHORED.get_or_init(|| {
        let src =
            DECODED.get_or_init(|| serde_json::from_str(DECOR_SOURCE).expect("authored decor"));
        assert_eq!(src.schema, 1);
        let mut ids = std::collections::BTreeSet::new();
        let mut convert = |pieces: &'static [OwnedDecor]| {
            pieces
                .iter()
                .map(|p| {
                    assert!(!p.id.is_empty() && ids.insert(p.id.as_str()));
                    assert!(p.center.iter().all(|x| x.is_finite() && x.abs() <= 30.));
                    assert!(p
                        .size
                        .iter()
                        .all(|x| x.is_finite() && (0.005..=8.).contains(x)));
                    Decor {
                        id: &p.id,
                        center: p.center,
                        size: p.size,
                        srgb: p.srgb,
                    }
                })
                .collect::<Vec<Decor>>()
        };
        HeldDecor {
            neighborhood: convert(&src.neighborhood),
            broken_sky: convert(&src.broken_sky),
            secondary_chair: convert(&src.secondary_chair),
        }
    })
}

#[test]
fn invalid_drain_atomic() {
    let p = Profile::default();
    let bad = p
        .stage(&[
            ("use_radius_mm", "800"),
            ("drain_target", "aero:missing:drain"),
        ])
        .unwrap_err();
    assert_eq!(bad.source.as_deref(), Some(LOCATOR));
    assert_eq!(bad.code, "missing-reference");
    assert_eq!(p.use_radius_mm(), 700);
    assert_eq!(p.decor("broken-sky").len(), 1);
    assert_eq!(
        p.stage(&[("broken_chair", "true")])
            .unwrap()
            .decor("broken-sky")
            .len(),
        7
    );
    let n = p.stage(&[("street_cutoff_m", "2")]).unwrap();
    assert!(!n.draws("neighborhood", "street-hours", [0., 1., -3.6], [0., 1., 0.]));
    assert!(p.draws("neighborhood", "street-hours", [0., 1., -3.6], [0., 1., 0.]));
}

#[test]
fn material_edit_typed_with_bounds() {
    let p = Profile::default();
    assert_eq!(p.chair_roughness(), 0.25);
    assert_eq!(
        p.stage(&[("chair_roughness", "0.65")])
            .unwrap()
            .chair_roughness(),
        0.65
    );
    for v in ["NaN", "1.001", "-1", "Infinity"] {
        assert!(p.stage(&[("chair_roughness", v)]).is_err());
    }
}

use crate::{Error, Rules, AUTHORED};
use aero_content::Manifest;
use serde::{Deserialize, Serialize};
const Q: i64 = 1_000_000;
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(deny_unknown_fields)]
pub(crate) struct PlanarBox {
    x: i32,
    z: i32,
    hx: i32,
    hz: i32,
    cos: i32,
    sin: i32,
}
impl PlanarBox {
    fn load(m: &Manifest, id: &str) -> Result<Self, Error> {
        let b = m.box_geometry(id).map_err(|_| Error::MissingCollision)?;
        let [qx, qy, qz, qw] = b.rotation_xyzw;
        if qx.abs() > 1e-6 || qz.abs() > 1e-6 {
            return Err(Error::UnsupportedLayout);
        }
        let mm = |n: f32| (n as f64 * 1000.).round() as i32;
        let s = Self {
            x: mm(b.center[0]),
            z: mm(b.center[2]),
            hx: mm(b.half[0]),
            hz: mm(b.half[2]),
            cos: ((1. - 2. * qy as f64 * qy as f64) * Q as f64).round() as i32,
            sin: ((2. * qy as f64 * qw as f64) * Q as f64).round() as i32,
        };
        if !s.valid() {
            return Err(Error::UnsupportedLayout);
        }
        Ok(s)
    }
    fn valid(&self) -> bool {
        (-11000..=11000).contains(&self.x)
            && (-11000..=11000).contains(&self.z)
            && (1..=11000).contains(&self.hx)
            && (1..=11000).contains(&self.hz)
            && (-1000001..=1000001).contains(&self.cos)
            && (-1000001..=1000001).contains(&self.sin)
            && ((self.cos as i64) * (self.cos as i64) + (self.sin as i64) * (self.sin as i64)
                - Q * Q)
                .abs()
                < 500_000_000
    }
    fn local(&self, x: i32, z: i32) -> (i64, i64) {
        let dx = x as i64 - self.x as i64;
        let dz = z as i64 - self.z as i64;
        (
            dx * self.cos as i64 - dz * self.sin as i64,
            dx * self.sin as i64 + dz * self.cos as i64,
        )
    }
    fn contains(&self, x: i32, z: i32, pad: i32) -> bool {
        let (u, v) = self.local(x, z);
        u.abs() <= (self.hx + pad) as i64 * Q && v.abs() <= (self.hz + pad) as i64 * Q
    }
    fn intersects(&self, p: (i32, i32), q: (i32, i32)) -> bool {
        // Segment vs oriented box, inclusive tangencies. SAT along each local axis
        // plus the segment normal. i128 avoids precision loss in edge tests.
        let (ax, az) = self.local(p.0, p.1);
        let (bx, bz) = self.local(q.0, q.1);
        let hx = self.hx as i64 * Q;
        let hz = self.hz as i64 * Q;
        if ax.min(bx) > hx || ax.max(bx) < -hx || az.min(bz) > hz || az.max(bz) < -hz {
            return false;
        }
        let dx = (bx - ax) as i128;
        let dz = (bz - az) as i128;
        (dz * (ax + bx) as i128 - dx * (az + bz) as i128).abs()
            <= 2 * (hx as i128 * dz.abs() + hz as i128 * dx.abs())
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(deny_unknown_fields)]
pub(crate) struct Layout {
    pillar: PlanarBox,
    door: PlanarBox,
    pub valve: [i32; 2],
    pub target: [i32; 2],
}
impl Layout {
    pub fn load(m: &Manifest) -> Result<Self, Error> {
        let getpos = |id: &str, action: &str| {
            let r = m.get(id).ok_or(Error::MissingCollision)?;
            if r.field("action").map_err(|_| Error::UnsupportedLayout)? != action {
                return Err(Error::UnsupportedLayout);
            }
            let b = PlanarBox::load(m, r.field("collider").map_err(|_| Error::MissingCollision)?)?;
            Ok([b.x, b.z])
        };
        let s = Self {
            pillar: PlanarBox::load(m, "lobby.pillar.collider")?,
            door: PlanarBox::load(m, "lobby.door.collider")?,
            valve: getpos("lobby.valve.trigger", "turn-valve")?,
            target: getpos("lobby.target.trigger", "hit-target")?,
        };
        if !s.valid() || s.blocked(0, 0, false) {
            return Err(Error::UnsupportedLayout);
        }
        Ok(s)
    }
    pub(crate) fn valid(&self) -> bool {
        self.pillar.valid()
            && self.door.valid()
            && [self.valve, self.target]
                .iter()
                .all(|p| (-4500..=4500).contains(&p[0]) && (-5300..=500).contains(&p[1]))
    }
    pub(crate) fn blocked(&self, x: i32, z: i32, opened: bool) -> bool {
        !(-4500..=4500).contains(&x)
            || !(-5300..=500).contains(&z)
            || self.pillar.contains(x, z, 150)
            || (!opened && self.door.contains(x, z, 150))
    }
    pub(crate) fn occluded(&self, from: (i32, i32), to: [i32; 2], opened: bool) -> bool {
        self.pillar.intersects(from, (to[0], to[1]))
            || !opened && self.door.intersects(from, (to[0], to[1]))
    }
}
pub(crate) fn load_rules(m: &Manifest) -> Result<Rules, Error> {
    let defaults = Rules::parse(1, AUTHORED).map_err(|_| Error::InvalidRules)?;
    let mut csv = String::from("clip,total,begin,end,chain,damage,hitstop\n");
    for (i, name) in ["ren.combo.a", "ren.combo.b", "ren.combo.c"]
        .iter()
        .enumerate()
    {
        let a = m.get(name).ok_or(Error::InvalidRules)?;
        let err = |_| Error::InvalidRules;
        let clip = a.field("clip").map_err(err)?;
        let total = m
            .get(clip)
            .ok_or(Error::InvalidRules)?
            .ticks("duration")
            .map_err(err)?;
        use std::fmt::Write;
        let _ = writeln!(
            csv,
            "{},{},{},{},{},{},{}",
            clip,
            total,
            a.ticks("start").map_err(err)?,
            a.ticks("end").map_err(err)?,
            a.field("chain").map_err(err)?,
            defaults.attacks[i].damage,
            defaults.attacks[i].hitstop
        );
    }
    Rules::parse(1, &csv).map_err(|_| Error::InvalidRules)
}

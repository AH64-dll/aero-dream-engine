//! Original rounded industrial profiles, unit bounding boxes; no imported meshes required.
use three_d::{self as t, InnerSpace};
fn done(
    positions: Vec<t::Vec3>,
    normals: Vec<t::Vec3>,
    uvs: Vec<t::Vec2>,
    indices: Vec<u32>,
) -> t::CpuMesh {
    t::CpuMesh {
        positions: t::Positions::F32(positions),
        normals: Some(normals),
        uvs: Some(uvs),
        indices: t::Indices::U32(indices),
        ..Default::default()
    }
}
pub fn ring() -> t::CpuMesh {
    let mut p = vec![];
    let mut n = vec![];
    let mut uv = vec![];
    let mut ix = vec![];
    for i in 0..=36 {
        for j in 0..=10 {
            let u = i as f32 / 36.;
            let v = j as f32 / 10.;
            let (a, b) = (u * std::f32::consts::TAU, v * std::f32::consts::TAU);
            let major = 0.79;
            let minor = 0.21;
            p.push(t::vec3(
                (major + minor * b.cos()) * a.cos(),
                (major + minor * b.cos()) * a.sin(),
                minor * b.sin(),
            ));
            n.push(t::vec3(b.cos() * a.cos(), b.cos() * a.sin(), b.sin()));
            uv.push(t::vec2(u, v));
            if i < 36 && j < 10 {
                let k = i * 11 + j;
                ix.extend([k, k + 11, k + 1, k + 11, k + 12, k + 1]);
            }
        }
    }
    done(p, n, uv, ix)
}
pub fn bevel() -> t::CpuMesh {
    let mut p = vec![];
    let mut n = vec![];
    let mut uv = vec![];
    let mut ix = vec![];
    let x = t::vec3(1., 0., 0.);
    let y = t::vec3(0., 1., 0.);
    let z = t::vec3(0., 0., 1.);
    let points: [f32; 8] = [-1., -0.96, -0.90, -0.82, 0.82, 0.90, 0.96, 1.];
    for (face, right, up) in [
        (z, x, y),
        (-z, -x, y),
        (x, -z, y),
        (-x, z, y),
        (y, x, -z),
        (-y, x, z),
    ] {
        let base = p.len() as u32;
        for (i, &a) in points.iter().enumerate() {
            for (j, &b) in points.iter().enumerate() {
                let v = face + right * a + up * b;
                let core = t::vec3(
                    v.x.clamp(-0.82, 0.82),
                    v.y.clamp(-0.82, 0.82),
                    v.z.clamp(-0.82, 0.82),
                );
                let normal = (v - core).normalize();
                p.push(core + normal * 0.18);
                n.push(normal);
                uv.push(t::vec2(a * 0.5 + 0.5, b * 0.5 + 0.5));
                if i < 7 && j < 7 {
                    let k = base + (i * 8 + j) as u32;
                    ix.extend([k, k + 8, k + 1, k + 8, k + 9, k + 1]);
                }
            }
        }
    }
    done(p, n, uv, ix)
}

/// Turn a bottom-to-top (height, radius) profile around its vertical axis.
/// Rings share normals along the silhouette. Duplicate the seam for UVs.
pub fn turned(profile: &[(f32, f32)]) -> t::CpuMesh {
    let (mut p, mut n, mut uv, mut ix) = (vec![], vec![], vec![], vec![]);
    let end = profile.len() - 1;
    for (i, &(height, radius)) in profile.iter().enumerate() {
        let prev = profile[i.saturating_sub(1)];
        let next = profile[(i + 1).min(end)];
        let (dy, dr) = (next.0 - prev.0, next.1 - prev.1);
        for j in 0..=32 {
            let u = j as f32 / 32.;
            let (sn, cs) = (u * std::f32::consts::TAU).sin_cos();
            p.push(t::vec3(radius * cs, height, radius * sn));
            n.push(t::vec3(dy * cs, -dr, dy * sn).normalize());
            uv.push(t::vec2(u, (height + 1.) * 0.5));
            if i < end && j < 32 {
                let k = (i * 33 + j) as u32;
                if radius > 0. {
                    ix.extend([k, k + 33, k + 1]);
                }
                if profile[i + 1].1 > 0. {
                    ix.extend([k + 1, k + 33, k + 34]);
                }
            }
        }
    }
    done(p, n, uv, ix)
}

pub fn crescent() -> t::CpuMesh {
    let (mut p, mut n, mut uv, mut ix) = (vec![], vec![], vec![], vec![]);
    for i in 0..=32 {
        let u = i as f32 / 32.;
        let a = (0.30 + 1.40 * u) * std::f32::consts::PI;
        let (sa, ca) = a.sin_cos();
        let radius = 0.018 + 0.30 * (u * std::f32::consts::PI).sin();
        let slope = 0.30 / 1.40 * (u * std::f32::consts::PI).cos();
        for j in 0..=12 {
            let v = j as f32 / 12.;
            let (sb, cb) = (v * std::f32::consts::TAU).sin_cos();
            let r = 0.68 + radius * cb;
            p.push(t::vec3(ca * r + 0.10, sa * r, radius * sb));
            n.push(t::vec3(ca * cb + sa * slope / r, sa * cb - ca * slope / r, sb).normalize());
            uv.push(t::vec2(u, v));
            if i < 32 && j < 12 {
                let k = i * 13 + j;
                ix.extend([k, k + 13, k + 1, k + 1, k + 13, k + 14]);
            }
        }
    }
    done(p, n, uv, ix)
}

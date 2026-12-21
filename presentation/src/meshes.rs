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

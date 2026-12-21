//! Art direction for original stand-alone chapters. Dressing stays outside the simulation and never writes a quest or hit.
use crate::*;
fn put(v: &mut SceneView, id: String, p: [f32; 3], s: [f32; 3], c: [u8; 3], m: Material) {
    v.shapes
        .push(Shape::cube(&format!("dress.{id}"), p, s, c, m));
}
fn orb(v: &mut SceneView, id: String, p: [f32; 3], s: [f32; 3], c: [u8; 3], m: Material) {
    let mut a = Shape::cube(&format!("dress.{id}"), p, s, c, m);
    a.mesh = MeshKind::Sphere;
    v.shapes.push(a)
}
fn lean(
    v: &mut SceneView,
    id: String,
    p: [f32; 3],
    s: [f32; 3],
    c: [u8; 3],
    rad: f32,
    m: Material,
) {
    let mut a = Shape::cube(&format!("dress.{id}"), p, s, c, m);
    a.rotation = [0., 0., (rad / 2.).sin(), (rad / 2.).cos()];
    v.shapes.push(a)
}
pub fn decorate_adventure(v: &mut SceneView, area: &str, reduced_motion: bool) {
    let t = if reduced_motion {
        0.
    } else {
        (v.tag.tick % 36000) as f32 / 60.
    };
    let cream = [229, 231, 204];
    let dark = [32, 59, 77];
    let mint = [128, 231, 198];
    let blue = [79, 169, 187];
    let amber = [249, 182, 97];
    let rose = [201, 119, 160];
    let plum = [88, 76, 123];
    // Appearance preserves exact authored world center, extent & shape for solid geometry.
    for s in &mut v.shapes {
        if s.id.contains("memory") || s.id.contains("beacon") || s.id.contains("heart") {
            s.mesh = MeshKind::Sphere;
            s.material = Material::Glow;
        }
        if s.id.contains("chair") || s.id.contains("desk") {
            s.roughness = Some(0.38);
        }
    }
    furnish(v);
    if area == "neighborhood" {
        face_television_to_seat(v);
    }
    match area {
        "deep-end" => {
            // Match D's actual swim lane x=2.6..3.8, z=-5.5..-1.1. Land is a contiguous pearl deck; eastern pool is open.
            put(
                v,
                "pier.land".into(),
                [-0.60, -0.12, -2.75],
                [6.4, 0.20, 6.5],
                [153, 196, 183],
                Material::Matte,
            );
            for (name, z, len) in [("front", -0.3, 1.6), ("rear", -5.75, 0.5)] {
                put(
                    v,
                    format!("pier.{name}"),
                    [3.2, -0.12, z],
                    [1.2, 0.20, len],
                    [153, 196, 183],
                    Material::Matte,
                );
            }
            put(
                v,
                "pool.base".into(),
                [3.2, -2.45, -3.3],
                [1.24, 0.1, 4.44],
                blue,
                Material::Tile,
            );
            for i in 0..5 {
                put(
                    v,
                    format!("pool.edge.{i}"),
                    [2.53, -0.008, -1.32 - i as f32 * 0.91],
                    [0.045, 0.025, 0.41],
                    mint,
                    Material::Glow,
                );
            }
            // T-shaped pearl jetty sits above the analytical ocean. Water, horizon and sun share a camera, not a billboard.
            put(
                v,
                "jetty.middle".into(),
                [0., -0.11, -2.7],
                [1.45, 0.20, 6.6],
                cream,
                Material::Matte,
            );
            put(
                v,
                "jetty.bridge".into(),
                [0., -0.11, -2.05],
                [5.7, 0.20, 1.1],
                cream,
                Material::Matte,
            );
            for i in 0..8 {
                let x = if i % 2 == 0 { -0.64 } else { 0.64 };
                let z = 0.0 - (i / 2) as f32 * 1.35;
                put(
                    v,
                    format!("jetty.tick.{i}"),
                    [x, 0.002, z],
                    [0.045, 0.013, 0.6],
                    blue,
                    Material::Glow,
                );
            }
            for i in 0..4 {
                let x = if i % 2 == 0 { -5.8 } else { 6.4 };
                let z = -4. - (i / 2) as f32 * 4.7;
                orb(
                    v,
                    format!("atoll.{i}"),
                    [x, -0.35, z],
                    [3.5, 0.77, 2.7],
                    [133, 195, 135],
                    Material::Matte,
                );
                let a = 0.45 * (i as f32 - 1.5);
                lean(
                    v,
                    format!("mast.{i}"),
                    [x, 1.08, z],
                    [0.16, 2.85, 0.16],
                    cream,
                    a,
                    Material::Metal,
                );
                orb(
                    v,
                    format!("buoy.{i}"),
                    [x - 1.30 * a.sin(), 2.42, z],
                    [0.59, 0.82, 0.59],
                    mint,
                    Material::Metal,
                );
            }
        }
        "dream-lab" => {
            put(
                v,
                "laboratory.floor".into(),
                [0., -0.08, -2.4],
                [9.5, 0.14, 8.2],
                [145, 134, 178],
                Material::Tile,
            );
            for i in 0..7 {
                let x = -4.2 + i as f32 * 1.4;
                let h = 2. + (i * 7 % 5) as f32 * 0.49;
                put(
                    v,
                    format!("tower.{i}"),
                    [x, h * 0.5, -7.4],
                    [0.37, h, 0.43],
                    if i % 3 == 0 { rose } else { cream },
                    Material::Matte,
                );
                orb(
                    v,
                    format!("lab.vapor.{i}"),
                    [x, h + 0.43 + 0.12 * (i as f32 + t * 0.4).sin(), -7.4],
                    [0.24, 0.24, 0.24],
                    mint,
                    Material::Glow,
                );
            }
            for (i, sg) in [-1., 1.].into_iter().enumerate() {
                lean(
                    v,
                    format!("arch.{i}"),
                    [sg * 1.08, 1.63, -5.45],
                    [0.18, 3.4, 0.28],
                    mint,
                    sg * 0.13,
                    Material::Glow,
                );
            }
        }
        "neighborhood" => {
            put(
                v,
                "street".into(),
                [0., -0.11, -2.8],
                [9.6, 0.2, 9.0],
                [125, 133, 151],
                Material::Matte,
            );
            for i in 0..5 {
                put(
                    v,
                    format!("tile.{i}"),
                    [0., 0.004, -0.2 - i as f32 * 1.35],
                    [0.07, 0.014, 0.61],
                    cream,
                    Material::Matte,
                );
            }
            for i in 0..6 {
                let sg = if i % 2 == 0 { -1. } else { 1. };
                let x = sg * (5.6 + (i % 3) as f32 * 0.17);
                let z = 1.3 - (i / 2) as f32 * 3.3;
                let h = 1.82 + (i % 3) as f32 * 0.35;
                put(
                    v,
                    format!("house.{i}"),
                    [x, h * 0.5, z],
                    [2.1, h, 2.25],
                    if i % 3 == 0 {
                        [183, 172, 142]
                    } else {
                        [163, 188, 168]
                    },
                    Material::Matte,
                );
                put(
                    v,
                    format!("eave.{i}"),
                    [x, h + 0.07, z],
                    [2.5, 0.18, 2.56],
                    plum,
                    Material::Matte,
                );
                for j in 0..2 {
                    put(
                        v,
                        format!("window.{i}.{j}"),
                        [x - sg * 1.059, h * 0.62, z + (0.56 - j as f32)],
                        [0.02, 0.57, 0.44],
                        amber,
                        Material::Glow,
                    );
                }
                put(
                    v,
                    format!("lamp.{i}"),
                    [sg * 3.55, 1.1, z],
                    [0.075, 2.2, 0.075],
                    dark,
                    Material::Metal,
                );
                orb(
                    v,
                    format!("lantern.{i}"),
                    [sg * 3.55, 2.34, z],
                    [0.36, 0.41, 0.36],
                    cream,
                    Material::Glow,
                );
            }
        }
        "lullaby" => {
            put(
                v,
                "music-box.floor".into(),
                [0., -0.09, -2.6],
                [9.4, 0.14, 8.2],
                [111, 96, 145],
                Material::Tile,
            );
            for i in 0..9 {
                let a = i as f32 * 0.69;
                let x = a.cos() * 4.4;
                let z = -3. + a.sin() * 4.;
                let y = 2.65 + 0.38 * (a + t * 0.38).sin();
                put(
                    v,
                    format!("string.{i}"),
                    [x, (y + 5.) * 0.5, z],
                    [0.018, 5. - y, 0.018],
                    cream,
                    Material::Matte,
                );
                orb(
                    v,
                    format!("note.{i}"),
                    [x, y, z],
                    [0.26, 0.34, 0.26],
                    if i % 2 == 0 { amber } else { mint },
                    Material::Metal,
                );
            }
            put(
                v,
                "toy-stage".into(),
                [0., 0.012, -2.4],
                [4.95, 0.026, 1.07],
                [163, 111, 136],
                Material::Matte,
            );
        }
        "arcade" => {
            put(
                v,
                "floor".into(),
                [0., -0.07, -2.5],
                [9.6, 0.12, 8.4],
                dark,
                Material::Tile,
            );
            for i in 0..6 {
                let z = 0.3 - i as f32 * 1.28;
                for (j, x) in [-4.45, 4.45].into_iter().enumerate() {
                    let c = if (i + j) % 3 == 0 {
                        mint
                    } else if (i + j) % 3 == 1 {
                        rose
                    } else {
                        amber
                    };
                    put(
                        v,
                        format!("arc.pier.{i}.{j}"),
                        [x, 1.35, z],
                        [0.13, 2.7, 0.21],
                        c,
                        Material::Glow,
                    );
                }
                put(
                    v,
                    format!("ceiling.{i}"),
                    [0., 2.8, z],
                    [8.9, 0.08, 0.08],
                    blue,
                    Material::Glow,
                );
            }
        }
        "broken-sky" => {
            put(
                v,
                "terrace".into(),
                [0., -0.12, -2.1],
                [6.9, 0.22, 8.8],
                cream,
                Material::Matte,
            );
            for i in 0..13 {
                let x = -10. + i as f32 * 1.62;
                let h = 0.8 + ((i * 37) % 9) as f32 * 0.33;
                let z = -7.8 - ((i * 13) % 5) as f32 * 0.8;
                lean(
                    v,
                    format!("slab.{i}"),
                    [x, h * 0.61, z],
                    [0.64, h, 0.76],
                    if i % 3 == 0 { plum } else { [95, 139, 155] },
                    ((i % 5) - 2) as f32 * 0.13,
                    Material::Matte,
                );
            }
            for i in 0..5 {
                let x = -3.37;
                let z = 1. - 1.4 * i as f32;
                put(
                    v,
                    format!("rail.{i}"),
                    [x, 0.34, z],
                    [0.07, 0.70, 0.07],
                    dark,
                    Material::Metal,
                );
            }
        }
        _ => {}
    }
}

// Rotate the entire display assembly around its authored location without moving its interaction anchor.
fn face_television_to_seat(v: &mut SceneView) {
    let Some(chair) = v
        .shapes
        .iter()
        .find(|s| s.id == "reading-seat")
        .map(|s| s.center)
    else {
        return;
    };
    let Some(center) = v
        .shapes
        .iter()
        .find(|s| s.id == "television")
        .map(|s| s.center)
    else {
        return;
    };
    let yaw = (chair[0] - center[0]).atan2(chair[2] - center[2]);
    let (si, co) = yaw.sin_cos();
    let (sy, cy) = (yaw / 2.).sin_cos();
    for s in &mut v.shapes {
        if s.id != "television" && !s.id.starts_with("finish.television.") {
            continue;
        }
        let (x, z) = (s.center[0] - center[0], s.center[2] - center[2]);
        s.center[0] = center[0] + co * x + si * z;
        s.center[2] = center[2] - si * x + co * z;
        let [qx, qy, qz, qw] = s.rotation;
        s.rotation = [
            cy * qx + sy * qz,
            cy * qy + sy * qw,
            cy * qz - sy * qx,
            cy * qw - sy * qy,
        ];
    }
}

// Style the actual authored objects, with mesh pieces parented to their physical bounds rather than to screen positions.
pub(crate) fn furnish(v: &mut SceneView) {
    let mut parts = Vec::new();
    for s in &mut v.shapes {
        let id = s.id.clone();
        let leaf = id.rsplit('.').next().unwrap_or(&id);
        let p = s.center;
        let sz = s.size;
        let base = s.color;
        let mut part = |suffix: &str,
                        rel: [f32; 3],
                        frac: [f32; 3],
                        rgb: [u8; 3],
                        mat: Material,
                        mesh: MeshKind| {
            let mut q = Shape::cube(
                &format!("finish.{id}.{suffix}"),
                [
                    p[0] + rel[0] * sz[0],
                    p[1] + rel[1] * sz[1],
                    p[2] + rel[2] * sz[2],
                ],
                [sz[0] * frac[0], sz[1] * frac[1], sz[2] * frac[2]],
                rgb,
                mat,
            );
            q.mesh = mesh;
            parts.push(q);
        };
        let ink = [67, 84, 106];
        let cream = [232, 226, 189];
        let ice = [130, 230, 222];
        if leaf.ends_with("valve") {
            s.mesh = MeshKind::Bevel;
            s.size = [sz[0] * 0.66, sz[1] * 0.74, sz[2] * 0.82];
            s.color = [96, 135, 142];
            part(
                "wheel",
                [0., 0.02, 0.48],
                [1., 1., 0.8],
                base,
                Material::Metal,
                MeshKind::Ring,
            );
            part(
                "axle",
                [0., 0.02, 0.43],
                [0.22, 0.22, 0.25],
                cream,
                Material::Metal,
                MeshKind::Sphere,
            );
            part(
                "spoke.x",
                [0., 0.02, 0.48],
                [0.72, 0.07, 0.04],
                base,
                Material::Matte,
                MeshKind::Box,
            );
            part(
                "spoke.y",
                [0., 0.02, 0.48],
                [0.07, 0.72, 0.04],
                base,
                Material::Matte,
                MeshKind::Box,
            );
            part(
                "stand",
                [0., -0.79, 0.],
                [0.34, 1., 0.34],
                ink,
                Material::Metal,
                MeshKind::Bevel,
            );
        } else if matches!(
            leaf,
            "horizon" | "lab-door" | "arcade-gate" | "drain" | "return"
        ) {
            s.mesh = MeshKind::Ring;
            s.material = Material::Metal;
            s.color = [117, 162, 165];
            part(
                "light",
                [0., 0., -0.12],
                [0.90, 0.90, 0.36],
                ice,
                Material::Glow,
                MeshKind::Ring,
            );
            part(
                "well",
                [0., 0., -0.32],
                [0.69, 0.70, 0.12],
                [84, 145, 166],
                Material::Metal,
                MeshKind::Sphere,
            );
        } else if leaf == "desk" || leaf == "reflecting-chair" || leaf == "sofa" {
            let seat = leaf != "desk";
            s.mesh = MeshKind::Bevel;
            s.size[1] = sz[1] * if seat { 0.28 } else { 0.16 };
            s.center[1] += sz[1] * if seat { -0.12 } else { 0.42 };
            for (j, (xx, zz)) in [(-0.39, -0.33), (0.39, -0.33), (-0.39, 0.33), (0.39, 0.33)]
                .into_iter()
                .enumerate()
            {
                part(
                    &format!("foot{j}"),
                    [xx, if seat { -0.35 } else { -0.04 }, zz],
                    [0.08, if seat { 0.31 } else { 0.86 }, 0.09],
                    ink,
                    Material::Metal,
                    MeshKind::Bevel,
                );
            }
            if seat {
                part(
                    "back",
                    [0., 0.17, -0.40],
                    [0.99, 0.69, 0.19],
                    base,
                    Material::Matte,
                    MeshKind::Bevel,
                );
            }
        } else if leaf == "television" {
            s.mesh = MeshKind::Bevel;
            s.color = ink;
            part(
                "glass",
                [-0.055, 0.03, 0.48],
                [0.77, 0.67, 0.19],
                ice,
                Material::Glow,
                MeshKind::Bevel,
            );
            // Program guide/scan marks on top of the curving CRT, modeled in the same local coordinates.
            // No jitter or flashing; readable as a display in both player and reduced-motion cameras.
            for (label, xx, yy, ww, hh, col) in [
                ("station", -0.13, 0.15, 0.29, 0.026, [47, 104, 108]),
                ("channel", 0.16, 0.15, 0.078, 0.064, [229, 202, 131]),
                ("signal", -0.052, -0.12, 0.52, 0.018, [57, 123, 126]),
                ("tuner", 0.068, -0.12, 0.026, 0.075, [238, 205, 136]),
            ] {
                part(
                    label,
                    [xx, yy, 0.586],
                    [ww, hh, 0.018],
                    col,
                    Material::Matte,
                    MeshKind::Bevel,
                );
            }
            for j in 0..2 {
                part(
                    &format!("knob{j}"),
                    [0.39, 0.18 - 0.23 * j as f32, 0.50],
                    [0.086, 0.11, 0.17],
                    cream,
                    Material::Metal,
                    MeshKind::Sphere,
                );
            }
        } else if leaf == "target" || leaf == "lullaby-heart" {
            s.mesh = MeshKind::Bevel;
            s.size[0] *= 0.86;
            s.size[2] *= 0.72;
            part(
                "plate",
                [0., 0.24, 0.39],
                [0.67, 0.24, 0.25],
                ink,
                Material::Matte,
                MeshKind::Bevel,
            );
            part(
                "ring",
                [0., 0.24, 0.52],
                [0.49, 0.18, 0.27],
                cream,
                Material::Metal,
                MeshKind::Ring,
            );
            part(
                "eye",
                [0., 0.24, 0.54],
                [0.17, 0.064, 0.12],
                base,
                Material::Glow,
                MeshKind::Sphere,
            );
        } else if leaf == "bell" {
            s.mesh = MeshKind::Bell;
            s.color = [241, 167, 65];
            s.size[1] *= 0.75;
            part(
                "clapper",
                [0., -0.41, 0.],
                [0.29, 0.26, 0.29],
                cream,
                Material::Metal,
                MeshKind::Sphere,
            );
            part(
                "handle",
                [0., 0.43, 0.],
                [0.27, 0.26, 0.31],
                ink,
                Material::Metal,
                MeshKind::Ring,
            );
        } else if leaf == "kite" {
            s.mesh = MeshKind::Bevel;
            s.color = [237, 94, 118];
            s.size = [sz[0] * 0.67, sz[1] * 0.67, sz[2] * 0.40];
            s.rotation = [
                0.,
                0.,
                (std::f32::consts::FRAC_PI_8).sin(),
                (std::f32::consts::FRAC_PI_8).cos(),
            ];
            part(
                "spar",
                [0., 0., 0.23],
                [0.055, 0.92, 0.07],
                cream,
                Material::Matte,
                MeshKind::Bevel,
            );
            part(
                "crossbar",
                [0., 0., 0.24],
                [0.92, 0.05, 0.07],
                cream,
                Material::Matte,
                MeshKind::Bevel,
            );
            part(
                "tail",
                [0., -0.55, 0.],
                [0.18, 0.11, 0.1],
                ice,
                Material::Glow,
                MeshKind::Bevel,
            );
        } else if leaf == "top" {
            s.mesh = MeshKind::Spindle;
            s.color = [71, 192, 183];
            s.size[1] *= 0.74;
            part(
                "peg",
                [0., 0.43, 0.],
                [0.15, 0.25, 0.15],
                ink,
                Material::Metal,
                MeshKind::Bevel,
            );
            part(
                "band",
                [0., 0.08, 0.],
                [1.02, 0.1, 1.02],
                cream,
                Material::Glow,
                MeshKind::Sphere,
            );
        } else if leaf == "moon" {
            s.mesh = MeshKind::Crescent;
            s.color = [255, 219, 123];
            s.material = Material::Glow;
            part(
                "star",
                [0.17, 0.05, 0.],
                [0.19, 0.19, 0.19],
                ice,
                Material::Glow,
                MeshKind::Sphere,
            );
        } else if leaf == "doll" {
            s.mesh = MeshKind::Sphere;
            s.size = [sz[0] * 0.78, sz[1] * 0.61, sz[2] * 0.75];
            s.center[1] -= sz[1] * 0.18;
            s.color = [168, 115, 207];
            part(
                "head",
                [0., 0.27, 0.],
                [0.75, 0.43, 0.75],
                cream,
                Material::Matte,
                MeshKind::Sphere,
            );
            for (name, d) in [("left", -1.), ("right", 1.)] {
                part(
                    name,
                    [d * 0.14, 0.28, 0.35],
                    [0.10, 0.07, 0.09],
                    ink,
                    Material::Matte,
                    MeshKind::Sphere,
                );
                part(
                    &format!("arm-{name}"),
                    [d * 0.42, 0., 0.],
                    [0.22, 0.16, 0.23],
                    cream,
                    Material::Matte,
                    MeshKind::Sphere,
                );
            }
        } else if leaf.ends_with("memory") || matches!(leaf, "green" | "blue" | "apricot") {
            s.mesh = MeshKind::Sphere;
            part(
                "collar",
                [0., -0.30, 0.],
                [0.95, 0.10, 0.91],
                cream,
                Material::Metal,
                MeshKind::Bevel,
            );
        } else {
            s.mesh = MeshKind::Bevel;
        }
    }
    v.shapes.extend(parts);
}

/// World-space Dream Lab motes. Their lifetime/seed are pinned in the authoritative D snapshot.
pub fn add_scatter(v: &mut SceneView, age: Option<u16>, duration: u16, seed: u32) {
    add_scatter_with_motion(v, age, duration, seed, false);
}

/// Keep the authored burst visible in accessibility mode without moving its 25 particles.
pub fn add_scatter_with_motion(
    v: &mut SceneView,
    age: Option<u16>,
    duration: u16,
    seed: u32,
    reduced: bool,
) {
    let Some(age) = age else { return };
    if duration == 0 || age >= duration {
        return;
    }
    let t = if reduced {
        0.25
    } else {
        f32::from(age) / f32::from(duration)
    };
    let lift = (std::f32::consts::PI * t).sin();
    let mut x = seed;
    let mut next = || {
        x = x.wrapping_mul(1664525).wrapping_add(1013904223);
        ((x >> 8) as f32 / 16_777_216.) * 2. - 1.
    };
    for i in 0..25 {
        let a = next();
        let b = next();
        let c = next();
        let p = [
            a * 0.28 + lift * a * (0.72 + t),
            0.68 + b * 0.2 + lift * (0.43 + b * 0.49),
            -2.2 + c * 0.24 + lift * c * 0.77,
        ];
        let s = 0.036 + 0.048 * (0.5 + 0.5 * b);
        orb(
            v,
            format!("matter.{i}"),
            p,
            [s, s * 0.76, s],
            if i % 3 == 0 {
                [243, 160, 187]
            } else {
                [140, 235, 217]
            },
            if i % 3 == 0 {
                Material::Metal
            } else {
                Material::Glow
            },
        );
    }
}

/// Apply a linear PBR material parameter to the authored chair and its original mesh children.
pub fn apply_chair_roughness(v: &mut SceneView, value: f32) -> Result<(), String> {
    if !value.is_finite() || !(0.0..=1.).contains(&value) {
        return Err("invalid chair roughness".into());
    }
    for sh in &mut v.shapes {
        if sh.id == "reflecting-chair" || sh.id.starts_with("finish.reflecting-chair.") {
            sh.material = Material::Metal;
            sh.roughness = Some(value);
        }
    }
    Ok(())
}

/// Read-only room feedback: original first-person mesh rig, pre-flip gather and end-state color seal.
/// Projection derives only from the actual player camera. No gameplay hit boxes or damage originate here.
pub fn adventure_feedback(
    v: &mut SceneView,
    area: &str,
    ren: bool,
    swing_age: Option<u16>,
    gather_remaining: Option<u16>,
    reward: bool,
    reduced: bool,
) {
    if area == "lullaby" && ren {
        // Relative basis computed from the actual camera's horizontal direction; true Z occlusion.
        let eye = v.camera.eye;
        let dx = v.camera.target[0] - eye[0];
        let dz = v.camera.target[2] - eye[2];
        let l = (dx * dx + dz * dz).sqrt().max(0.001);
        let f = [dx / l, dz / l];
        let r = [-f[1], f[0]];
        let motion = swing_age.map_or(0., |a| {
            if a < 5 {
                -0.15 * (a as f32 / 5.)
            } else if a < 10 {
                0.85 * ((a - 5) as f32 / 5.)
            } else {
                0.85 * (1. - ((a - 10) as f32 / 15.).min(1.))
            }
        });
        let motion = if reduced { motion * 0.24 } else { motion };
        let x = 0.33 - motion * 0.46;
        let yaw = (-f[0]).atan2(-f[1]);
        let mut part = |id: &str,
                        u: f32,
                        y: f32,
                        z: f32,
                        size: [f32; 3],
                        roll: f32,
                        c: [u8; 3],
                        mat: Material| {
            let p = [
                eye[0] + r[0] * u + f[0] * z,
                eye[1] + y,
                eye[2] + r[1] * u + f[1] * z,
            ];
            let mut s = Shape::cube(&format!("rig.ren.{id}"), p, size, c, mat);
            s.mesh = MeshKind::Bevel;
            let (sy, cy) = (yaw / 2.).sin_cos();
            let (sz, cz) = (roll / 2.).sin_cos();
            s.rotation = [sy * sz, sy * cz, cy * sz, cy * cz];
            v.shapes.push(s)
        };
        let angle = -0.38 + motion * 0.99;
        part(
            "cuff",
            x,
            -0.33,
            0.51,
            [0.12, 0.12, 0.2],
            0.11,
            [81, 99, 137],
            Material::Matte,
        );
        part(
            "glove",
            x,
            -0.26,
            0.64,
            [0.115, 0.12, 0.12],
            angle,
            [140, 187, 178],
            Material::Matte,
        );
        part(
            "guard",
            x,
            -0.213,
            0.68,
            [0.24, 0.028, 0.070],
            angle,
            [226, 187, 116],
            Material::Metal,
        );
        part(
            "blade",
            x - 0.18 * angle.sin(),
            -0.21 + 0.18 * angle.cos(),
            0.68,
            [0.043, 0.37, 0.034],
            angle,
            [124, 229, 225],
            Material::Metal,
        );
    }
    if area == "dream-lab" {
        if let Some(n) = gather_remaining {
            let t = if reduced {
                0.4
            } else {
                (f32::from(n) / 35.).min(1.)
            };
            for i in 0..16 {
                let theta = std::f32::consts::TAU * i as f32 / 16. + t;
                orb(
                    v,
                    format!("gather.{i}"),
                    [
                        2. + t * theta.cos() * 0.64,
                        1.02 + t * theta.sin() * 0.56,
                        -2.56 + t * (theta * 2.).sin() * 0.15,
                    ],
                    [0.06; 3],
                    [176, 240, 233],
                    Material::Glow,
                )
            }
        }
    }
    if area == "broken-sky" && reward {
        // Lime/coral horizon prisms mark the earned completion without flicker or fullscreen corruption.
        for i in 0..7 {
            lean(
                v,
                format!("reward.{i}"),
                [
                    -2.1 + i as f32 * 0.70,
                    1.9 + (i as f32 * 1.5).sin() * 0.25,
                    -5.75,
                ],
                [0.035, 0.62, 0.04],
                if i % 2 == 0 {
                    [235, 198, 155]
                } else {
                    [166, 220, 193]
                },
                -0.3 + i as f32 * 0.09,
                Material::Glow,
            );
        }
    }
}

/// Stage 2 room-specific visual indicators derived strictly from read-only state.
/// Never alters physics, collision, or quest progress.
pub fn decorate_room_state(v: &mut SceneView, area: &str, state: &RoomVisualState, reduced: bool) {
    let mint = [132, 248, 212];
    let dim = [78, 72, 108];
    let amber = [249, 182, 97];
    let coral = [246, 134, 84];
    let cream = [232, 226, 189];
    let flash = if reduced {
        0.45
    } else {
        f32::from(state.flash_intensity.min(100)) / 100.
    };
    let pulse = if reduced {
        0.
    } else {
        ((v.tag.tick % 60) as f32 / 60. * std::f32::consts::TAU).sin()
    };
    match area {
        "deep-end" => {
            // Progressive jetty flow beacons guide back toward the drain as valves turn.
            for i in 0..3u8 {
                let lit = state.valves_turned > i;
                let z = -1.6 - f32::from(i) * 1.45;
                for x in [-0.72, 0.72] {
                    orb(
                        v,
                        format!("flow.{i}.{}", if x < 0. { "l" } else { "r" }),
                        [x, 0.09, z],
                        [0.10, 0.07, 0.10],
                        if lit { mint } else { [70, 118, 126] },
                        if lit { Material::Glow } else { Material::Matte },
                    );
                }
            }
            if state.valves_turned >= 3 {
                let mut ring = Shape::cube(
                    "drain.ready",
                    [0., 1.1, -5.32],
                    [1.62, 1.62, 0.09],
                    mint,
                    Material::Glow,
                );
                ring.mesh = MeshKind::Ring;
                v.shapes.push(ring);
            }
        }
        "dream-lab" => {
            if state.desk_scattered {
                let mut zone = Shape::cube(
                    "desk.footprint",
                    [0., 0.035, -2.2],
                    [1.45, 1.05, 0.05],
                    [110, 232, 224],
                    Material::Glow,
                );
                zone.mesh = MeshKind::Ring;
                let c = std::f32::consts::FRAC_1_SQRT_2;
                zone.rotation = [c, 0., 0., c];
                v.shapes.push(zone);
            }
            if state.flip_pending {
                let shade = if flash > 0.25 { amber } else { [170, 148, 118] };
                let lift = 1.65 + pulse * 0.14 * flash;
                for (i, (x, z)) in [(-2.6, -1.8), (2.6, -1.8), (-2.6, -4.2), (2.6, -4.2)]
                    .into_iter()
                    .enumerate()
                {
                    lean(
                        v,
                        format!("grav.warn.{i}"),
                        [x, lift, z],
                        [0.22, 0.56, 0.08],
                        shade,
                        if i % 2 == 0 { 0.42 } else { -0.42 },
                        Material::Glow,
                    );
                }
            }
        }
        "neighborhood" => {
            // Street landmarks: benches and porch posts outside solid paths.
            for (i, x) in [-3.4, 3.4].into_iter().enumerate() {
                put(
                    v,
                    format!("bench.{i}"),
                    [x, 0.26, -2.65],
                    [0.34, 0.10, 0.92],
                    [118, 92, 74],
                    Material::Matte,
                );
                put(
                    v,
                    format!("bench.leg.{i}"),
                    [x, 0.12, -2.65],
                    [0.26, 0.22, 0.72],
                    [62, 76, 88],
                    Material::Metal,
                );
            }
            // Six-memory lantern pips mounted on a dark overhead rail near the street horizon.
            put(
                v,
                "mem.rail".into(),
                [0., 2.75, -5.6],
                [2.8, 0.035, 0.035],
                [52, 62, 78],
                Material::Metal,
            );
            for i in 0..6u8 {
                let collected = state.memories_collected > i;
                orb(
                    v,
                    format!("mem.pip.{i}"),
                    [-1.25 + f32::from(i) * 0.50, 2.75, -5.6],
                    [0.11, 0.11, 0.11],
                    if collected { amber } else { dim },
                    if collected {
                        Material::Glow
                    } else {
                        Material::Matte
                    },
                );
            }
        }
        "lullaby" => {
            // Five-toy regather/opening progress beads along the front edge of the stage.
            for i in 0..5u8 {
                let tuned = state.toy_mask & (1 << i) != 0;
                let x = -1.6 + f32::from(i) * 0.8;
                orb(
                    v,
                    format!("stage.pip.{i}"),
                    [x, 0.06, -1.86],
                    [0.12, 0.08, 0.12],
                    if tuned { mint } else { dim },
                    if tuned {
                        Material::Glow
                    } else {
                        Material::Matte
                    },
                );
            }
        }
        "arcade" => {
            let colors = [[44, 202, 106], [71, 152, 255], [255, 158, 79]];
            put(
                v,
                "arcade.pip.bar".into(),
                [0., 2.45, -5.0],
                [2.1, 0.035, 0.035],
                [58, 72, 92],
                Material::Metal,
            );
            for i in 0..3u8 {
                let lit = state.arcade_progress > i;
                orb(
                    v,
                    format!("arcade.pip.{i}"),
                    [-0.8 + f32::from(i) * 0.8, 2.45, -5.0],
                    [0.15, 0.15, 0.15],
                    if lit { colors[i as usize] } else { dim },
                    if lit { Material::Glow } else { Material::Matte },
                );
            }
            if state.stamp_earned {
                let mut ring = Shape::cube(
                    "return.ready",
                    [1.5, 0.95, -5.0],
                    [1.48, 2.02, 0.10],
                    mint,
                    Material::Glow,
                );
                ring.mesh = MeshKind::Ring;
                v.shapes.push(ring);
            }
        }
        "broken-sky" => {
            if state.stamp_earned {
                let mut halo = Shape::cube(
                    "dress.horizon.halo",
                    [0., 1.2, -5.42],
                    [1.72, 2.38, 0.08],
                    if flash > 0.3 { cream } else { coral },
                    Material::Glow,
                );
                halo.mesh = MeshKind::Ring;
                v.shapes.push(halo);
            }
        }
        _ => {}
    }
}

/// First-person rig for Scientist (tuning fork) and Ren (sword with hitstop),
/// projected strictly from the active camera basis.
pub fn adventure_feedback_ex(
    v: &mut SceneView,
    area: &str,
    ren: bool,
    phase: (Option<u16>, Option<u16>, bool),
    reduced: bool,
    state: &RoomVisualState,
) {
    let (swing_age, gather_remaining, reward) = phase;
    let effective_swing = if state.hitstop_active {
        Some(7)
    } else {
        swing_age
    };
    adventure_feedback(
        v,
        area,
        ren,
        effective_swing,
        gather_remaining,
        reward,
        reduced,
    );
    if !ren
        && matches!(
            area,
            "deep-end" | "dream-lab" | "neighborhood" | "lullaby" | "arcade"
        )
    {
        let eye = v.camera.eye;
        let dx = v.camera.target[0] - eye[0];
        let dz = v.camera.target[2] - eye[2];
        let l = (dx * dx + dz * dz).sqrt().max(0.001);
        let f = [dx / l, dz / l];
        let r = [-f[1], f[0]];
        let bob = if reduced {
            0.
        } else {
            state.stride_phase.sin() * 0.018
        };
        let tune_pulse = if reduced {
            0.
        } else {
            state
                .tune_age
                .map_or(0., |a| ((12u16.saturating_sub(a)) as f32 / 12.) * 0.07)
        };
        let yaw = (-f[0]).atan2(-f[1]);
        let (sy, cy) = (yaw / 2.).sin_cos();
        let mut fork =
            |id: &str, u: f32, y: f32, z: f32, size: [f32; 3], c: [u8; 3], mat: Material| {
                let p = [
                    eye[0] + r[0] * u + f[0] * z,
                    eye[1] + y + bob + tune_pulse * 0.5,
                    eye[2] + r[1] * u + f[1] * z,
                ];
                let mut s = Shape::cube(&format!("rig.sci.{id}"), p, size, c, mat);
                s.mesh = MeshKind::Bevel;
                s.rotation = [0., sy, 0., cy];
                v.shapes.push(s);
            };
        let glow = if state.tune_age.is_some() {
            [144, 255, 224]
        } else {
            [128, 206, 228]
        };
        fork(
            "stem",
            0.46,
            -0.38,
            0.54 + tune_pulse,
            [0.032, 0.16, 0.032],
            [86, 108, 128],
            Material::Metal,
        );
        fork(
            "base",
            0.46,
            -0.29,
            0.54 + tune_pulse,
            [0.11, 0.028, 0.032],
            [224, 190, 120],
            Material::Metal,
        );
        fork(
            "tine-l",
            0.42,
            -0.21,
            0.54 + tune_pulse,
            [0.022, 0.15, 0.022],
            glow,
            Material::Glow,
        );
        fork(
            "tine-r",
            0.50,
            -0.21,
            0.54 + tune_pulse,
            [0.022, 0.15, 0.022],
            glow,
            Material::Glow,
        );
    }
}

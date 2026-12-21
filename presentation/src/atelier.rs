//! Original 'Tide Archive' lobby dressing. Read-only decorations never provide collision or quest triggers.
//! Public-domain geometric primitives and our own authored palette; no source-game art is used.
use crate::*;
fn add(v: &mut SceneView, id: &str, p: [f32; 3], size: [f32; 3], c: [u8; 3], m: Material) {
    v.shapes.push(Shape::cube(id, p, size, c, m));
}
pub fn decorate_lobby(v: &mut SceneView, valve_open: bool, hp: u8, reduced_motion: bool) {
    crate::chapters::furnish(v);
    let sea = [57, 146, 158];
    let shell = [191, 218, 208];
    let ivory = [237, 235, 191];
    let coral = [238, 108, 67];
    let mint = [111, 237, 185];
    let dark = [34, 69, 91];
    add(
        v,
        "archive.floor",
        [0., -0.19, -2.4],
        [9.6, 0.16, 6.9],
        sea,
        Material::Tile,
    );
    add(
        v,
        "archive.wall.left",
        [-4.82, 1.5, -2.4],
        [0.26, 3., 6.8],
        shell,
        Material::Matte,
    );
    add(
        v,
        "archive.wall.right",
        [4.82, 1.5, -2.4],
        [0.26, 3., 6.8],
        shell,
        Material::Matte,
    );
    add(
        v,
        "archive.wall.back",
        [0., 1.55, -5.77],
        [9.8, 3.1, 0.16],
        dark,
        Material::Matte,
    );
    add(
        v,
        "archive.sill",
        [0., 0.53, -5.63],
        [9.6, 0.13, 0.18],
        ivory,
        Material::Matte,
    );
    for i in 0..7 {
        let x = -3.96 + i as f32 * 1.32;
        add(
            v,
            &format!("archive.lintel.{i}"),
            [x, 2.61, -5.51],
            [1.10, 0.10, 0.24],
            mint,
            Material::Glow,
        );
        add(
            v,
            &format!("archive.column.{i}"),
            [x - 0.61, 1.65, -5.49],
            [0.09, 1.96, 0.18],
            shell,
            Material::Matte,
        );
    }
    for i in 0..4 {
        let z = -0.8 - i as f32 * 1.2;
        add(
            v,
            &format!("archive.waymark.{i}"),
            [1.42, 0.018, z],
            [0.045, 0.018, 0.62],
            if valve_open { ivory } else { mint },
            Material::Glow,
        );
    }
    // A runner and a triplet of overhead ribs frame the obstructed opening; no labels disclose hidden route state.
    for i in 0..3 {
        let z = -1. - 1.8 * i as f32;
        add(
            v,
            &format!("archive.rib.{i}"),
            [0., 3.02, z],
            [9.7, 0.12, 0.14],
            shell,
            Material::Matte,
        );
    }
    // World-space enamel chevrons: when ordinary movement hits the pier, its face still shows a readable exit.
    if let Some(p) = v
        .shapes
        .iter()
        .find(|s| s.id == "lobby.pillar")
        .map(|s| s.center)
    {
        for (i, x) in [-0.15, 0.06].into_iter().enumerate() {
            for (j, a) in [-0.55_f32, 0.55_f32].into_iter().enumerate() {
                let y = if j == 0 { 0.648 } else { 0.548 };
                let mut line = Shape::cube(
                    &format!("archive.direction.{i}.{j}"),
                    [p[0] + x, p[1] + y, p[2] + 0.257],
                    [0.216, 0.040, 0.009],
                    dark,
                    Material::Matte,
                );
                line.rotation = [0., 0., (a * 0.5).sin(), (a * 0.5).cos()];
                v.shapes.push(line);
            }
        }
    }
    // Dress the actual supplied valve and target, so moving a K2 transform moves its visual descendants.
    if let Some(p) = v
        .shapes
        .iter()
        .find(|s| s.id == "lobby.valve")
        .map(|s| s.center)
    {
        let theta = if valve_open { 0.78 } else { 0. };
        let cc = if valve_open { mint } else { coral };
        for (i, a) in [theta, theta + std::f32::consts::FRAC_PI_2]
            .into_iter()
            .enumerate()
        {
            let mut s = Shape::cube(
                &format!("archive.handwheel.{i}"),
                [p[0], p[1], p[2] + 0.18],
                [0.60, 0.058, 0.05],
                cc,
                Material::Metal,
            );
            s.rotation = [0., 0., (a * 0.5).sin(), (a * 0.5).cos()];
            v.shapes.push(s);
        }
        add(
            v,
            "archive.plinth",
            [p[0], 0.42, p[2]],
            [0.16, 0.76, 0.18],
            shell,
            Material::Metal,
        );
    }
    if let Some(p) = v
        .shapes
        .iter()
        .find(|s| s.id == "lobby.target")
        .map(|s| s.center)
    {
        let phase = if reduced_motion {
            0.
        } else {
            ((v.tag.tick % 180) as f32 * std::f32::consts::TAU / 180.).sin() * 0.045
        };
        let mut s = Shape::cube(
            "archive.target.core",
            [p[0], p[1] + 0.49 + phase, p[2] + 0.34],
            [0.29; 3],
            if hp > 0 { ivory } else { mint },
            Material::Glow,
        );
        s.mesh = MeshKind::Sphere;
        v.shapes.push(s);
    }
}

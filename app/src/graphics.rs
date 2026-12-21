use aero_content::{Kind, Manifest, Record};
use aero_presentation::*;
use aero_simulation::View;
pub fn view(m: &Manifest, st: &View, frame: u64, content: &str) -> Result<SceneView, String> {
    let need = |key: &str| m.get(key).ok_or_else(|| format!("missing K2 record {key}"));
    let field = |r: &Record, k: &str| r.field(k).map(str::to_string).map_err(|e| e.to_string());
    let mut shapes = vec![];
    for r in m.records().filter(|r| r.kind == Kind::Prop) {
        let g = m.box_geometry(&r.id).map_err(|e| e.to_string())?;
        let mat = m
            .surface(&field(r, "material")?)
            .map_err(|e| e.to_string())?;
        let mut col = mat.albedo_srgb;
        if r.id == "lobby.valve" && st.valve {
            col = [79, 240, 160]
        }
        if r.id == "lobby.target" && st.target_hp < 30 {
            col = [205, 50, 94]
        }
        let mut shape = Shape::cube(
            &r.id,
            g.center,
            g.full_size(),
            col,
            if r.id.contains("valve") {
                Material::Metal
            } else {
                Material::Matte
            },
        );
        shape.rotation = g.rotation_xyzw;
        shape.roughness = Some(mat.roughness);
        shapes.push(shape)
    }
    let dirs = [[0., -1.], [1., 0.], [0., 1.], [-1., 0.]];
    let [dx, dz] = dirs[st.facing as usize];
    let cam = need("lobby.camera")?;
    let h = need(&field(cam, "transform")?)?
        .vector::<3>("position")
        .map_err(|e| e.to_string())?[1];
    let x = st.x_mm as f32 / 1000.;
    let z = st.z_mm as f32 / 1000.;
    let eye = [x, h, z];
    let mut tag = example_tag();
    tag.tick = st.tick;
    tag.frame = frame;
    tag.build = crate::binary_identity().into();
    tag.session = crate::session_identity().into();
    tag.shader = env!("AERO_PRESENTATION").into();
    tag.content = content.into();
    tag.rule = crate::rules_identity(m, st.revision);
    tag.generation = u64::from(st.revision);
    let fov = cam.float("fov").map_err(|e| e.to_string())?;
    let valve = m
        .box_geometry("lobby.valve.collider")
        .map_err(|e| e.to_string())?;
    let near_valve = (x - valve.center[0]).powi(2) + (z - valve.center[2]).powi(2) <= 0.6 * 0.6;
    let mut result = SceneView {
        tag,
        camera: PlayerCamera {
            eye,
            target: [x + dx, h - 0.08, z + dz],
            fov_deg: fov,
            up: [0., 1., 0.],
        },
        sky: [0.13, 0.36, 0.57],
        shapes,
        prompt: Some(
            if !st.valve {
                if near_valve {
                    "F: TURN VALVE"
                } else {
                    "Find the coral valve"
                }
            } else if st.target_hp == 30 {
                "Valve open | Aim at target | J: strike"
            } else {
                "Calibration complete | ESC: leave"
            }
            .into(),
        ),
    };
    aero_presentation::decorate_lobby(&mut result, st.valve, st.target_hp, false);
    Ok(result)
}

//! Camera-oriented procedural atmosphere. Optional, authored for the original chapter fixtures.
use super::{vec, PlayerCamera};
use three_d::{
    self as td,
    context::{self as g, HasContext},
    InnerSpace,
};
pub(super) struct Sky {
    ctx: td::Context,
    program: g::Program,
    vao: Option<g::VertexArray>,
}
impl Sky {
    pub fn new(ctx: &td::Context) -> Result<Self, String> {
        unsafe {
            let program = ctx.create_program()?;
            let mut r = Self {
                ctx: ctx.clone(),
                program,
                vao: None,
            };
            for (stage, src) in [
                (
                    g::VERTEX_SHADER,
                    include_str!("../../shaders/fog-present.vert"),
                ),
                (
                    g::FRAGMENT_SHADER,
                    include_str!("../../shaders/archive-sky.frag"),
                ),
            ] {
                let s = ctx.create_shader(stage)?;
                ctx.shader_source(s, src);
                ctx.compile_shader(s);
                if !ctx.get_shader_compile_status(s) {
                    let e = ctx.get_shader_info_log(s);
                    ctx.delete_shader(s);
                    return Err(format!("archive sky compile: {e}"));
                };
                ctx.attach_shader(program, s);
                ctx.delete_shader(s);
            }
            ctx.link_program(program);
            if !ctx.get_program_link_status(program) {
                return Err(format!(
                    "archive sky link {}",
                    ctx.get_program_info_log(program)
                ));
            }
            r.vao = Some(ctx.create_vertex_array()?);
            Ok(r)
        }
    }
    pub fn draw(&self, ca: &PlayerCamera, zone: i32, tick: u64, reduced: bool, w: u32, h: u32) {
        unsafe {
            let gl = &self.ctx;
            let forward = (vec(ca.target) - vec(ca.eye)).normalize();
            let up_ref = vec(ca.up).normalize();
            let right_raw = forward.cross(up_ref);
            let right = if right_raw.dot(right_raw) > 1e-6 {
                right_raw.normalize()
            } else {
                forward.cross(td::vec3(0., 0., 1.)).normalize()
            };
            let up = right.cross(forward).normalize();
            gl.use_program(Some(self.program));
            let loc = |n| gl.get_uniform_location(self.program, n);
            for (name, v) in [
                ("eye", vec(ca.eye)),
                ("ahead", forward),
                ("right_axis", right),
                ("up_axis", up),
            ] {
                gl.uniform_3_f32(loc(name).as_ref(), v.x, v.y, v.z)
            }
            for (name, x) in [
                ("tan_half", (ca.fov_deg * 0.5).to_radians().tan()),
                ("aspect", w as f32 / h as f32),
                (
                    "seconds",
                    if reduced {
                        0.
                    } else {
                        (tick % 360000) as f32 / 60.
                    },
                ),
            ] {
                gl.uniform_1_f32(loc(name).as_ref(), x)
            }
            gl.uniform_1_i32(loc("zone").as_ref(), zone);
            gl.viewport(0, 0, w as i32, h as i32);
            gl.disable(g::SCISSOR_TEST);
            gl.disable(g::BLEND);
            gl.disable(g::CULL_FACE);
            gl.enable(g::DEPTH_TEST);
            gl.depth_func(g::ALWAYS);
            gl.depth_mask(true);
            gl.color_mask(true, true, true, true);
            gl.bind_vertex_array(self.vao);
            gl.draw_arrays(g::TRIANGLES, 0, 3);
            gl.bind_vertex_array(None);
            gl.use_program(None);
            gl.depth_func(g::LESS);
        }
    }
}
impl Drop for Sky {
    fn drop(&mut self) {
        unsafe {
            if let Some(v) = self.vao {
                self.ctx.delete_vertex_array(v)
            }
            self.ctx.delete_program(self.program)
        }
    }
}

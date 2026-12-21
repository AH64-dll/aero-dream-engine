//! Cache just the two HUD strips. Screen pixels never leave the GPU during play.
use super::HeartPhase;
use three_d::{
    context::{self as gl, HasContext},
    Context,
};
type OverlayKey = (String, Option<(HeartPhase, bool)>, crate::HudStyle);

pub(super) struct Hud {
    ctx: Context,
    program: gl::Program,
    vao: Option<gl::VertexArray>,
    texture: Option<gl::Texture>,
    key: Option<OverlayKey>,
}
impl Hud {
    pub fn new(ctx: &Context) -> Result<Self, String> {
        unsafe {
            let program = ctx.create_program()?;
            let mut h = Self {
                ctx: ctx.clone(),
                program,
                vao: None,
                texture: None,
                key: None,
            };
            for (kind, src) in [
                (
                    gl::VERTEX_SHADER,
                    include_str!("../../shaders/fog-present.vert"),
                ),
                (
                    gl::FRAGMENT_SHADER,
                    include_str!("../../shaders/desktop-hud.frag"),
                ),
            ] {
                let shader = ctx.create_shader(kind)?;
                ctx.shader_source(shader, src);
                ctx.compile_shader(shader);
                if !ctx.get_shader_compile_status(shader) {
                    let msg = ctx.get_shader_info_log(shader);
                    ctx.delete_shader(shader);
                    return Err(msg);
                }
                ctx.attach_shader(program, shader);
                ctx.delete_shader(shader);
            }
            ctx.link_program(program);
            if !ctx.get_program_link_status(program) {
                return Err(ctx.get_program_info_log(program));
            }
            h.vao = Some(ctx.create_vertex_array()?);
            h.texture = Some(ctx.create_texture()?);
            Ok(h)
        }
    }
    pub fn draw(
        &mut self,
        w: u32,
        h: u32,
        prompt: Option<&str>,
        notice: Option<(HeartPhase, bool)>,
        style: crate::HudStyle,
    ) -> Result<(), String> {
        let prompt = prompt.unwrap_or_default();
        if prompt.is_empty() && notice.is_none() {
            return Ok(());
        }
        // At the largest font scale, the upper panel ends at row 120 and
        // three prompt lines consume 150 rows. Small windows use one full strip.
        // Multi-line pause cards span the center. Cache their full mask only
        // while paused, then return to the two small gameplay strips.
        let rows = if prompt.contains('\n') { h } else { h.min(320) };
        let ctx = &self.ctx;
        unsafe {
            ctx.active_texture(gl::TEXTURE0);
            ctx.bind_texture(gl::TEXTURE_2D, self.texture);
            if !self
                .key
                .as_ref()
                .is_some_and(|(s, n, old)| s == prompt && *n == notice && *old == style)
            {
                let mut mask = vec![[0u8; 4]; (w * rows) as usize];
                if !prompt.is_empty() {
                    crate::hud::panel_impl(&mut mask, w, rows, prompt, true, style);
                }
                if let Some((phase, hit)) = notice {
                    crate::hud::combat_pixels(&mut mask, w, rows, phase, hit);
                }
                ctx.tex_parameter_i32(gl::TEXTURE_2D, gl::TEXTURE_MIN_FILTER, gl::NEAREST as i32);
                ctx.tex_parameter_i32(gl::TEXTURE_2D, gl::TEXTURE_MAG_FILTER, gl::NEAREST as i32);
                ctx.tex_image_2d(
                    gl::TEXTURE_2D,
                    0,
                    gl::RGBA8 as i32,
                    w as i32,
                    rows as i32,
                    0,
                    gl::RGBA,
                    gl::UNSIGNED_BYTE,
                    gl::PixelUnpackData::Slice(Some(mask.as_flattened())),
                );
                if ctx.get_error() != gl::NO_ERROR {
                    return Err("HUD upload failed".into());
                }
                self.key = Some((prompt.into(), notice, style));
            }
            ctx.use_program(Some(self.program));
            ctx.bind_vertex_array(self.vao);
            ctx.disable(gl::DEPTH_TEST);
            ctx.disable(gl::SCISSOR_TEST);
            ctx.disable(gl::CULL_FACE);
            ctx.color_mask(true, true, true, true);
            let origin = ctx.get_uniform_location(self.program, "origin");
            for (y, start, length) in [(0, rows / 2, rows - rows / 2), (h - rows / 2, 0, rows / 2)]
            {
                if (start == 0 && notice.is_none() && h > rows)
                    || (start > 0 && prompt.is_empty() && h > rows)
                {
                    continue;
                }
                ctx.viewport(0, y as i32, w as i32, length as i32);
                ctx.uniform_1_i32(origin.as_ref(), (start + length + y - 1) as i32);
                // Transparent texels discard. Dim texels multiply the background;
                // opaque glyphs replace it. The same mask layout drives CPU captures.
                let dim = ctx.get_uniform_location(self.program, "dim");
                if (start > 0 || h <= 320) && !style.contrast && !prompt.is_empty() {
                    ctx.enable(gl::BLEND);
                    ctx.blend_equation(gl::FUNC_ADD);
                    ctx.blend_color(0.25, 0.25, 1. / 3., 1.);
                    ctx.blend_func(gl::ZERO, gl::CONSTANT_COLOR);
                    ctx.uniform_1_i32(dim.as_ref(), 1);
                    ctx.draw_arrays(gl::TRIANGLES, 0, 3);
                }
                ctx.disable(gl::BLEND);
                ctx.uniform_1_i32(dim.as_ref(), 0);
                ctx.draw_arrays(gl::TRIANGLES, 0, 3);
            }
            ctx.disable(gl::BLEND);
            ctx.enable(gl::DEPTH_TEST);
            ctx.viewport(0, 0, w as i32, h as i32);
            ctx.bind_vertex_array(None);
            ctx.bind_texture(gl::TEXTURE_2D, None);
            ctx.use_program(None);
        }
        Ok(())
    }
}
impl Drop for Hud {
    fn drop(&mut self) {
        unsafe {
            if let Some(t) = self.texture {
                self.ctx.delete_texture(t)
            }
            if let Some(v) = self.vao {
                self.ctx.delete_vertex_array(v)
            }
            self.ctx.delete_program(self.program);
        }
    }
}

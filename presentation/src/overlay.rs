//! A stage can share the current fully linked GPU program when the source is byte-identical.
//! Its stamped density is independent of the active stage. Same-thread resources are retired
//! after synchronous render readback/completion. No unbounded asynchronous queues.
use sha2::{Digest, Sha256};
use std::rc::Rc;
use three_d::{
    self as td,
    context::{self as g, HasContext},
};
pub const DEFAULT_FOG_FRAGMENT: &str = include_str!("../../shaders/fog-present.frag");
const VERT: &str = include_str!("../../shaders/fog-present.vert");
#[derive(Clone, Debug, PartialEq)]
pub struct OverlayStamp {
    pub generation: u64,
    pub shader_sha256: String,
    pub density: f32,
}
#[derive(Default)]
pub(super) struct Pipeline {
    pub active: Option<Stage>,
    pub staged: Option<Stage>,
}
impl Pipeline {
    pub fn prepare(
        &mut self,
        ctx: &td::Context,
        generation: u64,
        density: f32,
        source: &str,
    ) -> Result<OverlayStamp, String> {
        self.abort();
        if generation == 0
            || self
                .active
                .as_ref()
                .is_some_and(|p| generation <= p.stamp.generation)
        {
            return Err("K4 stale shader generation; retain active".into());
        }
        if !density.is_finite() || !(0.0..=1.).contains(&density) || source.len() > 32 * 1024 {
            return Err("K4 invalid fog density/source budget; retain active".into());
        }
        let r = if let Some(known) = self
            .active
            .as_ref()
            .filter(|known| &*known.resource.source == source)
        {
            Rc::clone(&known.resource)
        } else {
            Rc::new(Resource::link(ctx, source)?)
        };
        let stamp = OverlayStamp {
            generation,
            shader_sha256: r.shader_sha256.clone(),
            density,
        };
        self.staged = Some(Stage {
            stamp: stamp.clone(),
            resource: r,
        });
        Ok(stamp)
    }
    pub fn abort(&mut self) {
        self.staged = None;
    }
    pub fn commit(&mut self) -> Option<OverlayStamp> {
        let new = self.staged.take()?;
        let stamp = new.stamp.clone();
        self.active = Some(new);
        Some(stamp)
    }
}
pub(super) struct Stage {
    pub stamp: OverlayStamp,
    resource: Rc<Resource>,
}
impl Stage {
    pub fn draw(&self, w: u32, h: u32) -> Result<(), String> {
        self.resource.draw(w, h, self.stamp.density)
    }
}
struct Resource {
    source: Box<str>,
    shader_sha256: String,
    ctx: td::Context,
    prog: g::Program,
    vao: Option<g::VertexArray>,
    textures: Vec<g::Texture>,
}
impl Resource {
    fn link(ctx: &td::Context, source: &str) -> Result<Self, String> {
        let mut hash = Sha256::new();
        hash.update(VERT.as_bytes());
        hash.update([0]);
        hash.update(source.as_bytes());
        unsafe {
            let prog = ctx.create_program()?;
            let mut r = Self {
                ctx: ctx.clone(),
                prog,
                vao: None,
                textures: Vec::new(),
                shader_sha256: format!("{:x}", hash.finalize()),
                source: source.into(),
            };
            for (stage, src) in [(g::VERTEX_SHADER, VERT), (g::FRAGMENT_SHADER, source)] {
                let shader = ctx.create_shader(stage)?;
                ctx.shader_source(shader, src);
                ctx.compile_shader(shader);
                if !ctx.get_shader_compile_status(shader) {
                    let log = ctx.get_shader_info_log(shader);
                    ctx.delete_shader(shader);
                    return Err(format!(
                        "shaders/fog-present.frag driver compile: {}",
                        log.trim()
                    ));
                }
                ctx.attach_shader(prog, shader);
                ctx.delete_shader(shader);
            }
            ctx.link_program(prog);
            if !ctx.get_program_link_status(prog) {
                return Err(format!(
                    "fog pipeline link: {}",
                    ctx.get_program_info_log(prog)
                ));
            }
            for name in ["u_scene", "u_depth", "u_density"] {
                if ctx.get_uniform_location(prog, name).is_none() {
                    return Err(format!("fog pipeline interface missing uniform {name}"));
                }
            }
            r.vao = Some(ctx.create_vertex_array()?);
            for _ in 0..2 {
                r.textures.push(ctx.create_texture()?)
            }
            Ok(r)
        }
    }
    fn draw(&self, w: u32, h: u32, density: f32) -> Result<(), String> {
        let ctx = &self.ctx;
        unsafe {
            // Snapshot the current color and depth from the real framebuffer; never sample the render target being written.
            for (i, format) in [g::RGBA8, g::DEPTH_COMPONENT24].into_iter().enumerate() {
                ctx.active_texture(g::TEXTURE0 + i as u32);
                ctx.bind_texture(g::TEXTURE_2D, Some(self.textures[i]));
                for (p, val) in [
                    (g::TEXTURE_MIN_FILTER, g::NEAREST),
                    (g::TEXTURE_MAG_FILTER, g::NEAREST),
                    (g::TEXTURE_WRAP_S, g::CLAMP_TO_EDGE),
                    (g::TEXTURE_WRAP_T, g::CLAMP_TO_EDGE),
                ] {
                    ctx.tex_parameter_i32(g::TEXTURE_2D, p, val as i32)
                }
                ctx.copy_tex_image_2d(g::TEXTURE_2D, 0, format, 0, 0, w as i32, h as i32, 0);
            }
            ctx.viewport(0, 0, w as i32, h as i32);
            ctx.disable(g::SCISSOR_TEST);
            ctx.disable(g::CULL_FACE);
            ctx.disable(g::DEPTH_TEST);
            ctx.disable(g::BLEND);
            ctx.depth_mask(false);
            ctx.color_mask(true, true, true, true);
            ctx.use_program(Some(self.prog));
            ctx.uniform_1_i32(ctx.get_uniform_location(self.prog, "u_scene").as_ref(), 0);
            ctx.uniform_1_i32(ctx.get_uniform_location(self.prog, "u_depth").as_ref(), 1);
            ctx.uniform_1_f32(
                ctx.get_uniform_location(self.prog, "u_density").as_ref(),
                density,
            );
            ctx.bind_vertex_array(self.vao);
            ctx.draw_arrays(g::TRIANGLES, 0, 3);
            ctx.bind_vertex_array(None);
            ctx.use_program(None);
            ctx.depth_mask(true);
            for i in [1, 0] {
                ctx.active_texture(g::TEXTURE0 + i);
                ctx.bind_texture(g::TEXTURE_2D, None)
            }
            let err = ctx.get_error();
            if err != g::NO_ERROR {
                return Err(format!("K4 overlay GPU pass failed GL 0x{err:x}"));
            }
            Ok(())
        }
    }
}
impl Drop for Resource {
    fn drop(&mut self) {
        unsafe {
            for tex in &self.textures {
                self.ctx.delete_texture(*tex)
            }
            if let Some(vao) = self.vao {
                self.ctx.delete_vertex_array(vao)
            }
            self.ctx.delete_program(self.prog)
        }
    }
}

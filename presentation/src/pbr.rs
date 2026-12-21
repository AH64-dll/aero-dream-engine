//! Offscreen Rust PBR. Pixel capture and monitor presentation are different evidence.
use super::*;
#[path = "egl.rs"]
mod egl;
#[path = "imported.rs"]
mod imported;
pub use imported::ImportedArt;
#[path = "meshes.rs"]
mod meshes;
#[path = "overlay.rs"]
mod overlay;
#[path = "sky.rs"]
mod sky;
pub use overlay::{OverlayStamp, DEFAULT_FOG_FRAGMENT};
use std::{collections::HashMap, mem::ManuallyDrop, sync::Arc};
use three_d::{self as td, context::HasContext, InnerSpace};
#[cfg(feature = "desktop")]
#[path = "desktop_hud.rs"]
mod desktop_hud;
enum Owner {
    Buffer(egl::Egl),
    #[cfg(feature = "desktop")]
    Desktop(Box<crate::window::Window>),
}
impl Owner {
    fn bind(&self) -> Result<(), String> {
        match self {
            Self::Buffer(e) => e.bind(),
            #[cfg(feature = "desktop")]
            Self::Desktop(w) => w.bind(),
        }
    }
    fn prepare_destroy(&mut self) -> Result<(), String> {
        match self {
            Self::Buffer(e) => e.prepare_destroy(),
            #[cfg(feature = "desktop")]
            Self::Desktop(w) => w.bind(),
        }
    }
}
type Key = (MeshKind, Material, [u8; 3], u32);
#[derive(Clone, Copy, PartialEq, Eq)]
enum Surface {
    Active,
    Preview,
    Desktop,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct FrameTiming {
    pub submit_micros: u64,
    pub fence_micros: u64,
    pub readback_micros: u64,
    pub hud_pack_micros: u64,
}
pub struct OfflineRenderer {
    #[cfg(feature = "profiling")]
    timestamps: Option<[td::context::NativeQuery; 4]>,
    last_timing: FrameTiming,
    pub hud_style: HudStyle,
    models: ManuallyDrop<HashMap<Key, td::Gm<td::Mesh, td::PhysicalMaterial>>>,
    overlay: ManuallyDrop<overlay::Pipeline>,
    sky: ManuallyDrop<Option<sky::Sky>>,
    ctx: ManuallyDrop<td::Context>,
    owner: Owner,
    #[cfg(feature = "desktop")]
    hud: ManuallyDrop<Option<desktop_hud::Hud>>,
    art: Option<ImportedArt>,
    last_frame: Option<FrameTag>,
    width: u32,
    height: u32,
    pub driver: String,
}
fn vec(a: [f32; 3]) -> td::Vec3 {
    td::vec3(a[0], a[1], a[2])
}
fn checker_texture() -> td::CpuTexture {
    static CACHE: std::sync::OnceLock<td::CpuTexture> = std::sync::OnceLock::new();
    CACHE
        .get_or_init(|| {
            let data = (0..64)
                .map(|i| {
                    let c = if (i / 8 + i % 8) % 2 == 0 { 255 } else { 116 };
                    [c, c, c]
                })
                .collect();
            td::CpuTexture {
                name: "original-8x8-check".into(),
                width: 8,
                height: 8,
                data: td::TextureData::RgbU8(data),
                min_filter: td::Interpolation::Nearest,
                mag_filter: td::Interpolation::Nearest,
                mipmap: None,
                ..Default::default()
            }
        })
        .clone()
}
fn build_model(
    ctx: &td::Context,
    art: Option<&ImportedArt>,
    mesh_kind: MeshKind,
    mat_kind: Material,
    color: [u8; 3],
    roughness: f32,
) -> td::Gm<td::Mesh, td::PhysicalMaterial> {
    let mut material = td::CpuMaterial {
        name: format!("{mat_kind:?}"),
        albedo: td::Srgba::new(color[0], color[1], color[2], 255),
        metallic: if matches!(mesh_kind, MeshKind::Lamp(_)) {
            art.expect("validated lamp").lamp_metallic
        } else if mat_kind == Material::Metal {
            0.72
        } else {
            0.04
        },
        roughness,
        ..Default::default()
    };
    if mat_kind == Material::Glow {
        material.emissive = td::Srgba::new(color[0], color[1], color[2], 255);
    }
    if mat_kind == Material::Tile {
        material.albedo_texture = Some(checker_texture());
    }
    let mesh = match mesh_kind {
        MeshKind::Lamp(i) => art.expect("checked lamp").lamp(i as usize),
        MeshKind::Stack(i) => art.expect("checked stack").garden(i as usize),
        MeshKind::Box => td::CpuMesh::cube(),
        MeshKind::Bevel => meshes::bevel(),
        MeshKind::Ring => meshes::ring(),
        MeshKind::Bell => meshes::turned(&[
            (-1., 0.),
            (-1., 0.97),
            (-0.88, 1.),
            (-0.68, 0.80),
            (-0.37, 0.68),
            (0.4, 0.58),
            (0.73, 0.46),
            (0.95, 0.26),
            (1., 0.),
        ]),
        MeshKind::Spindle => meshes::turned(&[
            (-1., 0.),
            (-0.8, 0.12),
            (-0.23, 0.72),
            (0.16, 1.),
            (0.37, 0.98),
            (0.70, 0.72),
            (0.87, 0.44),
            (1., 0.),
        ]),
        MeshKind::Crescent => meshes::crescent(),
        MeshKind::Sphere => td::CpuMesh::sphere(16),
    };
    td::Gm::new(
        td::Mesh::new(ctx, &mesh),
        td::PhysicalMaterial::new_opaque(ctx, &material),
    )
}
impl OfflineRenderer {
    pub fn new(width: u32, height: u32) -> Result<Self, String> {
        if !(16..=4096).contains(&width) || !(16..=4096).contains(&height) {
            return Err("K4 invalid capture dimensions".into());
        }
        let owner = egl::Egl::new(width, height)?;
        let low = unsafe { td::context::Context::from_loader_function(egl::Egl::proc) };
        Self::init(width, height, Owner::Buffer(owner), low)
    }
    #[cfg(feature = "desktop")]
    pub fn desktop(width: u32, height: u32, vsync: bool) -> Result<Self, String> {
        let window = crate::window::Window::gl_window(width, height, vsync)?;
        let low =
            unsafe { td::context::Context::from_loader_function(crate::window::Window::proc) };
        Self::init(width, height, Owner::Desktop(Box::new(window)), low)
    }
    #[cfg(feature = "desktop")]
    pub fn window(&mut self) -> Result<&mut crate::window::Window, String> {
        match &mut self.owner {
            Owner::Desktop(w) => Ok(w),
            _ => Err("no desktop window".into()),
        }
    }
    fn init(
        width: u32,
        height: u32,
        owner: Owner,
        low: td::context::Context,
    ) -> Result<Self, String> {
        let driver = unsafe {
            format!(
                "{} / {} / {}",
                low.get_parameter_string(td::context::VENDOR),
                low.get_parameter_string(td::context::RENDERER),
                low.get_parameter_string(td::context::VERSION)
            )
        };
        let ctx = td::Context::from_gl_context(Arc::new(low)).map_err(|e| e.to_string())?;
        Ok(Self {
            models: ManuallyDrop::new(HashMap::new()),
            overlay: ManuallyDrop::new(overlay::Pipeline::default()),
            sky: ManuallyDrop::new(None),
            ctx: ManuallyDrop::new(ctx),
            owner,
            #[cfg(feature = "desktop")]
            hud: ManuallyDrop::new(None),
            art: None,
            last_frame: None,
            #[cfg(feature = "profiling")]
            timestamps: None,
            last_timing: FrameTiming::default(),
            hud_style: HudStyle::default(),
            width,
            height,
            driver,
        })
    }
    pub fn install_art(&mut self, data: ImportedArt) -> Result<(), String> {
        data.validate()?;
        self.owner.bind()?;
        self.models
            .retain(|(mesh, _, _, _), _| !matches!(mesh, MeshKind::Lamp(_) | MeshKind::Stack(_)));
        self.art = Some(data);
        Ok(())
    }
    /// Replace any pending candidate. Rejection retains the active generation, with no staged
    /// candidate to accidentally publish. Only byte-identical shader source shares the linked program.
    pub fn prepare_overlay(
        &mut self,
        generation: u64,
        density: f32,
        fragment: Option<&str>,
    ) -> Result<OverlayStamp, String> {
        self.owner.bind()?;
        self.overlay.prepare(
            &self.ctx,
            generation,
            density,
            fragment.unwrap_or(DEFAULT_FOG_FRAGMENT),
        )
    }
    pub fn commit_overlay(&mut self) -> Option<OverlayStamp> {
        self.owner.bind().ok()?;
        let committed = self.overlay.commit();
        if committed.is_some() {
            self.last_frame = None
        };
        committed
    }
    pub fn abort_overlay(&mut self) {
        if self.owner.bind().is_ok() {
            self.overlay.abort()
        }
    }
    pub fn active_overlay(&self) -> Option<&OverlayStamp> {
        self.overlay.active.as_ref().map(|r| &r.stamp)
    }
    pub fn validate_fragment(&self, source: &str) -> Result<(), String> {
        self.owner.bind()?;
        unsafe {
            let s = self.ctx.create_shader(td::context::FRAGMENT_SHADER)?;
            self.ctx.shader_source(s, source);
            self.ctx.compile_shader(s);
            let ok = self.ctx.get_shader_compile_status(s);
            let log = self.ctx.get_shader_info_log(s);
            self.ctx.delete_shader(s);
            if ok {
                Ok(())
            } else {
                Err(format!("fragment compile: {}", log.trim()))
            }
        }
    }
    /// Top-left row-major camera-space depth in metres. Reject mismatched last complete frame.
    pub fn depth_metres(&self, expected: &FrameTag) -> Result<Vec<f32>, String> {
        if self.last_frame.as_ref() != Some(expected) {
            return Err("stale or missing depth surface".into());
        }
        self.owner.bind()?;
        let d = td::RenderTarget::screen(&self.ctx, self.width, self.height).read_depth();
        let w = self.width as usize;
        if d.len() != w * self.height as usize
            || unsafe { self.ctx.get_error() } != td::context::NO_ERROR
        {
            return Err("incomplete depth surface".into());
        }
        Ok(d.chunks_exact(w)
            .rev()
            .flat_map(|r| r.iter().map(|z| 0.04 * 120. / (120. - z * (120. - 0.04))))
            .collect())
    }
    pub fn render(&mut self, view: &SceneView) -> Result<Capture, String> {
        self.render_inner(view, None, true, Surface::Active)?
            .ok_or_else(|| "capture unavailable".into())
    }
    /// Complete and read the staged image without replacing the active generation. The returned
    /// capture must not be published before commit and its depth is not an active depth surface.
    /// The temporary pixels live only in this offscreen context and will be overwritten by a normal render.
    pub fn preview_overlay(&mut self, view: &SceneView) -> Result<Capture, String> {
        self.render_inner(view, None, true, Surface::Preview)?
            .ok_or_else(|| "staged capture unavailable".into())
    }
    pub fn render_area(
        &mut self,
        view: &SceneView,
        area: &str,
        reduced_motion: bool,
    ) -> Result<Capture, String> {
        let zone = Self::zone(area)?;
        self.render_inner(view, Some((zone, reduced_motion)), true, Surface::Active)?
            .ok_or_else(|| "capture unavailable".into())
    }
    fn zone(area: &str) -> Result<i32, String> {
        Ok(match area {
            "deep-end" => 0,
            "dream-lab" => 1,
            "neighborhood" => 2,
            "lullaby" => 3,
            "arcade" => 4,
            "broken-sky" => 5,
            _ => return Err(format!("K4 unknown area {area}")),
        })
    }
    /// Pre-compile sky, desktop HUD, and base PBR shaders before gameplay starts so tick 0 does not stall.
    pub fn warm_up(&mut self) -> Result<(), String> {
        self.owner.bind()?;
        let ctx = &self.ctx;
        if self.sky.is_none() {
            *self.sky = Some(sky::Sky::new(ctx)?);
        }
        #[cfg(feature = "desktop")]
        if self.hud.is_none() && matches!(self.owner, Owner::Desktop(_)) {
            *self.hud = Some(desktop_hud::Hud::new(ctx)?);
        }
        let w = self.width;
        let h = self.height;
        let cam = td::Camera::new_perspective(
            td::Viewport::new_at_origo(w, h),
            td::vec3(0., 1., 1.),
            td::vec3(0., 1., -1.),
            td::vec3(0., 1., 0.),
            td::degrees(68.),
            0.04,
            120.,
        );
        let sun = td::DirectionalLight::new(ctx, 2., td::Srgba::WHITE, td::vec3(-0.55, -1., -0.7));
        let amb = td::AmbientLight::new(ctx, 0.65, td::Srgba::WHITE);
        let lights: [&dyn td::Light; 2] = [&amb, &sun];
        let rt = td::RenderTarget::screen(ctx, w, h);
        rt.clear(td::ClearState::color_and_depth(0.1, 0.2, 0.3, 1., 1.));
        if let Some(ref sky) = *self.sky {
            let dummy = PlayerCamera::new([0., 1., 1.], [0., 1., -1.], 68.);
            sky.draw(&dummy, 0, 0, true, w, h);
        }
        for (mesh_kind, mat_kind) in [
            (MeshKind::Box, Material::Matte),
            (MeshKind::Box, Material::Tile),
            (MeshKind::Sphere, Material::Glow),
            (MeshKind::Bevel, Material::Metal),
            (MeshKind::Ring, Material::Metal),
            (MeshKind::Bell, Material::Metal),
            (MeshKind::Spindle, Material::Metal),
            (MeshKind::Crescent, Material::Glow),
        ] {
            let roughness = if mat_kind == Material::Metal {
                0.24_f32
            } else {
                0.65_f32
            };
            let color = [180u8, 180, 180];
            let key = (mesh_kind, mat_kind, color, roughness.to_bits());
            let m = self.models.entry(key).or_insert_with(|| {
                build_model(
                    ctx,
                    self.art.as_ref(),
                    mesh_kind,
                    mat_kind,
                    color,
                    roughness,
                )
            });
            m.set_transformation(td::Mat4::from_translation(td::vec3(0., 1., -3.)));
            rt.render(&cam, [&*m], &lights);
        }
        unsafe {
            ctx.finish();
        }
        Ok(())
    }
    /// Draw directly to the double-buffered desktop surface. No GL readback or completion fence.
    #[cfg(feature = "desktop")]
    pub fn present_area(
        &mut self,
        view: &SceneView,
        area: &str,
        reduced: bool,
        notice: Option<(HeartPhase, bool)>,
    ) -> Result<(), String> {
        self.draw_desktop(view, area, reduced, notice)?;
        self.window()?.swap();
        Ok(())
    }
    #[cfg(feature = "desktop")]
    fn draw_desktop(
        &mut self,
        view: &SceneView,
        area: &str,
        reduced: bool,
        notice: Option<(HeartPhase, bool)>,
    ) -> Result<(), String> {
        if !matches!(self.owner, Owner::Desktop(_)) {
            return Err("no desktop surface".into());
        }
        self.render_inner(
            view,
            Some((Self::zone(area)?, reduced)),
            false,
            Surface::Desktop,
        )?;
        let t = std::time::Instant::now();
        if self.hud.is_none() {
            *self.hud = Some(desktop_hud::Hud::new(&self.ctx)?);
        }
        self.hud.as_mut().unwrap().draw(
            self.width,
            self.height,
            view.prompt.as_deref(),
            notice,
            self.hud_style,
        )?;
        self.last_timing.hud_pack_micros = t.elapsed().as_micros() as u64;
        if unsafe { self.ctx.get_error() } != td::context::NO_ERROR {
            return Err("desktop GL error".into());
        }
        Ok(())
    }
    #[cfg(feature = "profiling")]
    /// Optional paired native profiling. World-only (including sky, art and geometry) is identical
    /// in the two arms; HUD compositing/presentation are intentionally not timed here.
    /// Timestamps bracket true GL commands; synchronous query harvest makes profiling cost explicit.
    pub fn timed_area(
        &mut self,
        view: &SceneView,
        area: &str,
        reduced: bool,
        capture: bool,
    ) -> Result<(FrameTiming, Option<[u64; 3]>), String> {
        if view.prompt.is_some() {
            return Err("matched world-only profile requires HUD off".into());
        }
        let zone = Self::zone(area)?;
        self.owner.bind()?;
        if self.timestamps.is_none() {
            let mut q = Vec::new();
            unsafe {
                for _ in 0..4 {
                    match self.ctx.create_query() {
                        Ok(x) => q.push(x),
                        Err(_) => break,
                    }
                }
            }
            if q.len() == 4 {
                self.timestamps = q.try_into().ok()
            } else {
                unsafe {
                    for x in q {
                        self.ctx.delete_query(x)
                    }
                }
            }
        }
        self.render_inner(view, Some((zone, reduced)), capture, Surface::Active)?;
        let gpu = self.timestamps.map(|q| {
            let ns = q.map(|t| unsafe {
                self.ctx
                    .get_query_parameter_u64(t, td::context::QUERY_RESULT)
            });
            [
                ns[1].saturating_sub(ns[0]),
                ns[2].saturating_sub(ns[1]),
                ns[3].saturating_sub(ns[2]),
            ]
        });
        Ok((self.last_timing, gpu))
    }
    pub fn last_timing(&self) -> FrameTiming {
        self.last_timing
    }
    /// Scoped benchmark only: same PBR geometry but no readback, no window or HUD, with explicit completion fence.
    /// Refuse a UI-bearing scene so this test cannot claim an equal picture without rendering UI.
    pub fn benchmark_draw(&mut self, view: &SceneView) -> Result<FrameTiming, String> {
        if view.prompt.is_some() {
            return Err("no-readback workload cannot include CPU readback HUD".into());
        }
        self.render_inner(view, None, false, Surface::Active)?;
        Ok(self.last_timing)
    }
    fn render_inner(
        &mut self,
        view: &SceneView,
        zone: Option<(i32, bool)>,
        capture: bool,
        surface: Surface,
    ) -> Result<Option<Capture>, String> {
        let t0 = std::time::Instant::now();
        self.last_frame = None;
        view.validate()?;
        let ov = match surface {
            Surface::Active | Surface::Desktop => self.overlay.active.as_ref(),
            Surface::Preview => Some(
                self.overlay
                    .staged
                    .as_ref()
                    .ok_or("K4 no pending overlay")?,
            ),
        };
        if let Some(stage) = ov {
            let stamp = &stage.stamp;
            if (view.tag.generation, &view.tag.shader) != (stamp.generation, &stamp.shader_sha256) {
                return Err("K4 overlay generation/shader mismatch".into());
            }
        }
        self.owner.bind()?;
        let ctx = &self.ctx;
        let w = self.width;
        let h = self.height;
        let ca = &view.camera;
        let cam = td::Camera::new_perspective(
            td::Viewport::new_at_origo(w, h),
            vec(ca.eye),
            vec(ca.target),
            vec(ca.up).normalize(),
            td::degrees(ca.fov_deg),
            0.04,
            120.,
        );
        let preset = zone.map(|(z, _)| lighting_for_zone(z));
        let amb = match preset {
            Some(p) => td::AmbientLight::new(
                ctx,
                p.ambient_intensity,
                td::Srgba::new(
                    p.ambient_color[0],
                    p.ambient_color[1],
                    p.ambient_color[2],
                    255,
                ),
            ),
            None => td::AmbientLight::new(ctx, 0.65, td::Srgba::WHITE),
        };
        let sun = match preset {
            Some(p) => td::DirectionalLight::new(
                ctx,
                p.sun_intensity,
                td::Srgba::new(p.sun_color[0], p.sun_color[1], p.sun_color[2], 255),
                vec(p.sun_dir),
            ),
            None => {
                td::DirectionalLight::new(ctx, 2., td::Srgba::WHITE, td::vec3(-0.55, -1., -0.7))
            }
        };
        let rim = preset.map(|p| {
            td::DirectionalLight::new(
                ctx,
                p.rim_intensity,
                td::Srgba::new(p.rim_color[0], p.rim_color[1], p.rim_color[2], 255),
                vec(p.rim_dir),
            )
        });
        let two_lights: [&dyn td::Light; 2] = [&amb, &sun];
        let three_lights: [&dyn td::Light; 3];
        let lights: &[&dyn td::Light] = if let Some(ref r) = rim {
            three_lights = [&amb, &sun, r];
            &three_lights
        } else {
            &two_lights
        };
        let rt = td::RenderTarget::screen(ctx, w, h);
        #[cfg(feature = "profiling")]
        if let Some(q) = self.timestamps {
            unsafe {
                ctx.query_counter(q[0], td::context::TIMESTAMP);
            }
        }
        rt.clear(td::ClearState::color_and_depth(
            view.sky[0],
            view.sky[1],
            view.sky[2],
            1.,
            1.,
        ));
        if let Some((zone, reduced)) = zone {
            if self.sky.is_none() {
                *self.sky = Some(sky::Sky::new(ctx)?);
            }
            if let Some(ref sky) = *self.sky {
                sky.draw(ca, zone, view.tag.tick, reduced, w, h)
            }
        }
        #[cfg(feature = "profiling")]
        if let Some(q) = self.timestamps {
            unsafe {
                ctx.query_counter(q[1], td::context::TIMESTAMP);
            }
        }
        let extra = match (self.art.as_ref(), zone) {
            (Some(a), Some((z, r))) => a.extras(z, view.tag.tick, r),
            _ => vec![],
        };
        for s in view.shapes.iter().chain(&extra) {
            match s.mesh {
                MeshKind::Lamp(i)
                    if self
                        .art
                        .as_ref()
                        .is_none_or(|a| i as usize >= a.lamp_poses.len()) =>
                {
                    return Err("unresolved lamp pose".into())
                }
                MeshKind::Stack(i)
                    if self
                        .art
                        .as_ref()
                        .is_none_or(|a| i as usize >= a.layers.len()) =>
                {
                    return Err("unresolved sprite layer".into())
                }
                _ => {}
            }

            let roughness = s.roughness.unwrap_or(if s.material == Material::Metal {
                0.24
            } else {
                0.65
            });
            let key = (s.mesh, s.material, s.color, roughness.to_bits());
            // Long-running editors can cycle through arbitrarily many distinct materials.
            // Keep a strict limit, even if one frame alone exceeds it.
            if self.models.len() >= 1024 && !self.models.contains_key(&key) {
                self.models.clear();
            }
            let m = self.models.entry(key).or_insert_with(|| {
                build_model(
                    ctx,
                    self.art.as_ref(),
                    s.mesh,
                    s.material,
                    s.color,
                    roughness,
                )
            });
            let q = s.rotation;
            let tr = td::Mat4::from_translation(vec(s.center))
                * td::Mat4::from(td::Quat::new(q[3], q[0], q[1], q[2]))
                * td::Mat4::from_nonuniform_scale(
                    s.size[0] * 0.5,
                    s.size[1] * 0.5,
                    s.size[2] * 0.5,
                );
            m.set_transformation(tr);
            rt.render(&cam, [&*m], lights);
        }
        #[cfg(feature = "profiling")]
        if let Some(q) = self.timestamps {
            unsafe {
                ctx.query_counter(q[2], td::context::TIMESTAMP);
            }
        }
        if let Some(stage) = ov {
            stage.draw(w, h)?;
        }
        #[cfg(feature = "profiling")]
        if let Some(q) = self.timestamps {
            unsafe {
                ctx.query_counter(q[3], td::context::TIMESTAMP);
            }
        }
        let submit = t0.elapsed().as_micros() as u64;
        self.last_timing = FrameTiming {
            submit_micros: submit,
            ..Default::default()
        };
        if surface == Surface::Desktop {
            return Ok(None);
        }
        if !capture {
            let f = std::time::Instant::now();
            unsafe {
                ctx.finish();
            }
            self.last_timing.fence_micros = f.elapsed().as_micros() as u64;
            if unsafe { ctx.get_error() } != td::context::NO_ERROR {
                return Err("benchmark GL completion error".into());
            }
            return Ok(None);
        }
        let read = std::time::Instant::now();
        let depth = rt.read_depth_partially(td::ScissorBox {
            x: (w / 2) as i32,
            y: (h / 2) as i32,
            width: 1,
            height: 1,
        })[0];
        let mut pixels = rt.read_color::<[u8; 4]>();
        let glerr = unsafe { ctx.get_error() };
        if glerr != td::context::NO_ERROR {
            return Err(format!("readback GL error 0x{glerr:x}"));
        }
        self.last_timing.readback_micros = read.elapsed().as_micros() as u64;
        let pack = std::time::Instant::now();
        if let Some(prompt) = &view.prompt {
            crate::hud::panel_impl(&mut pixels, w, h, prompt, false, self.hud_style);
        }
        let c = Capture {
            tag: view.tag.clone(),
            origin: CaptureOrigin::Offscreen,
            width: w,
            height: h,
            pixels,
            renderer: self.driver.clone(),
            depth_center: depth,
        };
        c.require(&view.tag)?;
        if surface == Surface::Active {
            self.last_frame = Some(c.tag.clone());
        }
        self.last_timing.hud_pack_micros = pack.elapsed().as_micros() as u64;
        Ok(Some(c))
    }
}

impl Drop for OfflineRenderer {
    fn drop(&mut self) {
        // Safety: owned fields are destroyed exactly once, before Egl::drop, with *their*
        // GL context current. On device loss leak host wrappers rather than delete unrelated GL object names.
        if self.owner.prepare_destroy().is_ok() {
            unsafe {
                #[cfg(feature = "desktop")]
                ManuallyDrop::drop(&mut self.hud);
                #[cfg(feature = "profiling")]
                if let Some(q) = self.timestamps.take() {
                    for query in q {
                        self.ctx.delete_query(query);
                    }
                }
                ManuallyDrop::drop(&mut self.models);
                ManuallyDrop::drop(&mut self.sky);
                ManuallyDrop::drop(&mut self.overlay);
                ManuallyDrop::drop(&mut self.ctx);
            }
        }
    }
}

#[cfg(all(test, feature = "desktop"))]
#[test]
#[ignore = "requires a real or virtual SDL OpenGL display"]
fn desktop_pixels_match_reference() {
    for (w, h) in [(320, 180), (800, 450), (1920, 1080)] {
        let mut g = OfflineRenderer::desktop(w, h, false).unwrap();
        let mut scene = SceneView {
            tag: example_tag(),
            camera: PlayerCamera {
                eye: [0., 1., 0.],
                target: [0., 0.8, -1.],
                fov_deg: 68.,
                up: [0., 1., 0.],
            },
            sky: [0.2, 0.4, 0.6],
            shapes: vec![Shape::cube(
                "solid",
                [0., 1., -3.],
                [1., 1., 1.],
                [203, 110, 94],
                Material::Matte,
            )],
            prompt: Some(
                "A long prompt | F use | Enter retry | Look around and follow the light"
                    .to_string(),
            ),
        };
        for i in 0..5 {
            g.hud_style = HudStyle {
                scale: if i == 2 { 4 } else { 0 },
                contrast: i == 2,
            };
            let notice = (i < 4).then_some((HeartPhase::Open, i >= 1));
            if i == 3 {
                scene.prompt = None;
            }
            let mut reference = g.render_area(&scene, "lullaby", false).unwrap();
            if let Some((phase, hit)) = notice {
                combat_panel(&mut reference, phase, hit);
            }
            g.draw_desktop(&scene, "lullaby", false, notice).unwrap();
            assert_eq!(g.last_timing().readback_micros, 0);
            // Test-only capture of the back buffer *before* SDL swaps it.
            let actual = td::RenderTarget::screen(&g.ctx, w, h).read_color::<[u8; 4]>();
            assert_eq!(actual.len(), reference.pixels.len());
            let mut bad = 0;
            for (a, b) in actual.iter().zip(reference.pixels) {
                if (0..3).any(|c| a[c].abs_diff(b[c]) > 1) {
                    bad += 1;
                }
            }
            assert_eq!(bad, 0, "{w}x{h} case {i}");
        }
        println!("{} {w}x{h} HUD parity", g.driver);
    }
}

//! DirectDraw 4 and Direct3D 6 (IDirect3D3, IDirect3DDevice3), drawn by the
//! graphics card through OpenGL 3.3, at whatever size the game sets its
//! display mode to. Written for Drakan, which uses the HAL device only.
//!
//! COM objects live in guest memory as a vtable pointer and a spare word;
//! everything about them is kept here, by the object's address. Surfaces have
//! guest memory for their pixels, which `Lock` hands out. Textures go to the
//! card when they're drawn after a change. Surfaces the game renders to (the
//! primary chain and anything with the 3D-device capability) live on the card
//! as a framebuffer, and a `Lock` of one reads it back.
//!
//! The meaning of render states, texture stages, TEXTUREMAPBLEND and colour
//! keys follows Microsoft's DirectX 6 documentation. Where it was unclear,
//! D7VK's D3D6 device (https://github.com/WinterSnowfall/d7vk,
//! `src/ddraw/d3d6/d3d6_device.cpp`, zlib licence) was read as a reference;
//! no code is taken from it.

use super::gamma::Ramp;
use super::gl::{self, Gl};
use crate::cpu::{Cpu, GuestFn};
use std::collections::HashMap;
use std::ffi::c_void;

const OK: u32 = 0;
const E_NOINTERFACE: u32 = 0x8000_4002;
const E_INVALIDARG: u32 = 0x8007_0057;
const DDERR_NOTFOUND: u32 = 0x8876_00ff;
const DDERR_INVALIDPARAMS: u32 = 0x8007_0057;
const ENUM_CONTINUE: u32 = 1;

const DESC_SIZE: u32 = 0x7c;
const DESC1_SIZE: u32 = 0x6c;
const PIXEL_FORMAT: u32 = 0x48;
const CAPS: u32 = 0x68;

const DDSD_CAPS: u32 = 1;
const DDSD_HEIGHT: u32 = 2;
const DDSD_WIDTH: u32 = 4;
const DDSD_PITCH: u32 = 8;
const DDSD_BACKBUFFERCOUNT: u32 = 0x20;
const DDSD_ZBUFFERBITDEPTH: u32 = 0x40;
const DDSD_LPSURFACE: u32 = 0x800;
const DDSD_PIXELFORMAT: u32 = 0x1000;
const DDSD_MIPMAPCOUNT: u32 = 0x20000;

const CAPS_BACKBUFFER: u32 = 0x4;
const CAPS_COMPLEX: u32 = 0x8;
const CAPS_FLIP: u32 = 0x10;
const CAPS_FRONTBUFFER: u32 = 0x20;
const CAPS_PRIMARY: u32 = 0x200;
const CAPS_SYSTEMMEMORY: u32 = 0x800;
const CAPS_TEXTURE: u32 = 0x1000;
const CAPS_3DDEVICE: u32 = 0x2000;
const CAPS_VIDEOMEMORY: u32 = 0x4000;
const CAPS_LOCALVIDMEM: u32 = 0x1000_0000;
const CAPS_ZBUFFER: u32 = 0x20000;
const CAPS_MIPMAP: u32 = 0x40_0000;

const PF_ALPHAPIXELS: u32 = 1;
const PF_PALETTEINDEXED8: u32 = 0x20;
const PF_RGB: u32 = 0x40;
const PF_ZBUFFER: u32 = 0x400;
const PF_BUMPLUMINANCE: u32 = 0x40000;
const PF_BUMPDUDV: u32 = 0x80000;

/// GUID of the HAL device, {84E63DE0-46AA-11CF-816F-0000C020156E}.
const HAL_DEVICE: [u8; 16] = [0xe0, 0x3d, 0xe6, 0x84, 0xaa, 0x46, 0xcf, 0x11, 0x81, 0x6f, 0x00, 0x00, 0xc0, 0x20, 0x15, 0x6e];

/// The first dword of the interface ids QueryInterface is asked for.
const IID_DIRECTDRAW: u32 = 0x6c14_db80;
const IID_DIRECTDRAW2: u32 = 0xb3a6_f3e0;
const IID_DIRECTDRAW4: u32 = 0x9c59_509a;
const IID_DIRECT3D: u32 = 0x3bba_0080;
const IID_DIRECT3D2: u32 = 0x6aae_1ec1;
const IID_DIRECT3D3: u32 = 0xbb22_3240;
const IID_TEXTURE: u32 = 0x2cdc_d9e0;
const IID_TEXTURE2: u32 = 0x93281502;
const IID_GAMMA_CONTROL: u32 = 0x69c1_1c3e;

/// A pixel layout, from DDPIXELFORMAT.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Format {
    pub bits: u32,
    pub masks: [u32; 4],
    pub palette: bool,
    pub depth: bool,
    /// A bump map: the masks are du, dv and luminance, not colours (V8U8, L6V5U5).
    pub bump: bool,
}

impl Format {
    const RGB565: Format = Format { bits: 16, masks: [0xf800, 0x07e0, 0x001f, 0], palette: false, depth: false, bump: false };
    const ARGB1555: Format = Format { bits: 16, masks: [0x7c00, 0x03e0, 0x001f, 0x8000], palette: false, depth: false, bump: false };
    const ARGB4444: Format = Format { bits: 16, masks: [0x0f00, 0x00f0, 0x000f, 0xf000], palette: false, depth: false, bump: false };
    const XRGB8888: Format = Format { bits: 32, masks: [0xff_0000, 0xff00, 0xff, 0], palette: false, depth: false, bump: false };
    const ARGB8888: Format = Format { bits: 32, masks: [0xff_0000, 0xff00, 0xff, 0xff00_0000], palette: false, depth: false, bump: false };
    const PAL8: Format = Format { bits: 8, masks: [0; 4], palette: true, depth: false, bump: false };
    const Z16: Format = Format { bits: 16, masks: [0xffff, 0, 0, 0], palette: false, depth: true, bump: false };

    fn bytes(&self) -> u32 {
        self.bits.div_ceil(8).max(1)
    }

    fn read(cpu: &Cpu, at: u32) -> Format {
        let flags = cpu.r32(at + 4);
        let bits = cpu.r32(at + 12);
        if flags & PF_ZBUFFER != 0 {
            return Format { bits, masks: [cpu.r32(at + 20), 0, 0, 0], palette: false, depth: true, bump: false };
        }
        if flags & PF_PALETTEINDEXED8 != 0 {
            return Format::PAL8;
        }
        if flags & PF_BUMPDUDV != 0 {
            let luminance = if flags & PF_BUMPLUMINANCE != 0 { cpu.r32(at + 24) } else { 0 };
            return Format { bits, masks: [cpu.r32(at + 16), cpu.r32(at + 20), luminance, 0], palette: false, depth: false, bump: true };
        }
        let alpha = if flags & PF_ALPHAPIXELS != 0 { cpu.r32(at + 28) } else { 0 };
        Format { bits, masks: [cpu.r32(at + 16), cpu.r32(at + 20), cpu.r32(at + 24), alpha], palette: false, depth: false, bump: false }
    }

    fn write(&self, cpu: &mut Cpu, at: u32) {
        cpu.fill(at, 32, 0);
        cpu.w32(at, 32);
        cpu.w32(at + 12, self.bits);
        if self.depth {
            cpu.w32(at + 4, PF_ZBUFFER);
            cpu.w32(at + 20, self.masks[0]);
            return;
        }
        if self.palette {
            cpu.w32(at + 4, PF_RGB | PF_PALETTEINDEXED8);
            return;
        }
        if self.bump {
            cpu.w32(at + 4, PF_BUMPDUDV | if self.masks[2] != 0 { PF_BUMPLUMINANCE } else { 0 });
        } else {
            cpu.w32(at + 4, PF_RGB | if self.masks[3] != 0 { PF_ALPHAPIXELS } else { 0 });
        }
        for (index, mask) in self.masks.iter().enumerate() {
            cpu.w32(at + 16 + index as u32 * 4, *mask);
        }
    }

    /// A bump map's texel as the card keeps it: red and green are du and dv (a signed value
    /// of the field's width, 128 for none, 1 to 255 for -1 to 1), blue is the luminance (0 to
    /// 255), alpha 255. The shader (`fetch_bump`) undoes it.
    fn decode_bump(&self, value: u32) -> u32 {
        let signed = |mask: u32| -> u32 {
            if mask == 0 {
                return 128;
            }
            let shift = mask.trailing_zeros();
            let width = (mask >> shift).count_ones();
            let raw = ((value & mask) >> shift) as i32;
            let signed = if raw >= 1 << (width - 1) { raw - (1 << width) } else { raw };
            let unit = signed as f32 / (1 << (width - 1)) as f32;
            (unit.clamp(-1.0, 1.0) * 127.0 + 128.0).round() as u32
        };
        let luminance = match self.masks[2] {
            0 => 255,
            mask => {
                let shift = mask.trailing_zeros();
                let most = mask >> shift;
                ((value & mask) >> shift) * 255 / most
            }
        };
        0xff00_0000 | signed(self.masks[0]) << 16 | signed(self.masks[1]) << 8 | luminance
    }

    /// A pixel as 0xAARRGGBB. Formats with no alpha are opaque.
    fn decode(&self, value: u32) -> u32 {
        if self.bump {
            return self.decode_bump(value);
        }
        let channel = |mask: u32, absent: u32| -> u32 {
            if mask == 0 {
                return absent;
            }
            let shift = mask.trailing_zeros();
            let width = (mask >> shift).count_ones();
            let raw = (value & mask) >> shift;
            if width >= 8 { raw >> (width - 8) } else { (raw * 255 + ((1 << width) - 1) / 2) / ((1 << width) - 1) }
        };
        let [r, g, b, a] = self.masks;
        channel(a, 255) << 24 | channel(r, 0) << 16 | channel(g, 0) << 8 | channel(b, 0)
    }

    /// 0xAARRGGBB in this format.
    fn encode(&self, argb: u32) -> u32 {
        let channel = |mask: u32, value: u32| -> u32 {
            if mask == 0 {
                return 0;
            }
            let shift = mask.trailing_zeros();
            let width = (mask >> shift).count_ones();
            let scaled = if width >= 8 { value << (width - 8) } else { value >> (8 - width) };
            (scaled << shift) & mask
        };
        let [r, g, b, a] = self.masks;
        channel(r, argb >> 16 & 255) | channel(g, argb >> 8 & 255) | channel(b, argb & 255) | channel(a, argb >> 24)
    }
}

#[derive(Default)]
pub struct Surface {
    pub width: u32,
    pub height: u32,
    pub format: Format,
    pub caps: u32,
    pub pitch: u32,
    /// Guest memory for the pixels, made the first time they're needed.
    pub pixels: u32,
    /// The back buffer, a Z buffer, or the next smaller mip level.
    pub attached: Vec<u32>,
    pub key: Option<(u32, u32)>,
    pub palette: u32,
    /// The pixels changed since the card's copy was made.
    pub dirty: bool,
    /// The card's copy, for a texture.
    pub texture: u32,
    /// Whether the card's copy was made with the colour key as alpha 0.
    pub keyed: bool,
    /// For a surface the game renders to: its framebuffer on the card.
    pub target: Option<usize>,
    /// The texture interface object for this surface.
    pub texture_object: u32,
    /// For `Lock` of a render target: whether the guest copy must be put back.
    pub locked_target: bool,
    /// COM references, shared with the texture interface: the game's, and one for each
    /// surface it was attached to with `AddAttachedSurface`. At 0 the surface is freed.
    pub references: u32,
    /// For a back buffer or mip level made along with its complex surface: that surface.
    /// As in DirectDraw, such a part is freed with it, never on its own.
    pub part_of: u32,
}

#[derive(Clone, Copy, Default)]
pub struct Viewport {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
    pub min_z: f32,
    pub max_z: f32,
    pub background: u32,
}

#[derive(Clone, Copy)]
struct Stage {
    color: [u32; 3],
    alpha: [u32; 3],
    coordinates: u32,
    address: [u32; 2],
    filter: [u32; 3],
    texture: u32,
    /// BUMPENVMAT00, 01, 10, 11, BUMPENVLSCALE and BUMPENVLOFFSET, as float bits (stage
    /// states 7 to 10, 22 and 23). They matter when the stage's colour operation is one of
    /// the bump ones: its texture's du and dv move the next stage's coordinates.
    bump: [u32; 6],
}

impl Stage {
    fn new(first: bool) -> Stage {
        const MODULATE: u32 = 4;
        const SELECTARG1: u32 = 2;
        const DISABLE: u32 = 1;
        const TEXTURE: u32 = 2;
        const CURRENT: u32 = 1;
        Stage {
            color: [if first { MODULATE } else { DISABLE }, TEXTURE, CURRENT],
            alpha: [if first { SELECTARG1 } else { DISABLE }, TEXTURE, CURRENT],
            coordinates: if first { 0 } else { 1 },
            address: [1, 1],
            filter: [1, 1, 1],
            texture: 0,
            bump: [0; 6],
        }
    }
}

const RENDER_STATES: usize = 256;
/// Three stages, as the bump mapping the engine does with an environment picture needs
/// (bump on the second, the picture on the third); the device reports two unless bump mapping
/// is on.
const STAGES: usize = 3;
const BUMPENVMAP: u32 = 22;
const BUMPENVMAPLUMINANCE: u32 = 23;

/// For mods: draws land scaled, the game's pixel `from` on the target's `to`
/// (Drakan's menus, which the game draws at a fixed pixel size). Vertices
/// already in screen pixels, the viewport's clip and clear rectangles follow.
#[derive(Clone, Copy)]
pub struct Zoom {
    pub scale: f32,
    pub from: [f32; 2],
    pub to: [f32; 2],
}

impl Zoom {
    fn point(&self, value: f32, axis: usize) -> f32 {
        self.to[axis] + (value - self.from[axis]) * self.scale
    }

    /// A vertex's position zoomed. Direct3D has pixel centres on whole
    /// numbers, half a pixel from the edges the zoom works on.
    fn vertex(&self, value: f32, axis: usize) -> f32 {
        self.point(value + 0.5, axis) - 0.5
    }

    /// A rectangle (left, top, right, bottom) zoomed, unless it is all of the
    /// target: that stays all of it.
    fn rectangle(&self, rect: [f32; 4], width: f32, height: f32) -> [f32; 4] {
        if rect[0] <= 0.0 && rect[1] <= 0.0 && rect[2] >= width && rect[3] >= height {
            return rect;
        }
        std::array::from_fn(|i| self.point(rect[i], i % 2).round().clamp(0.0, if i % 2 == 0 { width } else { height }))
    }
}

pub struct D3d {
    /// See `Zoom`.
    zoom: Option<Zoom>,
    /// Draws sample their textures sharply (`SHARP_SAMPLING` in the shader),
    /// set by a mod around sprites it enlarges by a scale that isn't a whole
    /// number: plain bilinear filtering blurs a pixel font then (the weapon
    /// box's text at 1920x1080, user 2026-11-21).
    pub sharp: bool,
    gl: Option<&'static Gl>,
    renderer: Option<Renderer>,
    surfaces: HashMap<u32, Surface>,
    /// Texture interface objects, by address, to their surfaces.
    texture_objects: HashMap<u32, u32>,
    palettes: HashMap<u32, Vec<u32>>,
    viewports: HashMap<u32, Viewport>,
    materials: HashMap<u32, [f32; 4]>,
    /// Vertex buffers: their FVF, count and guest memory.
    vertex_buffers: HashMap<u32, (u32, u32, u32)>,
    vtables: HashMap<&'static str, u32>,
    pub display: (u32, u32, u32),
    pub primary: u32,
    /// The surface the device draws to.
    pub target: u32,
    viewport: u32,
    states: [u32; RENDER_STATES],
    stages: [Stage; STAGES],
    /// World, view and projection, D3D's row-major order.
    matrices: [[f32; 16]; 3],
    in_scene: bool,
    pub frames: u64,
    /// The picture shown last: a target's index.
    pub shown: Option<usize>,
    /// Surfaces freed since the start, for the heap log line.
    freed: u64,
    /// See `set_depth_area`.
    depth_area: Option<[i32; 4]>,
    /// The gamma ramp the game set. None while it changes nothing.
    gamma: Option<Ramp>,
}

fn identity() -> [f32; 16] {
    let mut m = [0.0; 16];
    m[0] = 1.0;
    m[5] = 1.0;
    m[10] = 1.0;
    m[15] = 1.0;
    m
}

impl D3d {
    fn new() -> D3d {
        let mut states = [0u32; RENDER_STATES];
        // Defaults from the DirectX 6 documentation.
        states[4] = 1; // TEXTUREPERSPECTIVE
        states[7] = 1; // ZENABLE
        states[8] = 3; // FILLMODE solid
        states[9] = 2; // SHADEMODE gouraud
        states[14] = 1; // ZWRITEENABLE
        states[17] = 1; // TEXTUREMAG nearest
        states[18] = 1; // TEXTUREMIN nearest
        states[19] = 2; // SRCBLEND one
        states[20] = 1; // DESTBLEND zero
        states[21] = 2; // TEXTUREMAPBLEND modulate
        states[22] = 3; // CULLMODE ccw
        states[23] = 4; // ZFUNC lessequal
        states[25] = 8; // ALPHAFUNC always
        states[29] = 1; // SPECULARENABLE
        states[38] = 0x3f80_0000; // FOGTABLEDENSITY 1.0
        states[37] = 0x3f80_0000; // FOGTABLEEND 1.0
        states[44] = 1; // TEXTUREADDRESSU wrap
        states[45] = 1; // TEXTUREADDRESSV wrap
        D3d {
            zoom: None,
            sharp: false,
            gl: None,
            renderer: None,
            surfaces: HashMap::new(),
            texture_objects: HashMap::new(),
            palettes: HashMap::new(),
            viewports: HashMap::new(),
            materials: HashMap::new(),
            vertex_buffers: HashMap::new(),
            vtables: HashMap::new(),
            display: (640, 480, 16),
            primary: 0,
            target: 0,
            viewport: 0,
            states,
            stages: [Stage::new(true), Stage::new(false), Stage::new(false)],
            matrices: [identity(); 3],
            in_scene: false,
            frames: 0,
            shown: None,
            freed: 0,
            depth_area: None,
            gamma: None,
        }
    }
}

/// Direct3D's own log lines (draws, states, uploads): only with the trace
/// filter `d3d`, so they don't bury other traces.
fn traced(cpu: &Cpu) -> bool {
    cpu.trace && cpu.trace_filter.as_deref() == Some("d3d")
}

/// For the heap log line: what the runtime holds in guest memory for the game's
/// surfaces and vertex buffers.
pub fn held(cpu: &Cpu) -> String {
    let Some(state) = cpu.host.d3d.as_deref() else { return String::from("no Direct3D") };
    let with_pixels = state.surfaces.values().filter(|s| s.pixels != 0);
    let pixel_bytes: u64 = with_pixels.clone().map(|s| s.pitch as u64 * s.height as u64).sum();
    let textures = state.surfaces.values().filter(|s| s.texture != 0).count();
    let vertex_bytes: u64 = state.vertex_buffers.values().map(|&(fvf, count, _)| vertex_size(fvf) as u64 * count.max(1) as u64).sum();
    format!(
        "{} surfaces ({} with pixels, {} MiB; {textures} on the card; {} freed so far), {} vertex buffers ({} MiB)",
        state.surfaces.len(),
        with_pixels.count(),
        pixel_bytes >> 20,
        state.freed,
        state.vertex_buffers.len(),
        vertex_bytes >> 20
    )
}

fn d3d(cpu: &mut Cpu) -> &mut D3d {
    &mut **cpu.host.d3d.get_or_insert_with(|| Box::new(D3d::new()))
}

/// Runs `work` with the state taken out of the CPU, so both can be used.
fn with<T>(cpu: &mut Cpu, work: impl FnOnce(&mut Cpu, &mut D3d) -> T) -> T {
    let mut state = cpu.host.d3d.take().unwrap_or_else(|| Box::new(D3d::new()));
    let result = work(cpu, &mut state);
    cpu.host.d3d = Some(state);
    result
}

type Method = (u32, u32, GuestFn);

macro_rules! method {
    ($offset:expr, $arguments:expr, |_cpu| $body:block) => {
        ($offset, $arguments, (|cpu: &mut Cpu| { let result: u32 = $body; cpu.finish(crate::host::asked::constant(result), $arguments); }) as GuestFn)
    };
    ($offset:expr, $arguments:expr, |$cpu:ident| $body:block) => {
        ($offset, $arguments, (|$cpu: &mut Cpu| { let result: u32 = $body; $cpu.finish(result, $arguments); }) as GuestFn)
    };
}

fn unknown() -> [Method; 3] {
    [method!(0x00, 3, |cpu| { query_interface(cpu) }), method!(0x04, 1, |_cpu| { 1 }), method!(0x08, 1, |_cpu| { 0 })]
}

/// IUnknown for surfaces and their texture interfaces, which count references:
/// the engine makes and releases thousands of textures on each level load, and
/// with nothing freed the game's heap filled after about 30 loads (Steam Deck, 2026-12-11).
fn counted() -> [Method; 3] {
    [
        method!(0x00, 3, |cpu| { query_interface(cpu) }),
        method!(0x04, 1, |cpu| { let this = cpu.arg(0); add_ref(d3d(cpu), this) }),
        method!(0x08, 1, |cpu| { let this = cpu.arg(0); release(cpu, this) }),
    ]
}

/// One more reference to a surface, or to the surface behind a texture interface.
/// Anything else (DirectDraw, the device, ...) isn't counted: returns 1.
fn add_ref(state: &mut D3d, object: u32) -> u32 {
    let surface = state.texture_objects.get(&object).copied().unwrap_or(object);
    match state.surfaces.get_mut(&surface) {
        Some(entry) => {
            entry.references += 1;
            entry.references
        }
        None => 1,
    }
}

/// One reference fewer; at none the surface is freed, unless it is a part of a
/// complex surface (freed with that) or the screen or the device's target.
fn release(cpu: &mut Cpu, object: u32) -> u32 {
    let state = d3d(cpu);
    let surface = state.texture_objects.get(&object).copied().unwrap_or(object);
    let Some(entry) = state.surfaces.get_mut(&surface) else { return 0 };
    entry.references = entry.references.saturating_sub(1);
    let (left, part) = (entry.references, entry.part_of != 0);
    if left == 0 && !part && surface != state.primary && surface != state.target {
        free_surface(cpu, surface);
    }
    left
}

/// Frees a surface: its pixels, its copy on the card, its texture interface, the
/// parts made along with it, and its references to surfaces attached to it.
/// A render target's framebuffer stays (the device's surfaces aren't freed).
fn free_surface(cpu: &mut Cpu, object: u32) {
    let state = d3d(cpu);
    let Some(surface) = state.surfaces.remove(&object) else { return };
    state.freed += 1;
    if surface.texture_object != 0 {
        state.texture_objects.remove(&surface.texture_object);
    }
    if state.stages.iter().any(|s| s.texture == object) {
        with(cpu, |cpu, state| {
            state.flush(cpu);
            for stage in state.stages.iter_mut().filter(|s| s.texture == object) {
                stage.texture = 0;
            }
        });
    }
    if surface.texture != 0 {
        if let Some(renderer) = d3d(cpu).renderer.as_mut() {
            renderer.textures_to_delete.push(surface.texture);
        }
    }
    for other in surface.attached {
        let part = d3d(cpu).surfaces.get(&other).is_some_and(|s| s.part_of == object || s.part_of == surface.part_of && s.part_of != 0);
        if part {
            free_surface(cpu, other);
        } else {
            release(cpu, other);
        }
    }
    for block in [surface.pixels, surface.texture_object, object] {
        if block != 0 {
            cpu.release(block);
        }
    }
}

fn vtable(cpu: &mut Cpu, name: &'static str) -> u32 {
    if let Some(table) = d3d(cpu).vtables.get(name) {
        return *table;
    }
    let (slots, methods): (u32, Vec<Method>) = match name {
        "IDirectDraw" => (32, display_methods(false)),
        "IDirectDraw4" => (32, display_methods(true)),
        "IDirectDrawSurface4" => (48, surface_methods()),
        "IDirectDrawPalette" => (8, palette_methods()),
        "IDirectDrawGammaControl" => (5, gamma_methods()),
        "IDirectDrawClipper" => (12, clipper_methods()),
        "IDirect3D3" => (12, direct3d_methods()),
        "IDirect3DDevice3" => (48, device_methods()),
        "IDirect3DViewport3" => (24, viewport_methods()),
        "IDirect3DMaterial3" => (8, material_methods()),
        "IDirect3DLight" => (8, unknown().to_vec()),
        "IDirect3DTexture2" => (8, texture_methods()),
        "IDirect3DVertexBuffer" => (10, vertex_buffer_methods()),
        _ => unreachable!(),
    };
    let table = super::ddraw::build_vtable(cpu, name, slots, &methods);
    d3d(cpu).vtables.insert(name, table);
    table
}

fn object(cpu: &mut Cpu, name: &'static str) -> u32 {
    let table = vtable(cpu, name);
    super::ddraw::object(cpu, table)
}

/// QueryInterface: DirectDraw hands out the later DirectDraw and Direct3D
/// interfaces, and a surface its texture interface. Anything else is this.
fn query_interface(cpu: &mut Cpu) -> u32 {
    let (this, id, out) = (cpu.arg(0), cpu.arg(1), cpu.arg(2));
    let wanted = cpu.r32(id);
    if traced(cpu) {
        println!("  QueryInterface {this:#x} for {wanted:#010x}");
    }
    let found = match wanted {
        IID_DIRECTDRAW4 | IID_DIRECTDRAW2 => object(cpu, "IDirectDraw4"),
        IID_DIRECTDRAW => this,
        IID_DIRECT3D3 | IID_DIRECT3D2 | IID_DIRECT3D => object(cpu, "IDirect3D3"),
        IID_TEXTURE2 | IID_TEXTURE => {
            let surface = d3d(cpu).texture_objects.get(&this).copied().unwrap_or(this);
            texture_object(cpu, surface)
        }
        IID_GAMMA_CONTROL => object(cpu, "IDirectDrawGammaControl"),
        _ => this,
    };
    if found == 0 {
        cpu.w32(out, 0);
        return E_NOINTERFACE;
    }
    // As in COM: the interface handed out is one more reference (counted for surfaces).
    add_ref(d3d(cpu), found);
    cpu.w32(out, found);
    OK
}

fn texture_object(cpu: &mut Cpu, surface: u32) -> u32 {
    if let Some(existing) = d3d(cpu).surfaces.get(&surface).map(|s| s.texture_object).filter(|&t| t != 0) {
        return existing;
    }
    let object = object(cpu, "IDirect3DTexture2");
    let state = d3d(cpu);
    state.texture_objects.insert(object, surface);
    if let Some(entry) = state.surfaces.get_mut(&surface) {
        entry.texture_object = object;
    }
    object
}

/// The surface a texture interface (or a surface) stands for.
fn surface_of_texture(cpu: &mut Cpu, object: u32) -> u32 {
    d3d(cpu).texture_objects.get(&object).copied().unwrap_or(object)
}

// ---------------------------------------------------------------- DirectDraw

/// The display modes offered: the common sizes, wide ones included (16:10
/// too), and the desktop's, in 16 and 32 bits, smallest first.
pub fn display_modes(desktop: Option<(u32, u32)>) -> Vec<(u32, u32)> {
    let mut modes = vec![(640, 480), (800, 600), (1024, 768), (1280, 720), (1280, 800), (1280, 960), (1280, 1024), (1366, 768), (1440, 900), (1600, 900), (1600, 1200), (1680, 1050), (1920, 1080), (1920, 1200), (2560, 1080), (2560, 1440), (2560, 1600), (2880, 1800), (3440, 1440), (3840, 2160), (3840, 2400)];
    if let Some((w, h)) = std::env::var("RECOMP_RESOLUTION").ok().and_then(|text| {
        let (w, h) = text.split_once('x')?;
        Some((w.parse().ok()?, h.parse().ok()?))
    }) {
        modes.push((w, h));
    }
    // The game needs 640x480 at least.
    modes.extend(desktop.filter(|&(w, h)| w >= 640 && h >= 480));
    modes.sort_unstable();
    modes.dedup();
    modes
}

fn write_surface_description(cpu: &mut Cpu, at: u32, surface: &Surface) {
    let size = if cpu.r32(at) == DESC1_SIZE { DESC1_SIZE } else { DESC_SIZE };
    cpu.fill(at, size, 0);
    cpu.w32(at, size);
    let mut flags = DDSD_CAPS | DDSD_HEIGHT | DDSD_WIDTH | DDSD_PITCH | DDSD_PIXELFORMAT;
    if surface.format.depth {
        flags |= DDSD_ZBUFFERBITDEPTH;
        cpu.w32(at + 0x18, surface.format.bits);
    }
    if surface.pixels != 0 {
        flags |= DDSD_LPSURFACE;
    }
    cpu.w32(at + 4, flags);
    cpu.w32(at + 8, surface.height);
    cpu.w32(at + 12, surface.width);
    cpu.w32(at + 16, surface.pitch);
    cpu.w32(at + 0x24, surface.pixels);
    if let Some((low, high)) = surface.key {
        cpu.w32(at + 0x40, low);
        cpu.w32(at + 0x44, high);
    }
    surface.format.write(cpu, at + PIXEL_FORMAT);
    cpu.w32(at + CAPS, surface.caps);
}

fn enumerate_modes(cpu: &mut Cpu) -> u32 {
    let (context, callback) = (cpu.arg(3), cpu.arg(4));
    let description = cpu.allocate(DESC_SIZE);
    let desktop = cpu.host.video.as_ref().and_then(|video| video.desktop());
    'all: for (width, height) in display_modes(desktop) {
        for format in [Format::RGB565, Format::XRGB8888] {
            let mode = Surface { width, height, format, pitch: width * format.bytes(), ..Surface::default() };
            cpu.w32(description, DESC_SIZE);
            write_surface_description(cpu, description, &mode);
            cpu.w32(description + 0x18, 60); // refresh rate
            let answer = super::call_guest(cpu, callback, &[description, context]);
            if traced(cpu) {
                let limits = cpu.r32(context + 4);
                let words: Vec<String> = (0..5).map(|i| format!("{:#x}", cpu.r32(limits + i * 4))).collect();
                println!("  mode {width}x{height}x{}: callback {callback:#x} answered {answer}, limits {}", format.bits, words.join(" "));
            }
            if answer == 0 {
                break 'all;
            }
        }
    }
    cpu.release(description);
    OK
}

fn display_caps(cpu: &mut Cpu, at: u32) {
    if at == 0 {
        return;
    }
    const CAPS_3D: u32 = 0x1;
    const CAPS_BLT: u32 = 0x40;
    const CAPS_BLTCOLORFILL: u32 = 0x0400_0000;
    const CAPS_BLTSTRETCH: u32 = 0x0200_0000;
    const CAPS_COLORKEY: u32 = 0x0040_0000;
    const CAPS_ZBLTS: u32 = 0x0010_0000;
    const CAPS2_WIDESURFACES: u32 = 0x1000;
    const CAPS2_CANRENDERWINDOWED: u32 = 0x80000;
    // The game's Options page greys its Brightness/Gamma bar out without it.
    const CAPS2_PRIMARYGAMMA: u32 = 0x20000;
    let size = cpu.r32(at).max(0x17c);
    cpu.fill(at + 4, size - 4, 0);
    cpu.w32(at + 4, CAPS_3D | CAPS_BLT | CAPS_BLTCOLORFILL | CAPS_BLTSTRETCH | CAPS_COLORKEY | CAPS_ZBLTS);
    cpu.w32(at + 8, CAPS2_WIDESURFACES | CAPS2_CANRENDERWINDOWED | CAPS2_PRIMARYGAMMA);
    cpu.w32(at + 0x0c, 0x0000_0001); // CKEYCAPS_DESTBLT ... enough for the game
    cpu.w32(at + 0x10, 0); // FX caps
    cpu.w32(at + 0x18, 0x400 | 0x200 | 0x100); // Z buffer depths 16, 24, 32
    cpu.w32(at + 0x3c, 256 << 20); // video memory total
    cpu.w32(at + 0x40, 255 << 20); // and free
    // ddsCaps: what surfaces can be made.
    cpu.w32(at + 0x68, CAPS_TEXTURE | CAPS_3DDEVICE | CAPS_ZBUFFER | CAPS_MIPMAP | CAPS_VIDEOMEMORY | CAPS_PRIMARY | CAPS_FLIP | CAPS_BACKBUFFER);
}

fn display_methods(fourth: bool) -> Vec<Method> {
    let mut methods = unknown().to_vec();
    methods.extend([
        method!(0x10, 4, |cpu| { let out = cpu.arg(2); let clipper = object(cpu, "IDirectDrawClipper"); cpu.w32(out, clipper); OK }),
        method!(0x14, 5, |cpu| { create_palette(cpu) }),
        method!(0x18, 4, |cpu| { create_surface(cpu) }),
        method!(0x20, 5, |cpu| { enumerate_modes(cpu) }),
        method!(0x28, 1, |_cpu| { OK }),
        method!(0x2c, 3, |cpu| { let (a, b) = (cpu.arg(1), cpu.arg(2)); display_caps(cpu, a); display_caps(cpu, b); OK }),
        method!(0x30, 2, |cpu| {
            let at = cpu.arg(1);
            let (w, h, bits) = d3d(cpu).display;
            let format = if bits == 32 { Format::XRGB8888 } else { Format::RGB565 };
            let mode = Surface { width: w, height: h, format, pitch: w * format.bytes(), ..Surface::default() };
            write_surface_description(cpu, at, &mode);
            OK
        }),
        method!(0x3c, 2, |cpu| { let at = cpu.arg(1); cpu.w32(at, 60); OK }),
        method!(0x40, 2, |cpu| { let at = cpu.arg(1); cpu.w32(at, 0); OK }),
        method!(0x44, 2, |cpu| { let at = cpu.arg(1); cpu.w32(at, 0); OK }),
        method!(0x4c, 1, |_cpu| { OK }),
        method!(0x50, 3, |_cpu| { OK }),
        method!(0x58, 3, |_cpu| { OK }),
        method!(0x5c, 4, |cpu| {
            let (total, free) = (cpu.arg(2), cpu.arg(3));
            if total != 0 { cpu.w32(total, 256 << 20); }
            if free != 0 { cpu.w32(free, 255 << 20); }
            OK
        }),
        method!(0x64, 1, |_cpu| { OK }),
        method!(0x68, 1, |_cpu| { OK }),
        method!(0x6c, 3, |cpu| {
            // DDDEVICEIDENTIFIER: driver and description strings, ids zero.
            let at = cpu.arg(1);
            cpu.fill(at, 0x428, 0);
            cpu.write_string(at, "recomp");
            cpu.write_string(at + 0x200, "Direct3D on OpenGL");
            OK
        }),
    ]);
    // SetDisplayMode: the first interface takes width, height and bits; the
    // later ones add the refresh rate and flags.
    methods.push(if fourth { method!(0x54, 6, |cpu| { set_display_mode(cpu) }) } else { method!(0x54, 4, |cpu| { set_display_mode(cpu) }) });
    methods
}

fn set_display_mode(cpu: &mut Cpu) -> u32 {
    let (width, height, bits) = (cpu.arg(1), cpu.arg(2), cpu.arg(3));
    println!("display mode {width}x{height}x{bits}");
    d3d(cpu).display = (width, height, bits);
    cpu.host.display = (width, height);
    if let Some(video) = cpu.host.video.as_mut() {
        video.set_shape(width as i32, height as i32);
    }
    OK
}

fn create_palette(cpu: &mut Cpu) -> u32 {
    let (entries, out) = (cpu.arg(2), cpu.arg(3));
    let palette = object(cpu, "IDirectDrawPalette");
    let colors: Vec<u32> = (0..256).map(|i| if entries != 0 { palette_entry(cpu, entries + i * 4) } else { 0xff00_0000 }).collect();
    d3d(cpu).palettes.insert(palette, colors);
    cpu.w32(out, palette);
    OK
}

/// A PALETTEENTRY (red, green, blue, flags) as 0xAARRGGBB.
fn palette_entry(cpu: &Cpu, at: u32) -> u32 {
    0xff00_0000 | (cpu.r8(at) as u32) << 16 | (cpu.r8(at + 1) as u32) << 8 | cpu.r8(at + 2) as u32
}

fn palette_methods() -> Vec<Method> {
    let mut methods = unknown().to_vec();
    methods.extend([
        method!(0x0c, 2, |cpu| { let at = cpu.arg(1); cpu.w32(at, 0x4); OK }),
        method!(0x10, 5, |cpu| {
            let (this, start, count, out) = (cpu.arg(0), cpu.arg(2), cpu.arg(3), cpu.arg(4));
            let colors = d3d(cpu).palettes.get(&this).cloned().unwrap_or_default();
            for (index, color) in colors.iter().enumerate().skip(start as usize).take(count as usize) {
                let at = out + (index as u32 - start) * 4;
                cpu.w32(at, (color >> 16 & 255) | (color & 0xff00) | (color & 255) << 16);
            }
            OK
        }),
        method!(0x18, 5, |cpu| {
            let (this, start, count, entries) = (cpu.arg(0), cpu.arg(2), cpu.arg(3), cpu.arg(4));
            let values: Vec<u32> = (0..count.min(256u32.saturating_sub(start))).map(|i| palette_entry(cpu, entries + i * 4)).collect();
            let state = d3d(cpu);
            if let Some(colors) = state.palettes.get_mut(&this) {
                for (index, value) in values.into_iter().enumerate() {
                    colors[start as usize + index] = value;
                }
            }
            // Textures that use it are made again.
            for surface in state.surfaces.values_mut().filter(|s| s.palette == this) {
                surface.dirty = true;
            }
            OK
        }),
    ]);
    methods
}

/// IDirectDrawGammaControl, which the engine asks the screen's surface for.
fn gamma_methods() -> Vec<Method> {
    let mut methods = unknown().to_vec();
    methods.extend([
        // GetGammaRamp and SetGammaRamp: flags, then the ramp.
        method!(0x0c, 3, |cpu| { let at = cpu.arg(2); get_gamma(cpu, at) }),
        method!(0x10, 3, |cpu| { let at = cpu.arg(2); set_gamma(cpu, at) }),
    ]);
    methods
}

fn get_gamma(cpu: &mut Cpu, at: u32) -> u32 {
    if at == 0 {
        return E_INVALIDARG;
    }
    d3d(cpu).gamma.clone().unwrap_or_else(Ramp::even).write(cpu, at);
    OK
}

fn set_gamma(cpu: &mut Cpu, at: u32) -> u32 {
    if at == 0 {
        return E_INVALIDARG;
    }
    let ramp = Ramp::read(cpu, at);
    d3d(cpu).gamma = (!ramp.changes_nothing()).then_some(ramp);
    OK
}

fn clipper_methods() -> Vec<Method> {
    let mut methods = unknown().to_vec();
    methods.extend([
        method!(0x0c, 4, |_cpu| { OK }),
        method!(0x1c, 3, |_cpu| { OK }),
        method!(0x20, 3, |_cpu| { OK }),
        method!(0x24, 3, |_cpu| { OK }),
    ]);
    methods
}

fn new_surface(cpu: &mut Cpu, width: u32, height: u32, format: Format, caps: u32) -> u32 {
    let object = object(cpu, "IDirectDrawSurface4");
    let pitch = (width * format.bytes() + 3) & !3;
    let surface = Surface { width: width.max(1), height: height.max(1), format, caps, pitch, references: 1, ..Surface::default() };
    d3d(cpu).surfaces.insert(object, surface);
    object
}

/// Makes guest memory for a surface's pixels, the first time they're needed.
fn pixels(cpu: &mut Cpu, object: u32) -> u32 {
    let (existing, size) = {
        let surface = &d3d(cpu).surfaces[&object];
        (surface.pixels, surface.pitch * surface.height)
    };
    if existing != 0 {
        return existing;
    }
    let block = cpu.allocate(size);
    cpu.fill(block, size, 0);
    d3d(cpu).surfaces.get_mut(&object).unwrap().pixels = block;
    block
}

fn create_surface(cpu: &mut Cpu) -> u32 {
    let (description, out) = (cpu.arg(1), cpu.arg(2));
    let flags = cpu.r32(description + 4);
    let mut caps = cpu.r32(description + CAPS);
    let (display_width, display_height, bits) = d3d(cpu).display;
    let display_format = if bits == 32 { Format::XRGB8888 } else { Format::RGB565 };
    let (mut width, mut height) = (cpu.r32(description + 12), cpu.r32(description + 8));
    let mut format = if flags & DDSD_PIXELFORMAT != 0 { Format::read(cpu, description + PIXEL_FORMAT) } else { display_format };
    if caps & CAPS_ZBUFFER != 0 && flags & DDSD_PIXELFORMAT == 0 {
        let depth = cpu.r32(description + 0x18);
        format = Format { bits: if depth == 0 { 16 } else { depth }, masks: [0xffff, 0, 0, 0], palette: false, depth: true, bump: false };
    }
    if caps & CAPS_ZBUFFER != 0 && !format.depth {
        format = Format::Z16;
    }
    if caps & CAPS_PRIMARY != 0 {
        (width, height) = (display_width, display_height);
        format = display_format;
    }
    if caps & CAPS_SYSTEMMEMORY == 0 {
        caps |= CAPS_VIDEOMEMORY | CAPS_LOCALVIDMEM;
    }
    let surface = new_surface(cpu, width, height, format, caps);
    if traced(cpu) {
        let pixel_flags = if flags & DDSD_PIXELFORMAT != 0 { cpu.r32(description + PIXEL_FORMAT + 4) } else { 0 };
        println!("  surface {surface:#x}: {width}x{height}, {} bits, caps {caps:#x}{}, pixel flags {pixel_flags:#x}, masks {:x?}", format.bits, if format.depth { ", depth" } else { "" }, format.masks);
    }
    if caps & CAPS_PRIMARY != 0 {
        d3d(cpu).primary = surface;
        let count = if flags & DDSD_BACKBUFFERCOUNT != 0 { cpu.r32(description + 0x14) } else { 0 };
        if count > 0 {
            let back = new_surface(cpu, width, height, format, CAPS_BACKBUFFER | CAPS_3DDEVICE | CAPS_FLIP | CAPS_VIDEOMEMORY | CAPS_LOCALVIDMEM);
            d3d(cpu).surfaces.get_mut(&back).unwrap().part_of = surface;
            d3d(cpu).surfaces.get_mut(&surface).unwrap().attached.push(back);
            d3d(cpu).surfaces.get_mut(&surface).unwrap().caps |= CAPS_FRONTBUFFER | CAPS_FLIP;
        }
    }
    // A mip map chain: each level half the size of the one before.
    if caps & CAPS_MIPMAP != 0 && caps & CAPS_COMPLEX != 0 {
        let count = if flags & DDSD_MIPMAPCOUNT != 0 { cpu.r32(description + 0x18) } else {
            32 - width.max(height).max(1).leading_zeros()
        };
        let mut previous = surface;
        let (mut w, mut h) = (width, height);
        for _ in 1..count {
            w = (w / 2).max(1);
            h = (h / 2).max(1);
            let level = new_surface(cpu, w, h, format, caps & !CAPS_COMPLEX);
            d3d(cpu).surfaces.get_mut(&level).unwrap().part_of = surface;
            d3d(cpu).surfaces.get_mut(&previous).unwrap().attached.push(level);
            previous = level;
        }
    }
    cpu.w32(out, surface);
    OK
}

// ---------------------------------------------------------------- Surfaces

fn surface_methods() -> Vec<Method> {
    let mut methods = counted().to_vec();
    methods.extend([
        // AddAttachedSurface: the surface holds a reference to the one attached (a Z buffer).
        method!(0x0c, 2, |cpu| {
            let (this, other) = (cpu.arg(0), cpu.arg(1));
            let state = d3d(cpu);
            if let Some(surface) = state.surfaces.get_mut(&this) {
                surface.attached.push(other);
                add_ref(state, other);
            }
            OK
        }),
        method!(0x14, 6, |cpu| { blt(cpu) }),
        method!(0x18, 4, |_cpu| { OK }),
        method!(0x1c, 6, |cpu| { blt_fast(cpu) }),
        // DeleteAttachedSurface: gives back the reference AddAttachedSurface took.
        method!(0x20, 3, |cpu| {
            let (this, other) = (cpu.arg(0), cpu.arg(2));
            let state = d3d(cpu);
            let attached = state.surfaces.get(&this).is_some_and(|s| s.attached.contains(&other));
            let part = state.surfaces.get(&other).is_some_and(|s| s.part_of != 0);
            if attached {
                state.surfaces.get_mut(&this).unwrap().attached.retain(|&a| a != other);
                if !part {
                    release(cpu, other);
                }
            }
            OK
        }),
        // EnumAttachedSurfaces: each surface handed to the callback is a reference
        // the game releases, as with GetAttachedSurface.
        method!(0x24, 3, |cpu| {
            let (this, context, callback) = (cpu.arg(0), cpu.arg(1), cpu.arg(2));
            let attached = d3d(cpu).surfaces.get(&this).map(|s| s.attached.clone()).unwrap_or_default();
            let description = cpu.allocate(DESC_SIZE);
            for other in attached {
                if !d3d(cpu).surfaces.contains_key(&other) {
                    continue;
                }
                add_ref(d3d(cpu), other);
                cpu.w32(description, DESC_SIZE);
                with(cpu, |cpu, state| write_surface_description(cpu, description, &state.surfaces[&other]));
                if super::call_guest(cpu, callback, &[other, description, context]) == 0 {
                    break;
                }
            }
            cpu.release(description);
            OK
        }),
        method!(0x2c, 3, |cpu| { flip(cpu) }),
        method!(0x30, 3, |cpu| { get_attached(cpu) }),
        method!(0x34, 2, |_cpu| { OK }),
        method!(0x38, 2, |cpu| {
            let (this, at) = (cpu.arg(0), cpu.arg(1));
            let caps = d3d(cpu).surfaces.get(&this).map_or(0, |s| s.caps);
            cpu.fill(at, 16, 0);
            cpu.w32(at, caps);
            OK
        }),
        method!(0x3c, 2, |cpu| { let at = cpu.arg(1); cpu.w32(at, 0); DDERR_NOTFOUND }),
        method!(0x40, 3, |cpu| {
            let (this, at) = (cpu.arg(0), cpu.arg(2));
            match d3d(cpu).surfaces.get(&this).and_then(|s| s.key) {
                Some((low, high)) => { cpu.w32(at, low); cpu.w32(at + 4, high); OK }
                None => DDERR_NOTFOUND,
            }
        }),
        method!(0x44, 2, |cpu| { let at = cpu.arg(1); cpu.w32(at, 0x50); OK }),
        method!(0x48, 2, |_cpu| { OK }),
        method!(0x50, 2, |cpu| {
            let (this, at) = (cpu.arg(0), cpu.arg(1));
            let palette = d3d(cpu).surfaces.get(&this).map_or(0, |s| s.palette);
            cpu.w32(at, palette);
            if palette == 0 { DDERR_NOTFOUND } else { OK }
        }),
        method!(0x54, 2, |cpu| {
            let (this, at) = (cpu.arg(0), cpu.arg(1));
            let format = d3d(cpu).surfaces.get(&this).map(|s| s.format).unwrap_or_default();
            format.write(cpu, at);
            OK
        }),
        method!(0x58, 2, |cpu| {
            let (this, at) = (cpu.arg(0), cpu.arg(1));
            with(cpu, |cpu, state| if let Some(surface) = state.surfaces.get(&this) { write_surface_description(cpu, at, surface) });
            OK
        }),
        method!(0x5c, 3, |_cpu| { OK }),
        method!(0x60, 1, |_cpu| { OK }),
        method!(0x64, 5, |cpu| { lock(cpu) }),
        method!(0x68, 2, |_cpu| { OK }),
        method!(0x6c, 1, |_cpu| { OK }),
        method!(0x70, 2, |_cpu| { OK }),
        method!(0x74, 3, |cpu| {
            const DDCKEY_SRCBLT: u32 = 8;
            let (this, flags, at) = (cpu.arg(0), cpu.arg(1), cpu.arg(2));
            if flags & DDCKEY_SRCBLT != 0 {
                let key = (at != 0).then(|| (cpu.r32(at), cpu.r32(at + 4)));
                if let Some(surface) = d3d(cpu).surfaces.get_mut(&this) {
                    surface.key = key;
                    surface.dirty = true;
                }
            }
            OK
        }),
        method!(0x7c, 2, |cpu| {
            let (this, palette) = (cpu.arg(0), cpu.arg(1));
            if let Some(surface) = d3d(cpu).surfaces.get_mut(&this) {
                surface.palette = palette;
                surface.dirty = true;
            }
            OK
        }),
        method!(0x80, 2, |cpu| { unlock(cpu) }),
        method!(0x90, 2, |cpu| { let at = cpu.arg(1); let display = object(cpu, "IDirectDraw4"); cpu.w32(at, display); OK }),
        method!(0x94, 2, |_cpu| { OK }),
        method!(0x98, 2, |_cpu| { OK }),
        method!(0xa0, 5, |_cpu| { OK }),
        method!(0xa4, 4, |_cpu| { DDERR_NOTFOUND }),
        method!(0xa8, 2, |_cpu| { OK }),
        method!(0xac, 2, |cpu| { let at = cpu.arg(1); cpu.w32(at, 1); OK }),
        method!(0xb0, 1, |_cpu| { OK }),
    ]);
    methods
}

fn get_attached(cpu: &mut Cpu) -> u32 {
    let (this, caps_at, out) = (cpu.arg(0), cpu.arg(1), cpu.arg(2));
    let wanted = cpu.r32(caps_at);
    let state = d3d(cpu);
    let attached = state.surfaces.get(&this).map(|s| s.attached.clone()).unwrap_or_default();
    let found = attached.into_iter().find(|other| state.surfaces.get(other).is_some_and(|s| s.caps & wanted == wanted || (wanted & CAPS_BACKBUFFER != 0 && s.caps & CAPS_BACKBUFFER != 0)));
    if let Some(other) = found {
        add_ref(state, other);
    }
    cpu.w32(out, found.unwrap_or(0));
    if found.is_some() { OK } else { DDERR_NOTFOUND }
}

fn is_target(surface: &Surface) -> bool {
    surface.caps & (CAPS_PRIMARY | CAPS_BACKBUFFER | CAPS_3DDEVICE) != 0 && !surface.format.depth
}

fn lock(cpu: &mut Cpu) -> u32 {
    let (this, description) = (cpu.arg(0), cpu.arg(2));
    if !d3d(cpu).surfaces.contains_key(&this) {
        return DDERR_INVALIDPARAMS;
    }
    let at = pixels(cpu, this);
    let scripted = cpu.host.script.scripted;
    with(cpu, |cpu, state| {
        let mut copied = false;
        // A render target's pixels are on the card: read them back.
        if is_target(&state.surfaces[&this]) {
            state.flush(cpu);
            let target = state.target_of(this);
            if let (Some(renderer), Some(target)) = (state.renderer.as_mut(), target) {
                let surface = &state.surfaces[&this];
                renderer.read_back(cpu, target, at, surface.pitch, surface.format, surface.width, surface.height);
                copied = true;
            }
            state.surfaces.get_mut(&this).unwrap().locked_target = true;
        } else if state.surfaces[&this].format.depth {
            copied = read_depth_back(cpu, state, this, at);
        }
        if scripted {
            let surface = &state.surfaces[&this];
            let kind = if surface.format.depth { "depth surface" } else if is_target(surface) { "render target" } else { "texture or plain surface" };
            super::asked::read(kind, is_target(surface) || surface.format.depth, copied);
        }
        write_surface_description(cpu, description, &state.surfaces[&this]);
    });
    OK
}

/// For mods: the part (left, top, right, bottom) of a depth buffer that a `Lock` of it has to
/// fill, all of it with `None`. Reading the whole depth back from the card is slow at high
/// resolutions, and the game locks all of it to look at a few pixels (the lens flares).
pub fn set_depth_area(cpu: &mut Cpu, area: Option<[i32; 4]>) {
    d3d(cpu).depth_area = area;
}

/// Copies the card's depth into a locked depth surface's guest memory at `at`; false when
/// there is none to copy.
fn read_depth_back(cpu: &mut Cpu, state: &mut D3d, object: u32, at: u32) -> bool {
    let Some(target) = state.depth_target(object) else { return false };
    let area = state.depth_area;
    let Some(renderer) = state.renderer.as_mut() else { return false };
    let surface = &state.surfaces[&object];
    let (width, height) = (renderer.targets[target].width.min(surface.width as i32), renderer.targets[target].height.min(surface.height as i32));
    let Some([left, top, right, bottom]) = area_within(area, width, height) else { return true };
    let mut depths = renderer.read_depth(target, [left, top, right, bottom]).into_iter();
    for y in top..bottom {
        for x in left..right {
            let value = depth_value(depths.next().unwrap_or(1.0), surface.format.masks[0]);
            write_pixel(cpu, at + y as u32 * surface.pitch, x as u32, surface.format.bytes(), value);
        }
    }
    true
}

/// The part of `area` (everything with `None`) inside a surface, `None` when there is none.
fn area_within(area: Option<[i32; 4]>, width: i32, height: i32) -> Option<[i32; 4]> {
    let [left, top, right, bottom] = area.unwrap_or([0, 0, width, height]);
    let inside = [left.max(0), top.max(0), right.min(width), bottom.min(height)];
    (inside[0] < inside[2] && inside[1] < inside[3]).then_some(inside)
}

/// A depth from 0 (near) to 1 (far) as a depth surface with this mask holds it.
fn depth_value(depth: f32, mask: u32) -> u32 {
    if mask == 0 {
        return 0;
    }
    let shift = mask.trailing_zeros();
    ((depth.clamp(0.0, 1.0) as f64 * (mask >> shift) as f64).round() as u32) << shift
}

fn unlock(cpu: &mut Cpu) -> u32 {
    let this = cpu.arg(0);
    with(cpu, |cpu, state| {
        let Some(surface) = state.surfaces.get_mut(&this) else { return };
        surface.dirty = true;
        if std::mem::replace(&mut surface.locked_target, false) {
            let (pixels, pitch, format, width, height) = (surface.pixels, surface.pitch, surface.format, surface.width, surface.height);
            if let Some(target) = state.target_of(this) {
                if let Some(renderer) = state.renderer.as_mut() {
                    renderer.write_back(cpu, target, pixels, pitch, format, width, height);
                }
            }
        }
    });
    OK
}

impl D3d {
    /// The renderer, made once there is OpenGL.
    fn renderer(&mut self, cpu: &Cpu) -> Option<&mut Renderer> {
        if self.renderer.is_none() {
            let gl = self.gl.or_else(|| cpu.host.video.as_ref().and_then(|video| video.gl()))?;
            self.gl = Some(gl);
            match Renderer::new(gl, row_msaa(cpu)) {
                Ok(renderer) => self.renderer = Some(renderer),
                Err(problem) => {
                    eprintln!("Direct3D can't draw: {problem}");
                    return None;
                }
            }
        }
        self.renderer.as_mut()
    }

    /// The framebuffer of a surface the game renders to, made on first use.
    fn target_of(&mut self, object: u32) -> Option<usize> {
        let (width, height, existing) = {
            let surface = self.surfaces.get(&object)?;
            (surface.width, surface.height, surface.target)
        };
        if existing.is_some() {
            return existing;
        }
        let renderer = self.renderer.as_mut()?;
        let index = renderer.add_target(width as i32, height as i32).ok()?;
        self.surfaces.get_mut(&object)?.target = Some(index);
        Some(index)
    }

    /// The framebuffer whose depth a depth surface stands for: that of the surface it is
    /// attached to, else the device's.
    fn depth_target(&self, object: u32) -> Option<usize> {
        let owner = self.surfaces.values().find(|surface| surface.target.is_some() && surface.attached.contains(&object));
        owner.or_else(|| self.surfaces.get(&self.target))?.target
    }

    fn flush(&mut self, _cpu: &mut Cpu) {
        if let Some(renderer) = self.renderer.as_mut() {
            renderer.flush();
        }
    }
}

const BLT_COLORFILL: u32 = 0x400;
const BLT_DEPTHFILL: u32 = 0x0200_0000;
const BLT_KEYSRC: u32 = 0x8000;
const BLTFAST_SRCCOLORKEY: u32 = 1;

fn rectangle(cpu: &Cpu, at: u32, width: u32, height: u32) -> [i32; 4] {
    if at == 0 {
        [0, 0, width as i32, height as i32]
    } else {
        [cpu.r32(at) as i32, cpu.r32(at + 4) as i32, cpu.r32(at + 8) as i32, cpu.r32(at + 12) as i32]
    }
}

fn blt(cpu: &mut Cpu) -> u32 {
    let (this, target_rect, source, source_rect, flags, fx) = (cpu.arg(0), cpu.arg(1), cpu.arg(2), cpu.arg(3), cpu.arg(4), cpu.arg(5));
    if flags & (BLT_COLORFILL | BLT_DEPTHFILL) != 0 {
        let value = cpu.r32(fx + 0x50);
        return fill(cpu, this, target_rect, value, flags & BLT_DEPTHFILL != 0);
    }
    if source == 0 {
        return OK;
    }
    copy(cpu, this, target_rect, None, source, source_rect, flags & BLT_KEYSRC != 0)
}

fn blt_fast(cpu: &mut Cpu) -> u32 {
    let (this, x, y, source, source_rect, flags) = (cpu.arg(0), cpu.arg(1), cpu.arg(2), cpu.arg(3), cpu.arg(4), cpu.arg(5));
    copy(cpu, this, 0, Some((x as i32, y as i32)), source, source_rect, flags & BLTFAST_SRCCOLORKEY != 0)
}

fn fill(cpu: &mut Cpu, this: u32, rect_at: u32, value: u32, depth: bool) -> u32 {
    with(cpu, |cpu, state| {
        let Some(surface) = state.surfaces.get(&this) else { return };
        let rect = rectangle(cpu, rect_at, surface.width, surface.height);
        let (format, target, width, height, pitch) = (surface.format, is_target(surface), surface.width, surface.height, surface.pitch);
        if depth || format.depth {
            if let Some(renderer) = state.renderer.as_mut() {
                let target = state.target;
                let index = state.surfaces.get(&target).and_then(|s| s.target);
                if let Some(index) = index {
                    renderer.flush();
                    renderer.clear(index, None, Some(1.0), None);
                }
            }
            return;
        }
        if target {
            state.renderer(cpu);
            if let Some(index) = state.target_of(this) {
                let renderer = state.renderer.as_mut().unwrap();
                renderer.flush();
                renderer.clear(index, Some(format.decode(value)), None, Some(rect));
            }
            return;
        }
        let pixels = pixels_in(cpu, state, this);
        for y in rect[1].max(0)..rect[3].min(height as i32) {
            for x in rect[0].max(0)..rect[2].min(width as i32) {
                write_pixel(cpu, pixels + y as u32 * pitch, x as u32, format.bytes(), value);
            }
        }
        state.surfaces.get_mut(&this).unwrap().dirty = true;
    });
    OK
}

/// A surface's pixels, made on first use; 0 for a surface already freed.
fn pixels_in(cpu: &mut Cpu, state: &mut D3d, object: u32) -> u32 {
    let Some(surface) = state.surfaces.get_mut(&object) else { return 0 };
    if surface.pixels == 0 {
        let size = surface.pitch * surface.height;
        let block = cpu.allocate(size);
        cpu.fill(block, size, 0);
        surface.pixels = block;
    }
    surface.pixels
}

fn read_pixel(cpu: &Cpu, row: u32, x: u32, bytes: u32) -> u32 {
    match bytes {
        1 => cpu.r8(row + x) as u32,
        2 => cpu.r16(row + x * 2) as u32,
        3 => cpu.r16(row + x * 3) as u32 | (cpu.r8(row + x * 3 + 2) as u32) << 16,
        _ => cpu.r32(row + x * 4),
    }
}

fn write_pixel(cpu: &mut Cpu, row: u32, x: u32, bytes: u32, value: u32) {
    match bytes {
        1 => cpu.w8(row + x, value as u8),
        2 => cpu.w16(row + x * 2, value as u16),
        3 => {
            cpu.w16(row + x * 3, value as u16);
            cpu.w8(row + x * 3 + 2, (value >> 16) as u8);
        }
        _ => cpu.w32(row + x * 4, value),
    }
}

/// A surface's pixels as 0xAARRGGBB, top row first. With `key`, pixels in
/// the colour key's range come out with alpha 0.
fn decode_surface(cpu: &Cpu, state: &D3d, object: u32, key: bool) -> Vec<u32> {
    let surface = &state.surfaces[&object];
    let palette = state.palettes.get(&surface.palette);
    let bytes = surface.format.bytes();
    let mut out = Vec::with_capacity((surface.width * surface.height) as usize);
    if surface.pixels == 0 {
        out.resize((surface.width * surface.height) as usize, 0xff00_0000);
        return out;
    }
    for y in 0..surface.height {
        let row = surface.pixels + y * surface.pitch;
        for x in 0..surface.width {
            let raw = read_pixel(cpu, row, x, bytes);
            let mut color = if surface.format.palette { palette.map_or(0xff00_0000 | raw * 0x010101, |p| p[raw as usize & 255]) } else { surface.format.decode(raw) };
            if key {
                if let Some((low, high)) = surface.key {
                    if raw >= low && raw <= high {
                        color = 0;
                    }
                }
            }
            out.push(color);
        }
    }
    out
}

fn copy(cpu: &mut Cpu, this: u32, target_rect: u32, at: Option<(i32, i32)>, source: u32, source_rect: u32, key: bool) -> u32 {
    with(cpu, |cpu, state| {
        let (Some(target), Some(from)) = (state.surfaces.get(&this), state.surfaces.get(&source)) else { return };
        let from_rect = rectangle(cpu, source_rect, from.width, from.height);
        let to_rect = match at {
            Some((x, y)) => [x, y, x + from_rect[2] - from_rect[0], y + from_rect[3] - from_rect[1]],
            None => rectangle(cpu, target_rect, target.width, target.height),
        };
        let (into_target, from_target) = (is_target(target), is_target(from));
        if into_target {
            state.renderer(cpu);
            // A render target copied onto another, such as the picture onto the
            // primary surface in a window: the copy is what is shown.
            if from_target {
                let (Some(to), Some(from_index)) = (state.target_of(this), state.target_of(source)) else { return };
                let renderer = state.renderer.as_mut().unwrap();
                renderer.flush();
                renderer.blit(from_index, from_rect, to, to_rect);
                if this == state.primary {
                    state.present(cpu, to);
                }
                return;
            }
            let pixels = decode_surface(cpu, state, source, key);
            let size = (state.surfaces[&source].width, state.surfaces[&source].height);
            let Some(to) = state.target_of(this) else { return };
            let renderer = state.renderer.as_mut().unwrap();
            renderer.flush();
            renderer.draw_picture(to, &pixels, size, from_rect, to_rect, key);
            if this == state.primary {
                state.present(cpu, to);
            }
            return;
        }
        // Memory to memory, pixel by pixel, in the target's format.
        if from_target {
            // Reading a render target into memory: read it back first.
            let from_pixels = pixels_in(cpu, state, source);
            if let (Some(index), Some(renderer)) = (state.surfaces[&source].target, state.renderer.as_mut()) {
                renderer.flush();
                let s = &state.surfaces[&source];
                renderer.read_back(cpu, index, from_pixels, s.pitch, s.format, s.width, s.height);
            }
        }
        let colors = decode_surface(cpu, state, source, key);
        let from_width = state.surfaces[&source].width;
        let pixels = pixels_in(cpu, state, this);
        let target = &state.surfaces[&this];
        let (width, height) = ((to_rect[2] - to_rect[0]).max(0), (to_rect[3] - to_rect[1]).max(0));
        let (source_width, source_height) = ((from_rect[2] - from_rect[0]).max(1), (from_rect[3] - from_rect[1]).max(1));
        for row in 0..height {
            let y = to_rect[1] + row;
            if y < 0 || y >= target.height as i32 {
                continue;
            }
            let sy = from_rect[1] + row * source_height / height.max(1);
            for column in 0..width {
                let x = to_rect[0] + column;
                if x < 0 || x >= target.width as i32 {
                    continue;
                }
                let sx = from_rect[0] + column * source_width / width.max(1);
                let color = colors.get((sy.max(0) as u32 * from_width + sx.max(0) as u32) as usize).copied().unwrap_or(0);
                if key && color == 0 {
                    continue;
                }
                write_pixel(cpu, pixels + y as u32 * target.pitch, x as u32, target.format.bytes(), target.format.encode(color));
            }
        }
        state.surfaces.get_mut(&this).unwrap().dirty = true;
    });
    OK
}

fn flip(cpu: &mut Cpu) -> u32 {
    let this = cpu.arg(0);
    with(cpu, |cpu, state| {
        state.renderer(cpu);
        let back = state.surfaces.get(&this).and_then(|s| s.attached.iter().copied().find(|a| state.surfaces.get(a).is_some_and(|s| s.caps & CAPS_BACKBUFFER != 0)));
        let shown = back.unwrap_or(this);
        if let Some(index) = state.target_of(shown) {
            state.present(cpu, index);
        }
    });
    super::ddraw::wait_for_refresh(cpu);
    super::video::pump(cpu);
    OK
}

impl D3d {
    fn present(&mut self, _cpu: &mut Cpu, target: usize) {
        if let Some(renderer) = self.renderer.as_mut() {
            renderer.flush();
            // What the window shows is the target's texture.
            renderer.resolve(target);
            renderer.collect();
        }
        self.shown = Some(target);
        self.frames += 1;
    }
}

/// The picture on screen, as a texture with the top row first, and its size.
pub fn front_texture(cpu: &Cpu) -> Option<(u32, i32, i32)> {
    let state = cpu.host.d3d.as_ref()?;
    let renderer = state.renderer.as_ref()?;
    let target = renderer.targets.get(state.shown?)?;
    Some((target.texture, target.width, target.height))
}

/// The ramp the window shows that picture through, if the game set one.
pub(crate) fn gamma(cpu: &Cpu) -> Option<&Ramp> {
    cpu.host.d3d.as_ref()?.gamma.as_ref()
}

/// Frames shown so far, for the window to know when there's a new one.
pub fn frames(cpu: &Cpu) -> Option<u64> {
    cpu.host.d3d.as_ref().filter(|state| state.shown.is_some()).map(|state| state.frames)
}

/// The picture on screen as RGB, for a screenshot: with the gamma ramp, as the window shows it.
pub fn current_frame(cpu: &Cpu) -> Option<(u32, u32, Vec<u8>)> {
    let state = cpu.host.d3d.as_ref()?;
    let renderer = state.renderer.as_ref()?;
    let index = state.shown?;
    let (width, height, pixels) = renderer.read(index);
    let mut pixels: Vec<u8> = pixels.iter().flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8]).collect();
    if let Some(ramp) = &state.gamma {
        ramp.apply(&mut pixels);
    }
    Some((width as u32, height as u32, pixels))
}

// ---------------------------------------------------------------- Direct3D

/// Whether bump mapping is on: `--bump-mapping=on` or `off` (`RECOMP_BUMP_MAPPING`) when given,
/// else the launcher's *Bump mapping* row (`mods/bump_mapping.rs`, on by default). The engine
/// only uses it when the device reports the two bump texture operations and the settings'
/// graphics flag 0x100 is set (`Drakan.exe` 0x43ce60 sets its device flags 0x800 and 0x1000 from
/// the caps, 0x43d0b0 clears them when the flag is off).
fn bump_mapping(cpu: &Cpu) -> bool {
    match std::env::var_os("RECOMP_BUMP_MAPPING") {
        Some(value) => value == "1",
        None => crate::host::mod_choice(cpu, "bump_mapping") == Some(1),
    }
}

/// The anti-aliasing hotkey: the next level (off, 2x, 4x, 8x, as far as the card goes). Returns
/// the level now and the most the card offers, or `None` when nothing is drawn with the card yet.
pub(crate) fn step_msaa(cpu: &mut Cpu) -> Option<(i32, i32)> {
    let state = d3d(cpu);
    let renderer = state.renderer.as_mut()?;
    let most = recomp_msaa::card().map_or(1, |card| card.most());
    let wanted = recomp_msaa::next(renderer.samples, most);
    if wanted != renderer.samples {
        renderer.set_samples(wanted);
        eprintln!("anti-aliasing {wanted}x (changed in the game, the card offers {most}x)");
    }
    Some((renderer.samples, most))
}

/// The samples per pixel the launcher's *Anti-aliasing* row asks for (`mods/anti_aliasing.rs`:
/// Off, 2x, 4x, 8x; the file's name sorts it first on the Graphics tab); `--msaa=N` wins over it.
fn row_msaa(cpu: &Cpu) -> i32 {
    recomp_msaa::of_choice(crate::host::mod_choice(cpu, "anti_aliasing"))
}

/// What the original's settings window held: `Settings101`'s graphics flags at 0x20. The window
/// never opens in the port, so the saved block and the preset decide; bump mapping (0x100)
/// follows the switch instead.
pub(crate) fn settings_read(cpu: &mut Cpu, data: u32, size: u32) {
    const GRAPHICS_FLAGS: u32 = 0x20;
    const BUMP_MAPPING: u32 = 0x100;
    if size < GRAPHICS_FLAGS + 4 {
        return;
    }
    let saved = cpu.r32(data + GRAPHICS_FLAGS);
    let flags = if bump_mapping(cpu) { saved | BUMP_MAPPING } else { saved & !BUMP_MAPPING };
    if flags != saved {
        crate::host::patch445::log_line(&format!("bump mapping: the saved settings' graphics flags {saved:#x} are {flags:#x} by the switch"));
        cpu.w32(data + GRAPHICS_FLAGS, flags);
    }
}

fn write_device_description(cpu: &mut Cpu, at: u32) {
    let size = cpu.r32(at);
    let size = if size == 0 || size > 0xfc { 0xfc } else { size };
    cpu.fill(at, size, 0);
    cpu.w32(at, size);
    cpu.w32(at + 4, 0x7ff); // every field is valid
    cpu.w32(at + 8, 2); // D3DCOLOR_RGB
    // FLOATTLVERTEX, EXECUTESYSTEMMEMORY, TLVERTEXSYSTEMMEMORY, TEXTUREVIDEOMEMORY,
    // DRAWPRIMTLVERTEX, CANRENDERAFTERFLIP, HWRASTERIZATION, DRAWPRIMITIVES2.
    cpu.w32(at + 0x0c, 0x1 | 0x10 | 0x40 | 0x200 | 0x400 | 0x800 | 0x80 | 0x2000);
    cpu.w32(at + 0x10, 8);
    cpu.w32(at + 0x14, 1); // transform caps: clip
    cpu.w32(at + 0x18, 1); // clipping
    cpu.w32(at + 0x1c, 16);
    cpu.w32(at + 0x20, 7);
    cpu.w32(at + 0x24, 1);
    cpu.w32(at + 0x28, 8);
    for primitive in [0x2c, 0x64] {
        let p = at + primitive;
        cpu.w32(p, 56);
        cpu.w32(p + 4, 0x7f); // misc: masks and culling
        // raster: dither, z test, fog vertex and table, mip LOD bias, z bias,
        // range fog, anisotropy, w fog, z fog.
        cpu.w32(p + 8, 0x1 | 0x10 | 0x80 | 0x100 | 0x2000 | 0x4000 | 0x10000 | 0x20000 | 0x100000 | 0x200000);
        cpu.w32(p + 12, 0xff); // z compare: all
        cpu.w32(p + 16, 0x1fff); // source blend: all
        cpu.w32(p + 20, 0x1fff); // destination blend: all
        cpu.w32(p + 24, 0xff); // alpha compare: all
        cpu.w32(p + 28, 0x000f_ffff); // shading
        // texture: perspective, alpha, transparency, (no power of two needed).
        cpu.w32(p + 32, 0x1 | 0x4 | 0x8 | 0x40);
        cpu.w32(p + 36, 0x3f | 0x100 | 0x200 | 0x300); // filters
        cpu.w32(p + 40, 0xff); // blend
        cpu.w32(p + 44, 0x1f); // address: wrap, mirror, clamp, border, independent
    }
    cpu.w32(at + 0x9c, 0x400 | 0x100); // render depths 16, 32
    cpu.w32(at + 0xa0, 0x400 | 0x200 | 0x100); // z depths 16, 24, 32
    cpu.w32(at + 0xa4, 0);
    cpu.w32(at + 0xa8, 0xffff);
    cpu.w32(at + 0xac, 1);
    cpu.w32(at + 0xb0, 1);
    cpu.w32(at + 0xb4, 4096);
    cpu.w32(at + 0xb8, 4096);
    cpu.w32(at + 0xcc, 8192);
    cpu.w32(at + 0xd0, 8192);
    cpu.w32(at + 0xd4, 16);
    for (offset, value) in [(0xd8, -8192.0f32), (0xdc, -8192.0), (0xe0, 8192.0), (0xe4, 8192.0)] {
        cpu.w32(at + offset, value.to_bits());
    }
    cpu.w32(at + 0xf0, 2); // FVF: two texture coordinate sets
    // Texture ops: everything up to MODULATEINVCOLOR_ADDALPHA, and with bump mapping on
    // BUMPENVMAP (0x200000) and BUMPENVMAPLUMINANCE (0x400000).
    let bump = bump_mapping(cpu);
    cpu.w32(at + 0xf4, 0x000f_ffff | if bump { 0x0060_0000 } else { 0 });
    let stages = if bump { STAGES as u16 } else { 2 };
    cpu.w16(at + 0xf8, stages);
    cpu.w16(at + 0xfa, stages);
}

fn enumerate_devices(cpu: &mut Cpu) -> u32 {
    let (callback, context) = (cpu.arg(1), cpu.arg(2));
    let guid = cpu.allocate(16);
    cpu.bytes_mut(guid, 16).copy_from_slice(&HAL_DEVICE);
    let description = cpu.allocate(64);
    cpu.write_string(description, "Direct3D HAL");
    let name = cpu.allocate(16);
    cpu.write_string(name, "Direct3D HAL");
    let hardware = cpu.allocate(0xfc);
    cpu.w32(hardware, 0xfc);
    write_device_description(cpu, hardware);
    let software = cpu.allocate(0xfc);
    cpu.fill(software, 0xfc, 0);
    cpu.w32(software, 0xfc);
    super::call_guest(cpu, callback, &[guid, description, name, hardware, software, context]);
    OK
}

fn direct3d_methods() -> Vec<Method> {
    let mut methods = unknown().to_vec();
    methods.extend([
        method!(0x0c, 3, |cpu| { enumerate_devices(cpu) }),
        method!(0x10, 3, |cpu| { let out = cpu.arg(1); let light = object(cpu, "IDirect3DLight"); cpu.w32(out, light); OK }),
        method!(0x14, 3, |cpu| {
            let out = cpu.arg(1);
            let material = object(cpu, "IDirect3DMaterial3");
            d3d(cpu).materials.insert(material, [0.0, 0.0, 0.0, 1.0]);
            cpu.w32(out, material);
            OK
        }),
        method!(0x18, 3, |cpu| {
            let out = cpu.arg(1);
            let viewport = object(cpu, "IDirect3DViewport3");
            d3d(cpu).viewports.insert(viewport, Viewport { max_z: 1.0, ..Viewport::default() });
            cpu.w32(out, viewport);
            OK
        }),
        method!(0x1c, 3, |cpu| {
            // D3DFINDDEVICERESULT: size, guid, hardware and software descriptions.
            let result = cpu.arg(2);
            cpu.bytes_mut(result + 4, 16).copy_from_slice(&HAL_DEVICE);
            cpu.w32(result + 20, 0xfc);
            write_device_description(cpu, result + 20);
            OK
        }),
        method!(0x20, 5, |cpu| {
            let (surface, out) = (cpu.arg(2), cpu.arg(3));
            let device = object(cpu, "IDirect3DDevice3");
            with(cpu, |cpu, state| {
                state.target = surface;
                state.renderer(cpu);
                state.target_of(surface);
            });
            if traced(cpu) {
                println!("  device on surface {surface:#x}");
            }
            cpu.w32(out, device);
            OK
        }),
        method!(0x24, 5, |cpu| {
            let (description, out) = (cpu.arg(1), cpu.arg(2));
            let (fvf, count) = (cpu.r32(description + 8), cpu.r32(description + 12));
            let size = vertex_size(fvf) * count.max(1);
            let memory = cpu.allocate(size);
            let buffer = object(cpu, "IDirect3DVertexBuffer");
            d3d(cpu).vertex_buffers.insert(buffer, (fvf, count, memory));
            cpu.w32(out, buffer);
            OK
        }),
        method!(0x28, 4, |cpu| {
            let (callback, context) = (cpu.arg(2), cpu.arg(3));
            let format = cpu.allocate(32);
            for bits in [16, 24, 32] {
                let mask = if bits == 16 { 0xffff } else { 0xff_ffff };
                Format { bits, masks: [mask, 0, 0, 0], palette: false, depth: true, bump: false }.write(cpu, format);
                if super::call_guest(cpu, callback, &[format, context]) == 0 {
                    break;
                }
            }
            cpu.release(format);
            OK
        }),
        method!(0x2c, 1, |_cpu| { OK }),
    ]);
    methods
}

fn material_methods() -> Vec<Method> {
    let mut methods = unknown().to_vec();
    methods.extend([
        method!(0x0c, 2, |cpu| {
            // D3DMATERIAL: size, then the diffuse colour as four floats.
            let (this, at) = (cpu.arg(0), cpu.arg(1));
            let color = [0, 1, 2, 3].map(|i| f32::from_bits(cpu.r32(at + 4 + i * 4)));
            d3d(cpu).materials.insert(this, color);
            OK
        }),
        method!(0x10, 2, |_cpu| { OK }),
        method!(0x14, 3, |cpu| { let (this, out) = (cpu.arg(0), cpu.arg(2)); cpu.w32(out, this); OK }),
    ]);
    methods
}

fn texture_methods() -> Vec<Method> {
    let mut methods = counted().to_vec();
    methods.extend([
        method!(0x0c, 3, |cpu| { let (this, out) = (cpu.arg(0), cpu.arg(2)); let surface = surface_of_texture(cpu, this); cpu.w32(out, surface); OK }),
        method!(0x10, 3, |cpu| { let this = cpu.arg(0); let surface = surface_of_texture(cpu, this); if let Some(s) = d3d(cpu).surfaces.get_mut(&surface) { s.dirty = true; } OK }),
        method!(0x14, 2, |cpu| {
            // Load: the source texture's pixels, every level, into this one.
            let (this, source) = (cpu.arg(0), cpu.arg(1));
            let (mut to, mut from) = (surface_of_texture(cpu, this), surface_of_texture(cpu, source));
            loop {
                let (to_pixels, from_pixels) = with(cpu, |cpu, state| (pixels_in(cpu, state, to), pixels_in(cpu, state, from)));
                let state = d3d(cpu);
                let (Some(t), Some(f)) = (state.surfaces.get(&to), state.surfaces.get(&from)) else { break };
                let size = (t.pitch * t.height).min(f.pitch * f.height);
                let (key, palette) = (f.key, f.palette);
                let next = (t.attached.first().copied(), f.attached.first().copied());
                let t = state.surfaces.get_mut(&to).unwrap();
                t.dirty = true;
                if key.is_some() { t.key = key; }
                if palette != 0 { t.palette = palette; }
                let bytes = cpu.bytes(from_pixels, size).to_vec();
                cpu.bytes_mut(to_pixels, size).copy_from_slice(&bytes);
                match next {
                    (Some(a), Some(b)) => { to = a; from = b; }
                    _ => break,
                }
            }
            OK
        }),
    ]);
    methods
}

fn vertex_buffer_methods() -> Vec<Method> {
    let mut methods = unknown().to_vec();
    methods.extend([
        method!(0x0c, 4, |cpu| {
            let (this, out, size_out) = (cpu.arg(0), cpu.arg(2), cpu.arg(3));
            let (fvf, count, memory) = d3d(cpu).vertex_buffers.get(&this).copied().unwrap_or_default();
            cpu.w32(out, memory);
            if size_out != 0 { cpu.w32(size_out, vertex_size(fvf) * count); }
            OK
        }),
        method!(0x10, 1, |_cpu| { OK }),
        method!(0x14, 8, |_cpu| { OK }),
        method!(0x18, 2, |cpu| {
            let (this, at) = (cpu.arg(0), cpu.arg(1));
            let (fvf, count, _) = d3d(cpu).vertex_buffers.get(&this).copied().unwrap_or_default();
            cpu.w32(at + 4, 0);
            cpu.w32(at + 8, fvf);
            cpu.w32(at + 12, count);
            OK
        }),
        method!(0x1c, 3, |_cpu| { OK }),
    ]);
    methods
}

// ---------------------------------------------------------------- Viewports

fn viewport_methods() -> Vec<Method> {
    let mut methods = unknown().to_vec();
    methods.extend([
        method!(0x0c, 2, |_cpu| { OK }),
        method!(0x10, 2, |cpu| { get_viewport(cpu) }),
        method!(0x14, 2, |cpu| { set_viewport(cpu) }),
        method!(0x18, 5, |_cpu| { OK }),
        method!(0x1c, 3, |_cpu| { OK }),
        method!(0x20, 2, |cpu| {
            let (this, material) = (cpu.arg(0), cpu.arg(1));
            let color = d3d(cpu).materials.get(&material).copied().unwrap_or([0.0; 4]);
            let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u32;
            if let Some(viewport) = d3d(cpu).viewports.get_mut(&this) {
                viewport.background = 0xff00_0000 | byte(color[0]) << 16 | byte(color[1]) << 8 | byte(color[2]);
            }
            OK
        }),
        method!(0x24, 3, |_cpu| { OK }),
        method!(0x28, 2, |_cpu| { OK }),
        method!(0x2c, 3, |_cpu| { OK }),
        method!(0x30, 4, |cpu| {
            let (this, count, rects, flags) = (cpu.arg(0), cpu.arg(1), cpu.arg(2), cpu.arg(3));
            let color = d3d(cpu).viewports.get(&this).map_or(0, |v| v.background);
            clear(cpu, this, count, rects, flags, color, 1.0)
        }),
        method!(0x34, 2, |_cpu| { OK }),
        method!(0x38, 2, |_cpu| { OK }),
        method!(0x3c, 4, |_cpu| { DDERR_NOTFOUND }),
        method!(0x40, 2, |cpu| { get_viewport(cpu) }),
        method!(0x44, 2, |cpu| { set_viewport(cpu) }),
        method!(0x48, 2, |_cpu| { OK }),
        method!(0x4c, 3, |_cpu| { OK }),
        method!(0x50, 7, |cpu| {
            let (this, count, rects, flags, color, z) = (cpu.arg(0), cpu.arg(1), cpu.arg(2), cpu.arg(3), cpu.arg(4), f32::from_bits(cpu.arg(5)));
            clear(cpu, this, count, rects, flags, color, z)
        }),
    ]);
    methods
}

/// D3DVIEWPORT and D3DVIEWPORT2 share the first five fields; both end in
/// the depth range.
fn set_viewport(cpu: &mut Cpu) -> u32 {
    let (this, at) = (cpu.arg(0), cpu.arg(1));
    let mut viewport = d3d(cpu).viewports.get(&this).copied().unwrap_or_default();
    viewport.x = cpu.r32(at + 4);
    viewport.y = cpu.r32(at + 8);
    viewport.width = cpu.r32(at + 12);
    viewport.height = cpu.r32(at + 16);
    viewport.min_z = f32::from_bits(cpu.r32(at + 36));
    viewport.max_z = f32::from_bits(cpu.r32(at + 40));
    if !(viewport.max_z > viewport.min_z) {
        (viewport.min_z, viewport.max_z) = (0.0, 1.0);
    }
    let state = d3d(cpu);
    state.viewports.insert(this, viewport);
    if state.viewport == this {
        if let Some(renderer) = state.renderer.as_mut() {
            renderer.flush();
        }
    }
    OK
}

fn get_viewport(cpu: &mut Cpu) -> u32 {
    let (this, at) = (cpu.arg(0), cpu.arg(1));
    let viewport = d3d(cpu).viewports.get(&this).copied().unwrap_or_default();
    for (offset, value) in [(4, viewport.x), (8, viewport.y), (12, viewport.width), (16, viewport.height)] {
        cpu.w32(at + offset, value);
    }
    cpu.w32(at + 36, viewport.min_z.to_bits());
    cpu.w32(at + 40, viewport.max_z.to_bits());
    OK
}

fn clear(cpu: &mut Cpu, _viewport: u32, count: u32, rects: u32, flags: u32, color: u32, z: f32) -> u32 {
    const TARGET: u32 = 1;
    const ZBUFFER: u32 = 2;
    with(cpu, |cpu, state| {
        state.renderer(cpu);
        let target = state.target;
        let Some(index) = state.target_of(target) else { return };
        let areas: Vec<[i32; 4]> = (0..count).map(|i| {
            let at = rects + i * 16;
            [cpu.r32(at) as i32, cpu.r32(at + 4) as i32, cpu.r32(at + 8) as i32, cpu.r32(at + 12) as i32]
        }).collect();
        let zoom = state.zoom;
        let renderer = state.renderer.as_mut().unwrap();
        renderer.flush();
        let (width, height) = (renderer.targets[index].width as f32, renderer.targets[index].height as f32);
        let areas: Vec<[i32; 4]> = match zoom {
            Some(zoom) => areas.iter().map(|area| zoom.rectangle(area.map(|v| v as f32), width, height).map(|v| v as i32)).collect(),
            None => areas,
        };
        for area in if areas.is_empty() { vec![None] } else { areas.into_iter().map(Some).collect() } {
            renderer.clear(index, (flags & TARGET != 0).then_some(color | 0xff00_0000), (flags & ZBUFFER != 0).then_some(z), area);
        }
    });
    OK
}

// ---------------------------------------------------------------- The device

fn device_methods() -> Vec<Method> {
    let mut methods = unknown().to_vec();
    methods.extend([
        method!(0x0c, 3, |cpu| {
            let (hardware, software) = (cpu.arg(1), cpu.arg(2));
            if hardware != 0 { write_device_description(cpu, hardware); }
            if software != 0 { let size = cpu.r32(software).clamp(4, 0xfc); cpu.fill(software + 4, size - 4, 0); }
            OK
        }),
        method!(0x10, 2, |_cpu| { OK }),
        method!(0x14, 2, |_cpu| { OK }),
        method!(0x18, 2, |_cpu| { OK }),
        method!(0x1c, 4, |_cpu| { DDERR_NOTFOUND }),
        method!(0x20, 3, |cpu| { enumerate_texture_formats(cpu) }),
        method!(0x24, 1, |cpu| { d3d(cpu).in_scene = true; OK }),
        method!(0x28, 1, |cpu| { with(cpu, |cpu, state| { state.in_scene = false; state.flush(cpu); }); OK }),
        method!(0x2c, 2, |cpu| { let at = cpu.arg(1); let direct3d = object(cpu, "IDirect3D3"); cpu.w32(at, direct3d); OK }),
        method!(0x30, 2, |cpu| {
            let viewport = cpu.arg(1);
            with(cpu, |cpu, state| { state.flush(cpu); state.viewport = viewport; });
            OK
        }),
        method!(0x34, 2, |cpu| { let at = cpu.arg(1); let viewport = d3d(cpu).viewport; cpu.w32(at, viewport); OK }),
        method!(0x38, 3, |cpu| {
            let surface = cpu.arg(1);
            with(cpu, |cpu, state| { state.flush(cpu); state.target = surface; state.target_of(surface); });
            OK
        }),
        method!(0x3c, 2, |cpu| { let at = cpu.arg(1); let target = d3d(cpu).target; cpu.w32(at, target); OK }),
        method!(0x54, 3, |cpu| {
            let (kind, at) = (cpu.arg(1) as usize, cpu.arg(2));
            let value = d3d(cpu).states.get(kind).copied().unwrap_or(0);
            cpu.w32(at, value);
            OK
        }),
        method!(0x58, 3, |cpu| { let (kind, value) = (cpu.arg(1), cpu.arg(2)); set_render_state(cpu, kind, value); OK }),
        method!(0x5c, 3, |cpu| { let at = cpu.arg(2); cpu.w32(at, 0); OK }),
        method!(0x60, 3, |cpu| {
            if traced(cpu) { println!("  light state {} = {:#x}", cpu.arg(1), cpu.arg(2)); }
            OK
        }),
        method!(0x64, 3, |cpu| { set_transform(cpu) }),
        method!(0x68, 3, |cpu| {
            let (kind, at) = (cpu.arg(1), cpu.arg(2));
            let matrix = d3d(cpu).matrices.get(kind as usize - 1).copied().unwrap_or_else(identity);
            for (index, value) in matrix.iter().enumerate() { cpu.w32(at + index as u32 * 4, value.to_bits()); }
            OK
        }),
        method!(0x6c, 3, |_cpu| { OK }),
        method!(0x70, 6, |cpu| {
            let (kind, fvf, vertices, count) = (cpu.arg(1), cpu.arg(2), cpu.arg(3), cpu.arg(4));
            draw(cpu, kind, fvf, vertices, count, None);
            OK
        }),
        method!(0x74, 8, |cpu| {
            let (kind, fvf, vertices, _vertex_count, indices, index_count) = (cpu.arg(1), cpu.arg(2), cpu.arg(3), cpu.arg(4), cpu.arg(5), cpu.arg(6));
            draw(cpu, kind, fvf, vertices, index_count, Some(indices));
            OK
        }),
        method!(0x78, 2, |_cpu| { OK }),
        method!(0x7c, 2, |cpu| { let at = cpu.arg(1); cpu.fill(at, 24, 0); OK }),
        method!(0x88, 6, |cpu| {
            let (kind, buffer, start, count) = (cpu.arg(1), cpu.arg(2), cpu.arg(3), cpu.arg(4));
            let (fvf, _, memory) = d3d(cpu).vertex_buffers.get(&buffer).copied().unwrap_or_default();
            draw(cpu, kind, fvf, memory + start * vertex_size(fvf), count, None);
            OK
        }),
        method!(0x8c, 6, |cpu| {
            let (kind, buffer, indices, count) = (cpu.arg(1), cpu.arg(2), cpu.arg(3), cpu.arg(4));
            let (fvf, _, memory) = d3d(cpu).vertex_buffers.get(&buffer).copied().unwrap_or_default();
            draw(cpu, kind, fvf, memory, count, Some(indices));
            OK
        }),
        method!(0x90, 6, |_cpu| { OK }),
        method!(0x94, 3, |cpu| {
            let (stage, at) = (cpu.arg(1) as usize, cpu.arg(2));
            let texture = d3d(cpu).stages.get(stage).map_or(0, |s| s.texture);
            let object = if texture != 0 { texture_object(cpu, texture) } else { 0 };
            // The interface handed out is a reference the game releases.
            add_ref(d3d(cpu), object);
            cpu.w32(at, object);
            OK
        }),
        // SetTexture: the device holds a reference to each stage's texture, as Direct3D does.
        method!(0x98, 3, |cpu| {
            let (stage, texture) = (cpu.arg(1) as usize, cpu.arg(2));
            let surface = if texture == 0 { 0 } else { surface_of_texture(cpu, texture) };
            let old = with(cpu, |cpu, state| {
                let old = state.stages.get(stage).map_or(0, |s| s.texture);
                if stage < STAGES && old != surface {
                    state.flush(cpu);
                    state.stages[stage].texture = surface;
                    add_ref(state, surface);
                    old
                } else {
                    0
                }
            });
            if old != 0 {
                release(cpu, old);
            }
            OK
        }),
        method!(0x9c, 4, |cpu| {
            let (stage, kind, at) = (cpu.arg(1) as usize, cpu.arg(2), cpu.arg(3));
            let value = d3d(cpu).stages.get(stage).map_or(0, |s| stage_state(s, kind));
            cpu.w32(at, value);
            OK
        }),
        method!(0xa0, 4, |cpu| {
            let (stage, kind, value) = (cpu.arg(1) as usize, cpu.arg(2), cpu.arg(3));
            if traced(cpu) {
                println!("  stage {stage} state {kind} = {value:#x}");
            }
            with(cpu, |cpu, state| {
                if stage < STAGES && stage_state(&state.stages[stage], kind) != value {
                    state.flush(cpu);
                    set_stage_state(&mut state.stages[stage], kind, value);
                }
            });
            OK
        }),
        method!(0xa4, 2, |cpu| { let at = cpu.arg(1); cpu.w32(at, 1); OK }),
    ]);
    methods
}

fn stage_state(stage: &Stage, kind: u32) -> u32 {
    match kind {
        1 => stage.color[0], 2 => stage.color[1], 3 => stage.color[2],
        4 => stage.alpha[0], 5 => stage.alpha[1], 6 => stage.alpha[2],
        11 => stage.coordinates,
        12 | 13 => stage.address[0], 14 => stage.address[1],
        16 => stage.filter[0], 17 => stage.filter[1], 18 => stage.filter[2],
        7..=10 => stage.bump[kind as usize - 7],
        22 | 23 => stage.bump[kind as usize - 18],
        _ => 0,
    }
}

fn set_stage_state(stage: &mut Stage, kind: u32, value: u32) {
    match kind {
        1 => stage.color[0] = value, 2 => stage.color[1] = value, 3 => stage.color[2] = value,
        4 => stage.alpha[0] = value, 5 => stage.alpha[1] = value, 6 => stage.alpha[2] = value,
        11 => stage.coordinates = value,
        12 => stage.address = [value; 2], 13 => stage.address[0] = value, 14 => stage.address[1] = value,
        16 => stage.filter[0] = value, 17 => stage.filter[1] = value, 18 => stage.filter[2] = value,
        7..=10 => stage.bump[kind as usize - 7] = value,
        22 | 23 => stage.bump[kind as usize - 18] = value,
        _ => {}
    }
}

fn set_render_state(cpu: &mut Cpu, kind: u32, value: u32) {
    if traced(cpu) {
        println!("  render state {kind} = {value:#x}");
    }
    with(cpu, |cpu, state| {
        let index = kind as usize;
        if index >= RENDER_STATES || state.states[index] == value {
            return;
        }
        state.flush(cpu);
        state.states[index] = value;
        match kind {
            // TEXTUREHANDLE: the handle is the surface, from GetHandle.
            1 => state.stages[0].texture = value,
            // TEXTUREADDRESS sets both directions.
            3 => { state.states[44] = value; state.states[45] = value; }
            // TEXTUREMAPBLEND: the DirectX 5 way to set the first stage.
            21 => apply_texture_map_blend(state, value),
            _ => {}
        }
    });
}

/// The legacy blend modes as texture stage settings. MODULATE takes its
/// alpha from the texture when it has alpha, otherwise from the vertex; that
/// is decided at draw time, so it is marked with a value of its own here.
fn apply_texture_map_blend(state: &mut D3d, mode: u32) {
    const SELECTARG1: u32 = 2;
    const SELECTARG2: u32 = 3;
    const MODULATE: u32 = 4;
    const ADD: u32 = 7;
    const BLENDTEXTUREALPHA: u32 = 13;
    const DIFFUSE: u32 = 0;
    const TEXTURE: u32 = 2;
    let stage = &mut state.stages[0];
    let (color, alpha) = match mode {
        1 | 7 => ([SELECTARG1, TEXTURE, DIFFUSE], [SELECTARG1, TEXTURE, DIFFUSE]),   // DECAL, COPY
        2 => ([MODULATE, TEXTURE, DIFFUSE], [MODULATE_ALPHA_BY_FORMAT, TEXTURE, DIFFUSE]), // MODULATE
        3 => ([BLENDTEXTUREALPHA, TEXTURE, DIFFUSE], [SELECTARG2, TEXTURE, DIFFUSE]), // DECALALPHA
        4 => ([MODULATE, TEXTURE, DIFFUSE], [MODULATE, TEXTURE, DIFFUSE]),           // MODULATEALPHA
        8 => ([ADD, TEXTURE, DIFFUSE], [SELECTARG2, TEXTURE, DIFFUSE]),              // ADD
        _ => ([MODULATE, TEXTURE, DIFFUSE], [MODULATE_ALPHA_BY_FORMAT, TEXTURE, DIFFUSE]),
    };
    stage.color = color;
    stage.alpha = alpha;
}

/// An alpha operation of this runtime's own: the texture's alpha if it has
/// one, the vertex's if not, as TEXTUREMAPBLEND's MODULATE does.
const MODULATE_ALPHA_BY_FORMAT: u32 = 100;

fn set_transform(cpu: &mut Cpu) -> u32 {
    const WORLD: u32 = 1;
    const VIEW: u32 = 2;
    const PROJECTION: u32 = 3;
    let (kind, at) = (cpu.arg(1), cpu.arg(2));
    let matrix: [f32; 16] = std::array::from_fn(|i| f32::from_bits(cpu.r32(at + i as u32 * 4)));
    with(cpu, |cpu, state| {
        state.flush(cpu);
        if let Some(slot) = match kind { WORLD => Some(0), VIEW => Some(1), PROJECTION => Some(2), _ => None } {
            state.matrices[slot] = matrix;
        }
    });
    OK
}

fn enumerate_texture_formats(cpu: &mut Cpu) -> u32 {
    let (callback, context) = (cpu.arg(1), cpu.arg(2));
    let at = cpu.allocate(32);
    for format in [Format::RGB565, Format::ARGB1555, Format::ARGB4444, Format::XRGB8888, Format::ARGB8888, Format::PAL8] {
        format.write(cpu, at);
        if super::call_guest(cpu, callback, &[at, context]) == 0 {
            break;
        }
    }
    cpu.release(at);
    OK
}

// ---------------------------------------------------------------- Vertices

const FVF_XYZ: u32 = 0x2;
const FVF_XYZRHW: u32 = 0x4;
const FVF_POSITION_MASK: u32 = 0xe;
const FVF_NORMAL: u32 = 0x10;
const FVF_RESERVED1: u32 = 0x20;
const FVF_DIFFUSE: u32 = 0x40;
const FVF_SPECULAR: u32 = 0x80;

/// The DirectX 5 vertex types as FVF codes.
fn fvf_of(kind: u32) -> u32 {
    match kind {
        1 => FVF_XYZ | FVF_NORMAL | 0x100,
        2 => FVF_XYZ | FVF_RESERVED1 | FVF_DIFFUSE | FVF_SPECULAR | 0x100,
        3 => FVF_XYZRHW | FVF_DIFFUSE | FVF_SPECULAR | 0x100,
        other => other,
    }
}

fn vertex_size(fvf: u32) -> u32 {
    let fvf = fvf_of(fvf);
    let mut size = match fvf & FVF_POSITION_MASK {
        FVF_XYZRHW => 16,
        0x6 => 16,
        0x8 => 20,
        0xa => 24,
        0xc => 28,
        0xe => 32,
        _ => 12,
    };
    if fvf & FVF_NORMAL != 0 { size += 12; }
    if fvf & FVF_RESERVED1 != 0 { size += 4; }
    if fvf & FVF_DIFFUSE != 0 { size += 4; }
    if fvf & FVF_SPECULAR != 0 { size += 4; }
    size + ((fvf >> 8) & 15) * 8
}

/// A vertex as the shader takes it: position (x, y, z, rhw or 1), diffuse,
/// specular, two sets of texture coordinates, and the rectangle of the first
/// set a sharp draw stays inside (`sharp_rectangle`; zero otherwise).
const FLOATS: usize = 20;
/// Where in a vertex the first texture coordinates and the rectangle start.
const TEX0: usize = 12;
const RECT: usize = 16;

fn read_vertex(cpu: &Cpu, fvf: u32, at: u32, out: &mut Vec<f32>) {
    let f = |offset: u32| f32::from_bits(cpu.r32(at + offset));
    let color = |value: u32| [(value >> 16 & 255) as f32 / 255.0, (value >> 8 & 255) as f32 / 255.0, (value & 255) as f32 / 255.0, (value >> 24) as f32 / 255.0];
    let transformed = fvf & FVF_POSITION_MASK == FVF_XYZRHW;
    let mut offset = 12;
    out.extend_from_slice(&[f(0), f(4), f(8)]);
    if transformed {
        out.push(f(12));
        offset = 16;
    } else {
        out.push(1.0);
        offset += match fvf & FVF_POSITION_MASK { 0x6 => 4, 0x8 => 8, 0xa => 12, 0xc => 16, 0xe => 20, _ => 0 };
    }
    if fvf & FVF_NORMAL != 0 { offset += 12; }
    if fvf & FVF_RESERVED1 != 0 { offset += 4; }
    let diffuse = if fvf & FVF_DIFFUSE != 0 { offset += 4; cpu.r32(at + offset - 4) } else { 0xffff_ffff };
    let specular = if fvf & FVF_SPECULAR != 0 { offset += 4; cpu.r32(at + offset - 4) } else { 0xff00_0000 };
    out.extend_from_slice(&color(diffuse));
    out.extend_from_slice(&color(specular));
    let sets = (fvf >> 8) & 15;
    for set in 0..2 {
        if set < sets {
            out.extend_from_slice(&[f(offset + set * 8), f(offset + set * 8 + 4)]);
        } else if sets > 0 {
            out.extend_from_slice(&[f(offset), f(offset + 4)]);
        } else {
            out.extend_from_slice(&[0.0, 0.0]);
        }
    }
    out.extend_from_slice(&[0.0; 4]);
}

/// For a sharp draw: writes into each of `vertices` the rectangle its first
/// texture coordinates span (left, top, right, bottom), so the shader keeps
/// its samples inside it and a glyph never shows its neighbour in the sheet.
fn sharp_rectangle(vertices: &mut [f32]) {
    let (mut low, mut high) = ([f32::MAX; 2], [f32::MIN; 2]);
    for vertex in vertices.chunks(FLOATS) {
        for axis in 0..2 {
            low[axis] = low[axis].min(vertex[TEX0 + axis]);
            high[axis] = high[axis].max(vertex[TEX0 + axis]);
        }
    }
    for vertex in vertices.chunks_mut(FLOATS) {
        vertex[RECT..RECT + 4].copy_from_slice(&[low[0], low[1], high[0], high[1]]);
    }
}

/// For a sprite that will be zoomed. At 1:1 only the texel each pixel's
/// centre hits counts, and a game's coordinates are loose within that:
/// Drakan's glyphs go from a texel's centre to a centre or an edge (124.5 to
/// 113 upside down, over 12 pixels). Enlarged, the outer rows and columns
/// were cut ("Ru ned", no underscores). This gives a sprite at 1:1 exactly
/// the texels its pixels hit, edge to edge, and moves its corners to the
/// pixels' edges. `size` is the texture's.
fn span_whole_texels(vertices: &mut [f32], size: [f32; 2]) {
    const SAME: f32 = 0.01;
    let mut low = [f32::MAX; 2];
    let mut high = [f32::MIN; 2];
    for vertex in vertices.chunks(FLOATS) {
        for axis in 0..2 {
            low[axis] = low[axis].min(vertex[axis]);
            high[axis] = high[axis].max(vertex[axis]);
        }
    }
    let corner = |x: f32, y: f32| vertices.chunks(FLOATS).find(|v| (v[0] - x).abs() < SAME && (v[1] - y).abs() < SAME).map(|v| [v[TEX0], v[TEX0 + 1]]);
    let (Some(start), Some(right), Some(below)) = (corner(low[0], low[1]), corner(high[0], low[1]), corner(low[0], high[1])) else { return };
    // For each screen axis: the coordinate that runs along it, and from where
    // to where it goes.
    let mut spans: [Option<(usize, f32, f32)>; 2] = [None; 2];
    for (axis, end) in [right, below].into_iter().enumerate() {
        let pixels = high[axis] - low[axis];
        for coordinate in 0..2 {
            let (from, to) = (start[coordinate] * size[coordinate], end[coordinate] * size[coordinate]);
            // Only a sprite at 1:1.
            if pixels < 1.0 || (to - from).abs() < SAME || ((to - from).abs() - pixels).abs() >= 0.75 {
                continue;
            }
            let hit = (from + SAME).floor();
            let span = if to > from { (hit, hit + pixels) } else { (hit + 1.0, hit + 1.0 - pixels) };
            spans[axis] = Some((coordinate, span.0 / size[coordinate], span.1 / size[coordinate]));
        }
    }
    let [Some(across), Some(down)] = spans else { return };
    for vertex in vertices.chunks_mut(FLOATS) {
        for (axis, (coordinate, from, to)) in [across, down].into_iter().enumerate() {
            vertex[TEX0 + coordinate] = if (vertex[axis] - low[axis]).abs() < SAME { from } else { to };
            vertex[axis] -= 0.5;
        }
    }
}

/// Whether a fan's four corners (x, y, z, 1/w) are a sprite: an upright rectangle on the
/// screen, all at one depth.
///
/// Drakan places its sprites on whole numbers, which are pixel centres in Direct3D, so a
/// sprite's right and lower edges run through the middle of the next pixels. Those aren't
/// drawn, but some of their samples are inside: with anti-aliasing they'd show a sliver of
/// what lies beside the sprite in its sheet (light marks after the letters of the Options
/// page). A sprite's edges are straight anyway, so it's drawn by pixel centres alone.
fn flat_sprite(corners: &[[f32; 4]; 4]) -> bool {
    let [a, b, c, d] = corners;
    let upright = (a[1] == b[1] && b[0] == c[0] && c[1] == d[1] && d[0] == a[0]) || (a[0] == b[0] && b[1] == c[1] && c[0] == d[0] && d[1] == a[1]);
    upright && corners.iter().all(|corner| corner[2..] == a[2..])
}

/// Moves the corners that lie on the viewport's left or upper edge half a pixel outwards.
///
/// The game cuts its scene off at the viewport's edge itself, at 0, which is the first pixel's
/// centre in Direct3D. So the scene covers only the inner half of the first column and row.
/// By pixel centres that's enough, but with anti-aliasing the samples in the outer half were
/// never drawn: they kept what was there before, a dark line with old snowflakes in it.
fn reach_viewport_edge(vertices: &mut [f32], edge: [f32; 2]) {
    const SAME: f32 = 0.01;
    for vertex in vertices.chunks_mut(FLOATS) {
        for axis in 0..2 {
            if (vertex[axis] - edge[axis]).abs() < SAME {
                vertex[axis] = edge[axis] - 0.5;
            }
        }
    }
}

fn draw(cpu: &mut Cpu, kind: u32, fvf: u32, vertices: u32, count: u32, indices: Option<u32>) {
    const POINTLIST: u32 = 1;
    const LINELIST: u32 = 2;
    const LINESTRIP: u32 = 3;
    const TRIANGLELIST: u32 = 4;
    const TRIANGLESTRIP: u32 = 5;
    const TRIANGLEFAN: u32 = 6;
    if count == 0 {
        return;
    }
    let fvf = fvf_of(fvf);
    let size = vertex_size(fvf);
    if traced(cpu) {
        let first: Vec<String> = (0..8).map(|i| format!("{:.3}", f32::from_bits(cpu.r32(vertices + i * 4)))).collect();
        // A sprite's opposite corner: with the first, its size and what it samples.
        if kind == TRIANGLEFAN && count == 4 && indices.is_none() && fvf & FVF_POSITION_MASK == FVF_XYZRHW {
            let opposite = |i: u32| f32::from_bits(cpu.r32(vertices + 2 * size + i * 4));
            let (u, v) = (f32::from_bits(cpu.r32(vertices + 24)), f32::from_bits(cpu.r32(vertices + 28)));
            println!("  quad to {:.3},{:.3} uv {u:.5},{v:.5} to {:.5},{:.5}", opposite(0), opposite(1), opposite(6), opposite(7));
        }
        let (diffuse, specular) = (cpu.r32(vertices + 16), cpu.r32(vertices + 20));
        let state = d3d(cpu);
        let (texture, blend, alpha_test, z) = (state.stages[0].texture, (state.states[27], state.states[19], state.states[20]), (state.states[15], state.states[25], state.states[24]), (state.states[7], state.states[14], state.states[23]));
        let (fog, cull, surface) = (state.states[28], state.states[22], state.texture_objects.get(&texture).copied().unwrap_or(texture));
        let format = state.surfaces.get(&surface).map(|s| s.format.masks);
        // Code addresses on the guest stack, the nearest callers first, to find
        // which function drew it.
        let callers: Vec<String> = (0..400).map(|i| cpu.r32(cpu.esp + i * 4)).filter(|&v| (0x401000..0x480000).contains(&v) || (0x11001000..0x11200000).contains(&v)).take(10).map(|v| format!("{v:x}")).collect();
        println!("  draw {kind} fvf {fvf:#x} count {count} indexed {} texture {texture:#x} format {format:x?} blend {blend:?} alpha test {alpha_test:?} z {z:?} fog {fog} cull {cull} first {} uv {} diffuse {:#x} specular {:#x} callers {}", indices.is_some(), first[..4].join(","), first[6..8].join(","), diffuse, specular, callers.join(","));
    }
    let vertex_at = |cpu: &Cpu, n: u32| -> u32 {
        let index = match indices { Some(list) => cpu.r16(list + n * 2) as u32, None => n };
        vertices + index * size
    };
    // The order the vertices are drawn in, as plain lists.
    let order: Vec<u32> = match kind {
        TRIANGLELIST => (0..count - count % 3).collect(),
        TRIANGLESTRIP => (0..count.saturating_sub(2)).flat_map(|i| if i % 2 == 0 { [i, i + 1, i + 2] } else { [i + 1, i, i + 2] }).collect(),
        TRIANGLEFAN => (1..count.saturating_sub(1)).flat_map(|i| [0, i, i + 1]).collect(),
        LINELIST => (0..count - count % 2).collect(),
        LINESTRIP => (0..count.saturating_sub(1)).flat_map(|i| [i, i + 1]).collect(),
        POINTLIST => (0..count).collect(),
        _ => return,
    };
    let primitive = match kind { POINTLIST => gl::POINTS, LINELIST | LINESTRIP => gl::LINES, _ => gl::TRIANGLES };
    let sprite = kind == TRIANGLEFAN && count == 4 && fvf & FVF_POSITION_MASK == FVF_XYZRHW
        && flat_sprite(&std::array::from_fn(|n| std::array::from_fn(|i| f32::from_bits(cpu.r32(vertex_at(cpu, n as u32) + i as u32 * 4)))));
    with(cpu, |cpu, state| {
        if state.renderer(cpu).is_none() {
            return;
        }
        let Some(target) = state.target_of(state.target) else { return };
        let mut draw_state = state.draw_state(cpu, fvf, primitive, target);
        draw_state.sprite = sprite;
        let (sharp, zoom) = (state.sharp, state.zoom);
        let texture_size = state.surfaces.get(&state.stages[0].texture).map(|s| [s.width as f32, s.height as f32]);
        let renderer = state.renderer.as_mut().unwrap();
        if let Some(zoom) = zoom {
            let [x, y, w, h, near, far] = draw_state.viewport;
            let (width, height) = (renderer.targets[target].width as f32, renderer.targets[target].height as f32);
            let [left, top, right, bottom] = zoom.rectangle([x, y, x + w, y + h], width, height);
            draw_state.viewport = [left, top, right - left, bottom - top, near, far];
        }
        let transformed = draw_state.transformed;
        let scene_edge = (transformed && !sprite && zoom.is_none() && primitive == gl::TRIANGLES && renderer.samples > 1)
            .then_some([draw_state.viewport[0], draw_state.viewport[1]]);
        renderer.begin(draw_state);
        let first = renderer.vertices.len();
        for n in order {
            read_vertex(cpu, fvf, vertex_at(cpu, n), &mut renderer.vertices);
        }
        if let Some(edge) = scene_edge {
            reach_viewport_edge(&mut renderer.vertices[first..], edge);
        }
        if let (Some(zoom), true) = (zoom, transformed) {
            if sharp {
                if let Some(size) = texture_size {
                    span_whole_texels(&mut renderer.vertices[first..], size);
                }
            }
            for vertex in renderer.vertices[first..].chunks_mut(FLOATS) {
                for axis in 0..2 {
                    vertex[axis] = zoom.vertex(vertex[axis], axis);
                }
            }
        }
        if sharp {
            sharp_rectangle(&mut renderer.vertices[first..]);
        }
    });
}

/// Where sharp sampling reads inside a texel, on one axis: `fraction` is the
/// position in the texel (0.5 its middle) and `scale` the screen pixels per
/// texel. The middle of the texel reads as the texel itself, and only the
/// last screen pixel before each edge blends towards the neighbour, half way
/// at the edge. A sprite whose edges lie on texel edges then never shows its
/// neighbour in the sheet. The shader does the same (`sharp` there).
#[cfg(test)]
fn sharp_fraction(fraction: f32, scale: f32) -> f32 {
    let room = (0.5 - 0.5 / scale.max(1.0)).max(0.0);
    let from_middle = fraction - 0.5;
    (from_middle - from_middle.clamp(-room, room)) * scale.max(1.0) + 0.5
}

/// For mods: see `D3d::sharp`.
pub fn set_sharp(cpu: &mut Cpu, on: bool) {
    d3d(cpu).sharp = on;
}

/// For mods: fills `area` (left, top, right, bottom in the game's screen pixels)
/// of the frame being drawn with `color` (0xRRGGBB), as a D3D Clear with one
/// rectangle does, such as the bars beside a picture drawn narrower than the screen.
pub fn fill_area(cpu: &mut Cpu, area: [i32; 4], color: u32) {
    with(cpu, |cpu, state| {
        state.renderer(cpu);
        let target = state.target;
        let Some(index) = state.target_of(target) else { return };
        let Some(renderer) = state.renderer.as_mut() else { return };
        renderer.flush();
        renderer.clear(index, Some(color | 0xff00_0000), None, Some(area));
    });
}

/// For mods: see `Zoom`. Returns the one it replaces, to put back.
pub fn set_zoom(cpu: &mut Cpu, zoom: Option<Zoom>) -> Option<Zoom> {
    std::mem::replace(&mut d3d(cpu).zoom, zoom)
}

/// Everything a draw depends on. Draws with equal states go to the card together.
#[derive(Clone, PartialEq)]
pub struct DrawState {
    target: usize,
    primitive: u32,
    transformed: bool,
    viewport: [f32; 6],
    matrix: [f32; 16],
    textures: [u32; STAGES],
    texture_alpha: [bool; STAGES],
    keyed: [bool; STAGES],
    color: [[u32; 3]; STAGES],
    alpha: [[u32; 3]; STAGES],
    coordinates: [u32; STAGES],
    address: [[u32; 2]; STAGES],
    filter: [[u32; 3]; STAGES],
    /// The bump settings of the stages that can have a stage after them.
    bump: [[u32; 6]; STAGES - 1],
    factor: u32,
    blend: Option<(u32, u32)>,
    alpha_test: Option<(u32, f32)>,
    depth_test: Option<u32>,
    depth_write: bool,
    cull: u32,
    specular: bool,
    fog: u32,
    fog_color: u32,
    fog_range: [f32; 3],
    color_key: bool,
    z_bias: u32,
    sharp: bool,
    /// Drawn without anti-aliasing: see `flat_sprite`.
    sprite: bool,
}

fn multiply(a: &[f32; 16], b: &[f32; 16]) -> [f32; 16] {
    std::array::from_fn(|i| {
        let (row, column) = (i / 4, i % 4);
        (0..4).map(|k| a[row * 4 + k] * b[k * 4 + column]).sum()
    })
}

impl D3d {
    fn draw_state(&mut self, cpu: &Cpu, fvf: u32, primitive: u32, target: usize) -> DrawState {
        let s = self.states;
        let viewport =self.viewports.get(&self.viewport).copied().unwrap_or_else(|| {
            let (w, h) = self.surfaces.get(&self.target).map_or((640, 480), |t| (t.width, t.height));
            Viewport { width: w, height: h, max_z: 1.0, ..Viewport::default() }
        });
        let mut textures = [0; STAGES];
        let mut texture_alpha = [false; STAGES];
        let mut keyed = [false; STAGES];
        let color_key = s[41] != 0;
        let mut alpha = [[0; 3]; STAGES];
        for stage in 0..STAGES {
            let surface = self.stages[stage].texture;
            alpha[stage] = self.stages[stage].alpha;
            if surface == 0 || !self.surfaces.contains_key(&surface) {
                continue;
            }
            let has_alpha = self.surfaces[&surface].format.masks[3] != 0;
            let has_key = color_key && self.surfaces[&surface].key.is_some();
            texture_alpha[stage] = has_alpha;
            keyed[stage] = has_key;
            textures[stage] = self.upload(cpu, surface, has_key);
            if alpha[stage][0] == MODULATE_ALPHA_BY_FORMAT {
                alpha[stage] = if has_alpha { [4, 2, 0] } else { [3, 2, 0] };
            }
        }
        for a in alpha.iter_mut() {
            if a[0] == MODULATE_ALPHA_BY_FORMAT {
                a[0] = 3;
            }
        }
        let matrix = multiply(&multiply(&self.matrices[0], &self.matrices[1]), &self.matrices[2]);
        DrawState {
            target,
            primitive,
            transformed: fvf & FVF_POSITION_MASK == FVF_XYZRHW,
            viewport: [viewport.x as f32, viewport.y as f32, viewport.width as f32, viewport.height as f32, viewport.min_z, viewport.max_z],
            matrix,
            textures,
            texture_alpha,
            keyed,
            color: std::array::from_fn(|i| self.stages[i].color),
            alpha,
            coordinates: std::array::from_fn(|i| self.stages[i].coordinates & 0xffff),
            address: std::array::from_fn(|i| self.stages[i].address),
            filter: std::array::from_fn(|i| {
                // The legacy filter states apply to the first stage.
                if i == 0 && (s[17] != 1 || s[18] != 1) { legacy_filter(s[17], s[18]) } else { self.stages[i].filter }
            }),
            bump: std::array::from_fn(|i| self.stages[i].bump),
            factor: s[60],
            blend: (s[27] != 0).then_some((s[19], s[20])),
            alpha_test: (s[15] != 0).then_some((s[25], (s[24] & 255) as f32 / 255.0)),
            depth_test: (s[7] != 0).then_some(s[23]),
            depth_write: s[14] != 0 && s[7] != 0,
            cull: s[22],
            specular: s[29] != 0,
            fog: if s[28] == 0 { 0 } else if s[35] != 0 { 1 + s[35] } else { 1 },
            fog_color: s[34],
            fog_range: [f32::from_bits(s[36]), f32::from_bits(s[37]), f32::from_bits(s[38])],
            color_key,
            z_bias: s[47],
            sharp: self.sharp,
            sprite: false,
        }
    }

    /// The card's copy of a texture and its mip levels, made again when the
    /// game changed it.
    fn upload(&mut self, cpu: &Cpu, object: u32, keyed: bool) -> u32 {
        let (dirty, texture, was_keyed) = {
            let surface = &self.surfaces[&object];
            (surface.dirty, surface.texture, surface.keyed)
        };
        if texture != 0 && !dirty && was_keyed == keyed {
            return texture;
        }
        let mut levels = Vec::new();
        let mut level = Some(object);
        while let Some(current) = level {
            let surface = &self.surfaces[&current];
            levels.push((surface.width, surface.height, decode_surface(cpu, self, current, keyed)));
            level = surface.attached.iter().copied().find(|a| self.surfaces.get(a).is_some_and(|s| s.caps & CAPS_MIPMAP != 0));
            if levels.len() > 16 {
                break;
            }
        }
        if traced(cpu) {
            let (w, h, texels) = &levels[0];
            let lit = texels.iter().filter(|&&t| t & 0xff_ffff != 0).count();
            let sizes: Vec<String> = levels.iter().map(|(w, h, _)| format!("{w}x{h}")).collect();
            let opaque = texels.iter().filter(|&&t| t >> 24 != 0).count();
            println!("  texture {object:#x}: {w}x{h}, levels {}, {lit} of {} texels not black, {opaque} not see-through, format {:x?}", sizes.join(" "), texels.len(), self.surfaces[&object].format.masks);
        }
        let Some(renderer) = self.renderer.as_mut() else { return 0 };
        renderer.flush();
        let name = renderer.upload(texture, &levels);
        let surface = self.surfaces.get_mut(&object).unwrap();
        surface.texture = name;
        surface.dirty = false;
        surface.keyed = keyed;
        name
    }
}

fn legacy_filter(magnify: u32, minify: u32) -> [u32; 3] {
    // TEXTUREMAG and TEXTUREMIN: 1 nearest, 2 linear, 3 mip nearest,
    // 4 mip linear, 5 linear mip nearest, 6 linear mip linear.
    let (min, mip) = match minify { 2 => (2, 1), 3 => (1, 2), 4 => (1, 3), 5 => (2, 2), 6 => (2, 3), _ => (1, 1) };
    [if magnify == 2 { 2 } else { 1 }, min, mip]
}

// ---------------------------------------------------------------- OpenGL

const VERTEX_SHADER: &str = "#version 330 core
in vec4 a_position;
in vec4 a_diffuse;
in vec4 a_specular;
in vec2 a_tex0;
in vec2 a_tex1;
in vec4 a_rect;
uniform int u_transformed;
uniform vec2 u_size;
uniform mat4 u_matrix;
uniform vec4 u_viewport;
uniform vec2 u_depth_range;
out vec4 v_diffuse;
out vec4 v_specular;
out vec2 v_tex0;
out vec2 v_tex1;
flat out vec4 v_rect;
out float v_w;
out float v_z;
void main() {
    v_rect = a_rect;
    vec3 screen;
    float w;
    if (u_transformed != 0) {
        // Screen positions, with pixel centres on whole numbers as in Direct3D.
        w = a_position.w != 0.0 ? 1.0 / a_position.w : 1.0;
        screen = vec3(a_position.xy + 0.5, a_position.z);
    } else {
        vec4 clip = u_matrix * vec4(a_position.xyz, 1.0);
        w = clip.w;
        vec3 ndc = clip.xyz / clip.w;
        screen = vec3(u_viewport.x + (ndc.x + 1.0) * 0.5 * u_viewport.z,
                      u_viewport.y + (1.0 - ndc.y) * 0.5 * u_viewport.w,
                      u_depth_range.x + ndc.z * (u_depth_range.y - u_depth_range.x));
    }
    // The buffer keeps the top row first, which OpenGL takes for the bottom.
    vec2 ndc = screen.xy / u_size * 2.0 - 1.0;
    gl_Position = vec4(ndc * w, (screen.z * 2.0 - 1.0) * w, w);
    v_diffuse = a_diffuse;
    v_specular = a_specular;
    v_tex0 = a_tex0;
    v_tex1 = a_tex1;
    v_w = w;
    v_z = screen.z;
}
";

const FRAGMENT_SHADER: &str = "#version 330 core
uniform sampler2D u_texture0;
uniform sampler2D u_texture1;
uniform sampler2D u_texture2;
uniform ivec3 u_textured;
uniform ivec3 u_coordinates;
uniform ivec3 u_color0;
uniform ivec3 u_color1;
uniform ivec3 u_color2;
uniform ivec3 u_alpha0;
uniform ivec3 u_alpha1;
uniform ivec3 u_alpha2;
uniform ivec3 u_keyed;
// The bump settings of the first and second stage: the matrix (00, 01, 10, 11), and the
// luminance scale and offset.
uniform vec4 u_bump0;
uniform vec4 u_bump1;
uniform vec2 u_luminance0;
uniform vec2 u_luminance1;
uniform vec4 u_factor;
uniform int u_specular;
uniform int u_fog;
uniform vec3 u_fog_color;
uniform vec3 u_fog_range;
uniform int u_alpha_test;
uniform float u_alpha_reference;
uniform int u_sharp;
in vec4 v_diffuse;
in vec4 v_specular;
in vec2 v_tex0;
in vec2 v_tex1;
flat in vec4 v_rect;
in float v_w;
in float v_z;
out vec4 o_color;

// Sharp sampling for enlarged sprites (see `sharp_fraction`): each texel stays
// solid, and only the last screen pixel before its edge blends with the next.
// Samples stay half a texel inside the sprite's own rectangle (`v_rect`), so a
// glyph whose edge falls inside a screen pixel never shows its neighbour.
vec2 sharp(vec2 at, vec2 size) {
    vec2 texel = at * size;
    vec2 scale = max(1.0 / max(fwidth(texel), vec2(1e-6)), vec2(1.0));
    vec2 base = floor(texel);
    vec2 from_middle = texel - base - 0.5;
    vec2 room = max(0.5 - 0.5 / scale, vec2(0.0));
    vec2 sample_at = base + (from_middle - clamp(from_middle, -room, room)) * scale + 0.5;
    // The first and last texel centres inside the rectangle. A game may give
    // coordinates already on texel centres (Drakan: u = (x + 0.5) / width, so
    // that each pixel hits a centre at 1:1); its rectangle then reaches half a
    // texel into the next glyph, and the last centre is a whole texel in.
    vec2 low = v_rect.xy * size;
    vec2 centred = step(abs(fract(low) - 0.5), vec2(0.1));
    vec2 first = low + 0.5 * (1.0 - centred);
    vec2 last = max(v_rect.zw * size - 0.5 - 0.5 * centred, first);
    return clamp(sample_at, first, last) / size;
}

int pick(ivec3 values, int stage) {
    return stage == 0 ? values.x : stage == 1 ? values.y : values.z;
}

vec4 fetch(int stage, vec2 at) {
    return stage == 0 ? texture(u_texture0, at) : stage == 1 ? texture(u_texture1, at) : texture(u_texture2, at);
}

vec2 texture_size(int stage) {
    return vec2(stage == 0 ? textureSize(u_texture0, 0) : stage == 1 ? textureSize(u_texture1, 0) : textureSize(u_texture2, 0));
}

vec4 argument(int a, vec4 current, vec4 texel) {
    int which = a & 15;
    vec4 value = which == 0 ? v_diffuse : which == 1 ? current : which == 2 ? texel : which == 3 ? u_factor : v_specular;
    if ((a & 0x20) != 0) value = vec4(value.a);
    if ((a & 0x10) != 0) value = 1.0 - value;
    return value;
}

vec4 operate(int op, vec4 a, vec4 b, vec4 current, vec4 texel) {
    if (op == 2) return a;
    if (op == 3) return b;
    if (op == 4) return a * b;
    if (op == 5) return a * b * 2.0;
    if (op == 6) return a * b * 4.0;
    if (op == 7) return a + b;
    if (op == 8) return a + b - 0.5;
    if (op == 9) return (a + b - 0.5) * 2.0;
    if (op == 10) return a - b;
    if (op == 11) return a + b - a * b;
    if (op == 12) return mix(b, a, v_diffuse.a);
    if (op == 13) return mix(b, a, texel.a);
    if (op == 14) return mix(b, a, u_factor.a);
    if (op == 15) return a + b * (1.0 - texel.a);
    if (op == 16) return mix(b, a, current.a);
    if (op == 18) return vec4(a.rgb + a.a * b.rgb, a.a);
    if (op == 19) return vec4(a.rgb * b.rgb + a.a, a.a);
    if (op == 20) return vec4((1.0 - a.a) * b.rgb + a.rgb, a.a);
    if (op == 21) return vec4((1.0 - a.rgb) * b.rgb + a.a, a.a);
    if (op == 24) return vec4(clamp(dot(a.rgb - 0.5, b.rgb - 0.5) * 4.0, 0.0, 1.0));
    return a * b;
}

bool passes(int test, float value, float reference) {
    if (test == 1) return false;
    if (test == 2) return value < reference;
    if (test == 3) return value == reference;
    if (test == 4) return value <= reference;
    if (test == 5) return value > reference;
    if (test == 6) return value != reference;
    if (test == 7) return value >= reference;
    return true;
}

void main() {
    vec4 current = v_diffuse;
    // What the bump stage before this one asks of it: coordinates moved, colour scaled.
    vec2 shift = vec2(0.0);
    float light = 1.0;
    for (int stage = 0; stage < 3; stage++) {
        ivec3 color = stage == 0 ? u_color0 : stage == 1 ? u_color1 : u_color2;
        ivec3 alpha = stage == 0 ? u_alpha0 : stage == 1 ? u_alpha1 : u_alpha2;
        if (color.x == 1) break;
        int textured = pick(u_textured, stage);
        if (color.x == 22 || color.x == 23) {
            // BUMPENVMAP and BUMPENVMAPLUMINANCE: this stage's texture holds du and dv (and the
            // luminance); they move the next stage's coordinates through the matrix, and the
            // luminance scales its colour. The colour passes on unchanged.
            shift = vec2(0.0);
            light = 1.0;
            if (textured != 0 && stage < 2) {
                int set = pick(u_coordinates, stage);
                vec4 bump = fetch(stage, set == 0 ? v_tex0 : v_tex1);
                vec2 d = (bump.rg * 255.0 - 128.0) / 127.0;
                vec4 m = stage == 0 ? u_bump0 : u_bump1;
                vec2 l = stage == 0 ? u_luminance0 : u_luminance1;
                shift = vec2(m.x * d.x + m.z * d.y, m.y * d.x + m.w * d.y);
                if (color.x == 23) light = clamp(bump.b * l.x + l.y, 0.0, 1.0);
            }
            continue;
        }
        vec4 texel = vec4(1.0);
        if (textured != 0) {
            int set = pick(u_coordinates, stage);
            vec2 at = set == 0 ? v_tex0 : v_tex1;
            if (u_sharp != 0) {
                at = sharp(at, texture_size(stage));
            }
            texel = fetch(stage, at + shift);
            texel.rgb *= light;
            if (pick(u_keyed, stage) != 0 && texel.a < 0.5) discard;
        }
        shift = vec2(0.0);
        light = 1.0;
        vec3 rgb = clamp(operate(color.x, argument(color.y, current, texel), argument(color.z, current, texel), current, texel).rgb, 0.0, 1.0);
        float a = current.a;
        if (alpha.x != 1) {
            a = clamp(operate(alpha.x, argument(alpha.y, current, texel), argument(alpha.z, current, texel), current, texel).a, 0.0, 1.0);
        }
        current = vec4(rgb, a);
    }
    if (u_specular != 0) current.rgb = clamp(current.rgb + v_specular.rgb, 0.0, 1.0);
    if (!passes(u_alpha_test, current.a, u_alpha_reference)) discard;
    float fog = 1.0;
    if (u_fog == 1) {
        fog = v_specular.a;
    } else if (u_fog > 1) {
        // Table fog by eye depth when the range is in world units, else by z.
        float depth = u_fog_range.y > 1.0 ? v_w : v_z;
        if (u_fog == 4) fog = (u_fog_range.y - depth) / max(u_fog_range.y - u_fog_range.x, 1e-6);
        else if (u_fog == 2) fog = exp(-u_fog_range.z * depth);
        else fog = exp(-pow(u_fog_range.z * depth, 2.0));
    }
    current.rgb = mix(u_fog_color, current.rgb, clamp(fog, 0.0, 1.0));
    o_color = current;
}
";

struct Uniforms {
    transformed: i32,
    size: i32,
    matrix: i32,
    viewport: i32,
    depth_range: i32,
    textured: i32,
    coordinates: i32,
    color: [i32; 3],
    alpha: [i32; 3],
    bump: [i32; 2],
    luminance: [i32; 2],
    keyed: i32,
    factor: i32,
    specular: i32,
    fog: i32,
    fog_color: i32,
    fog_range: i32,
    alpha_test: i32,
    alpha_reference: i32,
    sharp: i32,
}

pub struct Target {
    framebuffer: u32,
    pub texture: u32,
    depth: u32,
    pub width: i32,
    pub height: i32,
    /// The multisampled copy the game's drawing goes to when anti-aliasing is on, made at the
    /// first draw (`recomp_msaa`). Everything that reads or writes the texture first brings the
    /// two together (`Renderer::resolve`, `Renderer::drawing`).
    msaa: recomp_msaa::Multisampled,
}

pub struct Renderer {
    gl: &'static Gl,
    program: u32,
    uniforms: Uniforms,
    array: u32,
    buffer: u32,
    pub targets: Vec<Target>,
    /// The batch being collected, and the state it's drawn with.
    batch: Option<DrawState>,
    vertices: Vec<f32>,
    /// A texture for pictures copied onto a target.
    picture: u32,
    picture_program: u32,
    textures_to_delete: Vec<u32>,
    /// Samples per pixel for the targets drawn to (1 is off).
    samples: i32,
}

fn rgb(color: u32) -> [f32; 3] {
    [(color >> 16 & 255) as f32 / 255.0, (color >> 8 & 255) as f32 / 255.0, (color & 255) as f32 / 255.0]
}

fn blend_factor(factor: u32) -> u32 {
    match factor {
        1 => gl::ZERO,
        2 => gl::ONE,
        3 => gl::SRC_COLOR,
        4 => gl::ONE_MINUS_SRC_COLOR,
        5 => gl::SRC_ALPHA,
        6 => gl::ONE_MINUS_SRC_ALPHA,
        7 => gl::DST_ALPHA,
        8 => gl::ONE_MINUS_DST_ALPHA,
        9 => gl::DST_COLOR,
        10 => gl::ONE_MINUS_DST_COLOR,
        11 => gl::SRC_ALPHA_SATURATE,
        _ => gl::ONE,
    }
}

fn compare(function: u32) -> u32 {
    match function {
        1 => gl::NEVER,
        2 => gl::LESS,
        3 => gl::EQUAL,
        4 => gl::LEQUAL,
        5 => gl::GREATER,
        6 => gl::NOTEQUAL,
        7 => gl::GEQUAL,
        _ => gl::ALWAYS,
    }
}

const PICTURE_VERTEX: &str = "#version 330 core
uniform vec4 u_from;
uniform vec4 u_to;
out vec2 v_at;
void main() {
    vec2 corner = vec2(gl_VertexID & 1, (gl_VertexID >> 1) & 1);
    v_at = mix(u_from.xy, u_from.zw, corner);
    gl_Position = vec4(mix(u_to.xy, u_to.zw, corner), 0.0, 1.0);
}
";

const PICTURE_FRAGMENT: &str = "#version 330 core
uniform sampler2D u_picture;
uniform int u_key;
in vec2 v_at;
out vec4 o_color;
void main() {
    vec4 texel = texture(u_picture, v_at);
    if (u_key != 0 && texel.a < 0.5) discard;
    o_color = vec4(texel.rgb, 1.0);
}
";

impl Renderer {
    fn new(gl: &'static Gl, msaa: i32) -> Result<Renderer, String> {
        let program = gl.program(VERTEX_SHADER, FRAGMENT_SHADER, &[c"a_position", c"a_diffuse", c"a_specular", c"a_tex0", c"a_tex1", c"a_rect"])?;
        let u = |name| gl.uniform(program, name);
        let uniforms = Uniforms {
            transformed: u(c"u_transformed"),
            size: u(c"u_size"),
            matrix: u(c"u_matrix"),
            viewport: u(c"u_viewport"),
            depth_range: u(c"u_depth_range"),
            textured: u(c"u_textured"),
            coordinates: u(c"u_coordinates"),
            color: [u(c"u_color0"), u(c"u_color1"), u(c"u_color2")],
            alpha: [u(c"u_alpha0"), u(c"u_alpha1"), u(c"u_alpha2")],
            bump: [u(c"u_bump0"), u(c"u_bump1")],
            luminance: [u(c"u_luminance0"), u(c"u_luminance1")],
            keyed: u(c"u_keyed"),
            factor: u(c"u_factor"),
            specular: u(c"u_specular"),
            fog: u(c"u_fog"),
            fog_color: u(c"u_fog_color"),
            fog_range: u(c"u_fog_range"),
            alpha_test: u(c"u_alpha_test"),
            alpha_reference: u(c"u_alpha_reference"),
            sharp: u(c"u_sharp"),
        };
        let picture_program = gl.program(PICTURE_VERTEX, PICTURE_FRAGMENT, &[])?;
        let (mut array, mut buffer) = (0, 0);
        unsafe {
            (gl.gen_vertex_arrays)(1, &mut array);
            (gl.bind_vertex_array)(array);
            (gl.gen_buffers)(1, &mut buffer);
            (gl.bind_buffer)(gl::ARRAY_BUFFER, buffer);
            let stride = (FLOATS * 4) as i32;
            for (location, (count, first)) in [(4, 0), (4, 4), (4, 8), (2, TEX0), (2, TEX0 + 2), (4, RECT)].into_iter().enumerate() {
                (gl.enable_attribute)(location as u32);
                (gl.attribute_pointer)(location as u32, count, gl::FLOAT, 0, stride, (first * 4) as *const c_void);
            }
            (gl.use_program)(program);
            (gl.uniform_1i)(gl.uniform(program, c"u_texture0"), 0);
            (gl.uniform_1i)(gl.uniform(program, c"u_texture1"), 1);
            (gl.uniform_1i)(gl.uniform(program, c"u_texture2"), 2);
            (gl.pixel_store)(gl::UNPACK_ALIGNMENT, 1);
            (gl.pixel_store)(gl::PACK_ALIGNMENT, 1);
        }
        let picture = gl.texture(gl::NEAREST);
        println!("Direct3D draws with OpenGL on {}", gl.string(gl::RENDERER));
        crate::sys::catch_faults();
        let samples = recomp_msaa::card().map_or(1, |card| card.level(recomp_msaa::chosen(msaa)));
        Ok(Renderer { gl, program, uniforms, array, buffer, targets: Vec::new(), batch: None, vertices: Vec::new(), picture, picture_program, textures_to_delete: Vec::new(), samples })
    }

    fn add_target(&mut self, width: i32, height: i32) -> Result<usize, String> {
        let gl = self.gl;
        let texture = gl.texture(gl::LINEAR);
        let depth = gl.texture(gl::NEAREST);
        let mut framebuffer = 0;
        unsafe {
            (gl.bind_texture)(gl::TEXTURE_2D, texture);
            (gl.tex_image)(gl::TEXTURE_2D, 0, gl::RGBA8 as i32, width, height, 0, gl::RGBA, gl::UNSIGNED_BYTE, std::ptr::null());
            (gl.bind_texture)(gl::TEXTURE_2D, depth);
            (gl.tex_image)(gl::TEXTURE_2D, 0, gl::DEPTH_COMPONENT32F as i32, width, height, 0, gl::DEPTH_COMPONENT, gl::FLOAT, std::ptr::null());
            (gl.gen_framebuffers)(1, &mut framebuffer);
            (gl.bind_framebuffer)(gl::FRAMEBUFFER, framebuffer);
            (gl.framebuffer_texture)(gl::FRAMEBUFFER, gl::COLOR_ATTACHMENT0, gl::TEXTURE_2D, texture, 0);
            (gl.framebuffer_texture)(gl::FRAMEBUFFER, gl::DEPTH_ATTACHMENT, gl::TEXTURE_2D, depth, 0);
            let status = (gl.check_framebuffer)(gl::FRAMEBUFFER);
            if status != gl::FRAMEBUFFER_COMPLETE {
                return Err(format!("a {width}x{height} target can't be drawn to (status {status:#x})"));
            }
            (gl.viewport)(0, 0, width, height);
            (gl.disable)(gl::SCISSOR_TEST);
            (gl.color_mask)(1, 1, 1, 1);
            (gl.depth_mask)(1);
            (gl.clear_color)(0.0, 0.0, 0.0, 1.0);
            (gl.clear_depth)(1.0);
            (gl.clear)(gl::COLOR_BUFFER_BIT | gl::DEPTH_BUFFER_BIT);
        }
        self.targets.push(Target { framebuffer, texture, depth, width, height, msaa: recomp_msaa::Multisampled::new() });
        Ok(self.targets.len() - 1)
    }

    /// Changes the samples per pixel while the game runs (the anti-aliasing hotkey): what the
    /// multisampled copies hold goes into the targets' textures, the copies are deleted, and
    /// each target gets a new one, with the new count, at its next draw.
    fn set_samples(&mut self, wanted: i32) {
        self.flush();
        if let Some(card) = recomp_msaa::card() {
            for target in &mut self.targets {
                target.msaa.clear(card, target.framebuffer, target.width, target.height);
            }
        }
        self.samples = wanted;
    }

    /// The framebuffer the game's drawing on a target goes to: its multisampled one when there
    /// is one (then it holds the newer picture), else the target's own.
    fn drawing(&mut self, index: usize) -> u32 {
        let target = &mut self.targets[index];
        let Some(card) = recomp_msaa::card() else { return target.framebuffer };
        let shape = recomp_msaa::Shape { width: target.width, height: target.height, count: self.samples, far: 1.0 };
        let drawing = target.msaa.drawing(card, shape, target.framebuffer, None);
        if drawing.start_from_texture {
            // The texture was written to since: start from it. Drawing it as a picture rather
            // than blitting, as a blit onto samples needs rules of its own.
            let (texture, width, height) = (target.texture, target.width, target.height);
            let whole = [0, 0, width, height];
            self.draw_texture(drawing.framebuffer, (width, height), texture, (width, height), whole, whole, false);
        }
        drawing.framebuffer
    }

    /// Copies the samples into the target's texture, if drawing has changed them since.
    fn resolve(&mut self, index: usize) {
        let target = &mut self.targets[index];
        if let Some(card) = recomp_msaa::card() {
            target.msaa.resolve(card, target.framebuffer, target.width, target.height);
        }
    }

    /// Notes that something wrote to a target's texture directly (after `resolve`), so its
    /// samples have to start from the texture at the next draw.
    fn texture_written(&mut self, index: usize) {
        self.targets[index].msaa.written();
    }

    /// Starts or continues a batch with this state.
    fn begin(&mut self, state: DrawState) {
        if self.batch.as_ref() != Some(&state) {
            self.flush();
            self.batch = Some(state);
        }
    }

    pub fn flush(&mut self) {
        let Some(state) = self.batch.take() else { return };
        if self.vertices.is_empty() {
            return;
        }
        let framebuffer = self.drawing(state.target);
        let gl = self.gl;
        let u = &self.uniforms;
        let target = &self.targets[state.target];
        unsafe {
            (gl.bind_framebuffer)(gl::FRAMEBUFFER, framebuffer);
            (gl.viewport)(0, 0, target.width, target.height);
            (gl.use_program)(self.program);
            (gl.bind_vertex_array)(self.array);
            (gl.bind_buffer)(gl::ARRAY_BUFFER, self.buffer);
            (gl.buffer_data)(gl::ARRAY_BUFFER, (self.vertices.len() * 4) as isize, self.vertices.as_ptr() as *const c_void, gl::STREAM_DRAW);
            (gl.uniform_1i)(u.transformed, state.transformed as i32);
            (gl.uniform_2f)(u.size, target.width as f32, target.height as f32);
            (gl.uniform_matrix_4fv)(u.matrix, 1, 0, state.matrix.as_ptr());
            let [x, y, w, h, near, far] = state.viewport;
            (gl.uniform_4f)(u.viewport, x, y, w, h);
            (gl.uniform_2f)(u.depth_range, near, far);
            // The viewport also clips, as Direct3D does.
            (gl.enable)(gl::SCISSOR_TEST);
            (gl.scissor)(x as i32, y as i32, w as i32, h as i32);
            for stage in 0..STAGES {
                let [op, a, b] = state.color[stage];
                (gl.uniform_3i)(u.color[stage], op as i32, a as i32, b as i32);
                let [op, a, b] = state.alpha[stage];
                (gl.uniform_3i)(u.alpha[stage], op as i32, a as i32, b as i32);
                (gl.active_texture)(gl::TEXTURE0 + stage as u32);
                (gl.bind_texture)(gl::TEXTURE_2D, state.textures[stage]);
                if state.textures[stage] != 0 {
                    let [magnify, minify, mip] = state.filter[stage];
                    let linear = |v: u32| v >= 2;
                    let min = match (linear(minify), mip) {
                        (false, 2) => gl::NEAREST_MIPMAP_NEAREST,
                        (false, 3) => gl::NEAREST_MIPMAP_LINEAR,
                        (true, 2) => gl::LINEAR_MIPMAP_NEAREST,
                        (true, 3) => gl::LINEAR_MIPMAP_LINEAR,
                        (true, _) => gl::LINEAR,
                        _ => gl::NEAREST,
                    };
                    (gl.tex_parameter)(gl::TEXTURE_2D, gl::TEXTURE_MAG_FILTER, if linear(magnify) { gl::LINEAR } else { gl::NEAREST });
                    (gl.tex_parameter)(gl::TEXTURE_2D, gl::TEXTURE_MIN_FILTER, min);
                    gl.set_anisotropy(matches!(min, gl::LINEAR_MIPMAP_NEAREST | gl::LINEAR_MIPMAP_LINEAR));
                    let wrap = |mode: u32| match mode { 2 => gl::MIRRORED_REPEAT, 3 | 4 => gl::CLAMP_TO_EDGE, _ => gl::REPEAT };
                    (gl.tex_parameter)(gl::TEXTURE_2D, gl::TEXTURE_WRAP_S, wrap(state.address[stage][0]));
                    (gl.tex_parameter)(gl::TEXTURE_2D, gl::TEXTURE_WRAP_T, wrap(state.address[stage][1]));
                }
            }
            (gl.active_texture)(gl::TEXTURE0);
            (gl.uniform_3i)(u.textured, (state.textures[0] != 0) as i32, (state.textures[1] != 0) as i32, (state.textures[2] != 0) as i32);
            (gl.uniform_3i)(u.coordinates, state.coordinates[0].min(1) as i32, state.coordinates[1].min(1) as i32, state.coordinates[2].min(1) as i32);
            (gl.uniform_3i)(u.keyed, state.keyed[0] as i32, state.keyed[1] as i32, state.keyed[2] as i32);
            for stage in 0..STAGES - 1 {
                let [m00, m01, m10, m11, scale, offset] = state.bump[stage].map(f32::from_bits);
                (gl.uniform_4f)(u.bump[stage], m00, m01, m10, m11);
                (gl.uniform_2f)(u.luminance[stage], scale, offset);
            }
            let [r, g, b] = rgb(state.factor);
            (gl.uniform_4f)(u.factor, r, g, b, (state.factor >> 24) as f32 / 255.0);
            (gl.uniform_1i)(u.specular, state.specular as i32);
            (gl.uniform_1i)(u.fog, state.fog as i32);
            let [r, g, b] = rgb(state.fog_color);
            (gl.uniform_3f)(u.fog_color, r, g, b);
            let [start, end, density] = state.fog_range;
            (gl.uniform_3f)(u.fog_range, start, end, density);
            let (test, reference) = state.alpha_test.unwrap_or((8, 0.0));
            (gl.uniform_1i)(u.alpha_test, test as i32);
            (gl.uniform_1f)(u.alpha_reference, reference);
            (gl.uniform_1i)(u.sharp, state.sharp as i32);
            match state.blend {
                Some((source, destination)) => {
                    (gl.enable)(gl::BLEND);
                    // BOTHSRCALPHA and BOTHINVSRCALPHA set both factors.
                    let (s, d) = match source {
                        12 => (gl::SRC_ALPHA, gl::ONE_MINUS_SRC_ALPHA),
                        13 => (gl::ONE_MINUS_SRC_ALPHA, gl::SRC_ALPHA),
                        _ => (blend_factor(source), blend_factor(destination)),
                    };
                    (gl.blend_func)(s, d);
                }
                None => (gl.disable)(gl::BLEND),
            }
            match state.depth_test {
                Some(function) => {
                    (gl.enable)(gl::DEPTH_TEST);
                    (gl.depth_func)(compare(function));
                }
                None if state.depth_write => {
                    (gl.enable)(gl::DEPTH_TEST);
                    (gl.depth_func)(gl::ALWAYS);
                }
                None => (gl.disable)(gl::DEPTH_TEST),
            }
            (gl.depth_mask)(state.depth_write as u8);
            (gl.color_mask)(1, 1, 1, 1);
            // Direct3D culls by the order on screen, y down. The buffer keeps
            // that y as OpenGL's y, so Direct3D's clockwise is OpenGL's
            // counter-clockwise. CULL_CW (2) removes Direct3D-clockwise
            // triangles, so OpenGL's front faces are the clockwise ones; CULL_CCW
            // (3) the other way round.
            match state.cull {
                2 | 3 if state.primitive == gl::TRIANGLES => {
                    (gl.enable)(gl::CULL_FACE);
                    (gl.cull_face)(gl::BACK);
                    (gl.front_face)(if state.cull == 2 { gl::CW } else { gl::CCW });
                }
                _ => (gl.disable)(gl::CULL_FACE),
            }
            if state.sprite {
                (gl.disable)(gl::MULTISAMPLE);
            }
            (gl.draw_arrays)(state.primitive, 0, (self.vertices.len() / FLOATS) as i32);
            (gl.enable)(gl::MULTISAMPLE);
            let error = (gl.get_error)();
            if error != 0 {
                eprintln!("OpenGL error {error:#x} drawing with textures {:?}", state.textures);
            }
        }
        self.vertices.clear();
    }

    fn clear(&mut self, target: usize, color: Option<u32>, depth: Option<f32>, area: Option<[i32; 4]>) {
        let framebuffer = self.drawing(target);
        let gl = self.gl;
        let t = &self.targets[target];
        unsafe {
            (gl.bind_framebuffer)(gl::FRAMEBUFFER, framebuffer);
            (gl.viewport)(0, 0, t.width, t.height);
            match area {
                Some([left, top, right, bottom]) => {
                    (gl.enable)(gl::SCISSOR_TEST);
                    (gl.scissor)(left, top, (right - left).max(0), (bottom - top).max(0));
                }
                None => (gl.disable)(gl::SCISSOR_TEST),
            }
            let mut what = 0;
            if let Some(color) = color {
                let [r, g, b] = rgb(color);
                (gl.color_mask)(1, 1, 1, 1);
                (gl.clear_color)(r, g, b, 1.0);
                what |= gl::COLOR_BUFFER_BIT;
            }
            if let Some(depth) = depth {
                (gl.depth_mask)(1);
                (gl.clear_depth)(depth.clamp(0.0, 1.0) as f64);
                what |= gl::DEPTH_BUFFER_BIT;
            }
            (gl.clear)(what);
        }
    }

    /// Puts a texture and its levels on the card, replacing `old`.
    fn upload(&mut self, old: u32, levels: &[(u32, u32, Vec<u32>)]) -> u32 {
        let gl = self.gl;
        let name = if old != 0 { old } else { gl.texture(gl::LINEAR) };
        unsafe {
            (gl.active_texture)(gl::TEXTURE0);
            (gl.bind_texture)(gl::TEXTURE_2D, name);
            for (level, (width, height, texels)) in levels.iter().enumerate() {
                // 0xAARRGGBB in memory is blue first.
                (gl.tex_image)(gl::TEXTURE_2D, level as i32, gl::RGBA8 as i32, *width as i32, *height as i32, 0, gl::BGRA, gl::UNSIGNED_BYTE, texels.as_ptr() as *const c_void);
            }
            if levels.len() == 1 {
                // The maximum level first: with it at 0, as a new texture has
                // it, nothing is generated, and the texture is incomplete
                // (sampled as opaque black) for every mip-mapped filter.
                (gl.tex_parameter)(gl::TEXTURE_2D, gl::TEXTURE_MAX_LEVEL, 16);
                (gl.generate_mipmap)(gl::TEXTURE_2D);
            } else {
                (gl.tex_parameter)(gl::TEXTURE_2D, gl::TEXTURE_MAX_LEVEL, levels.len() as i32 - 1);
            }
        }
        name
    }

    fn collect(&mut self) {
        for name in self.textures_to_delete.drain(..) {
            unsafe { (self.gl.delete_textures)(1, &name) };
        }
    }

    /// Draws a picture, as 0xAARRGGBB with the top row first, onto a target.
    fn draw_picture(&mut self, target: usize, pixels: &[u32], size: (u32, u32), from: [i32; 4], to: [i32; 4], key: bool) {
        let gl = self.gl;
        unsafe {
            (gl.active_texture)(gl::TEXTURE0);
            (gl.bind_texture)(gl::TEXTURE_2D, self.picture);
            (gl.tex_image)(gl::TEXTURE_2D, 0, gl::RGBA8 as i32, size.0 as i32, size.1 as i32, 0, gl::BGRA, gl::UNSIGNED_BYTE, pixels.as_ptr() as *const c_void);
        }
        let framebuffer = self.drawing(target);
        let (width, height) = (self.targets[target].width, self.targets[target].height);
        self.draw_texture(framebuffer, (width, height), self.picture, (size.0 as i32, size.1 as i32), from, to, key);
    }

    /// Draws a rectangle of a texture (0xAARRGGBB, top row first, of `size`) onto a rectangle
    /// of a framebuffer of `target_size`, with no blending or depth.
    fn draw_texture(&mut self, framebuffer: u32, target_size: (i32, i32), texture: u32, size: (i32, i32), from: [i32; 4], to: [i32; 4], key: bool) {
        let gl = self.gl;
        let (w, h) = (size.0 as f32, size.1 as f32);
        let (tw, th) = (target_size.0 as f32, target_size.1 as f32);
        unsafe {
            (gl.active_texture)(gl::TEXTURE0);
            (gl.bind_texture)(gl::TEXTURE_2D, texture);
            (gl.bind_framebuffer)(gl::FRAMEBUFFER, framebuffer);
            (gl.viewport)(0, 0, target_size.0, target_size.1);
            (gl.use_program)(self.picture_program);
            (gl.bind_vertex_array)(self.array);
            let p = self.picture_program;
            (gl.uniform_1i)(gl.uniform(p, c"u_picture"), 0);
            (gl.uniform_1i)(gl.uniform(p, c"u_key"), key as i32);
            (gl.uniform_4f)(gl.uniform(p, c"u_from"), from[0] as f32 / w, from[1] as f32 / h, from[2] as f32 / w, from[3] as f32 / h);
            (gl.uniform_4f)(gl.uniform(p, c"u_to"), to[0] as f32 / tw * 2.0 - 1.0, to[1] as f32 / th * 2.0 - 1.0, to[2] as f32 / tw * 2.0 - 1.0, to[3] as f32 / th * 2.0 - 1.0);
            (gl.disable)(gl::BLEND);
            (gl.disable)(gl::DEPTH_TEST);
            (gl.disable)(gl::SCISSOR_TEST);
            (gl.disable)(gl::CULL_FACE);
            (gl.color_mask)(1, 1, 1, 1);
            (gl.draw_arrays)(gl::TRIANGLE_STRIP, 0, 4);
        }
    }

    fn blit(&mut self, from: usize, source: [i32; 4], to: usize, target: [i32; 4]) {
        let gl = self.gl;
        // Both textures are made current first, and the destination's samples start again from
        // its texture at their next draw.
        self.resolve(from);
        self.resolve(to);
        self.texture_written(to);
        unsafe {
            (gl.bind_framebuffer)(gl::READ_FRAMEBUFFER, self.targets[from].framebuffer);
            (gl.bind_framebuffer)(gl::DRAW_FRAMEBUFFER, self.targets[to].framebuffer);
            (gl.disable)(gl::SCISSOR_TEST);
            (gl.color_mask)(1, 1, 1, 1);
            (gl.blit_framebuffer)(source[0], source[1], source[2], source[3], target[0], target[1], target[2], target[3], gl::COLOR_BUFFER_BIT, gl::LINEAR as u32);
        }
    }

    /// A target's pixels as 0xRRGGBB, top row first.
    fn read(&self, target: usize) -> (usize, usize, Vec<u32>) {
        let t = &self.targets[target];
        let mut pixels = vec![0u32; (t.width * t.height) as usize];
        unsafe {
            (self.gl.bind_framebuffer)(gl::READ_FRAMEBUFFER, t.framebuffer);
            (self.gl.read_pixels)(0, 0, t.width, t.height, gl::BGRA, gl::UNSIGNED_BYTE, pixels.as_mut_ptr() as *mut c_void);
        }
        (t.width as usize, t.height as usize, pixels)
    }

    /// The depths in a part of a target (left, top, right, bottom, inside it), top row first.
    fn read_depth(&mut self, target: usize, [left, top, right, bottom]: [i32; 4]) -> Vec<f32> {
        self.flush();
        let drawn = self.drawing(target);
        let gl = self.gl;
        let own = self.targets[target].framebuffer;
        let mut depths = vec![1.0f32; ((right - left) * (bottom - top)) as usize];
        unsafe {
            if drawn != own {
                // Samples can't be read: one of each pixel goes to the target's own depth, which
                // has the same format and is unused while there are samples.
                (gl.bind_framebuffer)(gl::READ_FRAMEBUFFER, drawn);
                (gl.bind_framebuffer)(gl::DRAW_FRAMEBUFFER, own);
                (gl.disable)(gl::SCISSOR_TEST);
                (gl.depth_mask)(1);
                (gl.blit_framebuffer)(left, top, right, bottom, left, top, right, bottom, gl::DEPTH_BUFFER_BIT, gl::NEAREST as u32);
            }
            (gl.bind_framebuffer)(gl::READ_FRAMEBUFFER, own);
            (gl.read_pixels)(left, top, right - left, bottom - top, gl::DEPTH_COMPONENT, gl::FLOAT, depths.as_mut_ptr() as *mut c_void);
        }
        depths
    }

    /// Copies a target into guest memory in the surface's format, for a Lock.
    fn read_back(&mut self, cpu: &mut Cpu, target: usize, at: u32, pitch: u32, format: Format, width: u32, height: u32) {
        self.flush();
        self.resolve(target);
        let (w, h, pixels) = self.read(target);
        for y in 0..height.min(h as u32) {
            for x in 0..width.min(w as u32) {
                let value = format.encode(0xff00_0000 | pixels[(y as usize) * w + x as usize]);
                write_pixel(cpu, at + y * pitch, x, format.bytes(), value);
            }
        }
    }

    /// Puts guest pixels back on a target after a Lock.
    fn write_back(&mut self, cpu: &mut Cpu, target: usize, at: u32, pitch: u32, format: Format, width: u32, height: u32) {
        let mut pixels = Vec::with_capacity((width * height) as usize);
        for y in 0..height {
            for x in 0..width {
                pixels.push(format.decode(read_pixel(cpu, at + y * pitch, x, format.bytes())) | 0xff00_0000);
            }
        }
        let whole = [0, 0, width as i32, height as i32];
        self.draw_picture(target, &pixels, (width, height), whole, whole, false);
    }
}

/// DirectDraw's entry points: the display object.
pub fn find(name: &str) -> Option<GuestFn> {
    super::table! { name;
        "DirectDrawCreate" 3 |cpu| {
            let out = cpu.arg(1);
            let display = object(cpu, "IDirectDraw");
            cpu.w32(out, display);
            OK
        }
        "DirectDrawCreateClipper" 3 |cpu| {
            let out = cpu.arg(1);
            let clipper = object(cpu, "IDirectDrawClipper");
            cpu.w32(out, clipper);
            OK
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cpu::test_cpu;

    /// A texture with two mip levels made along with it, as `CreateSurface` makes one.
    fn mipmapped(cpu: &mut Cpu) -> (u32, u32, u32) {
        let caps = CAPS_MIPMAP | CAPS_VIDEOMEMORY;
        let root = new_surface(cpu, 8, 8, Format::RGB565, caps | CAPS_COMPLEX);
        let first = new_surface(cpu, 4, 4, Format::RGB565, caps);
        let second = new_surface(cpu, 2, 2, Format::RGB565, caps);
        let state = d3d(cpu);
        state.surfaces.get_mut(&root).unwrap().attached.push(first);
        state.surfaces.get_mut(&first).unwrap().attached.push(second);
        state.surfaces.get_mut(&first).unwrap().part_of = root;
        state.surfaces.get_mut(&second).unwrap().part_of = root;
        (root, first, second)
    }

    #[test]
    fn a_surface_is_freed_at_its_last_release_with_its_mip_levels() {
        let mut cpu = test_cpu();
        let (root, first, second) = mipmapped(&mut cpu);
        for level in [root, first, second] {
            pixels(&mut cpu, level);
        }
        assert_eq!(add_ref(d3d(&mut cpu), root), 2);
        assert_eq!(release(&mut cpu, root), 1);
        assert!(d3d(&mut cpu).surfaces.contains_key(&root));
        assert_eq!(release(&mut cpu, root), 0);
        let state = d3d(&mut cpu);
        assert!(state.surfaces.is_empty(), "the mip levels go with their surface");
        assert_eq!(state.freed, 3);
    }

    #[test]
    fn a_mip_level_released_alone_stays_until_its_surface_goes() {
        let mut cpu = test_cpu();
        let (root, first, _) = mipmapped(&mut cpu);
        // GetAttachedSurface hands out a reference, which the game gives back.
        add_ref(d3d(&mut cpu), first);
        release(&mut cpu, first);
        release(&mut cpu, first);
        assert!(d3d(&mut cpu).surfaces.contains_key(&first));
        release(&mut cpu, root);
        assert!(!d3d(&mut cpu).surfaces.contains_key(&first));
    }

    #[test]
    fn the_texture_interface_shares_its_surfaces_count() {
        let mut cpu = test_cpu();
        let surface = new_surface(&mut cpu, 4, 4, Format::RGB565, CAPS_VIDEOMEMORY);
        let texture = texture_object(&mut cpu, surface);
        // QueryInterface for the texture counts as a reference.
        add_ref(d3d(&mut cpu), texture);
        assert_eq!(release(&mut cpu, surface), 1);
        assert!(d3d(&mut cpu).texture_objects.contains_key(&texture));
        assert_eq!(release(&mut cpu, texture), 0);
        let state = d3d(&mut cpu);
        assert!(state.surfaces.is_empty());
        assert!(state.texture_objects.is_empty());
        // A call on the freed interface finds nothing, and doesn't fail.
        assert_eq!(release(&mut cpu, texture), 0);
        assert_eq!(add_ref(d3d(&mut cpu), texture), 1);
    }

    #[test]
    fn a_stage_holds_its_texture_and_forgets_it_when_freed() {
        let mut cpu = test_cpu();
        let surface = new_surface(&mut cpu, 4, 4, Format::RGB565, CAPS_VIDEOMEMORY);
        let state = d3d(&mut cpu);
        state.stages[0].texture = surface;
        add_ref(state, surface);
        release(&mut cpu, surface);
        assert!(d3d(&mut cpu).surfaces.contains_key(&surface), "SetTexture's reference keeps it");
        // TEXTUREHANDLE takes no reference: a stage may still name a freed surface.
        release(&mut cpu, surface);
        let state = d3d(&mut cpu);
        assert!(!state.surfaces.contains_key(&surface));
        assert_eq!(state.stages[0].texture, 0);
    }

    #[test]
    fn an_attached_z_buffer_is_released_with_its_surface() {
        let mut cpu = test_cpu();
        let target = new_surface(&mut cpu, 4, 4, Format::RGB565, CAPS_VIDEOMEMORY);
        let depth = new_surface(&mut cpu, 4, 4, Format::Z16, CAPS_ZBUFFER);
        let state = d3d(&mut cpu);
        state.surfaces.get_mut(&target).unwrap().attached.push(depth);
        add_ref(state, depth);
        release(&mut cpu, depth);
        assert!(d3d(&mut cpu).surfaces.contains_key(&depth), "the target's reference keeps it");
        release(&mut cpu, target);
        assert!(d3d(&mut cpu).surfaces.is_empty());
    }

    #[test]
    fn the_card_offers_gamma_so_the_games_bar_works() {
        const AT: u32 = 0x0020_0000;
        let mut cpu = test_cpu();
        cpu.w32(AT, 0x17c);
        display_caps(&mut cpu, AT);
        // The engine tests exactly these two bits (`Drakan.exe` 0x439b50): gamma, which
        // turns the bar on, and a calibrated ramp, which it would then ask for.
        assert_eq!(cpu.r32(AT + 8) & 0x12_0000, 0x2_0000);
    }

    #[test]
    fn the_games_gamma_ramp_is_kept_and_put_back() {
        const FIRST: u32 = 0x0020_0000;
        const SECOND: u32 = 0x0020_1000;
        let mut cpu = test_cpu();
        // As the engine does: it keeps the ramp it found and sets its own.
        assert_eq!(get_gamma(&mut cpu, FIRST), OK);
        assert_eq!((cpu.r16(FIRST), cpu.r16(FIRST + 0x1fe), cpu.r16(FIRST + 0x200)), (0, 0xffff, 0));
        for index in 0..0x300 {
            cpu.w16(SECOND + index * 2, 0x8000);
        }
        assert_eq!(set_gamma(&mut cpu, SECOND), OK);
        assert_eq!(gamma(&cpu), Some(&Ramp::read(&cpu, SECOND)));
        assert_eq!(set_gamma(&mut cpu, FIRST), OK);
        assert_eq!(gamma(&cpu), None);
        assert_eq!(set_gamma(&mut cpu, 0), E_INVALIDARG);
    }

    #[test]
    fn the_screen_and_the_target_are_never_freed() {
        let mut cpu = test_cpu();
        let primary = new_surface(&mut cpu, 4, 4, Format::RGB565, CAPS_PRIMARY);
        let target = new_surface(&mut cpu, 4, 4, Format::RGB565, CAPS_3DDEVICE);
        let state = d3d(&mut cpu);
        (state.primary, state.target) = (primary, target);
        release(&mut cpu, primary);
        release(&mut cpu, target);
        assert_eq!(d3d(&mut cpu).surfaces.len(), 2);
    }

    #[test]
    fn freed_pixels_go_back_to_the_heap() {
        let mut cpu = test_cpu();
        let surface = new_surface(&mut cpu, 4, 4, Format::RGB565, CAPS_VIDEOMEMORY);
        let block = pixels(&mut cpu, surface);
        let waiting = cpu.host.quarantine.len();
        release(&mut cpu, surface);
        assert!(cpu.host.quarantine.contains(&block));
        // The pixels and the surface object itself.
        assert_eq!(cpu.host.quarantine.len(), waiting + 2);
    }

    #[test]
    fn depths_fill_the_range_of_their_surface() {
        assert_eq!([0.0, 1.0, 0.5, -1.0, 2.0].map(|depth| depth_value(depth, 0xffff)), [0, 0xffff, 0x8000, 0, 0xffff]);
        assert_eq!(depth_value(1.0, 0xff_ffff), 0xff_ffff);
        assert_eq!(depth_value(1.0, 0xffff_ff00), 0xffff_ff00, "24 bits above the stencil's");
        assert_eq!(depth_value(1.0, 0), 0);
    }

    #[test]
    fn a_depth_area_is_cut_to_its_surface() {
        assert_eq!(area_within(None, 640, 480), Some([0, 0, 640, 480]));
        assert_eq!(area_within(Some([-3, 475, 8, 486]), 640, 480), Some([0, 475, 8, 480]));
        assert_eq!(area_within(Some([640, 10, 651, 21]), 640, 480), None);
    }

    #[test]
    fn a_depth_surface_stands_for_the_target_it_is_attached_to() {
        let mut cpu = test_cpu();
        let (shown, other) = (new_surface(&mut cpu, 4, 4, Format::RGB565, CAPS_3DDEVICE), new_surface(&mut cpu, 4, 4, Format::RGB565, CAPS_3DDEVICE));
        let depth = new_surface(&mut cpu, 4, 4, Format::Z16, CAPS_ZBUFFER);
        let state = d3d(&mut cpu);
        state.surfaces.get_mut(&shown).unwrap().target = Some(0);
        state.surfaces.get_mut(&other).unwrap().target = Some(1);
        assert_eq!(state.depth_target(depth), None);
        state.target = shown;
        assert_eq!(state.depth_target(depth), Some(0), "attached to nothing: the device's");
        state.surfaces.get_mut(&other).unwrap().attached.push(depth);
        assert_eq!(state.depth_target(depth), Some(1));
    }

    #[test]
    fn formats_round_trip_their_channels() {
        assert_eq!(Format::RGB565.decode(0xf800), 0xffff_0000);
        assert_eq!(Format::RGB565.encode(0xff00_ff00), 0x07e0);
        assert_eq!(Format::ARGB1555.decode(0x8000 | 0x001f), 0xff00_00ff);
        assert_eq!(Format::ARGB1555.decode(0x7c00) >> 24, 0);
        assert_eq!(Format::ARGB4444.decode(0xf0f0), 0xff00_ff00);
        assert_eq!(Format::XRGB8888.decode(0x12_3456), 0xff12_3456);
        assert_eq!(Format::ARGB8888.encode(0x8012_3456), 0x8012_3456);
    }

    /// Bump maps reach the card as red = du, green = dv, blue = luminance, with 128 for 0 and
    /// 1 for -1 and up to 254 for (nearly) 1, which the shader undoes with (value * 255 - 128) / 127.
    #[test]
    fn bump_maps_decode_to_biased_du_dv_and_luminance() {
        let v8u8 = Format { bits: 16, masks: [0xff, 0xff00, 0, 0], palette: false, depth: false, bump: true };
        let channels = |argb: u32| (argb >> 16 & 255, argb >> 8 & 255, argb & 255, argb >> 24);
        // No change: du = dv = 0, and luminance is full when there is none.
        assert_eq!(channels(v8u8.decode(0)), (128, 128, 255, 255));
        // du = -128 (the lowest), dv = 127 (the highest: 127/128 of the way up, 254).
        let (du, dv, _, _) = channels(v8u8.decode(0x7f80));
        assert_eq!((du, dv), (1, 254));
        // du = 64 is a half step up.
        let (du, _, _, _) = channels(v8u8.decode(0x0040));
        assert_eq!(du, 128 + 64);
        let l6v5u5 = Format { bits: 16, masks: [0x1f, 0x3e0, 0xfc00, 0], palette: false, depth: false, bump: true };
        // du = -16 (all five bits' sign), dv = 8 (half), luminance 63 of 63.
        let (du, dv, luminance, _) = channels(l6v5u5.decode(0xfc00 | 8 << 5 | 0x10));
        assert_eq!((du, dv, luminance), (1, 128 + 64, 255));
        // Luminance 0 and 21 of 63.
        assert_eq!(channels(l6v5u5.decode(0)).2, 0);
        assert_eq!(channels(l6v5u5.decode(21 << 10)).2, 85);
        // The shader's undoing gives back what the card holds.
        let undone = |byte: f32| (byte - 128.0) / 127.0;
        assert_eq!(undone(1.0), -1.0);
        assert_eq!(undone(128.0), 0.0);
    }

    #[test]
    fn display_modes_have_16_10_and_the_desktop() {
        let plain = super::display_modes(None);
        for mode in [(1280, 800), (1680, 1050), (1920, 1200), (2560, 1600)] {
            assert!(plain.contains(&mode));
        }
        let odd = super::display_modes(Some((3000, 2000)));
        assert!(odd.contains(&(3000, 2000)) && odd.windows(2).all(|pair| pair[0] < pair[1]));
        assert_eq!(super::display_modes(Some((1920, 1200))), plain);
        assert_eq!(super::display_modes(Some((320, 200))), plain);
    }

    #[test]
    fn a_zoom_scales_around_its_point_and_leaves_the_whole_target() {
        let zoom = super::Zoom { scale: 2.0, from: [640.0, 360.0], to: [640.0, 360.0] };
        assert_eq!(zoom.point(640.0, 0), 640.0);
        assert_eq!(zoom.point(300.0, 1), 240.0);
        assert_eq!(zoom.rectangle([540.0, 310.0, 740.0, 410.0], 1280.0, 720.0), [440.0, 260.0, 840.0, 460.0]);
        assert_eq!(zoom.rectangle([0.0, 0.0, 1280.0, 720.0], 1280.0, 720.0), [0.0, 0.0, 1280.0, 720.0]);
        // Never past the target, which a scissor can't be.
        assert_eq!(zoom.rectangle([100.0, 100.0, 740.0, 620.0], 1280.0, 720.0), [0.0, 0.0, 840.0, 720.0]);
    }

    #[test]
    fn a_zoomed_sprite_spans_whole_texels() {
        use super::{FLOATS, TEX0};
        // Glyphs at pixel (100, 50) as Drakan draws them: 6x12 upside down
        // (seen in a trace), and the same mirrored.
        for ((left, right), (first, last)) in [((87.5, 93.5), (87.0, 93.0)), ((93.5, 87.5), (94.0, 88.0))] {
            let mut quad: Vec<f32> = [(100.0f32, 50.0f32, left, 124.5f32), (106.0, 50.0, right, 124.5), (106.0, 62.0, right, 113.0), (100.0, 62.0, left, 113.0)]
                .iter()
                .flat_map(|&(x, y, u, v)| {
                    let mut vertex = [0.0f32; FLOATS];
                    (vertex[0], vertex[1], vertex[TEX0], vertex[TEX0 + 1]) = (x, y, u / 256.0, v / 256.0);
                    vertex
                })
                .collect();
            super::span_whole_texels(&mut quad, [256.0, 256.0]);
            assert_eq!((quad[0], quad[1]), (99.5, 49.5));
            let opposite = 2 * FLOATS;
            assert_eq!((quad[TEX0] * 256.0, quad[TEX0 + 1] * 256.0), (first, 125.0));
            assert_eq!((quad[opposite + TEX0] * 256.0, quad[opposite + TEX0 + 1] * 256.0), (last, 113.0));
        }
    }

    #[test]
    fn a_sprite_is_an_upright_rectangle_at_one_depth() {
        let corners = |points: [(f32, f32, f32); 4]| points.map(|(x, y, z)| [x, y, z, 1.0]);
        let letter = corners([(100.0, 50.0, 0.1), (106.0, 50.0, 0.1), (106.0, 62.0, 0.1), (100.0, 62.0, 0.1)]);
        assert!(super::flat_sprite(&letter));
        // The other way round, and mirrored.
        assert!(super::flat_sprite(&[letter[0], letter[3], letter[2], letter[1]]));
        assert!(super::flat_sprite(&[letter[1], letter[0], letter[3], letter[2]]));
        // A turned sprite and parts of the scene keep their smooth edges.
        assert!(!super::flat_sprite(&corners([(100.0, 50.0, 0.1), (106.0, 51.0, 0.1), (105.0, 62.0, 0.1), (99.0, 61.0, 0.1)])));
        assert!(!super::flat_sprite(&corners([(100.0, 50.0, 0.1), (106.0, 50.0, 0.2), (106.0, 62.0, 0.2), (100.0, 62.0, 0.1)])));
        assert!(!super::flat_sprite(&corners([(100.0, 50.0, 0.1), (106.0, 50.0, 0.1), (106.0, 62.0, 0.1), (103.0, 62.0, 0.1)])));
    }

    #[test]
    fn the_scene_covers_the_first_column_and_row_whole() {
        // A triangle the game cut off at the picture's upper left corner. The shader adds half
        // a pixel, so -0.5 is the picture's very edge.
        let corners = |points: [(f32, f32); 3], edge: [f32; 2]| {
            let mut vertices: Vec<f32> = points.iter().flat_map(|&(x, y)| { let mut v = [7.0f32; FLOATS]; (v[0], v[1]) = (x, y); v }).collect();
            super::reach_viewport_edge(&mut vertices, edge);
            assert!(vertices.chunks(FLOATS).all(|v| v[2..].iter().all(|&other| other == 7.0)), "only the place changes");
            vertices.chunks(FLOATS).map(|v| (v[0], v[1])).collect::<Vec<_>>()
        };
        assert_eq!(corners([(0.0, 0.0), (640.0, 0.0), (0.0, 480.0)], [0.0, 0.0]), [(-0.5, -0.5), (640.0, -0.5), (-0.5, 480.0)]);
        // The game's cut isn't always exact, and corners inside the picture stay.
        assert_eq!(corners([(0.001, 5.0), (0.5, 1.0), (30.0, -0.001)], [0.0, 0.0]), [(-0.5, 5.0), (0.5, 1.0), (30.0, -0.5)]);
        // A viewport that starts further in.
        assert_eq!(corners([(100.0, 50.0), (0.0, 0.0), (200.0, 60.0)], [100.0, 50.0]), [(99.5, 49.5), (0.0, 0.0), (200.0, 60.0)]);
    }

    #[test]
    fn a_sharp_draw_knows_the_rectangle_its_texture_spans() {
        // A glyph mirrored left to right: texels 13..8 across, 4..16 down.
        let mut vertices = Vec::new();
        for (u, v) in [(13.0, 4.0), (8.0, 4.0), (8.0, 16.0), (13.0, 16.0)] {
            let mut vertex = [0.0f32; FLOATS];
            vertex[TEX0] = u / 64.0;
            vertex[TEX0 + 1] = v / 32.0;
            vertices.extend_from_slice(&vertex);
        }
        sharp_rectangle(&mut vertices);
        for vertex in vertices.chunks(FLOATS) {
            assert_eq!(vertex[RECT..RECT + 4], [8.0 / 64.0, 4.0 / 32.0, 13.0 / 64.0, 16.0 / 32.0]);
            // The coordinates themselves stay as the game gave them.
            assert!(vertex[TEX0] == 8.0 / 64.0 || vertex[TEX0] == 13.0 / 64.0);
        }
    }

    #[test]
    fn sharp_sampling_keeps_texels_solid_and_off_the_neighbour() {
        // 1080p at "100%": 1080 / 768 screen pixels per texel.
        let scale = 1080.0 / 768.0;
        // The middle of a texel and most of it read as the texel itself.
        assert_eq!(sharp_fraction(0.5, scale), 0.5);
        assert_eq!(sharp_fraction(0.4, scale), 0.5);
        // The screen pixel nearest a sprite's edge, half a pixel inside it,
        // still reads the texel itself, never its neighbour in the sheet.
        let edge = 1.0 - 0.5 / scale;
        assert!((sharp_fraction(edge, scale) - 0.5).abs() < 1e-6);
        assert!((sharp_fraction(1.0 - edge, scale) - 0.5).abs() < 1e-6);
        // At the texel's edge it's half way to the next, as bilinear is.
        assert!((sharp_fraction(1.0, scale) - 1.0).abs() < 1e-6);
        // Not enlarged: plain bilinear filtering.
        assert_eq!(sharp_fraction(0.8, 1.0), 0.8);
        // Enlarged a lot: nearly nearest-neighbour.
        assert_eq!(sharp_fraction(0.9, 8.0), 0.5);
    }

    #[test]
    fn vertex_sizes_follow_the_fvf() {
        assert_eq!(vertex_size(3), 32); // TLVERTEX
        assert_eq!(vertex_size(2), 32); // LVERTEX
        assert_eq!(vertex_size(1), 32); // VERTEX
        assert_eq!(vertex_size(FVF_XYZRHW | FVF_DIFFUSE | 0x200), 36);
    }

    #[test]
    fn legacy_filters_map_to_stage_filters() {
        assert_eq!(legacy_filter(2, 6), [2, 2, 3]);
        assert_eq!(legacy_filter(1, 1), [1, 1, 1]);
    }

    #[test]
    fn transforms_multiply_in_direct3d_order() {
        let mut scale = identity();
        scale[0] = 2.0;
        let mut shift = identity();
        shift[12] = 3.0;
        // A row vector times scale, then shift: x * 2 + 3.
        let both = multiply(&scale, &shift);
        assert_eq!(both[0], 2.0);
        assert_eq!(both[12], 3.0);
    }
}

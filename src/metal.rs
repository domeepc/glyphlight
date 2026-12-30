//! The renderer's calls on Metal, for macOS: the part of miniquad's context that `renderer.rs` uses, under the same
//! names. Miniquad's own Metal context cannot run this renderer (no depth textures, no alpha blending of its own).
//!
//! GL's conventions are kept: vertices come out of the translated shaders upside down, so row 0 of every target is
//! its bottom, as in GL, and `gl_FragCoord` and `texelFetch` agree with it. Only `commit_frame` turns the picture over.
//!
//! A command buffer keeps what it uses alive until it is done, so buffers and textures may be released at once.
use miniquad::native::apple::{apple_util::*, frameworks::*};
use miniquad::{
    BlendFactor, BlendValue, BufferLayout, BufferType, BufferUsage, Comparison, Equation, FilterMode, MipmapFilterMode,
    PassAction, TextureFormat, TextureParams, TextureWrap, VertexAttribute, VertexFormat, VertexStep, window,
};
use objc::rc::{StrongPtr, autoreleasepool};
use objc::{class, msg_send, sel, sel_impl};

/// Vertex buffers come after the uniforms, which the shaders expect at 0.
const VERTICES: usize = 1;

/// Shows the finished picture, the right way up.
const PRESENT: &str = "
#include <metal_stdlib>
using namespace metal;
struct Corner { float4 at [[position]]; float2 uv; };
vertex Corner corner(uint i [[vertex_id]]) {
    float2 uv = float2((i << 1) & 2, i & 2);
    return { float4(uv * 2.0 - 1.0, 0.0, 1.0), uv };
}
fragment float4 picture(Corner in [[stage_in]], texture2d<float> tex [[texture(0)]]) {
    constexpr sampler nearest(filter::nearest);
    return float4(tex.sample(nearest, in.uv).rgb, 1.0);
}";

#[derive(Clone, Copy)]
pub struct BufferId(ObjcId);

#[derive(Clone, Copy)]
pub struct TextureId {
    texture: ObjcId,
    sampler: ObjcId,
}

#[derive(Clone, Copy)]
pub struct ShaderId {
    vertex: ObjcId,
    fragment: ObjcId,
}

#[derive(Clone, Copy)]
pub struct RenderPass {
    color: TextureId,
    depth: Option<TextureId>,
}

#[derive(Clone, Copy)]
pub struct Pipeline(usize);

pub struct Bindings {
    pub vertex_buffers: Vec<BufferId>,
    pub index_buffer: BufferId,
    pub images: Vec<TextureId>,
}

pub struct BufferSource<'a>(&'a [u8]);

impl<'a> BufferSource<'a> {
    pub fn slice<T>(data: &'a [T]) -> Self {
        Self(unsafe { std::slice::from_raw_parts(data.as_ptr().cast(), size_of_val(data)) })
    }
}

pub struct UniformsSource<'a>(&'a [u8]);

impl<'a> UniformsSource<'a> {
    pub fn table<T>(data: &'a T) -> Self {
        Self(BufferSource::slice(std::slice::from_ref(data)).0)
    }
}

/// Always adds, which is all the renderer asks for.
#[derive(Clone, Copy)]
pub struct BlendState(BlendFactor, BlendFactor);

impl BlendState {
    pub fn new(equation: Equation, source: BlendFactor, destination: BlendFactor) -> Self {
        assert!(equation == Equation::Add);
        Self(source, destination)
    }
}

#[derive(Clone, Copy)]
pub struct PipelineParams {
    pub depth_test: Comparison,
    pub depth_write: bool,
    pub color_blend: Option<BlendState>,
    /// As in GL, the colour's unless given.
    pub alpha_blend: Option<BlendState>,
    /// Which of red, green, blue and alpha are written.
    pub color_write: (bool, bool, bool, bool),
}

impl Default for PipelineParams {
    fn default() -> Self {
        Self {
            depth_test: Comparison::Always,
            depth_write: false,
            color_blend: None,
            alpha_blend: None,
            color_write: (true, true, true, true),
        }
    }
}

struct PipelineState {
    descriptor: ObjcId,
    depth: ObjcId,
    /// One for each pair of formats (colour, depth) it has drawn into.
    /// shortcut: made when first drawn with, make them in `new_pipeline` if the first sight of water stutters.
    made: Vec<([u64; 2], ObjcId)>,
}

pub struct Context {
    view: ObjcId,
    device: ObjcId,
    queue: ObjcId,
    /// The frame being put together, and the one last sent off.
    commands: Option<StrongPtr>,
    sent: Option<StrongPtr>,
    encoder: Option<StrongPtr>,
    formats: [u64; 2],
    pipelines: Vec<PipelineState>,
    index_buffer: ObjcId,
    /// Stands in for the window, and its size.
    screen: Option<(RenderPass, (f32, f32))>,
    present: ObjcId,
}

fn describe(error: ObjcId) -> String {
    if error == nil {
        return "no reason given".into();
    }
    unsafe { nsstring_to_string(msg_send![error, localizedDescription]) }
}

fn format(texture: Option<TextureId>) -> u64 {
    texture.map_or(0, |t| unsafe { msg_send![t.texture, pixelFormat] })
}

fn factor(factor: BlendFactor) -> u64 {
    use BlendValue::*;
    (match factor {
        BlendFactor::Zero => MTLBlendFactor::Zero,
        BlendFactor::One => MTLBlendFactor::One,
        BlendFactor::Value(SourceColor) => MTLBlendFactor::SourceColor,
        BlendFactor::Value(SourceAlpha) => MTLBlendFactor::SourceAlpha,
        BlendFactor::Value(DestinationColor) => MTLBlendFactor::DestinationColor,
        BlendFactor::Value(DestinationAlpha) => MTLBlendFactor::DestinationAlpha,
        BlendFactor::OneMinusValue(SourceColor) => MTLBlendFactor::OneMinusSourceColor,
        BlendFactor::OneMinusValue(SourceAlpha) => MTLBlendFactor::OneMinusSourceAlpha,
        BlendFactor::OneMinusValue(DestinationColor) => MTLBlendFactor::OneMinusDestinationColor,
        BlendFactor::OneMinusValue(DestinationAlpha) => MTLBlendFactor::OneMinusDestinationAlpha,
        BlendFactor::SourceAlphaSaturate => MTLBlendFactor::SourceAlphaSaturated,
    }) as u64
}

impl Context {
    pub fn new() -> Self {
        autoreleasepool(|| unsafe {
            let view = window::apple_view();
            let device: ObjcId = msg_send![view, device];
            assert!(device != nil, "this Mac has no graphics device that supports Metal");
            let mut new = Self {
                view,
                device,
                queue: msg_send![device, newCommandQueue],
                commands: None,
                sent: None,
                encoder: None,
                formats: [0; 2],
                pipelines: Vec::new(),
                index_buffer: nil,
                screen: None,
                present: nil,
            };
            let descriptor: ObjcId = msg_send![class!(MTLRenderPipelineDescriptor), new];
            let _: () = msg_send![descriptor, setVertexFunction: new.function(PRESENT, "corner")];
            let _: () = msg_send![descriptor, setFragmentFunction: new.function(PRESENT, "picture")];
            let target: u64 = msg_send![view, colorPixelFormat];
            new.present = new.state(descriptor, [target, 0]);
            new
        })
    }

    fn function(&self, source: &str, name: &str) -> ObjcId {
        unsafe {
            let options: ObjcId = msg_send![class!(MTLCompileOptions), new];
            // Metal 2.2 (macOS 10.15), which the shaders are translated to.
            let _: () = msg_send![options, setLanguageVersion: 0x20002u64];
            // GL keeps to the order written, and to what happens with infinities.
            let _: () = msg_send![options, setFastMathEnabled: NO];
            let mut error: ObjcId = nil;
            let library: ObjcId = msg_send![self.device, newLibraryWithSource: str_to_nsstring(source)
                options: options error: &mut error];
            let _: () = msg_send![options, release];
            assert!(library != nil, "Metal shader failed to compile: {}", describe(error));
            let function: ObjcId = msg_send![library, newFunctionWithName: str_to_nsstring(name)];
            assert!(function != nil, "Metal shader has no {name}");
            let _: () = msg_send![library, release];
            function
        }
    }

    fn state(&self, descriptor: ObjcId, [color, depth]: [u64; 2]) -> ObjcId {
        unsafe {
            let colors: ObjcId = msg_send![descriptor, colorAttachments];
            let first: ObjcId = msg_send![colors, objectAtIndexedSubscript: 0u64];
            let _: () = msg_send![first, setPixelFormat: color];
            let _: () = msg_send![descriptor, setDepthAttachmentPixelFormat: depth];
            let mut error: ObjcId = nil;
            let state: ObjcId = msg_send![self.device, newRenderPipelineStateWithDescriptor: descriptor
                error: &mut error];
            assert!(state != nil, "Metal pipeline failed (formats {color}, {depth}): {}", describe(error));
            state
        }
    }

    /// The translated stages of one program.
    pub fn new_shader(&mut self, vertex: &str, fragment: &str) -> ShaderId {
        autoreleasepool(|| ShaderId {
            vertex: self.function(vertex, "main0"),
            fragment: self.function(fragment, "main0"),
        })
    }

    /// Attributes are numbered in the order given, which is that of the `in`s in the shader.
    pub fn new_pipeline(
        &mut self,
        buffers: &[BufferLayout],
        attributes: &[VertexAttribute],
        shader: ShaderId,
        params: PipelineParams,
    ) -> Pipeline {
        autoreleasepool(|| unsafe {
            let descriptor: ObjcId = msg_send![class!(MTLRenderPipelineDescriptor), new];
            let _: () = msg_send![descriptor, setVertexFunction: shader.vertex];
            let _: () = msg_send![descriptor, setFragmentFunction: shader.fragment];

            let vertices: ObjcId = msg_send![class!(MTLVertexDescriptor), vertexDescriptor];
            let mut strides = vec![0u64; buffers.len()];
            for (i, attribute) in attributes.iter().enumerate() {
                let (format, size) = match attribute.format {
                    VertexFormat::Float2 => (MTLVertexFormat::Float2, 8),
                    VertexFormat::Float3 => (MTLVertexFormat::Float3, 12),
                    VertexFormat::Float4 => (MTLVertexFormat::Float4, 16),
                    other => panic!("no vertices of {other:?}"),
                };
                let all: ObjcId = msg_send![vertices, attributes];
                let one: ObjcId = msg_send![all, objectAtIndexedSubscript: i as u64];
                let _: () = msg_send![one, setFormat: format as u64];
                let _: () = msg_send![one, setOffset: strides[attribute.buffer_index]];
                let _: () = msg_send![one, setBufferIndex: (VERTICES + attribute.buffer_index) as u64];
                strides[attribute.buffer_index] += size;
            }
            for (i, (buffer, stride)) in buffers.iter().zip(strides).enumerate() {
                let (step, rate) = match buffer.step_func {
                    VertexStep::PerVertex => (MTLVertexStepFunction::PerVertex, 1),
                    VertexStep::PerInstance => (MTLVertexStepFunction::PerInstance, buffer.step_rate as u64),
                };
                let all: ObjcId = msg_send![vertices, layouts];
                let one: ObjcId = msg_send![all, objectAtIndexedSubscript: (VERTICES + i) as u64];
                let _: () = msg_send![one, setStride: stride];
                let _: () = msg_send![one, setStepFunction: step as u64];
                let _: () = msg_send![one, setStepRate: rate];
            }
            let _: () = msg_send![descriptor, setVertexDescriptor: vertices];

            let (r, g, b, a) = params.color_write;
            // MTLColorWriteMask: red is 8, alpha 1.
            let mask = [r, g, b, a].iter().fold(0u64, |mask, &on| mask << 1 | on as u64);
            let colors: ObjcId = msg_send![descriptor, colorAttachments];
            let first: ObjcId = msg_send![colors, objectAtIndexedSubscript: 0u64];
            let _: () = msg_send![first, setWriteMask: mask];

            if let Some(color) = params.color_blend {
                let alpha = params.alpha_blend.unwrap_or(color);
                let colors: ObjcId = msg_send![descriptor, colorAttachments];
                let first: ObjcId = msg_send![colors, objectAtIndexedSubscript: 0u64];
                let _: () = msg_send![first, setBlendingEnabled: YES];
                let _: () = msg_send![first, setSourceRGBBlendFactor: factor(color.0)];
                let _: () = msg_send![first, setDestinationRGBBlendFactor: factor(color.1)];
                let _: () = msg_send![first, setSourceAlphaBlendFactor: factor(alpha.0)];
                let _: () = msg_send![first, setDestinationAlphaBlendFactor: factor(alpha.1)];
            }

            let test = match params.depth_test {
                Comparison::Always => MTLCompareFunction::Always,
                Comparison::LessOrEqual => MTLCompareFunction::LessEqual,
                other => panic!("no depth test {other:?}"),
            };
            let wanted: ObjcId = msg_send![class!(MTLDepthStencilDescriptor), new];
            let _: () = msg_send![wanted, setDepthCompareFunction: test as u64];
            let _: () = msg_send![wanted, setDepthWriteEnabled: if params.depth_write { YES } else { NO }];
            let depth: ObjcId = msg_send![self.device, newDepthStencilStateWithDescriptor: wanted];
            let _: () = msg_send![wanted, release];

            self.pipelines.push(PipelineState { descriptor, depth, made: Vec::new() });
            Pipeline(self.pipelines.len() - 1)
        })
    }

    /// shortcut: all in memory the processor shares. Copy `Immutable` ones to private memory if the wood is slow on
    /// Intel Macs with a graphics card of their own.
    pub fn new_buffer(&mut self, _: BufferType, _: BufferUsage, source: BufferSource) -> BufferId {
        unsafe {
            // Metal has no empty buffers.
            let bytes = if source.0.is_empty() { &[0; 4] } else { source.0 };
            let buffer: ObjcId = msg_send![self.device, newBufferWithBytes: bytes.as_ptr() length: bytes.len() as u64
                options: MTLResourceOptions::StorageModeShared];
            assert!(buffer != nil, "no memory for {} bytes of graphics", bytes.len());
            BufferId(buffer)
        }
    }

    pub fn delete_buffer(&mut self, buffer: BufferId) {
        unsafe { msg_send![buffer.0, release] }
    }

    /// `of` is a pixel format that miniquad has no name for.
    fn texture(&mut self, params: TextureParams, of: Option<u64>, usage: u64) -> TextureId {
        let TextureParams { width, height, .. } = params;
        let format = of.unwrap_or_else(|| match params.format {
            TextureFormat::RGBA8 => MTLPixelFormat::RGBA8Unorm,
            TextureFormat::RGBA16F => MTLPixelFormat::RGBA16Float,
            TextureFormat::Depth32 => MTLPixelFormat::Depth32Float,
            other => panic!("no textures of {other:?}"),
        } as u64);
        let levels = if params.allocate_mipmaps { width.max(height).ilog2() + 1 } else { 1 };
        let filter = |f: FilterMode| {
            (match f {
                FilterMode::Nearest => MTLSamplerMinMagFilter::Nearest,
                FilterMode::Linear => MTLSamplerMinMagFilter::Linear,
            }) as u64
        };
        let mips = match params.mipmap_filter {
            MipmapFilterMode::None => MTLSamplerMipFilter::NotMipmapped,
            MipmapFilterMode::Nearest => MTLSamplerMipFilter::Nearest,
            MipmapFilterMode::Linear => MTLSamplerMipFilter::Linear,
        };
        let wrap = match params.wrap {
            TextureWrap::Repeat => MTLSamplerAddressMode::Repeat,
            TextureWrap::Mirror => MTLSamplerAddressMode::MirrorRepeat,
            TextureWrap::Clamp => MTLSamplerAddressMode::ClampToEdge,
        } as u64;
        unsafe {
            let wanted: ObjcId = msg_send![class!(MTLTextureDescriptor), new];
            let _: () = msg_send![wanted, setPixelFormat: format];
            let _: () = msg_send![wanted, setWidth: width as u64];
            let _: () = msg_send![wanted, setHeight: height as u64];
            let _: () = msg_send![wanted, setMipmapLevelCount: levels as u64];
            let _: () = msg_send![wanted, setStorageMode: MTLStorageMode::Private as u64];
            let _: () = msg_send![wanted, setUsage: usage];
            let texture: ObjcId = msg_send![self.device, newTextureWithDescriptor: wanted];
            let _: () = msg_send![wanted, release];
            assert!(texture != nil, "no {width}x{height} texture of format {format}");

            let wanted: ObjcId = msg_send![class!(MTLSamplerDescriptor), new];
            let _: () = msg_send![wanted, setMinFilter: filter(params.min_filter)];
            let _: () = msg_send![wanted, setMagFilter: filter(params.mag_filter)];
            let _: () = msg_send![wanted, setMipFilter: mips as u64];
            let _: () = msg_send![wanted, setSAddressMode: wrap];
            let _: () = msg_send![wanted, setTAddressMode: wrap];
            let sampler: ObjcId = msg_send![self.device, newSamplerStateWithDescriptor: wanted];
            let _: () = msg_send![wanted, release];
            TextureId { texture, sampler }
        }
    }

    pub fn new_texture_from_data_and_format(&mut self, bytes: &[u8], params: TextureParams) -> TextureId {
        let texture = self.texture(params, None, MTLTextureUsage::ShaderRead as u64);
        self.texture_update(texture, bytes);
        texture
    }

    pub fn new_render_texture(&mut self, params: TextureParams) -> TextureId {
        self.texture(params, None, MTLTextureUsage::ShaderRead as u64 | MTLTextureUsage::RenderTarget as u64)
    }

    /// Four floats a texel, read texel by texel.
    pub fn new_float_texture(&mut self, width: u32, height: u32) -> TextureId {
        let nearest = FilterMode::Nearest;
        let params = TextureParams { width, height, min_filter: nearest, mag_filter: nearest, ..Default::default() };
        // MTLPixelFormatRGBA32Float.
        self.texture(params, Some(125), MTLTextureUsage::ShaderRead as u64)
    }

    pub fn delete_texture(&mut self, texture: TextureId) {
        unsafe {
            let _: () = msg_send![texture.texture, release];
            let _: () = msg_send![texture.sampler, release];
        }
    }

    /// The commands of this frame, begun if need be.
    fn commands(&mut self) -> ObjcId {
        let queue = self.queue;
        **self.commands.get_or_insert_with(|| unsafe { StrongPtr::retain(msg_send![queue, commandBuffer]) })
    }

    /// Copies take their turn among the frame's commands, so none touches a texture an earlier frame still reads.
    fn copy(&mut self, work: impl FnOnce(ObjcId)) {
        assert!(self.encoder.is_none(), "copying in the middle of a pass");
        autoreleasepool(|| unsafe {
            let encoder: ObjcId = msg_send![self.commands(), blitCommandEncoder];
            work(encoder);
            let _: () = msg_send![encoder, endEncoding];
        });
    }

    pub fn texture_generate_mipmaps(&mut self, texture: TextureId) {
        self.copy(|encoder| unsafe { msg_send![encoder, generateMipmapsForTexture: texture.texture] });
    }

    pub fn texture_update(&mut self, texture: TextureId, bytes: &[u8]) {
        let (w, h): (u64, u64) = unsafe { (msg_send![texture.texture, width], msg_send![texture.texture, height]) };
        self.texture_update_part(texture, 0, 0, w as i32, h as i32, bytes);
    }

    /// Four bytes to a texel.
    pub fn texture_update_part(&mut self, texture: TextureId, x: i32, y: i32, w: i32, h: i32, bytes: &[u8]) {
        assert_eq!(bytes.len(), (w * h * 4) as usize);
        self.copy_in(texture, (x, y, w, h), bytes);
    }

    pub fn texture_update_floats(&mut self, texture: TextureId, x: i32, y: i32, w: i32, h: i32, texels: &[[f32; 4]]) {
        assert_eq!(texels.len(), (w * h) as usize);
        self.copy_in(texture, (x, y, w, h), BufferSource::slice(texels).0);
    }

    fn copy_in(&mut self, texture: TextureId, (x, y, w, h): (i32, i32, i32, i32), bytes: &[u8]) {
        if bytes.is_empty() {
            return;
        }
        let from = self.new_buffer(BufferType::VertexBuffer, BufferUsage::Stream, BufferSource(bytes));
        self.copy(|encoder| unsafe {
            msg_send![encoder, copyFromBuffer: from.0
                sourceOffset: 0u64
                sourceBytesPerRow: bytes.len() as u64 / h as u64
                sourceBytesPerImage: bytes.len() as u64
                sourceSize: MTLSize { width: w as u64, height: h as u64, depth: 1 }
                toTexture: texture.texture
                destinationSlice: 0u64
                destinationLevel: 0u64
                destinationOrigin: MTLOrigin { x: x as u64, y: y as u64, z: 0 }]
        });
        self.delete_buffer(from);
    }

    pub fn new_render_pass(&mut self, color: TextureId, depth: Option<TextureId>) -> RenderPass {
        RenderPass { color, depth }
    }

    /// And its textures, as miniquad does.
    pub fn delete_render_pass(&mut self, pass: RenderPass) {
        self.delete_texture(pass.color);
        pass.depth.into_iter().for_each(|depth| self.delete_texture(depth));
    }

    pub fn begin_pass(&mut self, pass: Option<RenderPass>, action: PassAction) {
        let pass = pass.unwrap_or_else(|| self.screen());
        let (color, depth) = match action {
            PassAction::Clear { color, depth, .. } => (color, depth),
            PassAction::Nothing => (None, None),
        };
        self.formats = [format(Some(pass.color)), format(pass.depth)];
        let load = |clear: bool| (if clear { MTLLoadAction::Clear } else { MTLLoadAction::Load }) as u64;
        autoreleasepool(|| unsafe {
            let wanted: ObjcId = msg_send![class!(MTLRenderPassDescriptor), renderPassDescriptor];
            let colors: ObjcId = msg_send![wanted, colorAttachments];
            let first: ObjcId = msg_send![colors, objectAtIndexedSubscript: 0u64];
            let _: () = msg_send![first, setTexture: pass.color.texture];
            let _: () = msg_send![first, setLoadAction: load(color.is_some())];
            let _: () = msg_send![first, setStoreAction: MTLStoreAction::Store as u64];
            if let Some((r, g, b, a)) = color {
                let clear = MTLClearColor::new(r as f64, g as f64, b as f64, a as f64);
                let _: () = msg_send![first, setClearColor: clear];
            }
            if let Some(texture) = pass.depth {
                let attachment: ObjcId = msg_send![wanted, depthAttachment];
                let _: () = msg_send![attachment, setTexture: texture.texture];
                let _: () = msg_send![attachment, setLoadAction: load(depth.is_some())];
                let _: () = msg_send![attachment, setStoreAction: MTLStoreAction::Store as u64];
                let _: () = msg_send![attachment, setClearDepth: depth.unwrap_or(1.0) as f64];
            }
            let encoder: ObjcId = msg_send![self.commands(), renderCommandEncoderWithDescriptor: wanted];
            assert!(encoder != nil, "Metal refused a pass");
            self.encoder = Some(StrongPtr::retain(encoder));
        });
    }

    pub fn begin_default_pass(&mut self, action: PassAction) {
        self.begin_pass(None, action);
    }

    /// The target that stands in for the window, as large as it is now.
    fn screen(&mut self) -> RenderPass {
        let size = window::screen_size();
        if let Some((pass, _)) = self.screen.take_if(|(_, old)| *old != size) {
            self.delete_render_pass(pass);
        }
        if self.screen.is_none() {
            let params = TextureParams { width: size.0 as u32, height: size.1 as u32, ..Default::default() };
            self.screen = Some((RenderPass { color: self.new_render_texture(params), depth: None }, size));
        }
        self.screen.unwrap().0
    }

    fn encoder(&self) -> ObjcId {
        **self.encoder.as_ref().expect("no pass has begun")
    }

    pub fn apply_pipeline(&mut self, pipeline: &Pipeline) {
        let (formats, encoder) = (self.formats, self.encoder());
        let PipelineState { descriptor, depth, ref made } = self.pipelines[pipeline.0];
        let state = made.iter().find(|(f, _)| *f == formats).map(|(_, state)| *state).unwrap_or_else(|| {
            let state = autoreleasepool(|| self.state(descriptor, formats));
            self.pipelines[pipeline.0].made.push((formats, state));
            state
        });
        unsafe {
            let _: () = msg_send![encoder, setRenderPipelineState: state];
            let _: () = msg_send![encoder, setDepthStencilState: depth];
        }
    }

    /// The images go to both stages: either may read them.
    pub fn apply_bindings(&mut self, bindings: &Bindings) {
        let encoder = self.encoder();
        self.index_buffer = bindings.index_buffer.0;
        unsafe {
            for (i, buffer) in bindings.vertex_buffers.iter().enumerate() {
                let _: () = msg_send![encoder, setVertexBuffer: buffer.0 offset: 0u64 atIndex: (VERTICES + i) as u64];
            }
            for (i, image) in bindings.images.iter().enumerate() {
                let _: () = msg_send![encoder, setVertexTexture: image.texture atIndex: i as u64];
                let _: () = msg_send![encoder, setVertexSamplerState: image.sampler atIndex: i as u64];
                let _: () = msg_send![encoder, setFragmentTexture: image.texture atIndex: i as u64];
                let _: () = msg_send![encoder, setFragmentSamplerState: image.sampler atIndex: i as u64];
            }
        }
    }

    /// Copied into the commands at once, so nothing is shared between frames. Metal takes up to 4 KB this way.
    pub fn apply_uniforms(&mut self, UniformsSource(bytes): UniformsSource) {
        let encoder = self.encoder();
        unsafe {
            let _: () = msg_send![encoder, setVertexBytes: bytes.as_ptr() length: bytes.len() as u64 atIndex: 0u64];
            let _: () = msg_send![encoder, setFragmentBytes: bytes.as_ptr() length: bytes.len() as u64 atIndex: 0u64];
        }
    }

    pub fn draw(&mut self, first: i32, count: i32, instances: i32) {
        // Unlike GL, Metal takes drawing nothing for a mistake.
        if count == 0 || instances == 0 {
            return;
        }
        unsafe {
            msg_send![self.encoder(), drawIndexedPrimitives: MTLPrimitiveType::Triangle as u64
                indexCount: count as u64
                indexType: MTLIndexType::UInt32 as u64
                indexBuffer: self.index_buffer
                indexBufferOffset: first as u64 * 4
                instanceCount: instances as u64]
        }
    }

    pub fn end_render_pass(&mut self) {
        let encoder = self.encoder.take().expect("no pass has begun");
        unsafe { msg_send![*encoder, endEncoding] }
    }

    pub fn commit_frame(&mut self) {
        let picture = self.screen().color.texture;
        autoreleasepool(|| unsafe {
            let commands = self.commands();
            // None while the window is hidden: the frame is drawn, but not shown.
            let drawable: ObjcId = msg_send![self.view, currentDrawable];
            if drawable != nil {
                let wanted: ObjcId = msg_send![class!(MTLRenderPassDescriptor), renderPassDescriptor];
                let colors: ObjcId = msg_send![wanted, colorAttachments];
                let first: ObjcId = msg_send![colors, objectAtIndexedSubscript: 0u64];
                let texture: ObjcId = msg_send![drawable, texture];
                let _: () = msg_send![first, setTexture: texture];
                let _: () = msg_send![first, setLoadAction: MTLLoadAction::DontCare as u64];
                let _: () = msg_send![first, setStoreAction: MTLStoreAction::Store as u64];
                let encoder: ObjcId = msg_send![commands, renderCommandEncoderWithDescriptor: wanted];
                let _: () = msg_send![encoder, setRenderPipelineState: self.present];
                let _: () = msg_send![encoder, setFragmentTexture: picture atIndex: 0u64];
                let _: () = msg_send![encoder, drawPrimitives: MTLPrimitiveType::Triangle as u64
                    vertexStart: 0u64 vertexCount: 3u64];
                let _: () = msg_send![encoder, endEncoding];
                let _: () = msg_send![commands, presentDrawable: drawable];
            }
            let _: () = msg_send![commands, commit];
        });
        self.sent = self.commands.take();
    }

    /// The last frame's bytes, bottom row first, once the GPU is done with it.
    pub fn read_pixels(&mut self, pixels: &mut [u8]) {
        let (pass, (w, h)) = self.screen.expect("nothing has been drawn");
        let (w, h) = (w as u64, h as u64);
        assert_eq!(pixels.len() as u64, w * h * 4);
        unsafe {
            let to: ObjcId = msg_send![self.device, newBufferWithLength: w * h * 4
                options: MTLResourceOptions::StorageModeShared];
            self.copy(|encoder| {
                msg_send![encoder, copyFromTexture: pass.color.texture
                    sourceSlice: 0u64
                    sourceLevel: 0u64
                    sourceOrigin: MTLOrigin { x: 0, y: 0, z: 0 }
                    sourceSize: MTLSize { width: w, height: h, depth: 1 }
                    toBuffer: to
                    destinationOffset: 0u64
                    destinationBytesPerRow: w * 4
                    destinationBytesPerImage: w * h * 4]
            });
            let copied = self.commands.take().unwrap();
            let _: () = msg_send![*copied, commit];
            let _: () = msg_send![*copied, waitUntilCompleted];
            for commands in self.sent.iter().chain([&copied]) {
                let status: u64 = msg_send![**commands, status];
                // 4 is completed.
                assert!(status == 4, "the GPU failed (status {status}): {}", describe(msg_send![**commands, error]));
            }
            let from: *const u8 = msg_send![to, contents];
            from.copy_to_nonoverlapping(pixels.as_mut_ptr(), pixels.len());
            let _: () = msg_send![to, release];
        }
    }
}

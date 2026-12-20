use std::path::Path;
use windows::core::{IUnknown, Interface, PCWSTR};
use windows::Win32::Foundation::{GENERIC_WRITE, HWND};
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_BEZIER_SEGMENT, D2D1_COLOR_F, D2D1_FIGURE_BEGIN_FILLED,
    D2D1_FIGURE_BEGIN_HOLLOW, D2D1_FIGURE_END_CLOSED, D2D1_FIGURE_END_OPEN, D2D1_GRADIENT_STOP,
    D2D1_PIXEL_FORMAT, D2D_POINT_2F, D2D_RECT_F, D2D_SIZE_F, D2D_SIZE_U,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1CreateFactory, ID2D1Bitmap1, ID2D1Brush, ID2D1Device, ID2D1DeviceContext, ID2D1Effect,
    ID2D1Factory, ID2D1Factory1, ID2D1Image, ID2D1LinearGradientBrush, ID2D1PathGeometry1,
    ID2D1RadialGradientBrush, ID2D1SolidColorBrush, CLSID_D2D1ColorMatrix,
    CLSID_D2D1DisplacementMap, CLSID_D2D1GaussianBlur, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
    D2D1_ARC_SEGMENT, D2D1_ARC_SIZE_LARGE, D2D1_ARC_SIZE_SMALL, D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
    D2D1_BITMAP_OPTIONS_TARGET, D2D1_BITMAP_PROPERTIES1, D2D1_BUFFER_PRECISION_8BPC_UNORM,
    D2D1_CAP_STYLE_ROUND, D2D1_COLORMATRIX_PROP_COLOR_MATRIX,
    D2D1_COLOR_INTERPOLATION_MODE_PREMULTIPLIED, D2D1_COLOR_SPACE_SRGB,
    D2D1_DEVICE_CONTEXT_OPTIONS_NONE, D2D1_DISPLACEMENTMAP_PROP_SCALE,
    D2D1_DRAW_TEXT_OPTIONS_CLIP, D2D1_DRAW_TEXT_OPTIONS_NONE, D2D1_ELLIPSE,
    D2D1_EXTEND_MODE_CLAMP, D2D1_FACTORY_TYPE_SINGLE_THREADED,
    D2D1_GAUSSIANBLUR_PROP_STANDARD_DEVIATION, D2D1_INTERPOLATION_MODE_HIGH_QUALITY_CUBIC,
    D2D1_INTERPOLATION_MODE_LINEAR, D2D1_LAYER_OPTIONS1_NONE, D2D1_LAYER_PARAMETERS1,
    D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES, D2D1_PROPERTY_TYPE_BLOB, D2D1_PROPERTY_TYPE_FLOAT,
    D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES, D2D1_ROUNDED_RECT, D2D1_STROKE_STYLE_PROPERTIES,
    D2D1_SWEEP_DIRECTION_CLOCKWISE, D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE,
};
use windows::Win32::Graphics::Direct3D::{
    D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP, D3D_FEATURE_LEVEL_11_0,
};
use windows::Win32::Graphics::Direct3D11::{
    D3D11CreateDevice, ID3D11Device, D3D11_CREATE_DEVICE_BGRA_SUPPORT,
    D3D11_CREATE_DEVICE_SINGLETHREADED, D3D11_SDK_VERSION,
};
use windows::Win32::Graphics::DirectComposition::{
    DCompositionCreateDevice, IDCompositionDevice, IDCompositionTarget, IDCompositionVisual,
};
use windows::Win32::Graphics::DirectWrite::{
    DWriteCreateFactory, IDWriteFactory, IDWriteTextFormat, DWRITE_FACTORY_TYPE_SHARED,
    DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STRETCH_SEMI_CONDENSED, DWRITE_FONT_STYLE_NORMAL,
    DWRITE_FONT_WEIGHT, DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_WEIGHT_LIGHT,
    DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_FONT_WEIGHT_NORMAL,
    DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_MEASURING_MODE_NATURAL, DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
    DWRITE_PARAGRAPH_ALIGNMENT_NEAR, DWRITE_PIXEL_GEOMETRY_FLAT,
    DWRITE_RENDERING_MODE_NATURAL_SYMMETRIC, DWRITE_TEXT_ALIGNMENT, DWRITE_TEXT_ALIGNMENT_CENTER,
    DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_TRAILING, DWRITE_TEXT_METRICS,
    DWRITE_TEXT_RANGE, DWRITE_TRIMMING, DWRITE_TRIMMING_GRANULARITY_CHARACTER,
    DWRITE_WORD_WRAPPING_NO_WRAP,
    DWRITE_WORD_WRAPPING_WRAP,
};
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_ALPHA_MODE_PREMULTIPLIED, DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC,
};
use windows::Win32::Graphics::Dxgi::{
    IDXGIDevice, IDXGIFactory2, IDXGISurface, IDXGISwapChain1, DXGI_SCALING_STRETCH,
    DXGI_SWAP_CHAIN_DESC1, DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL, DXGI_USAGE_RENDER_TARGET_OUTPUT,
};
use windows::Win32::Graphics::Imaging::{
    CLSID_WICImagingFactory, GUID_ContainerFormatPng, GUID_WICPixelFormat32bppPBGRA,
    IWICImagingFactory, WICBitmapDitherTypeNone, WICBitmapPaletteTypeCustom,
    WICDecodeMetadataCacheOnDemand,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED,
};

use crate::theme::{rgba, NotchStyle, Palette};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextAlign {
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontWeight {
    Regular,
    Medium,
    SemiBold,
    Bold,
}

#[derive(Debug, Clone, Copy)]
pub struct Ripple {
    pub x: f32,
    pub y: f32,
    pub age: f32,
    pub max_age: f32,
    pub max_r: f32,
    pub color: D2D1_COLOR_F,
}

#[derive(Debug, Clone, Copy)]
pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub age: f32,
    pub life: f32,
    pub size: f32,
    pub color: D2D1_COLOR_F,
    pub is_square: bool,
}

/// Zero-asset pool for `#4` shockwave ripples and `#5` milestone particle bursts.
pub struct MotionFxState {
    pub ripples: Vec<Ripple>,
    pub particles: Vec<Particle>,
    rng: u32,
}

impl MotionFxState {
    pub fn new() -> Self {
        Self {
            ripples: Vec::with_capacity(8),
            particles: Vec::with_capacity(48),
            rng: 0x2468_ACE1,
        }
    }

    fn rand01(&mut self) -> f32 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        (x & 0x00FF_FFFF) as f32 / 16_777_215.0
    }

    pub fn spawn_ripple(&mut self, x: f32, y: f32, max_r: f32, color: D2D1_COLOR_F) {
        if self.ripples.len() >= 10 {
            self.ripples.remove(0);
        }
        self.ripples.push(Ripple { x, y, age: 0.0, max_age: 0.52, max_r: max_r.max(12.0), color });
    }

    pub fn spawn_burst(&mut self, cx: f32, cy: f32, count: usize, base: D2D1_COLOR_F) {
        let palette = [
            base,
            rgba(255, 214, 10, 1.0),
            rgba(72, 236, 158, 1.0),
            rgba(182, 118, 255, 1.0),
            rgba(255, 112, 162, 1.0),
        ];
        for i in 0..count {
            if self.particles.len() >= 72 {
                break;
            }
            let ang = self.rand01() * std::f32::consts::TAU;
            let spd = 45.0 + self.rand01() * 115.0;
            let col = palette[i % palette.len()];
            let life = 0.55 + self.rand01() * 0.45;
            let size = 3.2 + self.rand01() * 3.8;
            self.particles.push(Particle {
                x: cx,
                y: cy,
                vx: ang.cos() * spd,
                vy: ang.sin() * spd - 36.0,
                age: 0.0,
                life,
                size,
                color: col,
                is_square: (i & 1) == 0,
            });
        }
    }

    pub fn step(&mut self, dt: f32) -> bool {
        let dt = dt.clamp(0.001, 0.05);
        for rp in &mut self.ripples {
            rp.age += dt;
        }
        self.ripples.retain(|r| r.age < r.max_age);
        for pt in &mut self.particles {
            pt.age += dt;
            pt.x += pt.vx * dt;
            pt.y += pt.vy * dt;
            pt.vy += 170.0 * dt;
            pt.vx *= 0.96;
        }
        self.particles.retain(|p| p.age < p.life);
        !self.ripples.is_empty() || !self.particles.is_empty()
    }

    pub fn is_active(&self) -> bool {
        !self.ripples.is_empty() || !self.particles.is_empty()
    }
}

pub struct D2DRenderer {
    pub d2d_factory: ID2D1Factory1,
    pub dwrite_factory: IDWriteFactory,
    pub d3d_device: ID3D11Device,
    pub d2d_device: ID2D1Device,
    pub ctx: ID2D1DeviceContext,
    pub swapchain: IDXGISwapChain1,
    pub dcomp_device: IDCompositionDevice,
    pub _dcomp_target: IDCompositionTarget,
    pub _dcomp_visual: IDCompositionVisual,
    pub noise_bmp: Option<ID2D1Bitmap1>,
    pub dpi: f32,
}

impl D2DRenderer {
    pub fn new(hwnd: HWND, width: u32, height: u32, dpi: f32) -> Result<Self, String> {
        unsafe {
            let width = width.max(2);
            let height = height.max(2);

            let feature_levels = [D3D_FEATURE_LEVEL_11_0];
            let dev_flags = D3D11_CREATE_DEVICE_BGRA_SUPPORT | D3D11_CREATE_DEVICE_SINGLETHREADED;
            let mut d3d_device: Option<ID3D11Device> = None;
            let hr_hw = D3D11CreateDevice(
                None,
                D3D_DRIVER_TYPE_HARDWARE,
                None,
                dev_flags,
                Some(&feature_levels),
                D3D11_SDK_VERSION,
                Some(&mut d3d_device),
                None,
                None,
            );
            if hr_hw.is_err() || d3d_device.is_none() {
                D3D11CreateDevice(
                    None,
                    D3D_DRIVER_TYPE_WARP,
                    None,
                    dev_flags,
                    Some(&feature_levels),
                    D3D11_SDK_VERSION,
                    Some(&mut d3d_device),
                    None,
                    None,
                )
                .map_err(|e| format!("D3D11CreateDevice failed: {e}"))?;
            }
            let d3d_device = d3d_device.ok_or("D3D11 device missing")?;
            let dxgi_device: IDXGIDevice = d3d_device
                .cast()
                .map_err(|e| format!("Cast IDXGIDevice failed: {e}"))?;

            let d2d_factory: ID2D1Factory1 =
                D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)
                    .map_err(|e| format!("D2D1CreateFactory failed: {e}"))?;

            let d2d_device = d2d_factory
                .CreateDevice(&dxgi_device)
                .map_err(|e| format!("CreateDevice failed: {e}"))?;

            let dwrite_factory: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)
                .map_err(|e| format!("DWriteCreateFactory failed: {e}"))?;

            let dcomp_device: IDCompositionDevice = DCompositionCreateDevice(&dxgi_device)
                .map_err(|e| format!("DCompositionCreateDevice failed: {e}"))?;

            Self::create_for_hwnd(
                hwnd,
                width,
                height,
                dpi,
                d3d_device,
                d2d_factory,
                d2d_device,
                dwrite_factory,
                dcomp_device,
            )
        }
    }

    pub fn new_shared(&self, hwnd: HWND, width: u32, height: u32, dpi: f32) -> Result<Self, String> {
        unsafe {
            Self::create_for_hwnd(
                hwnd,
                width.max(2),
                height.max(2),
                dpi,
                self.d3d_device.clone(),
                self.d2d_factory.clone(),
                self.d2d_device.clone(),
                self.dwrite_factory.clone(),
                self.dcomp_device.clone(),
            )
        }
    }

    #[allow(clippy::too_many_arguments)]
    unsafe fn create_for_hwnd(
        hwnd: HWND,
        width: u32,
        height: u32,
        dpi: f32,
        d3d_device: ID3D11Device,
        d2d_factory: ID2D1Factory1,
        d2d_device: ID2D1Device,
        dwrite_factory: IDWriteFactory,
        dcomp_device: IDCompositionDevice,
    ) -> Result<Self, String> {
        let dxgi_device: IDXGIDevice = d3d_device
            .cast()
            .map_err(|e| format!("Cast IDXGIDevice failed: {e}"))?;

        let ctx = d2d_device
            .CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)
            .map_err(|e| format!("CreateDeviceContext failed: {e}"))?;

        // Razor-sharp grayscale symmetric text antialiasing for premultiplied transparent composition!
        ctx.SetAntialiasMode(D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
        ctx.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
        if let Ok(params) = dwrite_factory.CreateCustomRenderingParams(
            1.8,
            0.55,
            0.0,
            DWRITE_PIXEL_GEOMETRY_FLAT,
            DWRITE_RENDERING_MODE_NATURAL_SYMMETRIC,
        ) {
            ctx.SetTextRenderingParams(&params);
        }

        let adapter = dxgi_device
            .GetAdapter()
            .map_err(|e| format!("GetAdapter failed: {e}"))?;
        let dxgi_factory: IDXGIFactory2 = adapter
            .GetParent()
            .map_err(|e| format!("GetParent IDXGIFactory2 failed: {e}"))?;

        let desc = DXGI_SWAP_CHAIN_DESC1 {
            Width: width,
            Height: height,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            Stereo: false.into(),
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
            BufferCount: 2,
            Scaling: DXGI_SCALING_STRETCH,
            SwapEffect: DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
            AlphaMode: DXGI_ALPHA_MODE_PREMULTIPLIED,
            Flags: 0,
        };

        let swapchain = dxgi_factory
            .CreateSwapChainForComposition(&dxgi_device, &desc, None)
            .map_err(|e| format!("CreateSwapChainForComposition failed: {e}"))?;

        let dcomp_target = dcomp_device
            .CreateTargetForHwnd(hwnd, true)
            .map_err(|e| format!("CreateTargetForHwnd failed: {e}"))?;

        let dcomp_visual = dcomp_device
            .CreateVisual()
            .map_err(|e| format!("CreateVisual failed: {e}"))?;

        dcomp_visual
            .SetContent(&swapchain)
            .map_err(|e| format!("SetContent failed: {e}"))?;
        dcomp_target
            .SetRoot(&dcomp_visual)
            .map_err(|e| format!("SetRoot failed: {e}"))?;
        dcomp_device
            .Commit()
            .map_err(|e| format!("DComp Commit failed: {e}"))?;

        let mut renderer = Self {
            d2d_factory,
            dwrite_factory,
            d3d_device,
            d2d_device,
            ctx,
            swapchain,
            dcomp_device,
            _dcomp_target: dcomp_target,
            _dcomp_visual: dcomp_visual,
            noise_bmp: None,
            dpi,
        };
        renderer.bind_target_bitmap()?;
        renderer.noise_bmp = renderer.build_frosted_noise_bitmap();
        Ok(renderer)
    }

    fn bind_target_bitmap(&mut self) -> Result<(), String> {
        unsafe {
            let surface: IDXGISurface = self
                .swapchain
                .GetBuffer(0)
                .map_err(|e| format!("GetBuffer(0) failed: {e}"))?;

            let props = D2D1_BITMAP_PROPERTIES1 {
                pixelFormat: D2D1_PIXEL_FORMAT {
                    format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                },
                dpiX: self.dpi,
                dpiY: self.dpi,
                bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
                colorContext: std::mem::ManuallyDrop::new(None),
            };
            let bitmap = self
                .ctx
                .CreateBitmapFromDxgiSurface(&surface, Some(&props))
                .map_err(|e| format!("CreateBitmapFromDxgiSurface failed: {e}"))?;
            self.ctx.SetTarget(&bitmap);
            self.ctx.SetDpi(self.dpi, self.dpi);
            Ok(())
        }
    }

    #[inline]
    pub fn snap(&self, dip: f32) -> f32 {
        let scale = (self.dpi / 96.0).max(1.0);
        (dip * scale).round() / scale
    }

    pub fn begin_frame(&self) {
        unsafe {
            self.ctx.BeginDraw();
            self.ctx.Clear(Some(&D2D1_COLOR_F {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 0.0,
            }));
        }
    }

    pub fn end_frame(&self) -> bool {
        self.end_frame_synced(true)
    }

    /// Presents the frame and returns `true` if D2D/DXGI reports device loss (`D2DERR_RECREATE_TARGET`
    /// or `DXGI_ERROR_DEVICE_REMOVED`/`RESET`) so the host can cleanly rebuild renderers after sleep/GPU reset.
    pub fn end_frame_synced(&self, vsync: bool) -> bool {
        const D2DERR_RECREATE_TARGET: i32 = 0x8899_000Cu32 as i32;
        const DXGI_ERROR_DEVICE_REMOVED: i32 = 0x887A_0005u32 as i32;
        const DXGI_ERROR_DEVICE_RESET: i32 = 0x887A_0007u32 as i32;
        unsafe {
            let draw_res = self.ctx.EndDraw(None, None);
            let mut need_recreate = draw_res
                .err()
                .map(|e| e.code().0 == D2DERR_RECREATE_TARGET)
                .unwrap_or(false);
            let pres_hr = self.swapchain.Present(if vsync { 1 } else { 0 }, Default::default());
            if pres_hr.0 == DXGI_ERROR_DEVICE_REMOVED || pres_hr.0 == DXGI_ERROR_DEVICE_RESET {
                need_recreate = true;
            }
            need_recreate
        }
    }

    pub fn push_opacity_layer(&self, opacity: f32, canvas_w: f32, canvas_h: f32) {
        unsafe {
            let lp = D2D1_LAYER_PARAMETERS1 {
                contentBounds: D2D_RECT_F {
                    left: 0.0,
                    top: 0.0,
                    right: canvas_w,
                    bottom: canvas_h,
                },
                geometricMask: std::mem::ManuallyDrop::new(None),
                maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                maskTransform: windows::Foundation::Numerics::Matrix3x2::identity(),
                opacity: opacity.clamp(0.0, 1.0),
                opacityBrush: std::mem::ManuallyDrop::new(None),
                layerOptions: D2D1_LAYER_OPTIONS1_NONE,
            };
            self.ctx.PushLayer(&lp, None);
            let _ = std::mem::ManuallyDrop::into_inner(lp.geometricMask);
            let _ = std::mem::ManuallyDrop::into_inner(lp.opacityBrush);
        }
    }

    pub fn pop_opacity_layer(&self) {
        unsafe {
            self.ctx.PopLayer();
        }
    }

    pub fn solid_brush(&self, color: D2D1_COLOR_F) -> Option<ID2D1SolidColorBrush> {
        unsafe { self.ctx.CreateSolidColorBrush(&color, None).ok() }
    }

    pub fn linear_gradient_brush(
        &self,
        x0: f32,
        y0: f32,
        x1: f32,
        y1: f32,
        c0: D2D1_COLOR_F,
        c1: D2D1_COLOR_F,
    ) -> Option<ID2D1LinearGradientBrush> {
        unsafe {
            let stops = [
                D2D1_GRADIENT_STOP { position: 0.0, color: c0 },
                D2D1_GRADIENT_STOP { position: 1.0, color: c1 },
            ];
            let coll = self
                .ctx
                .CreateGradientStopCollection(
                    &stops,
                    D2D1_COLOR_SPACE_SRGB,
                    D2D1_COLOR_SPACE_SRGB,
                    D2D1_BUFFER_PRECISION_8BPC_UNORM,
                    D2D1_EXTEND_MODE_CLAMP,
                    D2D1_COLOR_INTERPOLATION_MODE_PREMULTIPLIED,
                )
                .ok()?;
            let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
                startPoint: D2D_POINT_2F { x: x0, y: y0 },
                endPoint: D2D_POINT_2F { x: x1, y: y1 },
            };
            self.ctx.CreateLinearGradientBrush(&props, None, &coll).ok()
        }
    }

    pub fn radial_gradient_brush(
        &self,
        cx: f32,
        cy: f32,
        rx: f32,
        ry: f32,
        inner: D2D1_COLOR_F,
        outer: D2D1_COLOR_F,
    ) -> Option<ID2D1RadialGradientBrush> {
        unsafe {
            let stops = [
                D2D1_GRADIENT_STOP { position: 0.0, color: inner },
                D2D1_GRADIENT_STOP { position: 1.0, color: outer },
            ];
            let coll = self
                .ctx
                .CreateGradientStopCollection(
                    &stops,
                    D2D1_COLOR_SPACE_SRGB,
                    D2D1_COLOR_SPACE_SRGB,
                    D2D1_BUFFER_PRECISION_8BPC_UNORM,
                    D2D1_EXTEND_MODE_CLAMP,
                    D2D1_COLOR_INTERPOLATION_MODE_PREMULTIPLIED,
                )
                .ok()?;
            let props = D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES {
                center: D2D_POINT_2F { x: cx, y: cy },
                gradientOriginOffset: D2D_POINT_2F { x: 0.0, y: 0.0 },
                radiusX: rx,
                radiusY: ry,
            };
            self.ctx.CreateRadialGradientBrush(&props, None, &coll).ok()
        }
    }

    pub fn draw_ambient_glow(&self, cx: f32, cy: f32, rx: f32, ry: f32, color: D2D1_COLOR_F, strength: f32) {
        let inner = D2D1_COLOR_F { r: color.r, g: color.g, b: color.b, a: strength };
        let outer = D2D1_COLOR_F { r: color.r, g: color.g, b: color.b, a: 0.0 };
        if let Some(br) = self.radial_gradient_brush(cx, cy, rx, ry, inner, outer) {
            unsafe {
                let ell = D2D1_ELLIPSE {
                    point: D2D_POINT_2F { x: cx, y: cy },
                    radiusX: rx,
                    radiusY: ry,
                };
                self.ctx.FillEllipse(&ell, &br);
            }
        }
    }

    /// Generates a 128×128 subtle monochromatic frosted acrylic noise texture once at startup.
    fn build_frosted_noise_bitmap(&self) -> Option<ID2D1Bitmap1> {
        let w = 128u32;
        let h = 128u32;
        let mut pbgra = vec![0u8; (w * h * 4) as usize];
        let mut seed = 0x9E37_79B9u32;
        for px in pbgra.chunks_exact_mut(4) {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            let v = (seed & 0xFF) as u8;
            // Premultiplied white/dark micro-speckle for realistic frosted acrylic grain
            if v > 140 {
                let a = ((v - 140) / 8).min(12); // max ~4.7% alpha
                px[0] = a;
                px[1] = a;
                px[2] = a;
                px[3] = a;
            } else if v < 90 {
                let a = ((90 - v) / 10).min(9);
                px[0] = 0;
                px[1] = 0;
                px[2] = 0;
                px[3] = a;
            }
        }
        self.create_bitmap_from_pbgra(w, h, &pbgra)
    }

    pub fn draw_frosted_grain(&self, x: f32, y: f32, w: f32, h: f32, opacity: f32) {
        let Some(ref bmp) = self.noise_bmp else { return };
        let tile = 128.0f32;
        let mut ty = y;
        unsafe {
            while ty < y + h {
                let th = (y + h - ty).min(tile);
                let mut tx = x;
                while tx < x + w {
                    let tw = (x + w - tx).min(tile);
                    let dest = D2D_RECT_F { left: tx, top: ty, right: tx + tw, bottom: ty + th };
                    let src = D2D_RECT_F { left: 0.0, top: 0.0, right: tw, bottom: th };
                    self.ctx.DrawBitmap(
                        bmp,
                        Some(&dest),
                        opacity,
                        D2D1_INTERPOLATION_MODE_LINEAR,
                        Some(&src),
                        None,
                    );
                    tx += tile;
                }
                ty += tile;
            }
        }
    }

    /// Pushes a vertical soft-fade alpha mask layer (top & bottom `fade_px` dissolve smoothly to 0% alpha).
    pub fn push_vertical_fade_layer(&self, x: f32, y: f32, w: f32, h: f32, fade_px: f32) {
        unsafe {
            let ft = (fade_px / h.max(1.0)).clamp(0.02, 0.35);
            let stops = [
                D2D1_GRADIENT_STOP { position: 0.0, color: rgba(255, 255, 255, 0.0) },
                D2D1_GRADIENT_STOP { position: ft, color: rgba(255, 255, 255, 1.0) },
                D2D1_GRADIENT_STOP { position: 1.0 - ft, color: rgba(255, 255, 255, 1.0) },
                D2D1_GRADIENT_STOP { position: 1.0, color: rgba(255, 255, 255, 0.0) },
            ];
            let brush: Option<ID2D1Brush> = self
                .ctx
                .CreateGradientStopCollection(
                    &stops,
                    D2D1_COLOR_SPACE_SRGB,
                    D2D1_COLOR_SPACE_SRGB,
                    D2D1_BUFFER_PRECISION_8BPC_UNORM,
                    D2D1_EXTEND_MODE_CLAMP,
                    D2D1_COLOR_INTERPOLATION_MODE_PREMULTIPLIED,
                )
                .ok()
                .and_then(|coll| {
                    let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
                        startPoint: D2D_POINT_2F { x, y },
                        endPoint: D2D_POINT_2F { x, y: y + h },
                    };
                    self.ctx.CreateLinearGradientBrush(&props, None, &coll).ok()
                })
                .and_then(|b| b.cast::<ID2D1Brush>().ok());

            let lp = D2D1_LAYER_PARAMETERS1 {
                contentBounds: D2D_RECT_F { left: x, top: y, right: x + w, bottom: y + h },
                geometricMask: std::mem::ManuallyDrop::new(None),
                maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                maskTransform: windows::Foundation::Numerics::Matrix3x2::identity(),
                opacity: 1.0,
                opacityBrush: std::mem::ManuallyDrop::new(brush),
                layerOptions: D2D1_LAYER_OPTIONS1_NONE,
            };
            self.ctx.PushLayer(&lp, None);
            let _ = std::mem::ManuallyDrop::into_inner(lp.geometricMask);
            let _ = std::mem::ManuallyDrop::into_inner(lp.opacityBrush);
        }
    }

    pub fn set_transform_scale_offset(&self, cx: f32, cy: f32, sx: f32, sy: f32, dx: f32, dy: f32) {
        unsafe {
            let m = windows::Foundation::Numerics::Matrix3x2 {
                M11: sx,
                M12: 0.0,
                M21: 0.0,
                M22: sy,
                M31: cx - cx * sx + dx,
                M32: cy - cy * sy + dy,
            };
            self.ctx.SetTransform(&m);
        }
    }

    pub fn reset_transform(&self) {
        unsafe {
            self.ctx.SetTransform(&windows::Foundation::Numerics::Matrix3x2::identity());
        }
    }

    /// Draws an elevated card surface with optional Windows Fluent "Reveal" cursor spotlight & hover border glow.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_card_surface(
        &self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        r: f32,
        pal: &Palette,
        mouse_x: f32,
        mouse_y: f32,
        reveal_enabled: bool,
    ) {
        if w <= 1.0 || h <= 1.0 {
            return;
        }
        self.fill_rounded_rect(x, y, w, h, r, pal.surface);
        if !reveal_enabled || mouse_x < 0.0 || mouse_y < 0.0 {
            return;
        }
        let near_x = mouse_x.clamp(x, x + w);
        let near_y = mouse_y.clamp(y, y + h);
        let dist_sq = (mouse_x - near_x).powi(2) + (mouse_y - near_y).powi(2);
        if dist_sq > 135.0 * 135.0 {
            return;
        }
        unsafe {
            let rr = D2D1_ROUNDED_RECT {
                rect: D2D_RECT_F { left: x, top: y, right: x + w, bottom: y + h },
                radiusX: r,
                radiusY: r,
            };
            if let Ok(geo) = self.d2d_factory.CreateRoundedRectangleGeometry(&rr) {
                let lp = D2D1_LAYER_PARAMETERS1 {
                    contentBounds: rr.rect,
                    geometricMask: std::mem::ManuallyDrop::new(Some(geo.cast().unwrap())),
                    maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                    maskTransform: windows::Foundation::Numerics::Matrix3x2::identity(),
                    opacity: 1.0,
                    opacityBrush: std::mem::ManuallyDrop::new(None),
                    layerOptions: D2D1_LAYER_OPTIONS1_NONE,
                };
                self.ctx.PushLayer(&lp, None);
                let glow_col = if pal.is_light { pal.accent } else { rgba(255, 255, 255, 1.0) };
                self.draw_ambient_glow(mouse_x, mouse_y, 130.0, 110.0, glow_col, if pal.is_light { 0.10 } else { 0.075 });
                self.ctx.PopLayer();
                let _ = std::mem::ManuallyDrop::into_inner(lp.geometricMask);
                let _ = std::mem::ManuallyDrop::into_inner(lp.opacityBrush);
            }
            // Illuminated Fluent border around cursor
            let inner = D2D1_COLOR_F { a: if pal.is_light { 0.45 } else { 0.38 }, ..pal.accent };
            let outer = D2D1_COLOR_F { a: 0.0, ..pal.accent };
            if let Some(br) = self.radial_gradient_brush(mouse_x, mouse_y, 135.0, 135.0, inner, outer) {
                self.ctx.DrawRoundedRectangle(&rr, &br, 1.15, None);
            }
        }
    }

    /// Draws a smooth Catmull-Rom Cubic Bezier spline through `pts` with a soft vertical gradient area fill down to `base_y`.
    pub fn draw_smooth_area_curve(
        &self,
        pts: &[(f32, f32)],
        base_y: f32,
        stroke: f32,
        color: D2D1_COLOR_F,
        fill_top_alpha: f32,
    ) {
        if pts.len() < 2 {
            return;
        }
        unsafe {
            let add_spline_segments = |sink: &windows::Win32::Graphics::Direct2D::ID2D1GeometrySink| {
                let n = pts.len();
                for i in 0..(n - 1) {
                    let p0 = if i == 0 { pts[0] } else { pts[i - 1] };
                    let p1 = pts[i];
                    let p2 = pts[i + 1];
                    let p3 = if i + 2 < n { pts[i + 2] } else { pts[n - 1] };
                    let c1 = D2D_POINT_2F {
                        x: p1.0 + (p2.0 - p0.0) / 6.0,
                        y: p1.1 + (p2.1 - p0.1) / 6.0,
                    };
                    let c2 = D2D_POINT_2F {
                        x: p2.0 - (p3.0 - p1.0) / 6.0,
                        y: p2.1 - (p3.1 - p1.1) / 6.0,
                    };
                    sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                        point1: c1,
                        point2: c2,
                        point3: D2D_POINT_2F { x: p2.0, y: p2.1 },
                    });
                }
            };

            if fill_top_alpha > 0.005 {
                if let Ok(area_geo) = self.d2d_factory.CreatePathGeometry() {
                    if let Ok(sink) = area_geo.Open() {
                        sink.BeginFigure(D2D_POINT_2F { x: pts[0].0, y: base_y }, D2D1_FIGURE_BEGIN_FILLED);
                        sink.AddLine(D2D_POINT_2F { x: pts[0].0, y: pts[0].1 });
                        add_spline_segments(&sink);
                        let last = pts[pts.len() - 1];
                        sink.AddLine(D2D_POINT_2F { x: last.0, y: base_y });
                        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                        let _ = sink.Close();

                        let min_y = pts.iter().map(|p| p.1).fold(base_y, f32::min);
                        let c_top = D2D1_COLOR_F { a: fill_top_alpha, ..color };
                        let c_bot = D2D1_COLOR_F { a: 0.0, ..color };
                        if let Some(br) = self.linear_gradient_brush(pts[0].0, min_y, pts[0].0, base_y, c_top, c_bot) {
                            self.ctx.FillGeometry(&area_geo, &br, None);
                        }
                    }
                }
            }

            if let Ok(line_geo) = self.d2d_factory.CreatePathGeometry() {
                if let Ok(sink) = line_geo.Open() {
                    sink.BeginFigure(D2D_POINT_2F { x: pts[0].0, y: pts[0].1 }, D2D1_FIGURE_BEGIN_HOLLOW);
                    add_spline_segments(&sink);
                    sink.EndFigure(D2D1_FIGURE_END_OPEN);
                    let _ = sink.Close();
                    let style_props = D2D1_STROKE_STYLE_PROPERTIES {
                        startCap: D2D1_CAP_STYLE_ROUND,
                        endCap: D2D1_CAP_STYLE_ROUND,
                        ..Default::default()
                    };
                    let st = ID2D1Factory::CreateStrokeStyle(&self.d2d_factory, &style_props, None).ok();
                    if let Some(br) = self.solid_brush(color) {
                        self.ctx.DrawGeometry(&line_geo, &br, stroke, st.as_ref());
                    }
                }
            }
        }
    }

    pub fn build_silhouette_geometry(
        &self,
        style: NotchStyle,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        bottom_r: f32,
        ear_r: f32,
    ) -> Option<ID2D1PathGeometry1> {
        unsafe {
            let geo = self.d2d_factory.CreatePathGeometry().ok()?;
            let sink = geo.Open().ok()?;
            let left = x;
            let right = x + w;
            let top = y;
            let bot = y + h;

            match style {
                NotchStyle::FloatingIsland | NotchStyle::CassetteFrame => {
                    let r = if style == NotchStyle::CassetteFrame {
                        (bottom_r * 0.62).clamp(6.0, 14.0).min(h * 0.45)
                    } else {
                        bottom_r.min(h * 0.5).min(w * 0.45)
                    };
                    let k = 0.5522848 * r;
                    sink.BeginFigure(D2D_POINT_2F { x: left + r, y: top }, D2D1_FIGURE_BEGIN_FILLED);
                    sink.AddLine(D2D_POINT_2F { x: right - r, y: top });
                    sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                        point1: D2D_POINT_2F { x: right - r + k, y: top },
                        point2: D2D_POINT_2F { x: right, y: top + r - k },
                        point3: D2D_POINT_2F { x: right, y: top + r },
                    });
                    sink.AddLine(D2D_POINT_2F { x: right, y: bot - r });
                    sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                        point1: D2D_POINT_2F { x: right, y: bot - r + k },
                        point2: D2D_POINT_2F { x: right - r + k, y: bot },
                        point3: D2D_POINT_2F { x: right - r, y: bot },
                    });
                    sink.AddLine(D2D_POINT_2F { x: left + r, y: bot });
                    sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                        point1: D2D_POINT_2F { x: left + r - k, y: bot },
                        point2: D2D_POINT_2F { x: left, y: bot - r + k },
                        point3: D2D_POINT_2F { x: left, y: bot - r },
                    });
                    sink.AddLine(D2D_POINT_2F { x: left, y: top + r });
                    sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                        point1: D2D_POINT_2F { x: left, y: top + r - k },
                        point2: D2D_POINT_2F { x: left + r - k, y: top },
                        point3: D2D_POINT_2F { x: left + r, y: top },
                    });
                }
                NotchStyle::CyberHud | NotchStyle::DotMatrix => {
                    let ch = (bottom_r * 0.72).clamp(8.0, 20.0).min(h * 0.48);
                    let flare = if style == NotchStyle::DotMatrix { 0.0 } else { (ear_r * 0.6).min(10.0) };
                    sink.BeginFigure(D2D_POINT_2F { x: left - flare, y: 0.0 }, D2D1_FIGURE_BEGIN_FILLED);
                    sink.AddLine(D2D_POINT_2F { x: left, y: flare.min(h * 0.35) });
                    sink.AddLine(D2D_POINT_2F { x: left, y: bot - ch });
                    sink.AddLine(D2D_POINT_2F { x: left + ch, y: bot });
                    sink.AddLine(D2D_POINT_2F { x: right - ch, y: bot });
                    sink.AddLine(D2D_POINT_2F { x: right, y: bot - ch });
                    sink.AddLine(D2D_POINT_2F { x: right, y: flare.min(h * 0.35) });
                    sink.AddLine(D2D_POINT_2F { x: right + flare, y: 0.0 });
                }
                NotchStyle::Notch | NotchStyle::MinimalEdge | NotchStyle::StealthHairline => {
                    let ear = (if matches!(style, NotchStyle::MinimalEdge | NotchStyle::StealthHairline) {
                        ear_r * 0.45
                    } else {
                        ear_r
                    })
                    .min(h * 0.42)
                    .min(16.0);
                    let br = if style == NotchStyle::StealthHairline {
                        (bottom_r * 0.32).clamp(4.0, 10.0).min(h * 0.42)
                    } else {
                        bottom_r.min(h * 0.5).min(w * 0.35)
                    };
                    sink.BeginFigure(D2D_POINT_2F { x: left - ear, y: 0.0 }, D2D1_FIGURE_BEGIN_FILLED);
                    sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                        point1: D2D_POINT_2F { x: left - ear * 0.25, y: 0.0 },
                        point2: D2D_POINT_2F { x: left, y: ear * 0.25 },
                        point3: D2D_POINT_2F { x: left, y: ear },
                    });
                    sink.AddLine(D2D_POINT_2F { x: left, y: bot - br });
                    sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                        point1: D2D_POINT_2F { x: left, y: bot - br * 0.36 },
                        point2: D2D_POINT_2F { x: left + br * 0.36, y: bot },
                        point3: D2D_POINT_2F { x: left + br, y: bot },
                    });
                    sink.AddLine(D2D_POINT_2F { x: right - br, y: bot });
                    sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                        point1: D2D_POINT_2F { x: right - br * 0.36, y: bot },
                        point2: D2D_POINT_2F { x: right, y: bot - br * 0.36 },
                        point3: D2D_POINT_2F { x: right, y: bot - br },
                    });
                    sink.AddLine(D2D_POINT_2F { x: right, y: ear });
                    sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                        point1: D2D_POINT_2F { x: right, y: ear * 0.25 },
                        point2: D2D_POINT_2F { x: right + ear * 0.25, y: 0.0 },
                        point3: D2D_POINT_2F { x: right + ear, y: 0.0 },
                    });
                }
            }

            sink.EndFigure(D2D1_FIGURE_END_CLOSED);
            let _ = sink.Close();
            Some(geo)
        }
    }

    /// Draws the Liquid Glass v2 Notch / Floating Island / Cyber HUD shell with 3-color Album Mesh,
    /// Micro Frosted Grain, Chromatic Fresnel Rim, and optional Iridescent Aurora Edge Shimmer!
    #[allow(clippy::too_many_arguments)]
    pub fn draw_notch_shell_styled(
        &self,
        style: NotchStyle,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        bottom_r: f32,
        ear_r: f32,
        pal: &Palette,
        canvas_w: f32,
        canvas_h: f32,
        blurred_backdrop: Option<&ID2D1Bitmap1>,
        album_mesh: Option<[D2D1_COLOR_F; 3]>,
        iridescent_strength: f32,
        laser_progress: Option<f32>,
        elapsed_secs: f32,
    ) {
        let Some(geo) = self.build_silhouette_geometry(style, x, y, w, h, bottom_r, ear_r) else {
            return;
        };
        unsafe {
            // 1. Soft multi-step elevation shadow downward (never harsh)
            for (dy, spread, a_mul) in [(4.0, 2.5, 0.24), (9.0, 5.5, 0.14), (15.0, 9.0, 0.07)] {
                let sh_col = D2D1_COLOR_F {
                    r: pal.shadow.r,
                    g: pal.shadow.g,
                    b: pal.shadow.b,
                    a: pal.shadow.a * a_mul,
                };
                self.fill_rounded_rect(x - spread, y + dy, w + spread * 2.0, h + 1.0, bottom_r + spread * 0.5, sh_col);
            }

            // 2. Clipped interior: Blurred Wallpaper + Glaze + 3-Point Breathing Album Mesh + Frosted Acrylic Grain
            let layer_params = D2D1_LAYER_PARAMETERS1 {
                contentBounds: D2D_RECT_F {
                    left: 0.0,
                    top: 0.0,
                    right: canvas_w,
                    bottom: canvas_h,
                },
                geometricMask: std::mem::ManuallyDrop::new(Some(geo.cast().unwrap())),
                maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                maskTransform: windows::Foundation::Numerics::Matrix3x2::identity(),
                opacity: 1.0,
                opacityBrush: std::mem::ManuallyDrop::new(None),
                layerOptions: D2D1_LAYER_OPTIONS1_NONE,
            };
            self.ctx.PushLayer(&layer_params, None);

            if let Some(bg_bmp) = blurred_backdrop {
                self.draw_bitmap_hq(bg_bmp, 0.0, 0.0, canvas_w, canvas_h, if pal.is_light { 0.68 } else { 0.62 });
                if let Some(tint) = self.linear_gradient_brush(x, y, x, y + h, pal.glass_tint_top, pal.glass_tint_bottom) {
                    self.ctx.FillGeometry(&geo, &tint, None);
                }
            } else if let Some(bg) = self.linear_gradient_brush(x, y, x, y + h, pal.bg_top, pal.bg_bottom) {
                self.ctx.FillGeometry(&geo, &bg, None);
            }

            // Multi-Point Breathing Album Art Mesh Aura (3 harmonious radial glows!)
            if let Some([c0, c1, c2]) = album_mesh {
                let base_a = if pal.is_light { 0.16 } else { 0.23 };
                let drift1 = (elapsed_secs * 0.65).sin() * 0.08;
                let drift2 = (elapsed_secs * 0.52).cos() * 0.09;
                self.draw_ambient_glow(x + w * (0.22 + drift1), y + h * 0.42, w * 0.48, h * 0.82, c0, base_a);
                self.draw_ambient_glow(x + w * (0.74 - drift2), y + h * 0.62, w * 0.42, h * 0.75, c1, base_a * 0.78);
                self.draw_ambient_glow(x + w * 0.48, y + h * (0.24 + drift1 * 0.5), w * 0.36, h * 0.55, c2, base_a * 0.62);
            }

            // Micro Frosted Acrylic Grain (tactile macOS/Acrylic glass feel)
            self.draw_frosted_grain(x - ear_r, y, w + ear_r * 2.0, h, if pal.is_light { 0.55 } else { 0.72 });

            // Liquid Glass optical specular refraction sheen + subtle chromatic cyan/violet dispersion
            let sheen_top = rgba(232, 246, 255, if pal.is_light { 0.56 } else { 0.16 });
            let sheen_bot = rgba(255, 255, 255, 0.0);
            let sh_h = (h * 0.42).min(98.0);
            if let Some(sheen) = self.linear_gradient_brush(x, y, x, y + sh_h, sheen_top, sheen_bot) {
                let rect = D2D_RECT_F { left: x - ear_r, top: y, right: x + w + ear_r, bottom: y + sh_h };
                self.ctx.FillRectangle(&rect, &sheen);
            }
            if h > 50.0 {
                let bot_ref = rgba(212, 234, 255, if pal.is_light { 0.34 } else { 0.09 });
                if let Some(br_sh) = self.linear_gradient_brush(x, y + h - 22.0, x, y + h, rgba(255, 255, 255, 0.0), bot_ref) {
                    let rect = D2D_RECT_F { left: x, top: y + h - 22.0, right: x + w, bottom: y + h };
                    self.ctx.FillRectangle(&rect, &br_sh);
                }
            }

            // `#9` Signature silhouette surface details (DotMatrix grid / Cassette corner screws)
            if style == NotchStyle::DotMatrix {
                let mut dy = y + 6.0;
                while dy < y + h - 4.0 {
                    let mut dx = x + 8.0;
                    while dx < x + w - 6.0 {
                        self.fill_circle(dx, dy, 0.85, rgba(255, 255, 255, 0.075));
                        dx += 10.0;
                    }
                    dy += 10.0;
                }
            } else if style == NotchStyle::CassetteFrame && h > 26.0 {
                for (sx, sy) in [
                    (x + 8.0, y + 8.0),
                    (x + w - 8.0, y + 8.0),
                    (x + 8.0, y + h - 8.0),
                    (x + w - 8.0, y + h - 8.0),
                ] {
                    self.fill_circle(sx, sy, 2.2, rgba(210, 218, 232, 0.32));
                }
            }

            // MinimalEdge / StealthHairline signature bottom laser progress bar
            if matches!(style, NotchStyle::MinimalEdge | NotchStyle::StealthHairline) || laser_progress.is_some() {
                if let Some(lp) = laser_progress {
                    let pw = (w - bottom_r * 1.4).max(20.0) * lp.clamp(0.0, 1.0);
                    let lx = x + bottom_r * 0.7;
                    self.fill_rounded_rect(lx, y + h - 2.6, pw, 2.2, 1.1, pal.accent);
                }
            }

            self.ctx.PopLayer();
            let _ = std::mem::ManuallyDrop::into_inner(layer_params.geometricMask);
            let _ = std::mem::ManuallyDrop::into_inner(layer_params.opacityBrush);

            // 3. Chromatic Fresnel bevel rim + Optional Iridescent Siri/Aurora Rotating Rim Glow!
            if let Some(border) = self.linear_gradient_brush(x, y, x, y + h, pal.rim_top, pal.border) {
                self.ctx.DrawGeometry(&geo, &border, 1.15, None);
            }
            // Chromatic refraction whisper along bottom lens edge
            let chrom_left = rgba(88, 224, 255, if pal.is_light { 0.22 } else { 0.26 });
            let chrom_right = rgba(196, 128, 255, if pal.is_light { 0.22 } else { 0.26 });
            if let Some(chrom_br) = self.linear_gradient_brush(x, y + h, x + w, y + h, chrom_left, chrom_right) {
                let by = self.snap(y + h - 0.5);
                let inset = (bottom_r + 8.0).min(w * 0.35);
                if right_minus_left_ok(x + inset, x + w - inset) {
                    self.ctx.DrawLine(
                        D2D_POINT_2F { x: x + inset, y: by },
                        D2D_POINT_2F { x: x + w - inset, y: by },
                        &chrom_br,
                        1.05,
                        None,
                    );
                }
            }

            if iridescent_strength > 0.01 {
                let s = iridescent_strength.clamp(0.0, 1.0);
                let ang = elapsed_secs * 2.1;
                let (sn, cs) = ang.sin_cos();
                let cx = x + w * 0.5;
                let cy = y + h * 0.5;
                let rx = w * 0.55;
                let ry = h.max(40.0) * 0.55;
                let stops = [
                    D2D1_GRADIENT_STOP { position: 0.0, color: rgba(64, 224, 255, 0.85 * s) },
                    D2D1_GRADIENT_STOP { position: 0.33, color: rgba(182, 108, 255, 0.90 * s) },
                    D2D1_GRADIENT_STOP { position: 0.66, color: rgba(255, 102, 168, 0.88 * s) },
                    D2D1_GRADIENT_STOP { position: 1.0, color: rgba(72, 240, 178, 0.85 * s) },
                ];
                if let Ok(coll) = self.ctx.CreateGradientStopCollection(
                    &stops,
                    D2D1_COLOR_SPACE_SRGB,
                    D2D1_COLOR_SPACE_SRGB,
                    D2D1_BUFFER_PRECISION_8BPC_UNORM,
                    D2D1_EXTEND_MODE_CLAMP,
                    D2D1_COLOR_INTERPOLATION_MODE_PREMULTIPLIED,
                ) {
                    let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
                        startPoint: D2D_POINT_2F { x: cx - cs * rx, y: cy - sn * ry },
                        endPoint: D2D_POINT_2F { x: cx + cs * rx, y: cy + sn * ry },
                    };
                    if let Ok(aurora_br) = self.ctx.CreateLinearGradientBrush(&props, None, &coll) {
                        self.ctx.DrawGeometry(&geo, &aurora_br, 1.75, None);
                    }
                }
            }
        }
    }

    /// `#1` True Direct2D GPU Gooey Metaball bridge (`CLSID_D2D1GaussianBlur` + `CLSID_D2D1ColorMatrix` alpha threshold).
    /// MUST be called BEFORE `begin_frame()` so target switching stays 100% safe. Returns `None` on GPU/effect fallback.
    pub fn build_gooey_bridge_bitmap(
        &self,
        width_dip: f32,
        height_dip: f32,
        gap_dip: f32,
        spread_dip: f32,
        strength: f32,
        color: D2D1_COLOR_F,
    ) -> Option<ID2D1Bitmap1> {
        let w = (width_dip.max(24.0) * (self.dpi / 96.0)).ceil() as u32;
        let h = (height_dip.max(20.0) * (self.dpi / 96.0)).ceil() as u32;
        if w < 8 || h < 8 || strength <= 0.05 {
            return None;
        }
        unsafe {
            let fmt = D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
            };
            let props = D2D1_BITMAP_PROPERTIES1 {
                pixelFormat: fmt,
                dpiX: self.dpi,
                dpiY: self.dpi,
                bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET,
                ..Default::default()
            };
            let src_bmp = self.ctx.CreateBitmap(D2D_SIZE_U { width: w, height: h }, None, 0, &props).ok()?;
            let dst_bmp = self.ctx.CreateBitmap(D2D_SIZE_U { width: w, height: h }, None, 0, &props).ok()?;
            let prev_target = self.ctx.GetTarget().ok();

            // 1. Render two close rounded pill lobes into `src_bmp`
            self.ctx.SetTarget(&src_bmp);
            self.ctx.BeginDraw();
            self.ctx.Clear(Some(&D2D1_COLOR_F { r: 0.0, g: 0.0, b: 0.0, a: 0.0 }));
            let cy = height_dip * 0.5;
            let lobe_r = (height_dip * 0.34).max(6.0);
            let left_cx = (width_dip * 0.5 - gap_dip * 0.5 - lobe_r * 0.4).max(lobe_r * 0.6);
            let right_cx = (width_dip * 0.5 + gap_dip * 0.5 + lobe_r * 0.4).min(width_dip - lobe_r * 0.6);
            self.fill_circle(left_cx, cy, lobe_r, D2D1_COLOR_F { a: 1.0, ..color });
            self.fill_circle(right_cx, cy, lobe_r, D2D1_COLOR_F { a: 1.0, ..color });
            let bridge_h = (lobe_r * 0.55 * strength).max(3.0);
            self.fill_rounded_rect(left_cx, cy - bridge_h * 0.5, (right_cx - left_cx).max(2.0), bridge_h, bridge_h * 0.5, D2D1_COLOR_F { a: 0.92, ..color });
            if self.ctx.EndDraw(None, None).is_err() {
                if let Some(t) = prev_target { self.ctx.SetTarget(&t); }
                return None;
            }

            // 2. Chain GaussianBlur -> ColorMatrix steep alpha threshold -> crisp liquid meniscus!
            let blur: ID2D1Effect = self.ctx.CreateEffect(&CLSID_D2D1GaussianBlur).ok()?;
            let src_img: ID2D1Image = src_bmp.cast().ok()?;
            blur.SetInput(0, &src_img, false);
            let std_dev = (spread_dip * 0.28 * (0.5 + strength * 0.6)).clamp(2.0, 9.0);
            let _ = blur.SetValue(D2D1_GAUSSIANBLUR_PROP_STANDARD_DEVIATION.0 as u32, D2D1_PROPERTY_TYPE_FLOAT, &std_dev.to_le_bytes());

            let mat_fx: ID2D1Effect = self.ctx.CreateEffect(&CLSID_D2D1ColorMatrix).ok()?;
            let blur_out: ID2D1Image = blur.GetOutput().ok()?;
            mat_fx.SetInput(0, Some(&blur_out), false);
            // 5x4 matrix (row-major): boost alpha slope & shift threshold to snap soft blur into liquid contour
            let m: [f32; 20] = [
                1.0, 0.0, 0.0, 0.0,
                0.0, 1.0, 0.0, 0.0,
                0.0, 0.0, 1.0, 0.0,
                0.0, 0.0, 0.0, 22.0,
                0.0, 0.0, 0.0, -9.2,
            ];
            let bytes = std::slice::from_raw_parts(m.as_ptr() as *const u8, std::mem::size_of_val(&m));
            let _ = mat_fx.SetValue(D2D1_COLORMATRIX_PROP_COLOR_MATRIX.0 as u32, D2D1_PROPERTY_TYPE_BLOB, bytes);

            self.ctx.SetTarget(&dst_bmp);
            self.ctx.BeginDraw();
            self.ctx.Clear(Some(&D2D1_COLOR_F { r: 0.0, g: 0.0, b: 0.0, a: 0.0 }));
            if let Ok(out_img) = mat_fx.GetOutput() {
                self.ctx.DrawImage(&out_img, None, None, D2D1_INTERPOLATION_MODE_LINEAR, windows::Win32::Graphics::Direct2D::Common::D2D1_COMPOSITE_MODE_SOURCE_OVER);
            }
            let ok = self.ctx.EndDraw(None, None).is_ok();
            if let Some(t) = prev_target {
                self.ctx.SetTarget(&t);
            }
            ok.then_some(dst_bmp)
        }
    }

    /// `#7` Applies GPU Gaussian blur + optical bezel DisplacementMap lensing over a live captured region.
    /// Returns `None` if GPU effects fail so caller seamlessly falls back to wallpaper blur.
    pub fn build_lensing_backdrop_bitmap(
        &self,
        src_bmp: &ID2D1Bitmap1,
        width_px: u32,
        height_px: u32,
        refraction_strength: f32,
        chromatic: f32,
    ) -> Option<ID2D1Bitmap1> {
        let w = width_px.max(16);
        let h = height_px.max(16);
        unsafe {
            let fmt = D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
            };
            let props = D2D1_BITMAP_PROPERTIES1 {
                pixelFormat: fmt,
                dpiX: self.dpi,
                dpiY: self.dpi,
                bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET,
                ..Default::default()
            };
            let dst_bmp = self.ctx.CreateBitmap(D2D_SIZE_U { width: w, height: h }, None, 0, &props).ok()?;
            // Tiny procedural radial-bevel normal map (R=dx, G=dy around neutral 128)
            let nw = 64u32;
            let nh = 32u32;
            let mut nbuf = vec![0u8; (nw * nh * 4) as usize];
            for y in 0..nh {
                let ny = (y as f32 / (nh - 1) as f32) * 2.0 - 1.0;
                for x in 0..nw {
                    let nx = (x as f32 / (nw - 1) as f32) * 2.0 - 1.0;
                    let edge = (nx * nx + ny * ny).sqrt().clamp(0.0, 1.0);
                    let warp = edge * edge * edge;
                    let dx = (128.0 + nx * warp * 110.0).clamp(0.0, 255.0) as u8;
                    let dy = (128.0 + ny * warp * 110.0).clamp(0.0, 255.0) as u8;
                    let off = ((y * nw + x) * 4) as usize;
                    nbuf[off] = 128;
                    nbuf[off + 1] = dy;
                    nbuf[off + 2] = dx;
                    nbuf[off + 3] = 255;
                }
            }
            let nmap = self.create_bitmap_from_pbgra(nw, nh, &nbuf)?;
            let blur: ID2D1Effect = self.ctx.CreateEffect(&CLSID_D2D1GaussianBlur).ok()?;
            let src_img: ID2D1Image = src_bmp.cast().ok()?;
            blur.SetInput(0, &src_img, false);
            let sd = (10.0 + (1.0 - refraction_strength) * 6.0).clamp(6.0, 18.0);
            let _ = blur.SetValue(D2D1_GAUSSIANBLUR_PROP_STANDARD_DEVIATION.0 as u32, D2D1_PROPERTY_TYPE_FLOAT, &sd.to_le_bytes());

            let disp: ID2D1Effect = self.ctx.CreateEffect(&CLSID_D2D1DisplacementMap).ok()?;
            let blur_out = blur.GetOutput().ok()?;
            let nmap_img: ID2D1Image = nmap.cast().ok()?;
            disp.SetInput(0, Some(&blur_out), false);
            disp.SetInput(1, &nmap_img, false);
            let scale = (refraction_strength * 38.0 + chromatic * 14.0).clamp(0.0, 56.0);
            let _ = disp.SetValue(D2D1_DISPLACEMENTMAP_PROP_SCALE.0 as u32, D2D1_PROPERTY_TYPE_FLOAT, &scale.to_le_bytes());

            let prev_target = self.ctx.GetTarget().ok();
            self.ctx.SetTarget(&dst_bmp);
            self.ctx.BeginDraw();
            self.ctx.Clear(Some(&D2D1_COLOR_F { r: 0.0, g: 0.0, b: 0.0, a: 1.0 }));
            if let Ok(out_img) = disp.GetOutput() {
                self.ctx.DrawImage(&out_img, None, None, D2D1_INTERPOLATION_MODE_LINEAR, windows::Win32::Graphics::Direct2D::Common::D2D1_COMPOSITE_MODE_SOURCE_OVER);
            }
            let ok = self.ctx.EndDraw(None, None).is_ok();
            if let Some(t) = prev_target {
                self.ctx.SetTarget(&t);
            }
            ok.then_some(dst_bmp)
        }
    }

    /// `#9` Draws subtle CRT phosphor horizontal scanlines inside a clipped rectangle.
    pub fn draw_crt_scanlines(&self, x: f32, y: f32, w: f32, h: f32) {
        let mut sy = y + 2.0;
        let line_col = rgba(0, 0, 0, 0.16);
        while sy < y + h {
            self.fill_rounded_rect(x, sy, w, 1.0, 0.0, line_col);
            sy += 3.0;
        }
    }

    /// `#10` Draws micro ambient weather particles (rain streaks, snow dots, optional storm flash) inside the notch.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_weather_particles(
        &self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        weather_code: &str,
        density: f32,
        elapsed_secs: f32,
    ) {
        let is_storm = weather_code.contains("thunder") || weather_code.contains("storm");
        let is_rain = is_storm || weather_code.contains("rain") || weather_code.contains("shower");
        let is_snow = weather_code.contains("snow") || weather_code.contains("sleet");
        if !is_rain && !is_snow {
            return;
        }
        let n = ((10.0 + density.clamp(0.1, 1.0) * 24.0) as usize).min(36);
        if is_storm {
            let flash = ((elapsed_secs * 0.7).sin() * (elapsed_secs * 3.1).sin()).powi(12);
            if flash > 0.25 {
                self.fill_rounded_rect(x, y, w, h, 14.0, rgba(220, 235, 255, flash * 0.22));
            }
        }
        for i in 0..n {
            let seed = ((i as u32).wrapping_mul(2654435761)) as f32 / u32::MAX as f32;
            let seed2 = ((i as u32).wrapping_mul(1597334677)) as f32 / u32::MAX as f32;
            if is_rain {
                let speed = 135.0 + seed2 * 85.0;
                let py = y + ((seed * h + elapsed_secs * speed) % (h + 16.0)) - 8.0;
                let px = x + ((seed2 * w + elapsed_secs * 18.0) % w);
                self.draw_line(px, py, px - 2.4, py + 8.5, 1.0, rgba(160, 212, 255, 0.26));
            } else {
                let speed = 22.0 + seed2 * 24.0;
                let py = y + ((seed * h + elapsed_secs * speed) % (h + 12.0)) - 6.0;
                let px = x + (seed2 * w + (elapsed_secs * 1.4 + i as f32).sin() * 12.0).rem_euclid(w);
                self.fill_circle(px, py, 1.2 + seed * 1.1, rgba(242, 248, 255, 0.34));
            }
        }
    }

    /// Draws a Split Dual-Pill Companion Bubble (with `#1` GPU gooey metaball bitmap or graceful v1 glow bridge fallback).
    #[allow(clippy::too_many_arguments)]
    pub fn draw_companion_bubble(
        &self,
        main_right_x: f32,
        bx: f32,
        by: f32,
        bw: f32,
        bh: f32,
        pal: &Palette,
        canvas_w: f32,
        canvas_h: f32,
        blurred_backdrop: Option<&ID2D1Bitmap1>,
    ) {
        let gap = (bx - main_right_x).max(0.0);
        if gap < 14.0 {
            let bridge_a = ((14.0 - gap) / 14.0).clamp(0.0, 1.0) * 0.55;
            let bridge_h = (bh * 0.42) * ((14.0 - gap) / 14.0);
            let cy = by + bh * 0.5;
            self.fill_rounded_rect(
                main_right_x - 4.0,
                cy - bridge_h * 0.5,
                gap + 8.0,
                bridge_h.max(2.0),
                bridge_h * 0.5,
                D2D1_COLOR_F { a: bridge_a, ..pal.bg_bottom },
            );
        }
        self.draw_glass_capsule(bx, by, bw, bh, bh * 0.5, pal, canvas_w, canvas_h, blurred_backdrop);
    }

    /// Draws a floating frosted/liquid glass rounded capsule (used by the Dock & Settings window).
    pub fn draw_glass_capsule(
        &self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        r: f32,
        pal: &Palette,
        canvas_w: f32,
        canvas_h: f32,
        blurred_backdrop: Option<&ID2D1Bitmap1>,
    ) {
        unsafe {
            // Soft floating shadow
            for (dy, spread, a_mul) in [(3.0, 2.0, 0.24), (8.0, 5.0, 0.14)].iter() {
                let sh = D2D1_COLOR_F { r: pal.shadow.r, g: pal.shadow.g, b: pal.shadow.b, a: pal.shadow.a * a_mul };
                self.fill_rounded_rect(x - *spread, y + *dy, w + spread * 2.0, h, r + *spread * 0.4, sh);
            }

            let rr = D2D1_ROUNDED_RECT {
                rect: D2D_RECT_F { left: x, top: y, right: x + w, bottom: y + h },
                radiusX: r,
                radiusY: r,
            };
            let Ok(geo) = self.d2d_factory.CreateRoundedRectangleGeometry(&rr) else {
                return;
            };

            let layer_params = D2D1_LAYER_PARAMETERS1 {
                contentBounds: D2D_RECT_F { left: 0.0, top: 0.0, right: canvas_w, bottom: canvas_h },
                geometricMask: std::mem::ManuallyDrop::new(Some(geo.cast().unwrap())),
                maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                maskTransform: windows::Foundation::Numerics::Matrix3x2::identity(),
                opacity: 1.0,
                opacityBrush: std::mem::ManuallyDrop::new(None),
                layerOptions: D2D1_LAYER_OPTIONS1_NONE,
            };
            self.ctx.PushLayer(&layer_params, None);

            if let Some(bg_bmp) = blurred_backdrop {
                self.draw_bitmap_hq(bg_bmp, 0.0, 0.0, canvas_w, canvas_h, if pal.is_light { 0.68 } else { 0.62 });
                if let Some(tint) = self.linear_gradient_brush(x, y, x, y + h, pal.glass_tint_top, pal.glass_tint_bottom) {
                    self.ctx.FillRoundedRectangle(&rr, &tint);
                }
            } else if let Some(bg) = self.linear_gradient_brush(x, y, x, y + h, pal.bg_top, pal.bg_bottom) {
                self.ctx.FillRoundedRectangle(&rr, &bg);
            }

            self.draw_frosted_grain(x, y, w, h, if pal.is_light { 0.50 } else { 0.68 });

            // Liquid Glass crystalline top specular gleam + bottom edge refraction
            let sheen_top = rgba(235, 246, 255, if pal.is_light { 0.56 } else { 0.17 });
            let sheen_bot = rgba(255, 255, 255, 0.0);
            if let Some(sheen) = self.linear_gradient_brush(x, y, x, y + h * 0.48, sheen_top, sheen_bot) {
                let rect = D2D_RECT_F { left: x, top: y, right: x + w, bottom: y + h * 0.48 };
                self.ctx.FillRectangle(&rect, &sheen);
            }
            let bot_ref = rgba(220, 238, 255, if pal.is_light { 0.30 } else { 0.08 });
            if let Some(br_sh) = self.linear_gradient_brush(x, y + h - 18.0, x, y + h, rgba(255, 255, 255, 0.0), bot_ref) {
                let rect = D2D_RECT_F { left: x, top: y + h - 18.0, right: x + w, bottom: y + h };
                self.ctx.FillRectangle(&rect, &br_sh);
            }

            self.ctx.PopLayer();
            let _ = std::mem::ManuallyDrop::into_inner(layer_params.geometricMask);
            let _ = std::mem::ManuallyDrop::into_inner(layer_params.opacityBrush);

            // Outer glass border + top hairline highlight
            self.stroke_rounded_rect(x, y, w, h, r, 1.0, pal.border);
            if let Some(rim) = self.solid_brush(pal.rim_top) {
                let ty = self.snap(y + 0.5);
                self.ctx.DrawLine(
                    D2D_POINT_2F { x: x + r + 4.0, y: ty },
                    D2D_POINT_2F { x: x + w - r - 4.0, y: ty },
                    &rim,
                    0.9,
                    None,
                );
            }
        }
    }

    /// Draws a genuine macOS/iOS animated-style pill toggle switch (38×22 DIPs) with spring progress `t` in `0.0..=1.0`.
    pub fn draw_ios_switch_anim(&self, x: f32, y: f32, t: f32, pal: &Palette) {
        let w = 38.0;
        let h = 22.0;
        let t = t.clamp(0.0, 1.0);
        let track = D2D1_COLOR_F {
            r: pal.switch_off.r + (pal.switch_on.r - pal.switch_off.r) * t,
            g: pal.switch_off.g + (pal.switch_on.g - pal.switch_off.g) * t,
            b: pal.switch_off.b + (pal.switch_on.b - pal.switch_off.b) * t,
            a: pal.switch_off.a + (pal.switch_on.a - pal.switch_off.a) * t,
        };
        self.fill_rounded_rect(x, y, w, h, h * 0.5, track);
        if t < 0.85 {
            let ba = pal.border.a * (1.0 - t);
            self.stroke_rounded_rect(x, y, w, h, h * 0.5, 1.0, D2D1_COLOR_F { a: ba, ..pal.border });
        }
        // Subtle horizontal liquid stretch mid-flight (`t ~ 0.5`)
        let mid = (t * std::f32::consts::PI).sin();
        let kw = 16.4 + mid * 4.2;
        let kh = 16.4 - mid * 0.8;
        let cx = (x + 11.0) + (w - 22.0) * t;
        let cy = y + 11.0;
        self.fill_rounded_rect(cx - kw * 0.5, cy - kh * 0.5 + 1.0, kw, kh, kh * 0.5, rgba(0, 0, 0, 0.22));
        self.fill_rounded_rect(cx - kw * 0.5, cy - kh * 0.5, kw, kh, kh * 0.5, rgba(255, 255, 255, 0.99));
    }

    /// Draws a rotating circular Vinyl record with album art center label, realistic groove rings & spindle hole.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_vinyl_disc(
        &self,
        bmp: Option<&ID2D1Bitmap1>,
        cx: f32,
        cy: f32,
        rad: f32,
        angle_deg: f32,
        accent: D2D1_COLOR_F,
    ) {
        unsafe {
            // Outer dark vinyl disc + subtle specular groove rings
            self.fill_circle(cx, cy, rad, rgba(16, 18, 24, 0.96));
            self.stroke_circle(cx, cy, rad - 1.0, 1.0, rgba(255, 255, 255, 0.16));
            self.stroke_circle(cx, cy, rad * 0.86, 0.7, rgba(255, 255, 255, 0.08));
            self.stroke_circle(cx, cy, rad * 0.72, 0.7, rgba(255, 255, 255, 0.07));

            // Rotating inner album art circle clipped cleanly
            let art_r = rad * 0.68;
            let ell = D2D1_ELLIPSE {
                point: D2D_POINT_2F { x: cx, y: cy },
                radiusX: art_r,
                radiusY: art_r,
            };
            if let Ok(geo) = self.d2d_factory.CreateEllipseGeometry(&ell) {
                let lp = D2D1_LAYER_PARAMETERS1 {
                    contentBounds: D2D_RECT_F {
                        left: cx - art_r - 2.0,
                        top: cy - art_r - 2.0,
                        right: cx + art_r + 2.0,
                        bottom: cy + art_r + 2.0,
                    },
                    geometricMask: std::mem::ManuallyDrop::new(Some(geo.cast().unwrap())),
                    maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                    maskTransform: windows::Foundation::Numerics::Matrix3x2::identity(),
                    opacity: 1.0,
                    opacityBrush: std::mem::ManuallyDrop::new(None),
                    layerOptions: D2D1_LAYER_OPTIONS1_NONE,
                };
                self.ctx.PushLayer(&lp, None);

                let rad_a = angle_deg.to_radians();
                let (sin_a, cos_a) = rad_a.sin_cos();
                let rot = windows::Foundation::Numerics::Matrix3x2 {
                    M11: cos_a,
                    M12: sin_a,
                    M21: -sin_a,
                    M22: cos_a,
                    M31: cx - cx * cos_a + cy * sin_a,
                    M32: cy - cx * sin_a - cy * cos_a,
                };
                self.ctx.SetTransform(&rot);
                if let Some(b) = bmp {
                    self.draw_bitmap_hq(b, cx - art_r, cy - art_r, art_r * 2.0, art_r * 2.0, 1.0);
                } else {
                    self.fill_circle(cx, cy, art_r, accent);
                    // Subtle spinning label streak so rotation is visible even without album art
                    self.fill_rounded_rect(cx - art_r * 0.65, cy - 2.5, art_r * 0.45, 5.0, 2.5, rgba(255, 255, 255, 0.35));
                }
                self.ctx.SetTransform(&windows::Foundation::Numerics::Matrix3x2::identity());

                self.ctx.PopLayer();
                let _ = std::mem::ManuallyDrop::into_inner(lp.geometricMask);
                let _ = std::mem::ManuallyDrop::into_inner(lp.opacityBrush);
            }

            // Crisp metallic center spindle hole
            self.fill_circle(cx, cy, rad * 0.14, rgba(18, 22, 30, 0.96));
            self.stroke_circle(cx, cy, rad * 0.14, 1.0, rgba(255, 255, 255, 0.35));
        }
    }

    /// `#13` Retro translucent Cassette Tape Deck skin with dual reels whose tape radii track song progress.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_cassette_deck(
        &self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        angle_deg: f32,
        progress: f32,
        bass_shake: f32,
        accent: D2D1_COLOR_F,
        is_light: bool,
    ) {
        let shake_y = if bass_shake > 0.01 {
            (angle_deg * 0.9).sin() * bass_shake * 1.6
        } else {
            0.0
        };
        let cy = y + shake_y;
        let shell_bg = if is_light { rgba(226, 232, 240, 0.92) } else { rgba(24, 28, 38, 0.96) };
        let shell_rim = if is_light { rgba(15, 23, 42, 0.22) } else { rgba(255, 255, 255, 0.22) };
        self.fill_rounded_rect(x, cy, w, h, 10.0, shell_bg);
        self.stroke_rounded_rect(x, cy, w, h, 10.0, 1.0, shell_rim);

        // Classic colored paper label band at top of cassette
        let lx = x + 6.0;
        let ly = cy + 6.0;
        let lw = w - 12.0;
        let lh = h * 0.40;
        self.fill_rounded_rect(lx, ly, lw, lh, 5.0, D2D1_COLOR_F { a: 0.26, ..accent });
        self.fill_rounded_rect(lx, ly + lh * 0.52, lw, 3.0, 1.5, accent);
        self.fill_rounded_rect(lx + 5.0, ly + 4.0, lw * 0.52, 2.2, 1.1, rgba(255, 255, 255, 0.48));
        self.fill_rounded_rect(lx + 5.0, ly + 9.0, lw * 0.34, 2.0, 1.0, rgba(255, 255, 255, 0.28));

        // Recessed tape window
        let wx = x + 10.0;
        let wy = cy + h * 0.49;
        let ww = w - 20.0;
        let wh = h * 0.32;
        self.fill_rounded_rect(wx, wy, ww, wh, 5.0, rgba(8, 10, 16, 0.90));
        self.stroke_rounded_rect(wx, wy, ww, wh, 5.0, 0.8, rgba(255, 255, 255, 0.14));

        // Dual spinning reels: left spool shrinks as song progresses, right spool grows!
        let p = progress.clamp(0.0, 1.0);
        let max_spool = (wh * 0.42).max(6.0);
        let min_spool = (wh * 0.22).max(3.5);
        let left_tape = max_spool - (max_spool - min_spool) * p;
        let right_tape = min_spool + (max_spool - min_spool) * p;
        let reel_y = wy + wh * 0.5;
        let reel_l = wx + ww * 0.27;
        let reel_r = wx + ww * 0.73;

        // Magnetic tape ribbon connecting both reels along the bottom guide
        self.draw_line(
            reel_l,
            reel_y + left_tape * 0.75,
            reel_r,
            reel_y + right_tape * 0.75,
            1.4,
            rgba(72, 48, 38, 0.85),
        );

        for (rx, spool_r, dir) in [(reel_l, left_tape, 1.0f32), (reel_r, right_tape, 1.0f32)] {
            self.fill_circle(rx, reel_y, spool_r, rgba(64, 42, 34, 0.95));
            let hub_r = (wh * 0.19).max(3.0);
            self.fill_circle(rx, reel_y, hub_r, rgba(235, 238, 246, 0.92));
            let rad_base = (angle_deg * dir * 1.4).to_radians();
            for spoke in 0..3 {
                let a = rad_base + (spoke as f32) * (std::f32::consts::TAU / 3.0);
                let (sn, cs) = a.sin_cos();
                self.draw_line(
                    rx + cs * 1.6,
                    reel_y + sn * 1.6,
                    rx + cs * (hub_r - 0.5),
                    reel_y + sn * (hub_r - 0.5),
                    1.15,
                    rgba(20, 24, 34, 0.95),
                );
            }
            self.fill_circle(rx, reel_y, 1.5, rgba(16, 20, 28, 1.0));
        }

        // Bottom trapezoid capstan lip & tiny corner screws
        self.fill_rounded_rect(x + w * 0.18, cy + h - 9.0, w * 0.64, 6.0, 2.0, rgba(0, 0, 0, 0.42));
        for (sx, sy) in [
            (x + 5.5, cy + h - 5.5),
            (x + w - 5.5, cy + h - 5.5),
        ] {
            self.fill_circle(sx, sy, 1.7, rgba(200, 210, 224, 0.45));
        }
    }

    /// `#13` Holographic spinning CD / MiniDisc skin with sweeping rainbow iridescent glare.
    pub fn draw_holo_cd(
        &self,
        bmp: Option<&ID2D1Bitmap1>,
        cx: f32,
        cy: f32,
        rad: f32,
        angle_deg: f32,
        accent: D2D1_COLOR_F,
    ) {
        unsafe {
            // Base silver-mirror disc + clipped album art or accent
            self.fill_circle(cx, cy, rad, rgba(210, 222, 242, 0.92));
            let ell = D2D1_ELLIPSE {
                point: D2D_POINT_2F { x: cx, y: cy },
                radiusX: rad - 1.0,
                radiusY: rad - 1.0,
            };
            if let Ok(geo) = self.d2d_factory.CreateEllipseGeometry(&ell) {
                let lp = D2D1_LAYER_PARAMETERS1 {
                    contentBounds: D2D_RECT_F {
                        left: cx - rad - 1.0,
                        top: cy - rad - 1.0,
                        right: cx + rad + 1.0,
                        bottom: cy + rad + 1.0,
                    },
                    geometricMask: std::mem::ManuallyDrop::new(Some(geo.cast().unwrap())),
                    maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                    maskTransform: windows::Foundation::Numerics::Matrix3x2::identity(),
                    opacity: 1.0,
                    opacityBrush: std::mem::ManuallyDrop::new(None),
                    layerOptions: D2D1_LAYER_OPTIONS1_NONE,
                };
                self.ctx.PushLayer(&lp, None);

                let rad_a = angle_deg.to_radians();
                let (sin_a, cos_a) = rad_a.sin_cos();
                let rot = windows::Foundation::Numerics::Matrix3x2 {
                    M11: cos_a,
                    M12: sin_a,
                    M21: -sin_a,
                    M22: cos_a,
                    M31: cx - cx * cos_a + cy * sin_a,
                    M32: cy - cx * sin_a - cy * cos_a,
                };
                self.ctx.SetTransform(&rot);
                if let Some(b) = bmp {
                    self.draw_bitmap_hq(b, cx - rad, cy - rad, rad * 2.0, rad * 2.0, 0.92);
                } else {
                    self.fill_circle(cx, cy, rad, D2D1_COLOR_F { a: 0.55, ..accent });
                }
                self.ctx.SetTransform(&windows::Foundation::Numerics::Matrix3x2::identity());

                // Sweeping holographic rainbow sheen across the spinning CD surface
                let s_ang = (angle_deg * 1.15).to_radians();
                let (ss, cc) = s_ang.sin_cos();
                let stops = [
                    D2D1_GRADIENT_STOP { position: 0.0, color: rgba(255, 255, 255, 0.0) },
                    D2D1_GRADIENT_STOP { position: 0.34, color: rgba(64, 232, 255, 0.42) },
                    D2D1_GRADIENT_STOP { position: 0.50, color: rgba(255, 255, 255, 0.56) },
                    D2D1_GRADIENT_STOP { position: 0.66, color: rgba(224, 118, 255, 0.42) },
                    D2D1_GRADIENT_STOP { position: 1.0, color: rgba(255, 255, 255, 0.0) },
                ];
                if let Ok(coll) = self.ctx.CreateGradientStopCollection(
                    &stops,
                    D2D1_COLOR_SPACE_SRGB,
                    D2D1_COLOR_SPACE_SRGB,
                    D2D1_BUFFER_PRECISION_8BPC_UNORM,
                    D2D1_EXTEND_MODE_CLAMP,
                    D2D1_COLOR_INTERPOLATION_MODE_PREMULTIPLIED,
                ) {
                    let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
                        startPoint: D2D_POINT_2F { x: cx - cc * rad, y: cy - ss * rad },
                        endPoint: D2D_POINT_2F { x: cx + cc * rad, y: cy + ss * rad },
                    };
                    if let Ok(br) = self.ctx.CreateLinearGradientBrush(&props, None, &coll) {
                        let rect = D2D_RECT_F {
                            left: cx - rad,
                            top: cy - rad,
                            right: cx + rad,
                            bottom: cy + rad,
                        };
                        self.ctx.FillRectangle(&rect, &br);
                    }
                }

                self.ctx.PopLayer();
                let _ = std::mem::ManuallyDrop::into_inner(lp.geometricMask);
                let _ = std::mem::ManuallyDrop::into_inner(lp.opacityBrush);
            }

            // Clear plastic inner ring + center spindle hole
            self.stroke_circle(cx, cy, rad - 0.8, 1.0, rgba(255, 255, 255, 0.45));
            self.fill_circle(cx, cy, rad * 0.25, rgba(255, 255, 255, 0.22));
            self.stroke_circle(cx, cy, rad * 0.25, 0.9, rgba(255, 255, 255, 0.55));
            self.fill_circle(cx, cy, rad * 0.13, rgba(16, 20, 28, 0.92));
        }
    }

    /// `#3` Interactive cursor-tracking specular sheen highlight across a glass surface.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_cursor_specular_sheen(
        &self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        cursor_x: f32,
        cursor_y: f32,
        strength: f32,
        is_light: bool,
    ) {
        let s = strength.clamp(0.0, 1.0);
        if s <= 0.01 || w < 8.0 || h < 8.0 {
            return;
        }
        let lx = cursor_x.clamp(x - 40.0, x + w + 40.0);
        let ly = cursor_y.clamp(y - 30.0, y + h + 30.0);
        let alpha = if is_light { 0.24 * s } else { 0.14 * s };
        self.draw_ambient_glow(lx, ly, (w * 0.34).max(48.0), (h * 0.58).max(34.0), rgba(235, 246, 255, 1.0), alpha);
    }

    /// `#14` Sound Jelly smooth bezier audio visualizer.
    pub fn draw_sound_jelly_viz(
        &self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        bands: &[f32],
        accent: D2D1_COLOR_F,
    ) {
        if bands.len() < 2 || w < 6.0 || h < 6.0 {
            return;
        }
        let pts: Vec<(f32, f32)> = bands
            .iter()
            .enumerate()
            .map(|(i, &b)| {
                let px = x + (i as f32 / (bands.len() - 1) as f32) * w;
                let v = b.clamp(0.06, 1.0);
                (px, y + h - v * (h - 2.0) - 1.0)
            })
            .collect();
        self.draw_smooth_area_curve(&pts, y + h, 1.8, accent, 0.34);
    }

    /// `#14` Mirrored center-out symmetric waveform visualizer.
    pub fn draw_mirrored_wave_viz(
        &self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        bands: &[f32],
        accent: D2D1_COLOR_F,
    ) {
        if bands.is_empty() || w < 8.0 || h < 6.0 {
            return;
        }
        let n = bands.len();
        let step = w / n as f32;
        let bar_w = (step * 0.58).clamp(1.6, 5.0);
        let cy = y + h * 0.5;
        for (i, &raw) in bands.iter().enumerate() {
            let v = raw.clamp(0.08, 1.0);
            let half = (v * h * 0.46).max(1.5);
            let bx = x + i as f32 * step + (step - bar_w) * 0.5;
            let a = (0.55 + v * 0.45).min(1.0);
            self.fill_rounded_rect(
                bx,
                cy - half,
                bar_w,
                half * 2.0,
                bar_w * 0.5,
                D2D1_COLOR_F { a, ..accent },
            );
        }
    }

    /// `#14` Radial Halo circular spectrum wrapping around the Vinyl / CD / Cover art.
    pub fn draw_radial_halo_viz(
        &self,
        cx: f32,
        cy: f32,
        inner_r: f32,
        max_len: f32,
        bands: &[f32],
        accent: D2D1_COLOR_F,
    ) {
        let count = bands.len() * 2;
        if count == 0 {
            return;
        }
        for i in 0..count {
            let b = bands[i % bands.len()].clamp(0.08, 1.0);
            let ang = (i as f32 / count as f32) * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
            let (sn, cs) = ang.sin_cos();
            let len = 2.0 + b * max_len;
            self.draw_line(
                cx + cs * inner_r,
                cy + sn * inner_r,
                cx + cs * (inner_r + len),
                cy + sn * (inner_r + len),
                2.0,
                D2D1_COLOR_F { a: 0.50 + b * 0.50, ..accent },
            );
        }
    }

    /// `#14` Dual retro analog needle VU meter.
    pub fn draw_analog_vu_viz(
        &self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        bands: &[f32],
        accent: D2D1_COLOR_F,
        is_light: bool,
    ) {
        let half_w = (w - 6.0) * 0.5;
        let low: f32 = bands.iter().take(6).copied().sum::<f32>() / 6.0;
        let high: f32 = bands.iter().skip(6).copied().sum::<f32>() / (bands.len().saturating_sub(6).max(1) as f32);
        let bg = if is_light { rgba(15, 23, 42, 0.08) } else { rgba(255, 255, 255, 0.06) };
        let fg = if is_light { rgba(15, 23, 42, 0.72) } else { rgba(245, 248, 255, 0.85) };
        for (idx, (lbl, val)) in [("L", low), ("R", high)].iter().enumerate() {
            let mx = x + idx as f32 * (half_w + 6.0);
            self.fill_rounded_rect(mx, y, half_w, h, 7.0, bg);
            let px = mx + half_w * 0.5;
            let py = y + h - 4.0;
            let arc_r = (h * 0.78).min(half_w * 0.44);
            // Scale tick marks across [-52deg .. +52deg]
            for t in 0..=4 {
                let a = (-52.0f32 + t as f32 * 26.0 - 90.0).to_radians();
                let (sn, cs) = a.sin_cos();
                let tc = if t == 4 { rgba(255, 82, 92, 0.90) } else { fg };
                self.draw_line(
                    px + cs * (arc_r - 3.5),
                    py + sn * (arc_r - 3.5),
                    px + cs * arc_r,
                    py + sn * arc_r,
                    1.2,
                    tc,
                );
            }
            let ang = (-52.0 + val.clamp(0.0, 1.0) * 104.0 - 90.0).to_radians();
            let (sn, cs) = ang.sin_cos();
            self.draw_line(px, py, px + cs * (arc_r - 1.5), py + sn * (arc_r - 1.5), 1.8, accent);
            self.fill_circle(px, py, 2.5, fg);
            self.draw_text(lbl, mx + 5.0, y + 2.0, 14.0, 12.0, 8.2, FontWeight::Bold, TextAlign::Left, false, fg);
        }
    }

    /// `#15` Deterministic pseudo-waveform progress scrubber with live playhead animation & hover tooltip.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_waveform_scrubber(
        &self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        progress: f32,
        seed_key: &str,
        live_energy: f32,
        elapsed_secs: f32,
        animate: bool,
        accent: D2D1_COLOR_F,
        muted: D2D1_COLOR_F,
        hover_x: Option<f32>,
        hover_label: Option<&str>,
        pal: &Palette,
    ) {
        // Stable FNV-1a seed from track key so each track displays a distinct waveform profile
        let mut seed: u32 = 2166136261;
        for b in seed_key.bytes() {
            seed ^= b as u32;
            seed = seed.wrapping_mul(16777619);
        }
        if seed == 0 {
            seed = 0x5855_5245;
        }
        let n_bars = ((w / 5.2).floor() as usize).clamp(18, 68);
        let step = w / n_bars as f32;
        let bar_w = (step * 0.56).clamp(1.8, 3.2);
        let cy = y + h * 0.5;
        let prog = progress.clamp(0.0, 1.0);
        let played_x = x + w * prog;

        for i in 0..n_bars {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            let raw = ((seed & 0xFFFF) as f32) / 65535.0;
            let t = i as f32 / (n_bars.max(2) - 1) as f32;
            // Gentle song envelope: quieter intro/outro, fuller chorus middle
            let env = 0.42 + 0.58 * (t * std::f32::consts::PI).sin().powf(0.65);
            let mut amp = (0.20 + raw * 0.80) * env;
            let bx = x + i as f32 * step + (step - bar_w) * 0.5;
            if animate {
                let dist = ((bx - played_x) / w).abs();
                if dist < 0.14 {
                    let boost = (1.0 - dist / 0.14) * live_energy * 0.32;
                    amp = (amp + boost + (elapsed_secs * 9.0 + i as f32).sin() * live_energy * 0.08).clamp(0.16, 1.0);
                }
            }
            let bh = (amp * (h - 2.0)).max(3.0);
            let played = bx + bar_w * 0.5 <= played_x;
            let col = if played { accent } else { muted };
            self.fill_rounded_rect(bx, cy - bh * 0.5, bar_w, bh, bar_w * 0.5, col);
        }

        // Playhead hairline indicator
        self.fill_rounded_rect(played_x - 1.2, y + 1.0, 2.4, h - 2.0, 1.2, pal.text_primary);

        // Optional hover preview tooltip with exact target timestamp
        if let (Some(hx), Some(lbl)) = (hover_x, hover_label) {
            let clamped = hx.clamp(x + 20.0, x + w - 20.0);
            self.fill_rounded_rect(clamped - 21.0, y - 19.0, 42.0, 16.0, 5.0, pal.bg_bottom);
            self.stroke_rounded_rect(clamped - 21.0, y - 19.0, 42.0, 16.0, 5.0, 0.8, pal.border);
            self.draw_text(lbl, clamped - 20.0, y - 19.0, 40.0, 16.0, 9.2, FontWeight::SemiBold, TextAlign::Center, false, pal.text_primary);
        }
    }

    /// Renders active shockwave ripples (`#4`) and particle bursts (`#5`).
    pub fn draw_motion_fx(&self, fx: &MotionFxState) {
        for rp in &fx.ripples {
            let t = (rp.age / rp.max_age).clamp(0.0, 1.0);
            let ease = 1.0 - (1.0 - t) * (1.0 - t);
            let rad = rp.max_r * ease;
            let a = rp.color.a * (1.0 - t) * (1.0 - t);
            if a > 0.01 && rad > 1.0 {
                self.stroke_circle(
                    rp.x,
                    rp.y,
                    rad,
                    (2.4 * (1.0 - t * 0.65)).max(0.8),
                    D2D1_COLOR_F { a, ..rp.color },
                );
            }
        }
        for pt in &fx.particles {
            let t = (pt.age / pt.life).clamp(0.0, 1.0);
            let a = pt.color.a * (1.0 - t);
            if a > 0.02 {
                let sz = pt.size * (1.0 - t * 0.45);
                if pt.is_square {
                    self.fill_rounded_rect(pt.x - sz * 0.5, pt.y - sz * 0.5, sz, sz, 1.2, D2D1_COLOR_F { a, ..pt.color });
                } else {
                    self.fill_circle(pt.x, pt.y, sz * 0.55, D2D1_COLOR_F { a, ..pt.color });
                }
            }
        }
    }

    /// Draws a cleanly clipped moon phase disc (shadow never overflows outside the circular moon silhouette).
    #[allow(clippy::too_many_arguments)]
    pub fn draw_moon_phase(
        &self,
        cx: f32,
        cy: f32,
        rad: f32,
        phase_fraction: f32,
        illumination_pct: u8,
        lit_color: D2D1_COLOR_F,
        dark_color: D2D1_COLOR_F,
        rim_color: D2D1_COLOR_F,
    ) {
        unsafe {
            let ell = D2D1_ELLIPSE {
                point: D2D_POINT_2F { x: cx, y: cy },
                radiusX: rad,
                radiusY: rad,
            };
            let Ok(geo) = self.d2d_factory.CreateEllipseGeometry(&ell) else {
                return;
            };
            let layer_params = D2D1_LAYER_PARAMETERS1 {
                contentBounds: D2D_RECT_F {
                    left: cx - rad - 2.0,
                    top: cy - rad - 2.0,
                    right: cx + rad + 2.0,
                    bottom: cy + rad + 2.0,
                },
                geometricMask: std::mem::ManuallyDrop::new(Some(geo.cast().unwrap())),
                maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                maskTransform: windows::Foundation::Numerics::Matrix3x2::identity(),
                opacity: 1.0,
                opacityBrush: std::mem::ManuallyDrop::new(None),
                layerOptions: D2D1_LAYER_OPTIONS1_NONE,
            };
            self.ctx.PushLayer(&layer_params, None);
            self.fill_circle(cx, cy, rad, lit_color);
            if illumination_pct < 96 {
                // Shift dark umbra smoothly across the clipped lunar circle
                let shift = ((phase_fraction - 0.5) * rad * 2.15).clamp(-rad * 1.9, rad * 1.9);
                self.fill_circle(cx + shift, cy, rad * 0.98, dark_color);
            }
            self.ctx.PopLayer();
            let _ = std::mem::ManuallyDrop::into_inner(layer_params.geometricMask);
            let _ = std::mem::ManuallyDrop::into_inner(layer_params.opacityBrush);
            self.stroke_circle(cx, cy, rad, 1.0, rim_color);
        }
    }

    pub fn fill_rounded_rect(&self, x: f32, y: f32, w: f32, h: f32, r: f32, color: D2D1_COLOR_F) {
        unsafe {
            if let Some(brush) = self.solid_brush(color) {
                let rr = D2D1_ROUNDED_RECT {
                    rect: D2D_RECT_F { left: x, top: y, right: x + w, bottom: y + h },
                    radiusX: r,
                    radiusY: r,
                };
                self.ctx.FillRoundedRectangle(&rr, &brush);
            }
        }
    }

    pub fn stroke_rounded_rect(
        &self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        r: f32,
        stroke: f32,
        color: D2D1_COLOR_F,
    ) {
        unsafe {
            if let Some(brush) = self.solid_brush(color) {
                let sx = self.snap(x) + 0.5 / (self.dpi / 96.0).max(1.0);
                let sy = self.snap(y) + 0.5 / (self.dpi / 96.0).max(1.0);
                let rr = D2D1_ROUNDED_RECT {
                    rect: D2D_RECT_F { left: sx, top: sy, right: sx + w - 1.0, bottom: sy + h - 1.0 },
                    radiusX: r,
                    radiusY: r,
                };
                self.ctx.DrawRoundedRectangle(&rr, &brush, stroke, None);
            }
        }
    }

    pub fn fill_circle(&self, cx: f32, cy: f32, r: f32, color: D2D1_COLOR_F) {
        unsafe {
            if let Some(brush) = self.solid_brush(color) {
                let ell = D2D1_ELLIPSE {
                    point: D2D_POINT_2F { x: cx, y: cy },
                    radiusX: r,
                    radiusY: r,
                };
                self.ctx.FillEllipse(&ell, &brush);
            }
        }
    }

    pub fn stroke_circle(&self, cx: f32, cy: f32, r: f32, stroke: f32, color: D2D1_COLOR_F) {
        unsafe {
            if let Some(brush) = self.solid_brush(color) {
                let ell = D2D1_ELLIPSE {
                    point: D2D_POINT_2F { x: cx, y: cy },
                    radiusX: r,
                    radiusY: r,
                };
                self.ctx.DrawEllipse(&ell, &brush, stroke, None);
            }
        }
    }

    pub fn draw_line(&self, x0: f32, y0: f32, x1: f32, y1: f32, stroke: f32, color: D2D1_COLOR_F) {
        unsafe {
            if let Some(brush) = self.solid_brush(color) {
                self.ctx.DrawLine(
                    D2D_POINT_2F { x: x0, y: y0 },
                    D2D_POINT_2F { x: x1, y: y1 },
                    &brush,
                    stroke,
                    None,
                );
            }
        }
    }

    pub fn draw_progress_ring(
        &self,
        cx: f32,
        cy: f32,
        r: f32,
        stroke: f32,
        progress: f32,
        track_color: D2D1_COLOR_F,
        fill_color: D2D1_COLOR_F,
    ) {
        self.stroke_circle(cx, cy, r, stroke, track_color);
        let p = progress.clamp(0.0, 1.0);
        if p <= 0.005 {
            return;
        }
        if p >= 0.995 {
            self.stroke_circle(cx, cy, r, stroke, fill_color);
            return;
        }
        unsafe {
            let start_angle = -std::f32::consts::FRAC_PI_2;
            let end_angle = start_angle + p * std::f32::consts::TAU;
            let sx = cx + r * start_angle.cos();
            let sy = cy + r * start_angle.sin();
            let ex = cx + r * end_angle.cos();
            let ey = cy + r * end_angle.sin();

            let Ok(geo) = self.d2d_factory.CreatePathGeometry() else {
                return;
            };
            let Ok(sink) = geo.Open() else {
                return;
            };
            sink.BeginFigure(D2D_POINT_2F { x: sx, y: sy }, D2D1_FIGURE_BEGIN_HOLLOW);
            sink.AddArc(&D2D1_ARC_SEGMENT {
                point: D2D_POINT_2F { x: ex, y: ey },
                size: D2D_SIZE_F { width: r, height: r },
                rotationAngle: 0.0,
                sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
                arcSize: if p > 0.5 {
                    D2D1_ARC_SIZE_LARGE
                } else {
                    D2D1_ARC_SIZE_SMALL
                },
            });
            sink.EndFigure(D2D1_FIGURE_END_OPEN);
            let _ = sink.Close();

            let style_props = D2D1_STROKE_STYLE_PROPERTIES {
                startCap: D2D1_CAP_STYLE_ROUND,
                endCap: D2D1_CAP_STYLE_ROUND,
                ..Default::default()
            };
            let stroke_style =
                ID2D1Factory::CreateStrokeStyle(&self.d2d_factory, &style_props, None).ok();
            if let Some(brush) = self.solid_brush(fill_color) {
                self.ctx
                    .DrawGeometry(&geo, &brush, stroke, stroke_style.as_ref());
            }
        }
    }

    pub fn draw_text(
        &self,
        text: &str,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        size: f32,
        weight: FontWeight,
        align: TextAlign,
        wrap: bool,
        color: D2D1_COLOR_F,
    ) {
        if text.is_empty() || w <= 1.0 || h <= 1.0 {
            return;
        }
        unsafe {
            let font_name: Vec<u16> = if size >= 18.0 {
                "Segoe UI Variable Display\0".encode_utf16().collect()
            } else {
                "Segoe UI Variable Text\0".encode_utf16().collect()
            };
            let locale: Vec<u16> = "en-us\0".encode_utf16().collect();
            let dw_weight: DWRITE_FONT_WEIGHT = match weight {
                FontWeight::Regular => DWRITE_FONT_WEIGHT_NORMAL,
                FontWeight::Medium => DWRITE_FONT_WEIGHT_MEDIUM,
                FontWeight::SemiBold => DWRITE_FONT_WEIGHT_SEMI_BOLD,
                FontWeight::Bold => DWRITE_FONT_WEIGHT_BOLD,
            };
            let Ok(fmt): Result<IDWriteTextFormat, _> = self.dwrite_factory.CreateTextFormat(
                PCWSTR(font_name.as_ptr()),
                None,
                dw_weight,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                size,
                PCWSTR(locale.as_ptr()),
            ) else {
                return;
            };
            let dw_align: DWRITE_TEXT_ALIGNMENT = match align {
                TextAlign::Left => DWRITE_TEXT_ALIGNMENT_LEADING,
                TextAlign::Center => DWRITE_TEXT_ALIGNMENT_CENTER,
                TextAlign::Right => DWRITE_TEXT_ALIGNMENT_TRAILING,
            };
            let _ = fmt.SetTextAlignment(dw_align);
            let _ = fmt.SetParagraphAlignment(if wrap {
                DWRITE_PARAGRAPH_ALIGNMENT_NEAR
            } else {
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER
            });
            let _ = fmt.SetWordWrapping(if wrap {
                DWRITE_WORD_WRAPPING_WRAP
            } else {
                DWRITE_WORD_WRAPPING_NO_WRAP
            });
            if !wrap {
                if let Ok(ellipsis) = self.dwrite_factory.CreateEllipsisTrimmingSign(&fmt) {
                    let trimming = DWRITE_TRIMMING {
                        granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER,
                        delimiter: 0,
                        delimiterCount: 0,
                    };
                    let _ = fmt.SetTrimming(&trimming, &ellipsis);
                }
            }
            let wide: Vec<u16> = text.encode_utf16().collect();
            let sx = self.snap(x);
            let sy = self.snap(y);
            let rect = D2D_RECT_F {
                left: sx,
                top: sy,
                right: sx + w,
                bottom: sy + h,
            };
            if let Some(brush) = self.solid_brush(color) {
                self.ctx.DrawText(
                    &wide,
                    &fmt,
                    &rect,
                    &brush,
                    D2D1_DRAW_TEXT_OPTIONS_CLIP,
                    DWRITE_MEASURING_MODE_NATURAL,
                );
            }
        }
    }

    /// Renders a sleek editorial geometric clock (`Bahnschrift`) with bold hours, a gently breathing
    /// accent-tinted colon, and sleek lighter minutes so the Notch timepiece feels sculpted, never stiff.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_styled_clock(
        &self,
        hhmm: &str,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        size: f32,
        elapsed_secs: f32,
        hour_color: D2D1_COLOR_F,
        min_color: D2D1_COLOR_F,
        colon_accent: D2D1_COLOR_F,
    ) {
        let Some((hh, mm)) = hhmm.split_once(':') else {
            self.draw_text(hhmm, x, y, w, h, size, FontWeight::SemiBold, TextAlign::Right, false, hour_color);
            return;
        };
        unsafe {
            let font_name: Vec<u16> = "Bahnschrift\0".encode_utf16().collect();
            let locale: Vec<u16> = "en-us\0".encode_utf16().collect();
            let Ok(fmt_h) = self.dwrite_factory.CreateTextFormat(
                PCWSTR(font_name.as_ptr()),
                None,
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_SEMI_CONDENSED,
                size,
                PCWSTR(locale.as_ptr()),
            ) else {
                return;
            };
            let Ok(fmt_m) = self.dwrite_factory.CreateTextFormat(
                PCWSTR(font_name.as_ptr()),
                None,
                DWRITE_FONT_WEIGHT_LIGHT,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_SEMI_CONDENSED,
                size,
                PCWSTR(locale.as_ptr()),
            ) else {
                return;
            };
            for fmt in [&fmt_h, &fmt_m] {
                let _ = fmt.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
                let _ = fmt.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
            }
            let _ = fmt_h.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_TRAILING);
            let _ = fmt_m.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_LEADING);

            let colon_w = (size * 0.34).clamp(4.0, 6.5);
            let min_w = (size * 1.18).clamp(14.0, 22.0);
            let right_x = self.snap(x + w);
            let mm_x = right_x - min_w;
            let col_x = mm_x - colon_w;
            let hh_w = (col_x - x).max(14.0);
            let sy = self.snap(y + 0.5);

            // Hours (Bold geometric)
            if let Some(br_h) = self.solid_brush(hour_color) {
                let wh: Vec<u16> = hh.encode_utf16().collect();
                let rc = D2D_RECT_F { left: self.snap(x), top: sy, right: col_x, bottom: sy + h };
                self.ctx.DrawText(&wh, &fmt_h, &rc, &br_h, D2D1_DRAW_TEXT_OPTIONS_NONE, DWRITE_MEASURING_MODE_NATURAL);
            }

            // Gently breathing accent-tinted double-dot colon
            let pulse = 0.48 + 0.52 * ((elapsed_secs * 2.6).sin() * 0.5 + 0.5);
            let c_col = D2D1_COLOR_F { a: (colon_accent.a * pulse).clamp(0.32, 0.98), ..colon_accent };
            let cx = col_x + colon_w * 0.5;
            let cy = sy + h * 0.5;
            let dot_r = (size * 0.088).clamp(1.0, 1.45);
            let dot_dy = size * 0.19;
            self.fill_circle(cx, cy - dot_dy, dot_r, c_col);
            self.fill_circle(cx, cy + dot_dy, dot_r, c_col);

            // Minutes (Sleek light geometric)
            if let Some(br_m) = self.solid_brush(min_color) {
                let wm: Vec<u16> = mm.encode_utf16().collect();
                let rc = D2D_RECT_F { left: mm_x, top: sy, right: right_x + 2.0, bottom: sy + h };
                self.ctx.DrawText(&wm, &fmt_m, &rc, &br_m, D2D1_DRAW_TEXT_OPTIONS_NONE, DWRITE_MEASURING_MODE_NATURAL);
            }
            let _ = hh_w;
        }
    }

    /// Spotify / Apple Music style progressive word-by-word karaoke sweep using native DirectWrite TextLayout!
    /// Words before the singing frontier shine in `sung_color`, the currently sung word illuminates smoothly
    /// toward `glow_color`, and upcoming words in the same line wait softly in `unsung_color`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_karaoke_text(
        &self,
        text: &str,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        size: f32,
        weight: FontWeight,
        align: TextAlign,
        wrap: bool,
        progress: f32,
        sung_color: D2D1_COLOR_F,
        glow_color: D2D1_COLOR_F,
        unsung_color: D2D1_COLOR_F,
    ) {
        if text.is_empty() || w <= 1.0 || h <= 1.0 {
            return;
        }
        unsafe {
            let font_name: Vec<u16> = if size >= 18.0 {
                "Segoe UI Variable Display\0".encode_utf16().collect()
            } else {
                "Segoe UI Variable Text\0".encode_utf16().collect()
            };
            let locale: Vec<u16> = "en-us\0".encode_utf16().collect();
            let dw_weight: DWRITE_FONT_WEIGHT = match weight {
                FontWeight::Regular => DWRITE_FONT_WEIGHT_NORMAL,
                FontWeight::Medium => DWRITE_FONT_WEIGHT_MEDIUM,
                FontWeight::SemiBold => DWRITE_FONT_WEIGHT_SEMI_BOLD,
                FontWeight::Bold => DWRITE_FONT_WEIGHT_BOLD,
            };
            let Ok(fmt): Result<IDWriteTextFormat, _> = self.dwrite_factory.CreateTextFormat(
                PCWSTR(font_name.as_ptr()),
                None,
                dw_weight,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                size,
                PCWSTR(locale.as_ptr()),
            ) else {
                return;
            };
            let dw_align: DWRITE_TEXT_ALIGNMENT = match align {
                TextAlign::Left => DWRITE_TEXT_ALIGNMENT_LEADING,
                TextAlign::Center => DWRITE_TEXT_ALIGNMENT_CENTER,
                TextAlign::Right => DWRITE_TEXT_ALIGNMENT_TRAILING,
            };
            let _ = fmt.SetTextAlignment(dw_align);
            let _ = fmt.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
            let _ = fmt.SetWordWrapping(if wrap {
                DWRITE_WORD_WRAPPING_WRAP
            } else {
                DWRITE_WORD_WRAPPING_NO_WRAP
            });

            let wide: Vec<u16> = text.encode_utf16().collect();
            let layout_w = if wrap { w } else { 4096.0 };
            let Ok(layout) = self.dwrite_factory.CreateTextLayout(&wide, &fmt, layout_w, h) else {
                return;
            };

            // Synced karaoke marquee: if a single-line lyric overflows `w`, glide smoothly with `progress`
            // so the currently sung word is ALWAYS in view and long lyrics NEVER get clipped with `...`!
            let mut scroll_x = 0.0f32;
            if !wrap {
                let mut metrics = DWRITE_TEXT_METRICS::default();
                if layout.GetMetrics(&mut metrics).is_ok() {
                    let overflow = (metrics.widthIncludingTrailingWhitespace - w + 6.0).max(0.0);
                    if overflow > 1.0 {
                        let pan_t = ((progress - 0.18) / 0.68).clamp(0.0, 1.0);
                        let smooth = pan_t * pan_t * (3.0 - 2.0 * pan_t);
                        scroll_x = overflow * smooth;
                    }
                }
            }

            let Some(unsung_br) = self.solid_brush(unsung_color) else { return };
            let Some(sung_br) = self.solid_brush(sung_color) else { return };

            // Compute UTF-16 word spans so words light up organically one-by-one weighted by length
            let mut words: Vec<(u32, u32)> = Vec::new();
            let mut i = 0usize;
            while i < wide.len() {
                while i < wide.len() && wide[i] == b' ' as u16 {
                    i += 1;
                }
                let start = i;
                while i < wide.len() && wide[i] != b' ' as u16 {
                    i += 1;
                }
                if i > start {
                    words.push((start as u32, (i - start) as u32));
                }
            }

            let total_weight: f32 = words.iter().map(|&(_, len)| (len as f32).max(2.0)).sum::<f32>().max(1.0);
            let p = progress.clamp(0.0, 1.0);
            let mut acc = 0.0f32;
            for (start, len) in words {
                let w_weight = (len as f32).max(2.0);
                let w_start = acc / total_weight;
                let w_end = (acc + w_weight) / total_weight;
                acc += w_weight;

                let range = DWRITE_TEXT_RANGE {
                    startPosition: start,
                    length: len,
                };
                if p >= w_end {
                    if let Ok(unk) = sung_br.cast::<IUnknown>() {
                        let _ = layout.SetDrawingEffect(&unk, range);
                    }
                } else if p > w_start {
                    let local_t = ((p - w_start) / (w_end - w_start).max(0.001)).clamp(0.0, 1.0);
                    let ease = 1.0 - (1.0 - local_t) * (1.0 - local_t);
                    let peak = (local_t * std::f32::consts::PI).sin() * 0.35;
                    let col = D2D1_COLOR_F {
                        r: (unsung_color.r + (sung_color.r - unsung_color.r) * ease + (glow_color.r - sung_color.r) * peak).clamp(0.0, 1.0),
                        g: (unsung_color.g + (sung_color.g - unsung_color.g) * ease + (glow_color.g - sung_color.g) * peak).clamp(0.0, 1.0),
                        b: (unsung_color.b + (sung_color.b - unsung_color.b) * ease + (glow_color.b - sung_color.b) * peak).clamp(0.0, 1.0),
                        a: (unsung_color.a + (sung_color.a - unsung_color.a) * ease).clamp(0.0, 1.0),
                    };
                    if let Some(br) = self.solid_brush(col) {
                        if let Ok(unk) = br.cast::<IUnknown>() {
                            let _ = layout.SetDrawingEffect(&unk, range);
                        }
                    }
                }
            }

            let sx = self.snap(x);
            let sy = self.snap(y);
            if !wrap {
                self.push_clip(sx, sy, w, h);
                self.ctx.DrawTextLayout(
                    D2D_POINT_2F { x: sx - scroll_x, y: sy },
                    &layout,
                    &unsung_br,
                    D2D1_DRAW_TEXT_OPTIONS_CLIP,
                );
                self.pop_clip();
            } else {
                self.ctx.DrawTextLayout(
                    D2D_POINT_2F { x: sx, y: sy },
                    &layout,
                    &unsung_br,
                    D2D1_DRAW_TEXT_OPTIONS_CLIP,
                );
            }
        }
    }

    pub fn push_clip(&self, x: f32, y: f32, w: f32, h: f32) {
        unsafe {
            self.ctx.PushAxisAlignedClip(
                &D2D_RECT_F {
                    left: x,
                    top: y,
                    right: x + w,
                    bottom: y + h,
                },
                D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
            );
        }
    }

    pub fn pop_clip(&self) {
        unsafe {
            self.ctx.PopAxisAlignedClip();
        }
    }

    pub fn create_bitmap_from_pbgra(&self, width: u32, height: u32, pbgra: &[u8]) -> Option<ID2D1Bitmap1> {
        if width == 0 || height == 0 || pbgra.len() < (width * height * 4) as usize {
            return None;
        }
        unsafe {
            let props = D2D1_BITMAP_PROPERTIES1 {
                pixelFormat: D2D1_PIXEL_FORMAT {
                    format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                },
                dpiX: 96.0,
                dpiY: 96.0,
                bitmapOptions: Default::default(),
                colorContext: std::mem::ManuallyDrop::new(None),
            };
            self.ctx
                .CreateBitmap(
                    D2D_SIZE_U { width, height },
                    Some(pbgra.as_ptr() as *const _),
                    width * 4,
                    &props,
                )
                .ok()
        }
    }

    /// High-quality bicubic GPU bitmap draw — zero pixelation when scaling HD Dock icons & album covers!
    pub fn draw_bitmap_hq(&self, bmp: &ID2D1Bitmap1, x: f32, y: f32, w: f32, h: f32, opacity: f32) {
        unsafe {
            let dest = D2D_RECT_F {
                left: x,
                top: y,
                right: x + w,
                bottom: y + h,
            };
            self.ctx.DrawBitmap(
                bmp,
                Some(&dest),
                opacity,
                D2D1_INTERPOLATION_MODE_HIGH_QUALITY_CUBIC,
                None,
                None,
            );
        }
    }

    /// Draws a bitmap clipped smoothly to a rounded rectangle (crisp album art!).
    pub fn draw_bitmap_rounded(&self, bmp: &ID2D1Bitmap1, x: f32, y: f32, w: f32, h: f32, r: f32) {
        unsafe {
            let rr = D2D1_ROUNDED_RECT {
                rect: D2D_RECT_F { left: x, top: y, right: x + w, bottom: y + h },
                radiusX: r,
                radiusY: r,
            };
            let Ok(geo) = self.d2d_factory.CreateRoundedRectangleGeometry(&rr) else {
                self.draw_bitmap_hq(bmp, x, y, w, h, 1.0);
                return;
            };
            let layer_params = D2D1_LAYER_PARAMETERS1 {
                contentBounds: rr.rect,
                geometricMask: std::mem::ManuallyDrop::new(Some(geo.cast().unwrap())),
                maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                maskTransform: windows::Foundation::Numerics::Matrix3x2::identity(),
                opacity: 1.0,
                opacityBrush: std::mem::ManuallyDrop::new(None),
                layerOptions: D2D1_LAYER_OPTIONS1_NONE,
            };
            self.ctx.PushLayer(&layer_params, None);
            self.draw_bitmap_hq(bmp, x, y, w, h, 1.0);
            self.ctx.PopLayer();
            let _ = std::mem::ManuallyDrop::into_inner(layer_params.geometricMask);
            let _ = std::mem::ManuallyDrop::into_inner(layer_params.opacityBrush);
        }
    }
    /// Debug-only GPU readback of the current swapchain backbuffer (composited over optional wallpaper) for visual QA.
    #[cfg(debug_assertions)]
    pub fn readback_pbgra(&self) -> Option<(u32, u32, Vec<u8>)> {
        use windows::Win32::Graphics::Direct3D11::{
            ID3D11Texture2D, D3D11_CPU_ACCESS_READ, D3D11_MAP_READ, D3D11_MAPPED_SUBRESOURCE,
            D3D11_TEXTURE2D_DESC, D3D11_USAGE_STAGING,
        };
        unsafe {
            let back: ID3D11Texture2D = self.swapchain.GetBuffer(0).ok()?;
            let mut desc = D3D11_TEXTURE2D_DESC::default();
            back.GetDesc(&mut desc);
            let staging_desc = D3D11_TEXTURE2D_DESC {
                Usage: D3D11_USAGE_STAGING,
                BindFlags: 0,
                CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
                MiscFlags: 0,
                ..desc
            };
            let mut staging = None;
            self.d3d_device.CreateTexture2D(&staging_desc, None, Some(&mut staging)).ok()?;
            let staging = staging?;
            let ctx = self.d3d_device.GetImmediateContext().ok()?;
            ctx.CopyResource(&staging, &back);
            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            ctx.Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped)).ok()?;
            let w = desc.Width;
            let h = desc.Height;
            let mut out = vec![0u8; (w * h * 4) as usize];
            let src_ptr = mapped.pData as *const u8;
            let row_bytes = (w * 4) as usize;
            for y in 0..(h as usize) {
                let s = std::slice::from_raw_parts(src_ptr.add(y * mapped.RowPitch as usize), row_bytes);
                out[y * row_bytes..(y + 1) * row_bytes].copy_from_slice(s);
            }
            ctx.Unmap(&staging, 0);
            Some((w, h, out))
        }
    }
}

#[inline]
fn right_minus_left_ok(left: f32, right: f32) -> bool {
    right > left + 2.0
}

/// Decodes arbitrary PNG/JPEG/BMP bytes into premultiplied BGRA via Windows WIC.
pub fn decode_image_to_pbgra(bytes: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
    if bytes.is_empty() {
        return None;
    }
    unsafe {
        let factory: IWICImagingFactory =
            CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).ok()?;
        let stream = factory.CreateStream().ok()?;
        stream.InitializeFromMemory(bytes).ok()?;
        let decoder = factory
            .CreateDecoderFromStream(&stream, std::ptr::null(), WICDecodeMetadataCacheOnDemand)
            .ok()?;
        let frame = decoder.GetFrame(0).ok()?;
        let mut w = 0u32;
        let mut h = 0u32;
        frame.GetSize(&mut w, &mut h).ok()?;
        if w == 0 || h == 0 || w > 8192 || h > 8192 {
            return None;
        }
        let converter = factory.CreateFormatConverter().ok()?;
        converter
            .Initialize(
                &frame,
                &GUID_WICPixelFormat32bppPBGRA,
                WICBitmapDitherTypeNone,
                None,
                0.0,
                WICBitmapPaletteTypeCustom,
            )
            .ok()?;
        let stride = w * 4;
        let mut out = vec![0u8; (stride * h) as usize];
        converter.CopyPixels(std::ptr::null(), stride, &mut out).ok()?;
        Some((w, h, out))
    }
}

/// Saves a BGRA32/PBGRA32 pixel buffer directly to PNG using Windows WIC.
pub fn save_bgra_to_png(path: &Path, width: u32, height: u32, bgra: &[u8]) -> Result<(), String> {
    if width == 0 || height == 0 || bgra.len() < (width * height * 4) as usize {
        return Err("Invalid BGRA buffer".into());
    }
    unsafe {
        let factory: IWICImagingFactory =
            CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)
                .map_err(|e| format!("WIC factory failed: {e}"))?;
        let stream = factory
            .CreateStream()
            .map_err(|e| format!("CreateStream failed: {e}"))?;
        let wpath: Vec<u16> = path.to_string_lossy().encode_utf16().chain(std::iter::once(0)).collect();
        stream
            .InitializeFromFilename(PCWSTR(wpath.as_ptr()), GENERIC_WRITE.0)
            .map_err(|e| format!("InitializeFromFilename failed: {e}"))?;
        let encoder = factory
            .CreateEncoder(&GUID_ContainerFormatPng, std::ptr::null())
            .map_err(|e| format!("CreateEncoder failed: {e}"))?;
        encoder
            .Initialize(&stream, windows::Win32::Graphics::Imaging::WICBitmapEncoderNoCache)
            .map_err(|e| format!("Encoder init failed: {e}"))?;
        let mut frame = None;
        encoder
            .CreateNewFrame(&mut frame, std::ptr::null_mut())
            .map_err(|e| format!("CreateNewFrame failed: {e}"))?;
        let frame = frame.ok_or("Missing WIC frame")?;
        frame
            .Initialize(None)
            .map_err(|e| format!("Frame init failed: {e}"))?;
        frame
            .SetSize(width, height)
            .map_err(|e| format!("Frame SetSize failed: {e}"))?;
        let mut fmt = GUID_WICPixelFormat32bppPBGRA;
        frame
            .SetPixelFormat(&mut fmt)
            .map_err(|e| format!("SetPixelFormat failed: {e}"))?;
        frame
            .WritePixels(height, width * 4, bgra)
            .map_err(|e| format!("WritePixels failed: {e}"))?;
        frame.Commit().map_err(|e| format!("Frame Commit failed: {e}"))?;
        encoder.Commit().map_err(|e| format!("Encoder Commit failed: {e}"))?;
        Ok(())
    }
}

/// Converts & compresses an image file (PNG/JPG/BMP/WebP) to compressed JPEG or lossless PNG via Windows WIC.
pub fn convert_image_file(src_path: &str, to_jpeg: bool) -> Result<String, String> {
    let com_ok = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).is_ok() };
    let res = (|| -> Result<String, String> {
        let bytes = std::fs::read(src_path).map_err(|e| format!("Read failed: {e}"))?;
        let (w, h, pbgra) = decode_image_to_pbgra(&bytes).ok_or("Unsupported image format")?;
        let src = Path::new(src_path);
        let stem = src.file_stem().and_then(|s| s.to_str()).unwrap_or("image");
        let parent = src.parent().unwrap_or_else(|| Path::new("."));
        let ext = if to_jpeg { "jpg" } else { "png" };
        let dst = parent.join(format!("{stem}_xure.{ext}"));

        if !to_jpeg {
            save_bgra_to_png(&dst, w, h, &pbgra)?;
            return Ok(dst.to_string_lossy().into_owned());
        }

        // Encode compressed JPEG (24bppBGR, opaque) via WIC
        let mut bgr = vec![0u8; (w * h * 3) as usize];
        for (i, px) in pbgra.chunks_exact(4).enumerate() {
            bgr[i * 3] = px[0];
            bgr[i * 3 + 1] = px[1];
            bgr[i * 3 + 2] = px[2];
        }
        unsafe {
            let factory: IWICImagingFactory =
                CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)
                    .map_err(|e| format!("WIC factory: {e}"))?;
            let stream = factory.CreateStream().map_err(|e| format!("Stream: {e}"))?;
            let wpath: Vec<u16> = dst.to_string_lossy().encode_utf16().chain(std::iter::once(0)).collect();
            stream
                .InitializeFromFilename(PCWSTR(wpath.as_ptr()), GENERIC_WRITE.0)
                .map_err(|e| format!("Open dst: {e}"))?;
            let encoder = factory
                .CreateEncoder(&windows::Win32::Graphics::Imaging::GUID_ContainerFormatJpeg, std::ptr::null())
                .map_err(|e| format!("JPEG encoder: {e}"))?;
            encoder
                .Initialize(&stream, windows::Win32::Graphics::Imaging::WICBitmapEncoderNoCache)
                .map_err(|e| format!("Init: {e}"))?;
            let mut frame = None;
            encoder
                .CreateNewFrame(&mut frame, std::ptr::null_mut())
                .map_err(|e| format!("Frame: {e}"))?;
            let frame = frame.ok_or("Missing frame")?;
            frame.Initialize(None).map_err(|e| format!("Frame init: {e}"))?;
            frame.SetSize(w, h).map_err(|e| format!("Size: {e}"))?;
            let mut fmt = windows::Win32::Graphics::Imaging::GUID_WICPixelFormat24bppBGR;
            frame.SetPixelFormat(&mut fmt).map_err(|e| format!("Fmt: {e}"))?;
            frame.WritePixels(h, w * 3, &bgr).map_err(|e| format!("Write: {e}"))?;
            frame.Commit().map_err(|e| format!("Commit frame: {e}"))?;
            encoder.Commit().map_err(|e| format!("Commit enc: {e}"))?;
        }
        Ok(dst.to_string_lossy().into_owned())
    })();
    if com_ok {
        unsafe { CoUninitialize() };
    }
    res
}

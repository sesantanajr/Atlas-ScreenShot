//! Graphics device: Direct3D 11 (hardware, with the WARP software renderer as fallback for RDP/VDI) + Direct2D.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use windows::Win32::Foundation::{HMODULE, HWND};
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::Direct3D::*;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::DirectWrite::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::Graphics::Imaging::*;
use windows::Win32::System::Com::*;
use windows::core::{Interface, PCWSTR, Result};

use crate::geom::Size;
use crate::icons::IconCache;
use crate::text::TextEngine;

/// 32-bit premultiplied BGRA pixels, top-down, without padding between rows.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Pixels {
    pub w: u32,
    pub h: u32,
    pub data: Vec<u8>,
}

impl Pixels {
    pub fn new(w: u32, h: u32) -> Pixels {
        Pixels { w, h, data: vec![0; w as usize * h as usize * 4] }
    }

    pub fn stride(&self) -> usize {
        self.w as usize * 4
    }

    /// Color at a position, as straight RGBA bytes.
    pub fn get(&self, x: u32, y: u32) -> Option<[u8; 4]> {
        if x >= self.w || y >= self.h {
            return None;
        }
        let i = y as usize * self.stride() + x as usize * 4;
        let (b, g, r, a) = (self.data[i], self.data[i + 1], self.data[i + 2], self.data[i + 3]);
        let un = |c: u8| if a == 0 { 0 } else { ((c as u32 * 255 + a as u32 / 2) / a as u32).min(255) as u8 };
        Some([un(r), un(g), un(b), a])
    }

    /// Copy of a region, clamped to the image.
    pub fn crop(&self, x: i32, y: i32, w: i32, h: i32) -> Pixels {
        let x0 = x.clamp(0, self.w as i32) as usize;
        let y0 = y.clamp(0, self.h as i32) as usize;
        let x1 = (x.saturating_add(w)).clamp(x0 as i32, self.w as i32) as usize;
        let y1 = (y.saturating_add(h)).clamp(y0 as i32, self.h as i32) as usize;
        let mut data = Vec::with_capacity((x1 - x0) * (y1 - y0) * 4);
        for row in y0..y1 {
            let s = row * self.stride();
            data.extend_from_slice(&self.data[s + x0 * 4..s + x1 * 4]);
        }
        Pixels { w: (x1 - x0) as u32, h: (y1 - y0) as u32, data }
    }

    /// True when every pixel is fully opaque.
    pub fn is_opaque(&self) -> bool {
        self.data.as_chunks::<4>().0.iter().all(|p| p[3] == 255)
    }
}

static NEXT_IMAGE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

/// Shared image. The GPU copy is created on first use by each painter.
#[derive(Clone)]
pub struct Image(pub(crate) std::sync::Arc<ImageInner>);

pub(crate) struct ImageInner {
    pub id: u64,
    pub px: Pixels,
}

impl Image {
    pub fn new(px: Pixels) -> Image {
        let id = NEXT_IMAGE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        Image(std::sync::Arc::new(ImageInner { id, px }))
    }

    pub fn px(&self) -> &Pixels {
        &self.0.px
    }

    pub fn id(&self) -> u64 {
        self.0.id
    }

    pub fn size(&self) -> Size {
        Size { w: self.0.px.w as f32, h: self.0.px.h as f32 }
    }
}

impl std::fmt::Debug for Image {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Image#{}({}x{})", self.0.id, self.0.px.w, self.0.px.h)
    }
}

impl PartialEq for Image {
    fn eq(&self, o: &Image) -> bool {
        self.0.id == o.0.id
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Driver {
    /// GPU when there is one, software otherwise.
    Auto,
    /// Always software: same pixels on every computer, used by tests and by the documentation screenshots.
    Software,
}

/// Device and factories shared by every window of the process.
pub struct Gfx {
    pub d3d: ID3D11Device,
    pub d2d: ID2D1Device,
    pub d2d_factory: ID2D1Factory1,
    pub dwrite: IDWriteFactory,
    pub software: bool,
    pub text: RefCell<TextEngine>,
    pub(crate) icons: RefCell<IconCache>,
    pub(crate) round_stroke: ID2D1StrokeStyle1,
    pub(crate) flat_stroke: ID2D1StrokeStyle1,
    lost: Cell<bool>,
}

impl Gfx {
    pub fn new(driver: Driver) -> Result<Rc<Gfx>> {
        let kinds: &[D3D_DRIVER_TYPE] = match driver {
            Driver::Auto => &[D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP],
            Driver::Software => &[D3D_DRIVER_TYPE_WARP],
        };
        let mut last = None;
        for &kind in kinds {
            match Self::with_driver(kind) {
                Ok(g) => return Ok(Rc::new(g)),
                Err(e) => last = Some(e),
            }
        }
        Err(last.unwrap())
    }

    fn with_driver(kind: D3D_DRIVER_TYPE) -> Result<Gfx> {
        unsafe {
            let mut d3d = None;
            let levels = [
                D3D_FEATURE_LEVEL_11_1,
                D3D_FEATURE_LEVEL_11_0,
                D3D_FEATURE_LEVEL_10_1,
                D3D_FEATURE_LEVEL_10_0,
                D3D_FEATURE_LEVEL_9_3,
            ];
            D3D11CreateDevice(
                None,
                kind,
                HMODULE::default(),
                D3D11_CREATE_DEVICE_BGRA_SUPPORT | D3D11_CREATE_DEVICE_PREVENT_INTERNAL_THREADING_OPTIMIZATIONS,
                Some(&levels),
                D3D11_SDK_VERSION,
                Some(&mut d3d),
                None,
                None,
            )?;
            let d3d: ID3D11Device = d3d.unwrap();
            let dxgi: IDXGIDevice = d3d.cast()?;
            let d2d_factory: ID2D1Factory1 = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let d2d = d2d_factory.CreateDevice(&dxgi)?;
            let dwrite: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let stroke = |cap, join| {
                d2d_factory.CreateStrokeStyle(
                    &D2D1_STROKE_STYLE_PROPERTIES1 {
                        startCap: cap,
                        endCap: cap,
                        dashCap: cap,
                        lineJoin: join,
                        miterLimit: 10.0,
                        dashStyle: D2D1_DASH_STYLE_SOLID,
                        dashOffset: 0.0,
                        transformType: D2D1_STROKE_TRANSFORM_TYPE_NORMAL,
                    },
                    None,
                )
            };
            Ok(Gfx {
                round_stroke: stroke(D2D1_CAP_STYLE_ROUND, D2D1_LINE_JOIN_ROUND)?,
                flat_stroke: stroke(D2D1_CAP_STYLE_FLAT, D2D1_LINE_JOIN_MITER)?,
                text: RefCell::new(TextEngine::new(&dwrite)?),
                icons: RefCell::new(IconCache::default()),
                software: kind == D3D_DRIVER_TYPE_WARP,
                d3d,
                d2d,
                d2d_factory,
                dwrite,
                lost: Cell::new(false),
            })
        }
    }

    /// The device stopped working (driver update, GPU change): everything must be created again.
    pub fn is_lost(&self) -> bool {
        self.lost.get() || unsafe { self.d3d.GetDeviceRemovedReason() }.is_err()
    }

    pub fn mark_lost(&self) {
        self.lost.set(true);
    }

    /// Largest texture side the device accepts.
    pub fn max_texture(&self) -> u32 {
        match unsafe { self.d3d.GetFeatureLevel() } {
            l if l.0 >= D3D_FEATURE_LEVEL_11_0.0 => 16384,
            l if l.0 >= D3D_FEATURE_LEVEL_10_0.0 => 8192,
            _ => 4096,
        }
    }

    pub(crate) fn context(&self) -> Result<ID2D1DeviceContext> {
        unsafe {
            let dc = self.d2d.CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)?;
            dc.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            Ok(dc)
        }
    }

    unsafe fn wait_for_card(&self, ctx: &ID3D11DeviceContext) {
        unsafe {
            let mut q = None;
            let desc = D3D11_QUERY_DESC { Query: D3D11_QUERY_EVENT, MiscFlags: 0 };
            let _ = self.d3d.CreateQuery(&desc, Some(&mut q));
            let Some(q) = q else { return ctx.Flush() };
            ctx.End(&q);
            ctx.Flush();
            for _ in 0..50 {
                let mut done = windows::core::BOOL(0);
                // An answer that is not ready comes as S_FALSE, and the flag stays as it is.
                let r = ctx.GetData(&q, Some(&mut done as *mut _ as _), 4, 0);
                if r.is_err() || done.as_bool() {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
        }
    }

    /// Frees GPU memory kept for reuse. Called after the last window closes.
    pub fn trim(&self) {
        unsafe {
            self.d2d.ClearResources(0);
            let (Ok(ctx), Ok(dxgi)) = (self.d3d.GetImmediateContext(), self.d3d.cast::<IDXGIDevice3>()) else { return };
            // What was deleted is only freed when the video card finishes with it, and the driver frees it in steps.
            for _ in 0..3 {
                ctx.ClearState();
                self.wait_for_card(&ctx);
                dxgi.Trim();
            }
        }
    }
}

pub(crate) fn pixel_format(alpha: D2D1_ALPHA_MODE) -> D2D1_PIXEL_FORMAT {
    D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: alpha }
}

pub(crate) fn bitmap_props(options: D2D1_BITMAP_OPTIONS, alpha: D2D1_ALPHA_MODE) -> D2D1_BITMAP_PROPERTIES1 {
    D2D1_BITMAP_PROPERTIES1 {
        pixelFormat: pixel_format(alpha),
        dpiX: 96.0,
        dpiY: 96.0,
        bitmapOptions: options,
        colorContext: core::mem::ManuallyDrop::new(None),
    }
}

/// Uploads pixels to the GPU.
pub(crate) fn upload(dc: &ID2D1DeviceContext, px: &Pixels) -> Result<ID2D1Bitmap1> {
    unsafe {
        dc.CreateBitmap(
            D2D_SIZE_U { width: px.w, height: px.h },
            Some(px.data.as_ptr() as _),
            px.w * 4,
            &bitmap_props(D2D1_BITMAP_OPTIONS_NONE, D2D1_ALPHA_MODE_PREMULTIPLIED),
        )
    }
}

/// Swap chain shown in a window through DirectComposition, so the window can have transparent pixels (Mica).
pub(crate) fn composition_swap_chain(gfx: &Gfx, w: u32, h: u32, opaque: bool) -> Result<IDXGISwapChain1> {
    unsafe {
        let dxgi: IDXGIDevice1 = gfx.d3d.cast()?;
        let factory: IDXGIFactory2 = dxgi.GetAdapter()?.GetParent()?;
        let desc = swap_desc(w, h, if opaque { DXGI_ALPHA_MODE_IGNORE } else { DXGI_ALPHA_MODE_PREMULTIPLIED });
        let sc = factory.CreateSwapChainForComposition(&gfx.d3d, &desc, None)?;
        let _ = dxgi.SetMaximumFrameLatency(1);
        Ok(sc)
    }
}

/// Swap chain bound directly to an opaque window (capture overlay).
pub(crate) fn window_swap_chain(gfx: &Gfx, hwnd: HWND, w: u32, h: u32) -> Result<IDXGISwapChain1> {
    unsafe {
        let dxgi: IDXGIDevice1 = gfx.d3d.cast()?;
        let factory: IDXGIFactory2 = dxgi.GetAdapter()?.GetParent()?;
        let desc = swap_desc(w, h, DXGI_ALPHA_MODE_IGNORE);
        let sc = factory.CreateSwapChainForHwnd(&gfx.d3d, hwnd, &desc, None, None)?;
        let _ = factory.MakeWindowAssociation(hwnd, DXGI_MWA_NO_ALT_ENTER | DXGI_MWA_NO_WINDOW_CHANGES);
        let _ = dxgi.SetMaximumFrameLatency(1);
        Ok(sc)
    }
}

fn swap_desc(w: u32, h: u32, alpha: DXGI_ALPHA_MODE) -> DXGI_SWAP_CHAIN_DESC1 {
    DXGI_SWAP_CHAIN_DESC1 {
        Width: w.max(1),
        Height: h.max(1),
        Format: DXGI_FORMAT_B8G8R8A8_UNORM,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
        BufferCount: 2,
        Scaling: DXGI_SCALING_STRETCH,
        SwapEffect: DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
        AlphaMode: alpha,
        ..Default::default()
    }
}

/// COM must be ready on the calling thread, and stays that way until it ends. For the threads that last as long as the
/// program.
pub fn init_com() -> bool {
    unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE).is_ok() }
}

/// Runs something short that needs COM, and gives back what Windows keeps for each thread that uses it. Nothing that
/// belongs to COM may come out in the answer.
pub fn with_com<R>(work: impl FnOnce() -> R) -> R {
    let ours = init_com();
    let r = work();
    if ours {
        unsafe { CoUninitialize() };
    }
    r
}

fn wic() -> Result<IWICImagingFactory> {
    unsafe { CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER) }
}

fn wide(path: &std::path::Path) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    path.as_os_str().encode_wide().chain(Some(0)).collect()
}

/// Decodes PNG/JPEG/BMP/ICO/GIF/TIFF/WebP (whatever Windows can read) from memory.
pub fn decode_image(bytes: &[u8]) -> Result<Pixels> {
    unsafe {
        let f = wic()?;
        let stream = f.CreateStream()?;
        stream.InitializeFromMemory(bytes)?;
        let dec = f.CreateDecoderFromStream(&stream, std::ptr::null(), WICDecodeMetadataCacheOnLoad)?;
        read_largest_frame(&f, &dec)
    }
}

pub fn decode_image_file(path: &std::path::Path) -> Result<Pixels> {
    unsafe {
        let f = wic()?;
        let p = wide(path);
        let dec = f.CreateDecoderFromFilename(
            PCWSTR(p.as_ptr()),
            None,
            windows::Win32::Foundation::GENERIC_READ,
            WICDecodeMetadataCacheOnLoad,
        )?;
        read_largest_frame(&f, &dec)
    }
}

unsafe fn read_largest_frame(f: &IWICImagingFactory, dec: &IWICBitmapDecoder) -> Result<Pixels> {
    unsafe {
        let mut best = None;
        let mut area = 0u64;
        for i in 0..dec.GetFrameCount()? {
            let frame = dec.GetFrame(i)?;
            let (mut w, mut h) = (0, 0);
            frame.GetSize(&mut w, &mut h)?;
            if w as u64 * h as u64 > area {
                area = w as u64 * h as u64;
                best = Some(frame);
            }
        }
        let frame = best.ok_or_else(windows::core::Error::empty)?;
        let conv = f.CreateFormatConverter()?;
        conv.Initialize(
            &frame,
            &GUID_WICPixelFormat32bppPBGRA,
            WICBitmapDitherTypeNone,
            None,
            0.0,
            WICBitmapPaletteTypeCustom,
        )?;
        let (mut w, mut h) = (0, 0);
        conv.GetSize(&mut w, &mut h)?;
        let mut px = Pixels::new(w, h);
        let stride = px.stride() as u32;
        conv.CopyPixels(std::ptr::null(), stride, &mut px.data)?;
        Ok(px)
    }
}

/// Copy with another size, with a high quality filter. Works on any thread where COM is ready.
pub fn resize(px: &Pixels, w: u32, h: u32) -> Result<Pixels> {
    unsafe {
        let f = wic()?;
        let src = f.CreateBitmapFromMemory(px.w, px.h, &GUID_WICPixelFormat32bppPBGRA, px.stride() as u32, &px.data)?;
        let s = f.CreateBitmapScaler()?;
        s.Initialize(&src, w.max(1), h.max(1), WICBitmapInterpolationModeHighQualityCubic)?;
        let mut out = Pixels::new(w.max(1), h.max(1));
        let stride = out.stride() as u32;
        s.CopyPixels(std::ptr::null(), stride, &mut out.data)?;
        Ok(out)
    }
}

/// Encodes a PNG in memory.
pub fn encode_png(px: &Pixels) -> Result<Vec<u8>> {
    encode_wic(px, &GUID_ContainerFormatPng, None)
}

/// Encodes a JPEG in memory over a white background (JPEG has no transparency). `quality` goes from 1 to 100.
pub fn encode_jpeg(px: &Pixels, quality: u32) -> Result<Vec<u8>> {
    encode_wic(px, &GUID_ContainerFormatJpeg, Some(quality.clamp(1, 100) as f32 / 100.0))
}

/// Encodes a BMP in memory over a white background.
pub fn encode_bmp(px: &Pixels) -> Result<Vec<u8>> {
    encode_wic(px, &GUID_ContainerFormatBmp, None)
}

/// Pixels as opaque BGR over white, rows padded to 4 bytes.
pub fn flatten_bgr24(px: &Pixels) -> (Vec<u8>, usize) {
    let stride = (px.w as usize * 3 + 3) & !3;
    let mut out = vec![0u8; stride * px.h as usize];
    for (src, dst) in px.data.chunks_exact(px.stride().max(4)).zip(out.chunks_exact_mut(stride.max(4))) {
        for (s, d) in src.as_chunks::<4>().0.iter().zip(dst.as_chunks_mut::<3>().0) {
            let k = 255 - s[3];
            d[0] = s[0].saturating_add(k);
            d[1] = s[1].saturating_add(k);
            d[2] = s[2].saturating_add(k);
        }
    }
    (out, stride)
}

fn encode_wic(px: &Pixels, container: &windows::core::GUID, quality: Option<f32>) -> Result<Vec<u8>> {
    use windows::Win32::System::Com::StructuredStorage::*;
    unsafe {
        let f = wic()?;
        let stream = CreateStreamOnHGlobal(windows::Win32::Foundation::HGLOBAL::default(), true)?;
        let enc = f.CreateEncoder(container, std::ptr::null())?;
        enc.Initialize(&stream, WICBitmapEncoderNoCache)?;
        let mut frame = None;
        let mut bag = None;
        enc.CreateNewFrame(&mut frame, &mut bag)?;
        let frame = frame.unwrap();
        if let (Some(q), Some(bag)) = (quality, &bag) {
            let mut name: Vec<u16> = "ImageQuality\0".encode_utf16().collect();
            let opt = PROPBAG2 { pstrName: windows::core::PWSTR(name.as_mut_ptr()), ..Default::default() };
            let v = windows::Win32::System::Variant::VARIANT::from(q);
            bag.Write(1, &opt, &v)?;
        }
        frame.Initialize(bag.as_ref())?;
        frame.SetSize(px.w, px.h)?;
        frame.SetResolution(96.0, 96.0)?;
        if *container == GUID_ContainerFormatPng && !px.is_opaque() {
            let mut fmt = GUID_WICPixelFormat32bppBGRA;
            frame.SetPixelFormat(&mut fmt)?;
            let straight = unpremultiply(px);
            frame.WritePixels(px.h, px.w * 4, &straight)?;
        } else {
            let mut fmt = GUID_WICPixelFormat24bppBGR;
            frame.SetPixelFormat(&mut fmt)?;
            let (bgr, stride) = flatten_bgr24(px);
            frame.WritePixels(px.h, stride as u32, &bgr)?;
        }
        frame.Commit()?;
        enc.Commit()?;
        let mut stat = STATSTG::default();
        stream.Stat(&mut stat, STATFLAG_NONAME)?;
        let len = stat.cbSize as usize;
        let hg = GetHGlobalFromStream(&stream)?;
        let ptr = windows::Win32::System::Memory::GlobalLock(hg) as *const u8;
        let out = std::slice::from_raw_parts(ptr, len).to_vec();
        let _ = windows::Win32::System::Memory::GlobalUnlock(hg);
        Ok(out)
    }
}

/// Straight-alpha BGRA copy.
pub fn unpremultiply(px: &Pixels) -> Vec<u8> {
    let mut out = px.data.clone();
    for p in out.as_chunks_mut::<4>().0 {
        let a = p[3] as u32;
        if a != 0 && a != 255 {
            for c in &mut p[..3] {
                *c = ((*c as u32 * 255 + a / 2) / a).min(255) as u8;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Pixels {
        let mut p = Pixels::new(3, 2);
        for (i, b) in p.data.iter_mut().enumerate() {
            *b = if i % 4 == 3 { 255 } else { (i * 9 % 256) as u8 };
        }
        p
    }

    #[test]
    fn png_round_trip_is_lossless() {
        init_com();
        let p = sample();
        assert_eq!(decode_image(&encode_png(&p).unwrap()).unwrap(), p);
    }

    #[test]
    fn png_keeps_transparency() {
        init_com();
        let mut p = Pixels::new(2, 1);
        p.data.copy_from_slice(&[0, 0, 128, 128, 0, 0, 0, 0]);
        let back = decode_image(&encode_png(&p).unwrap()).unwrap();
        assert_eq!(back.get(0, 0), Some([255, 0, 0, 128]));
        assert_eq!(back.get(1, 0).unwrap()[3], 0);
    }

    #[test]
    fn jpeg_and_bmp_flatten_over_white() {
        init_com();
        let p = Pixels::new(16, 16);
        for bytes in [encode_jpeg(&p, 90).unwrap(), encode_bmp(&p).unwrap()] {
            let back = decode_image(&bytes).unwrap();
            assert!(back.get(8, 8).unwrap()[..3].iter().all(|c| *c >= 250));
        }
        assert!(encode_jpeg(&sample(), 100).is_ok());
    }

    #[test]
    fn crop_is_clamped() {
        let p = sample();
        let c = p.crop(1, 1, 50, 50);
        assert_eq!((c.w, c.h), (2, 1));
        assert_eq!(c.get(0, 0), p.get(1, 1));
        assert_eq!(p.crop(10, 10, 5, 5).data.len(), 0);
    }
}

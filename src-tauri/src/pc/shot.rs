//! A screenshot of the screen under the mouse, at its own size. A normal screen is copied with GDI, which needs no
//! graphics device and so takes the moment of the key press. On an HDR screen an 8-bit copy comes out washed: there one
//! Windows.Graphics.Capture frame is taken in half floats and brought to sRGB. It is also the way in when GDI sees black.

use std::path::Path;
use windows::core::{Interface, PCWSTR};
use windows::Graphics::Capture::{Direct3D11CaptureFramePool, GraphicsCaptureItem};
use windows::Graphics::DirectX::Direct3D11::IDirect3DDevice;
use windows::Graphics::DirectX::DirectXPixelFormat;
use windows::Win32::Devices::Display::*;
use windows::Win32::Foundation::{GENERIC_WRITE, HMODULE, POINT, RECT};
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_HARDWARE;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::IDXGIDevice;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Graphics::Imaging::*;
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED};
use windows::Win32::System::WinRT::Direct3D11::{CreateDirect3D11DeviceFromDXGIDevice, IDirect3DDxgiInterfaceAccess};
use windows::Win32::System::WinRT::Graphics::Capture::IGraphicsCaptureItemInterop;
use windows::Win32::UI::HiDpi::{SetThreadDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2};
use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;

fn err(e: windows::core::Error) -> String { format!("Screenshot failed: {}", e.message()) }

/// BGR bytes, top row first, and where its left top corner is on the desktop.
pub struct Picture {
    pub bgr: Vec<u8>,
    pub w: u32,
    pub h: u32,
    pub left: i32,
    pub top: i32,
}

/// The screen the mouse is on, as it is now. Nothing stays open afterwards. Call on a thread of its own.
pub fn grab() -> Result<Picture, String> {
    unsafe {
        // Real pixels, also when the screens have different scales.
        SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let mut at = POINT::default();
        let _ = GetCursorPos(&mut at);
        let monitor = MonitorFromPoint(at, MONITOR_DEFAULTTOPRIMARY);
        let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        let _ = GetMonitorInfoW(monitor, &mut info);
        let white = hdr_white(monitor);
        let copy = if white.is_none() { copy(info.rcMonitor).filter(|(bgr, ..)| bgr.iter().any(|b| *b != 0)) } else { None };
        let (bgr, w, h) = match copy { Some(c) => c, None => { let _com = Com::new(); frame(monitor, white)? } };
        Ok(Picture { bgr, w, h, left: info.rcMonitor.left, top: info.rcMonitor.top })
    }
}

/// COM for this thread, given back when it goes out of use.
struct Com(bool);
impl Com { fn new() -> Com { Com(unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok()) } }
impl Drop for Com { fn drop(&mut self) { if self.0 { unsafe { CoUninitialize() } } } }

/// What the screen shows at `r`, copied by GDI, as BGR bytes.
pub(crate) unsafe fn copy(r: RECT) -> Option<(Vec<u8>, u32, u32)> {
    unsafe {
        let (w, h) = (r.right - r.left, r.bottom - r.top);
        let info = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
        let screen = GetDC(None);
        let dc = CreateCompatibleDC(Some(screen));
        let mut bits = std::ptr::null_mut();
        let out = CreateDIBSection(Some(screen), &info, DIB_RGB_COLORS, &mut bits, None, 0).ok().and_then(|bitmap| {
            let old = SelectObject(dc, bitmap.into());
            let done = BitBlt(dc, 0, 0, w, h, Some(screen), r.left, r.top, SRCCOPY).is_ok() && GdiFlush().as_bool();
            let bgr = (done && !bits.is_null()).then(|| {
                let from = std::slice::from_raw_parts(bits as *const u8, w as usize * h as usize * 4);
                let mut bgr = vec![0u8; w as usize * h as usize * 3];
                for (from, to) in from.chunks_exact(4).zip(bgr.chunks_exact_mut(3)) { to.copy_from_slice(&from[..3]); }
                (bgr, w as u32, h as u32)
            });
            SelectObject(dc, old);
            let _ = DeleteObject(bitmap.into());
            bgr
        });
        let _ = DeleteDC(dc);
        ReleaseDC(None, screen);
        out
    }
}

impl Picture {
    /// The part at `x`, `y`, cut off at the edges.
    pub fn part(&self, x: u32, y: u32, w: u32, h: u32) -> Picture {
        let (x, y) = (x.min(self.w), y.min(self.h));
        let (w, h) = (w.min(self.w - x), h.min(self.h - y));
        let row = self.w as usize * 3;
        let bgr = (y..y + h).flat_map(|line| { let at = line as usize * row + x as usize * 3; &self.bgr[at..at + w as usize * 3] }).copied().collect();
        Picture { bgr, w, h, left: self.left + x as i32, top: self.top + y as i32 }
    }

    /// The CF_DIB block other programs paste: a 40 byte header, then the rows from the bottom up, each filled to 4 bytes.
    pub fn dib(&self) -> Vec<u8> {
        let row = self.w as usize * 3;
        let fill = row.next_multiple_of(4) - row;
        let mut out = Vec::with_capacity(40 + (row + fill) * self.h as usize);
        for n in [40, self.w, self.h, 1 | 24 << 16, 0, ((row + fill) * self.h as usize) as u32, 0, 0, 0, 0] { out.extend(n.to_le_bytes()); }
        for line in self.bgr.chunks_exact(row.max(1)).rev() {
            out.extend_from_slice(line);
            out.extend_from_slice(&[0; 3][..fill]);
        }
        out
    }

    /// The same picture, no higher than `most`: each new pixel is the mean of those it covers. None when it is that small already.
    pub fn within(&self, most: u32) -> Option<Picture> {
        if most == 0 || self.h <= most { return None; }
        let (w, h) = (((u64::from(self.w) * u64::from(most) + u64::from(self.h) / 2) / u64::from(self.h)).max(1) as u32, most);
        // Which old pixels each new one covers, and how much of each, of 256.
        let cover = |old: u32, new: u32| -> Vec<Vec<(usize, u32)>> {
            let step = f64::from(old) / f64::from(new);
            (0..new).map(|i| { let (a, b) = (f64::from(i) * step, (f64::from(i + 1) * step).min(f64::from(old))); (a as u32..(b.ceil() as u32).min(old)).map(|p| (p as usize, ((b.min(f64::from(p + 1)) - a.max(f64::from(p))) / (b - a) * 256.0).round() as u32)).collect() }).collect()
        };
        let (across, down, row) = (cover(self.w, w), cover(self.h, h), self.w as usize * 3);
        let mut bgr = Vec::with_capacity((w * h * 3) as usize);
        let mut line = vec![0u32; row];
        for d in &down {
            line.fill(0);
            for &(y, n) in d { for (l, &p) in line.iter_mut().zip(&self.bgr[y * row..(y + 1) * row]) { *l += u32::from(p) * n; } }
            for a in &across { for c in 0..3 { let s: u32 = a.iter().map(|&(x, n)| (line[x * 3 + c] >> 4) * n).sum(); bgr.push(((s + (1 << 11)) >> 12).min(255) as u8); } }
        }
        Some(Picture { bgr, w, h, left: self.left, top: self.top })
    }

    /// As a PNG, or as a JPEG when the name says so.
    pub fn save(&self, png: &Path) -> Result<(), String> { let _com = Com::new(); unsafe { save(png, &self.bgr, self.w, self.h) } }
}

/// The screen's pixels as BGR bytes.
unsafe fn frame(monitor: HMONITOR, white: Option<f32>) -> Result<(Vec<u8>, u32, u32), String> {
    unsafe {
        let (mut device, mut context) = (None, None);
        D3D11CreateDevice(None, D3D_DRIVER_TYPE_HARDWARE, HMODULE::default(), D3D11_CREATE_DEVICE_BGRA_SUPPORT, None, D3D11_SDK_VERSION, Some(&mut device), None, Some(&mut context)).map_err(err)?;
        let (device, context) = (device.ok_or("No graphics device")?, context.ok_or("No graphics device")?);
        let dxgi: IDXGIDevice = device.cast().map_err(err)?;
        let d3d: IDirect3DDevice = CreateDirect3D11DeviceFromDXGIDevice(&dxgi).and_then(|i| i.cast()).map_err(err)?;
        let interop = windows::core::factory::<GraphicsCaptureItem, IGraphicsCaptureItemInterop>().map_err(err)?;
        let item: GraphicsCaptureItem = interop.CreateForMonitor(monitor).map_err(err)?;
        let format = if white.is_some() { DirectXPixelFormat::R16G16B16A16Float } else { DirectXPixelFormat::B8G8R8A8UIntNormalized };
        let pool = Direct3D11CaptureFramePool::CreateFreeThreaded(&d3d, format, 1, item.Size().map_err(err)?).map_err(err)?;
        let session = pool.CreateCaptureSession(&item).map_err(err)?;
        // No yellow border around the captured screen; older Windows has no such switch.
        let _ = session.SetIsBorderRequired(false);
        // Neither way shows the mouse pointer.
        let _ = session.SetIsCursorCaptureEnabled(false);
        session.StartCapture().map_err(err)?;
        let got = (0..1500).find_map(|_| pool.TryGetNextFrame().ok().or_else(|| { std::thread::sleep(std::time::Duration::from_millis(2)); None }));
        let _ = session.Close();
        let got = got.ok_or("Windows gave no picture in 3 seconds")?;
        let access: IDirect3DDxgiInterfaceAccess = got.Surface().and_then(|s| s.cast()).map_err(err)?;
        let texture: ID3D11Texture2D = access.GetInterface().map_err(err)?;
        // The GPU's texture is copied to one the processor can read.
        let mut desc = D3D11_TEXTURE2D_DESC::default();
        texture.GetDesc(&mut desc);
        desc.Usage = D3D11_USAGE_STAGING;
        desc.BindFlags = 0;
        desc.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
        desc.MiscFlags = 0;
        let mut staging = None;
        device.CreateTexture2D(&desc, None, Some(&mut staging)).map_err(err)?;
        let staging = staging.ok_or("No memory for the picture")?;
        context.CopyResource(&staging, &texture);
        let mut map = D3D11_MAPPED_SUBRESOURCE::default();
        context.Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut map)).map_err(err)?;
        let (w, h) = (desc.Width as usize, desc.Height as usize);
        let rows = (0..h).map(|y| (map.pData as *const u8).add(y * map.RowPitch as usize));
        let mut bgr = vec![0u8; w * h * 3];
        match white {
            None => {
                for (row, out) in rows.zip(bgr.chunks_exact_mut(w * 3)) {
                    for (from, to) in std::slice::from_raw_parts(row, w * 4).chunks_exact(4).zip(out.chunks_exact_mut(3)) { to.copy_from_slice(&from[..3]); }
                }
            }
            Some(white) => {
                let halves: Vec<&[u16]> = rows.map(|r| std::slice::from_raw_parts(r as *const u16, w * 4)).collect();
                tone_map(&halves, &mut bgr, white);
            }
        }
        context.Unmap(&staging, 0);
        let _ = pool.Close();
        Ok((bgr, w as u32, h as u32))
    }
}

/// The scRGB value Windows shows SDR white at, when this screen is in HDR (or wide colour); None when it is not.
unsafe fn hdr_white(monitor: HMONITOR) -> Option<f32> {
    unsafe {
        let mut info = MONITORINFOEXW::default();
        info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
        if !GetMonitorInfoW(monitor, &mut info.monitorInfo).as_bool() { return None; }
        let (mut n_paths, mut n_modes) = (0, 0);
        GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, &mut n_paths, &mut n_modes).ok().ok()?;
        let mut paths = vec![DISPLAYCONFIG_PATH_INFO::default(); n_paths as usize];
        let mut modes = vec![DISPLAYCONFIG_MODE_INFO::default(); n_modes as usize];
        QueryDisplayConfig(QDC_ONLY_ACTIVE_PATHS, &mut n_paths, paths.as_mut_ptr(), &mut n_modes, modes.as_mut_ptr(), None).ok().ok()?;
        let header = |r#type, size: usize, adapter, id| DISPLAYCONFIG_DEVICE_INFO_HEADER { r#type, size: size as u32, adapterId: adapter, id };
        for p in &paths[..n_paths as usize] {
            let mut name = DISPLAYCONFIG_SOURCE_DEVICE_NAME { header: header(DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME, size_of::<DISPLAYCONFIG_SOURCE_DEVICE_NAME>(), p.sourceInfo.adapterId, p.sourceInfo.id), ..Default::default() };
            if DisplayConfigGetDeviceInfo(&mut name.header) != 0 || name.viewGdiDeviceName != info.szDevice { continue; }
            let mut colour = DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO { header: header(DISPLAYCONFIG_DEVICE_INFO_GET_ADVANCED_COLOR_INFO, size_of::<DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO>(), p.targetInfo.adapterId, p.targetInfo.id), ..Default::default() };
            // Bit 1: advanced colour is on.
            if DisplayConfigGetDeviceInfo(&mut colour.header) != 0 || colour.Anonymous.value & 2 == 0 { return None; }
            let mut level = DISPLAYCONFIG_SDR_WHITE_LEVEL { header: header(DISPLAYCONFIG_DEVICE_INFO_GET_SDR_WHITE_LEVEL, size_of::<DISPLAYCONFIG_SDR_WHITE_LEVEL>(), p.targetInfo.adapterId, p.targetInfo.id), ..Default::default() };
            // In thousandths of 80 nits, which is 1.0 in scRGB.
            let ok = DisplayConfigGetDeviceInfo(&mut level.header) == 0 && level.SDRWhiteLevel > 0;
            return Some(if ok { level.SDRWhiteLevel as f32 / 1000.0 } else { 1.0 });
        }
        None
    }
}

/// A half float as f32; negative values (colours outside sRGB) and NaN become 0.
fn half(h: u16) -> f32 {
    let (sign, exp, frac) = (h >> 15, (h >> 10) & 31, (h & 1023) as f32);
    if sign == 1 { return 0.0; }
    match exp {
        0 => frac * 2f32.powi(-24),
        31 => if frac == 0.0 { 1e6 } else { 0.0 },
        _ => (1.0 + frac / 1024.0) * 2f32.powi(exp as i32 - 15),
    }
}

fn srgb(v: f32) -> u8 {
    (255.0 * if v <= 0.003_130_8 { 12.92 * v } else { 1.055 * v.min(1.0).powf(1.0 / 2.4) - 0.055 } + 0.5) as u8
}

/// RGBA half floats (linear scRGB) to BGR bytes. Without highlights above SDR white, desktop content comes out exact.
/// With them, a pixel above the knee bends to fit under white; all three channels take one factor, so it keeps its hue.
fn tone_map(rows: &[&[u16]], bgr: &mut [u8], white: f32) {
    const KNEE: f32 = 0.9;
    let linear: Vec<f32> = (0..=u16::MAX).map(half).collect();
    let plain: Vec<u8> = linear.iter().map(|v| srgb(v / white)).collect();
    let top = rows.iter().flat_map(|r| r.chunks_exact(4)).flat_map(|p| &p[..3]).fold(0f32, |t, &c| t.max(linear[c as usize]));
    let knee = if top > white * 1.01 { KNEE * white } else { f32::MAX };
    let w = rows.first().map_or(1, |r| r.len() / 4).max(1);
    for (row, out) in rows.iter().zip(bgr.chunks_exact_mut(w * 3)) {
        for (p, to) in row.chunks_exact(4).zip(out.chunks_exact_mut(3)) {
            let (r, g, b) = (linear[p[0] as usize], linear[p[1] as usize], linear[p[2] as usize]);
            let max = r.max(g).max(b);
            if max <= knee {
                to.copy_from_slice(&[plain[p[2] as usize], plain[p[1] as usize], plain[p[0] as usize]]);
            } else {
                let t = (max / white - KNEE) / (1.0 - KNEE);
                let k = (KNEE + (1.0 - KNEE) * t / (1.0 + t)) / max;
                to.copy_from_slice(&[srgb(b * k), srgb(g * k), srgb(r * k)]);
            }
        }
    }
}

/// BGR bytes to a PNG file, with Windows' own encoder.
unsafe fn save(path: &Path, bgr: &[u8], w: u32, h: u32) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;
    unsafe {
        let wide: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
        let factory: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).map_err(err)?;
        let stream = factory.CreateStream().map_err(err)?;
        stream.InitializeFromFilename(PCWSTR(wide.as_ptr()), GENERIC_WRITE.0).map_err(err)?;
        let encoder = factory.CreateEncoder(if path.extension().is_some_and(|e| e == "jpg") { &GUID_ContainerFormatJpeg } else { &GUID_ContainerFormatPng }, std::ptr::null()).map_err(err)?;
        encoder.Initialize(&stream, WICBitmapEncoderNoCache).map_err(err)?;
        let mut frame = None;
        encoder.CreateNewFrame(&mut frame, std::ptr::null_mut()).map_err(err)?;
        let frame = frame.ok_or("No picture frame")?;
        frame.Initialize(None).map_err(err)?;
        frame.SetSize(w, h).map_err(err)?;
        let mut format = GUID_WICPixelFormat24bppBGR;
        frame.SetPixelFormat(&mut format).map_err(err)?;
        frame.WritePixels(h, w * 3, bgr).map_err(err)?;
        frame.Commit().map_err(err)?;
        encoder.Commit().map_err(err)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_part_and_its_clipboard_block() {
        // 3 x 2, each pixel its own number.
        let p = Picture { bgr: (0..6u8).flat_map(|n| [n; 3]).collect(), w: 3, h: 2, left: 100, top: 50 };
        let part = p.part(1, 0, 9, 9);
        assert_eq!((part.w, part.h, part.left, part.top, &part.bgr[..]), (2, 2, 101, 50, &[1, 1, 1, 2, 2, 2, 4, 4, 4, 5, 5, 5][..]));
        let d = part.dib();
        assert_eq!(d.len(), 40 + 2 * 8);
        assert_eq!((&d[..4], &d[4..8], &d[14..16]), (&[40, 0, 0, 0][..], &[2, 0, 0, 0][..], &[24, 0][..]));
        assert_eq!(&d[40..48], &[4, 4, 4, 5, 5, 5, 0, 0], "the bottom row first");
        assert_eq!(p.part(7, 7, 2, 2).bgr.len(), 0);
    }

    #[test]
    fn a_smaller_picture_is_the_mean_of_the_large_one() {
        let p = Picture { bgr: [0u8, 100, 200, 100, 50, 50, 250, 250].iter().flat_map(|n| [*n; 3]).collect(), w: 4, h: 2, left: 7, top: 8 };
        assert!(p.within(0).is_none() && p.within(2).is_none(), "it is that small already");
        let s = p.within(1).unwrap();
        assert_eq!((s.w, s.h, s.left, s.top, &s.bgr[..]), (2, 1, 7, 8, &[50, 50, 50, 200, 200, 200][..]));
        let white = Picture { bgr: vec![255; 2880 * 1800 * 3 / 100], w: 288, h: 180, left: 0, top: 0 }.within(108).unwrap();
        assert!((white.w, white.h) == (173, 108) && white.bgr.iter().all(|b| *b >= 254));
    }

    #[test]
    fn sdr_white_comes_out_white_and_highlights_do_not_clip() {
        assert_eq!(half(0x3c00), 1.0);
        assert_eq!(half(0xbc00), 0.0);
        let (one, two) = (0x3c00u16, 0x4000u16);
        // White at 1.0: a white pixel is 255, black is 0.
        let mut out = [0u8; 6];
        tone_map(&[&[one, one, one, one, 0, 0, 0, one]], &mut out, 1.0);
        assert_eq!(out, [255, 255, 255, 0, 0, 0]);
        // A pixel twice as bright as white stays under 255, above plain white's knee, and red stays the strongest.
        let mut out = [0u8; 3];
        tone_map(&[&[two, one, one, one]], &mut out, 1.0);
        assert!(out[2] > 240 && out[0] < out[2], "{out:?}");
    }
}

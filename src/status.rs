//! Live capture status shared between the tray process (writer) and the
//! settings window (reader), through a small named shared-memory block.
//! Nothing touches the disk.
//!
//! Consistency: a seqlock. The writer makes `seq` odd while writing and
//! even when done; the reader retries if `seq` changed or was odd.

use std::sync::atomic::{AtomicU32, Ordering};

use windows::core::w;
use windows::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
use windows::Win32::System::Memory::{
    CreateFileMappingW, MapViewOfFile, OpenFileMappingW, UnmapViewOfFile, FILE_MAP_ALL_ACCESS, FILE_MAP_READ,
    MEMORY_MAPPED_VIEW_ADDRESS, PAGE_READWRITE,
};

const NAME: windows::core::PCWSTR = w!("Local\\SyncRGB_Status");
const MAGIC: u32 = 0x5352_4742; // "SRGB"
const LAYOUT: u32 = 1;

pub const PREVIEW_W: usize = 256;
pub const PREVIEW_H: usize = 144;
pub const MAX_LEDS: usize = 254;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[repr(u32)]
pub enum CaptureState {
    /// Not started yet / unknown.
    #[default]
    Starting = 0,
    /// Capturing the configured monitor.
    Ok = 1,
    /// Configured monitor not found: capturing the primary one.
    Fallback = 2,
    /// No monitor could be opened yet (boot, secure desktop...); retrying.
    Waiting = 3,
    /// Capture paused (tray) or not needed by the current mode.
    Idle = 4,
}

impl CaptureState {
    fn from_u32(v: u32) -> Self {
        match v {
            1 => Self::Ok,
            2 => Self::Fallback,
            3 => Self::Waiting,
            4 => Self::Idle,
            _ => Self::Starting,
        }
    }
}

#[repr(C)]
struct Block {
    magic: u32,
    layout: u32,
    seq: AtomicU32,
    state: u32,
    width: u32,
    height: u32,
    fps_x10: u32,
    /// Analysed area after capture-area + black-bar detection, normalised 0..1.
    area: [f32; 4],
    preview_w: u32,
    preview_h: u32,
    led_count: u32,
    monitor: [u16; 128],
    message: [u16; 256],
    leds: [u8; MAX_LEDS * 3],
    pixels: [u8; PREVIEW_W * PREVIEW_H * 3],
}

const SIZE: usize = std::mem::size_of::<Block>();

/// A copy of the shared status, for the settings window.
#[derive(Clone, Debug, Default)]
pub struct Snapshot {
    pub state: CaptureState,
    pub width: u32,
    pub height: u32,
    pub fps: f32,
    pub area: [f32; 4],
    pub monitor: String,
    pub message: String,
    pub leds: Vec<(u8, u8, u8)>,
    pub preview_w: usize,
    pub preview_h: usize,
    /// RGB, preview_w * preview_h * 3.
    pub pixels: Vec<u8>,
}

fn put_wide(dst: &mut [u16], s: &str) {
    let mut n = 0;
    for (i, c) in s.encode_utf16().take(dst.len() - 1).enumerate() {
        dst[i] = c;
        n = i + 1;
    }
    dst[n..].fill(0);
}

fn get_wide(src: &[u16]) -> String {
    let end = src.iter().position(|&c| c == 0).unwrap_or(src.len());
    String::from_utf16_lossy(&src[..end])
}

// ───────────────────────── writer ─────────────────────────

pub struct StatusWriter {
    handle: HANDLE,
    view: MEMORY_MAPPED_VIEW_ADDRESS,
}

// The mapping is only touched from the capture thread.
unsafe impl Send for StatusWriter {}

impl StatusWriter {
    pub fn create() -> Option<Self> {
        unsafe {
            let handle = CreateFileMappingW(INVALID_HANDLE_VALUE, None, PAGE_READWRITE, 0, SIZE as u32, NAME).ok()?;
            let view = MapViewOfFile(handle, FILE_MAP_ALL_ACCESS, 0, 0, SIZE);
            if view.Value.is_null() {
                let _ = CloseHandle(handle);
                return None;
            }
            let b = &mut *(view.Value as *mut Block);
            b.magic = MAGIC;
            b.layout = LAYOUT;
            Some(Self { handle, view })
        }
    }

    fn block(&mut self) -> &mut Block {
        unsafe { &mut *(self.view.Value as *mut Block) }
    }

    fn write(&mut self, f: impl FnOnce(&mut Block)) {
        let b = self.block();
        let s = b.seq.load(Ordering::Relaxed);
        b.seq.store(s.wrapping_add(1) | 1, Ordering::Release); // odd: writing
        std::sync::atomic::fence(Ordering::Release);
        f(b);
        std::sync::atomic::fence(Ordering::Release);
        b.seq.store((s.wrapping_add(2)) & !1, Ordering::Release); // even: done
    }

    /// State and text only (no new frame).
    pub fn set_state(&mut self, state: CaptureState, monitor: &str, message: &str) {
        self.write(|b| {
            b.state = state as u32;
            put_wide(&mut b.monitor, monitor);
            put_wide(&mut b.message, message);
        });
    }

    /// Full update with a downscaled preview of the BGRA frame.
    #[allow(clippy::too_many_arguments)]
    pub fn publish(
        &mut self,
        state: CaptureState,
        monitor: &str,
        message: &str,
        frame: &[u8],
        pitch: u32,
        width: u32,
        height: u32,
        fps: f32,
        area: [f32; 4],
        leds: &[(u8, u8, u8)],
    ) {
        // Preview size keeping the aspect ratio.
        let (pw, ph) = {
            let a = width as f32 / height.max(1) as f32;
            if a >= PREVIEW_W as f32 / PREVIEW_H as f32 {
                (PREVIEW_W, ((PREVIEW_W as f32 / a) as usize).clamp(1, PREVIEW_H))
            } else {
                (((PREVIEW_H as f32 * a) as usize).clamp(1, PREVIEW_W), PREVIEW_H)
            }
        };
        self.write(|b| {
            b.state = state as u32;
            b.width = width;
            b.height = height;
            b.fps_x10 = (fps * 10.0) as u32;
            b.area = area;
            put_wide(&mut b.monitor, monitor);
            put_wide(&mut b.message, message);
            b.preview_w = pw as u32;
            b.preview_h = ph as u32;
            for y in 0..ph {
                let sy = (y * height as usize / ph).min(height as usize - 1);
                for x in 0..pw {
                    let sx = (x * width as usize / pw).min(width as usize - 1);
                    let o = sy * pitch as usize + sx * 4;
                    let d = (y * pw + x) * 3;
                    if o + 2 < frame.len() {
                        b.pixels[d] = frame[o + 2];
                        b.pixels[d + 1] = frame[o + 1];
                        b.pixels[d + 2] = frame[o];
                    }
                }
            }
            let n = leds.len().min(MAX_LEDS);
            b.led_count = n as u32;
            for (i, c) in leds.iter().take(n).enumerate() {
                b.leds[i * 3] = c.0;
                b.leds[i * 3 + 1] = c.1;
                b.leds[i * 3 + 2] = c.2;
            }
        });
    }
}

impl Drop for StatusWriter {
    fn drop(&mut self) {
        unsafe {
            let _ = UnmapViewOfFile(self.view);
            let _ = CloseHandle(self.handle);
        }
    }
}

// ───────────────────────── reader ─────────────────────────

/// Read the current status. None if SyncRGB (the tray process) is not running.
pub fn read() -> Option<Snapshot> {
    unsafe {
        let handle = OpenFileMappingW(FILE_MAP_READ.0, false, NAME).ok()?;
        let view = MapViewOfFile(handle, FILE_MAP_READ, 0, 0, SIZE);
        if view.Value.is_null() {
            let _ = CloseHandle(handle);
            return None;
        }
        let b = &*(view.Value as *const Block);
        let mut snap = None;
        if b.magic == MAGIC && b.layout == LAYOUT {
            for _ in 0..20 {
                let s1 = b.seq.load(Ordering::Acquire);
                if s1 & 1 == 1 {
                    std::thread::yield_now();
                    continue;
                }
                let pw = (b.preview_w as usize).min(PREVIEW_W);
                let ph = (b.preview_h as usize).min(PREVIEW_H);
                let n = (b.led_count as usize).min(MAX_LEDS);
                let s = Snapshot {
                    state: CaptureState::from_u32(b.state),
                    width: b.width,
                    height: b.height,
                    fps: b.fps_x10 as f32 / 10.0,
                    area: b.area,
                    monitor: get_wide(&b.monitor),
                    message: get_wide(&b.message),
                    leds: (0..n).map(|i| (b.leds[i * 3], b.leds[i * 3 + 1], b.leds[i * 3 + 2])).collect(),
                    preview_w: pw,
                    preview_h: ph,
                    pixels: b.pixels[..pw * ph * 3].to_vec(),
                };
                std::sync::atomic::fence(Ordering::Acquire);
                if b.seq.load(Ordering::Acquire) == s1 {
                    snap = Some(s);
                    break;
                }
            }
        }
        let _ = UnmapViewOfFile(view);
        let _ = CloseHandle(handle);
        snap
    }
}

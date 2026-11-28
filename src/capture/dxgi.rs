use windows::core::Interface;
use windows::Win32::Devices::Display::{
    DisplayConfigGetDeviceInfo, GetDisplayConfigBufferSizes, QueryDisplayConfig,
    DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME, DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME,
    DISPLAYCONFIG_MODE_INFO, DISPLAYCONFIG_PATH_INFO, DISPLAYCONFIG_SOURCE_DEVICE_NAME,
    DISPLAYCONFIG_TARGET_DEVICE_NAME, QDC_ONLY_ACTIVE_PATHS,
};
use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_UNKNOWN;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;

/// A monitor attached to the desktop, on any GPU.
#[derive(Clone, Debug, PartialEq)]
pub struct MonitorInfo {
    pub adapter_index: u32,
    pub output_index: u32,
    /// GDI device name, e.g. `\\.\DISPLAY1` (stable id used in the config).
    pub device_name: String,
    /// Monitor model from EDID, e.g. "LG ULTRAWIDE" (may be empty).
    pub friendly_name: String,
    pub width: u32,
    pub height: u32,
    pub primary: bool,
}

impl MonitorInfo {
    /// "LG ULTRAWIDE (3440x1440)" or "DISPLAY1 (1920x1080)".
    pub fn label(&self) -> String {
        let short = self.device_name.trim_start_matches(r"\\.\").to_string();
        let name = if self.friendly_name.is_empty() { short } else { self.friendly_name.clone() };
        format!("{} ({}x{})", name, self.width, self.height)
    }
}

fn wide_to_string(w: &[u16]) -> String {
    let end = w.iter().position(|&c| c == 0).unwrap_or(w.len());
    String::from_utf16_lossy(&w[..end])
}

/// GDI device name -> monitor friendly name, via the Display Config API.
fn friendly_names() -> Vec<(String, String)> {
    let mut out = Vec::new();
    unsafe {
        let (mut np, mut nm) = (0u32, 0u32);
        if GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, &mut np, &mut nm) != ERROR_SUCCESS {
            return out;
        }
        let mut paths = vec![DISPLAYCONFIG_PATH_INFO::default(); np as usize];
        let mut modes = vec![DISPLAYCONFIG_MODE_INFO::default(); nm as usize];
        if QueryDisplayConfig(QDC_ONLY_ACTIVE_PATHS, &mut np, paths.as_mut_ptr(), &mut nm, modes.as_mut_ptr(), None)
            != ERROR_SUCCESS
        {
            return out;
        }
        for p in paths.iter().take(np as usize) {
            let mut src = DISPLAYCONFIG_SOURCE_DEVICE_NAME::default();
            src.header.r#type = DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME;
            src.header.size = std::mem::size_of::<DISPLAYCONFIG_SOURCE_DEVICE_NAME>() as u32;
            src.header.adapterId = p.sourceInfo.adapterId;
            src.header.id = p.sourceInfo.id;
            let mut tgt = DISPLAYCONFIG_TARGET_DEVICE_NAME::default();
            tgt.header.r#type = DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME;
            tgt.header.size = std::mem::size_of::<DISPLAYCONFIG_TARGET_DEVICE_NAME>() as u32;
            tgt.header.adapterId = p.targetInfo.adapterId;
            tgt.header.id = p.targetInfo.id;
            if DisplayConfigGetDeviceInfo(&mut src.header) == 0 && DisplayConfigGetDeviceInfo(&mut tgt.header) == 0 {
                out.push((wide_to_string(&src.viewGdiDeviceName), wide_to_string(&tgt.monitorFriendlyDeviceName)));
            }
        }
    }
    out
}

/// All monitors attached to the desktop, on every adapter.
pub fn list_monitors() -> Vec<MonitorInfo> {
    let names = friendly_names();
    let mut out = Vec::new();
    unsafe {
        let Ok(factory) = CreateDXGIFactory1::<IDXGIFactory1>() else { return out };
        let mut a = 0;
        while let Ok(adapter) = factory.EnumAdapters1(a) {
            let mut o = 0;
            while let Ok(output) = adapter.EnumOutputs(o) {
                if let Ok(desc) = output.GetDesc() {
                    if desc.AttachedToDesktop.as_bool() {
                        let r = desc.DesktopCoordinates;
                        let device_name = wide_to_string(&desc.DeviceName);
                        let friendly_name = names
                            .iter()
                            .find(|(gdi, _)| gdi.eq_ignore_ascii_case(&device_name))
                            .map(|(_, f)| f.clone())
                            .unwrap_or_default();
                        out.push(MonitorInfo {
                            adapter_index: a,
                            output_index: o,
                            device_name,
                            friendly_name,
                            width: (r.right - r.left) as u32,
                            height: (r.bottom - r.top) as u32,
                            primary: r.left == 0 && r.top == 0,
                        });
                    }
                }
                o += 1;
            }
            a += 1;
        }
    }
    out
}

/// How the configured monitor was resolved.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MonitorMatch {
    /// The configured monitor.
    Exact,
    /// Configured monitor not found; using the primary one instead.
    FallbackPrimary,
}

/// Pick the monitor: by device name if set, else by the legacy index
/// (position in the list); if not found, the primary monitor.
pub fn resolve_monitor(device_name: &str, legacy_index: u32) -> Option<(MonitorInfo, MonitorMatch)> {
    let monitors = list_monitors();
    let found = if !device_name.is_empty() {
        monitors.iter().find(|m| m.device_name.eq_ignore_ascii_case(device_name))
    } else {
        monitors.get(legacy_index as usize)
    };
    if let Some(m) = found {
        return Some((m.clone(), MonitorMatch::Exact));
    }
    monitors
        .iter()
        .find(|m| m.primary)
        .or_else(|| monitors.first())
        .map(|m| (m.clone(), MonitorMatch::FallbackPrimary))
}

/// DXGI Desktop Duplication을 통한 화면 캡처
pub struct ScreenCapture {
    #[allow(dead_code)]
    device: ID3D11Device,
    context: ID3D11DeviceContext,
    duplication: IDXGIOutputDuplication,
    staging: ID3D11Texture2D,
    pub width: u32,
    pub height: u32,
    pub monitor: MonitorInfo,
}

impl ScreenCapture {
    /// Open Desktop Duplication on `monitor` (creates the D3D device on the
    /// monitor's own adapter, so monitors on any GPU work).
    pub fn open(monitor: &MonitorInfo) -> Result<Self, Box<dyn std::error::Error>> {
        unsafe {
            let factory: IDXGIFactory1 = CreateDXGIFactory1()?;
            let adapter = factory.EnumAdapters1(monitor.adapter_index)?;
            let output = adapter.EnumOutputs(monitor.output_index)?;
            let desc = output.GetDesc()?;
            if !wide_to_string(&desc.DeviceName).eq_ignore_ascii_case(&monitor.device_name) {
                return Err("monitor list changed".into());
            }

            let mut device = None;
            let mut context = None;
            D3D11CreateDevice(
                &adapter,
                D3D_DRIVER_TYPE_UNKNOWN,
                None,
                D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                None,
                D3D11_SDK_VERSION,
                Some(&mut device),
                None,
                Some(&mut context),
            )?;
            let device = device.ok_or("D3D11 디바이스 생성 실패")?;
            let context = context.ok_or("D3D11 컨텍스트 생성 실패")?;

            let output1: IDXGIOutput1 = output.cast()?;
            let duplication = output1.DuplicateOutput(&device)?;

            let width = (desc.DesktopCoordinates.right - desc.DesktopCoordinates.left) as u32;
            let height = (desc.DesktopCoordinates.bottom - desc.DesktopCoordinates.top) as u32;

            let staging_desc = D3D11_TEXTURE2D_DESC {
                Width: width,
                Height: height,
                MipLevels: 1,
                ArraySize: 1,
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                Usage: D3D11_USAGE_STAGING,
                BindFlags: 0,
                CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
                MiscFlags: 0,
            };
            let mut staging = None;
            device.CreateTexture2D(&staging_desc, None, Some(&mut staging))?;
            let staging = staging.ok_or("Staging 텍스처 생성 실패")?;

            log::info!("화면 캡처 초기화: {} {}x{}", monitor.label(), width, height);
            Ok(Self { device, context, duplication, staging, width, height, monitor: monitor.clone() })
        }
    }

    /// 프레임 캡처 → BGRA 픽셀 데이터 반환
    /// 반환: (데이터, 행 피치)
    pub fn capture_frame(&mut self) -> Result<(Vec<u8>, u32), CaptureError> {
        unsafe {
            let mut frame_info = DXGI_OUTDUPL_FRAME_INFO::default();
            let mut resource = None;

            // 다음 프레임 획득 (최대 100ms 대기)
            let result = self.duplication.AcquireNextFrame(100, &mut frame_info, &mut resource);

            match result {
                Ok(()) => {}
                Err(e) => {
                    let code = e.code();
                    if code == DXGI_ERROR_WAIT_TIMEOUT {
                        return Err(CaptureError::Timeout);
                    }
                    if code == DXGI_ERROR_ACCESS_LOST {
                        return Err(CaptureError::AccessLost);
                    }
                    return Err(CaptureError::Other(format!("AcquireNextFrame 실패: {}", e)));
                }
            }

            // 프레임 획득 성공 — 이후 모든 경로에서 ReleaseFrame 호출 보장
            let resource = match resource {
                Some(r) => r,
                None => {
                    let _ = self.duplication.ReleaseFrame();
                    return Err(CaptureError::Other("리소스 없음".into()));
                }
            };

            let texture: ID3D11Texture2D = match resource.cast() {
                Ok(t) => t,
                Err(e) => {
                    let _ = self.duplication.ReleaseFrame();
                    return Err(CaptureError::Other(format!("{}", e)));
                }
            };

            self.context.CopyResource(&self.staging, &texture);

            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            if let Err(e) = self.context.Map(&self.staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped)) {
                let _ = self.duplication.ReleaseFrame();
                return Err(CaptureError::Other(format!("Map 실패: {}", e)));
            }

            let pitch = mapped.RowPitch;
            let data_size = (pitch * self.height) as usize;
            let src = std::slice::from_raw_parts(mapped.pData as *const u8, data_size);
            let data = src.to_vec();

            self.context.Unmap(&self.staging, 0);
            let _ = self.duplication.ReleaseFrame();

            Ok((data, pitch))
        }
    }
}

#[derive(Debug)]
pub enum CaptureError {
    Timeout,
    AccessLost,
    Other(String),
}

impl std::fmt::Display for CaptureError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Timeout => write!(f, "프레임 타임아웃"),
            Self::AccessLost => write!(f, "Desktop Duplication 접근 손실"),
            Self::Other(msg) => write!(f, "{}", msg),
        }
    }
}

impl std::error::Error for CaptureError {}

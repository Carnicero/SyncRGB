/// Windows WASAPI 오디오 피크 미터
/// IAudioMeterInformation으로 출력 장치의 볼륨 레벨을 읽음 (0.0 ~ 1.0)
/// 원본 SyncLight와 동일: 노이즈 게이트(≤0.01→0), 스무딩 없이 원시값 전송
///
/// The meter can follow the Windows default output (empty id) or a specific
/// output device chosen in the GUI. When following the default, it notices
/// when the default changes (speakers -> headset, etc.) and re-binds.

use std::time::{Duration, Instant};

use windows::core::{HSTRING, PWSTR};
use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
use windows::Win32::Media::Audio::{
    eConsole, eRender, IMMDevice, IMMDeviceEnumerator, MMDeviceEnumerator, DEVICE_STATE_ACTIVE,
};
use windows::Win32::Media::Audio::Endpoints::IAudioMeterInformation;
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CLSCTX_ALL, COINIT_MULTITHREADED, STGM_READ,
};

/// How often to check whether the Windows default output changed.
const DEFAULT_CHECK_INTERVAL: Duration = Duration::from_millis(1500);

/// An active audio output device (for the GUI list).
#[derive(Clone, Debug)]
pub struct OutputDevice {
    pub id: String,
    pub name: String,
}

fn enumerator() -> windows::core::Result<IMMDeviceEnumerator> {
    unsafe {
        // Ignore RPC_E_CHANGED_MODE: the GUI thread may already be an STA.
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
    }
}

fn pwstr_to_string_and_free(p: PWSTR) -> String {
    unsafe {
        let s = p.to_string().unwrap_or_default();
        CoTaskMemFree(Some(p.0 as *const _));
        s
    }
}

fn device_id(dev: &IMMDevice) -> String {
    unsafe { dev.GetId().map(pwstr_to_string_and_free).unwrap_or_default() }
}

fn device_name(dev: &IMMDevice) -> String {
    unsafe {
        dev.OpenPropertyStore(STGM_READ)
            .and_then(|store| store.GetValue(&PKEY_Device_FriendlyName))
            .map(|v| v.to_string())
            .unwrap_or_else(|_| "?".into())
    }
}

/// Active output (render) devices, for the device picker.
pub fn list_output_devices() -> Vec<OutputDevice> {
    let mut out = Vec::new();
    let Ok(en) = enumerator() else { return out };
    unsafe {
        let Ok(coll) = en.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE) else { return out };
        let count = coll.GetCount().unwrap_or(0);
        for i in 0..count {
            if let Ok(dev) = coll.Item(i) {
                out.push(OutputDevice { id: device_id(&dev), name: device_name(&dev) });
            }
        }
    }
    out
}

fn default_output_id(en: &IMMDeviceEnumerator) -> Option<String> {
    unsafe { en.GetDefaultAudioEndpoint(eRender, eConsole).ok().map(|d| device_id(&d)) }
}

pub struct AudioMeter {
    meter: IAudioMeterInformation,
    enumerator: IMMDeviceEnumerator,
    /// What the user asked for: "" = Windows default, otherwise a device id.
    requested: String,
    /// The device actually being metered.
    bound_id: String,
    last_default_check: Instant,
    broken: bool,
}

impl AudioMeter {
    /// `device_id`: "" follows the Windows default output; otherwise the id
    /// from `list_output_devices()`. If that device is gone, falls back to
    /// the default output.
    pub fn new(device_id_req: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let en = enumerator()?;
        unsafe {
            let device = if device_id_req.is_empty() {
                en.GetDefaultAudioEndpoint(eRender, eConsole)?
            } else {
                match en.GetDevice(&HSTRING::from(device_id_req)) {
                    Ok(d) => d,
                    Err(e) => {
                        log::warn!("선택한 오디오 장치를 열 수 없음 ({}), 기본 장치 사용", e);
                        en.GetDefaultAudioEndpoint(eRender, eConsole)?
                    }
                }
            };
            let meter: IAudioMeterInformation = device.Activate(CLSCTX_ALL, None)?;
            let bound_id = device_id(&device);
            log::info!("오디오 미터: {}", device_name(&device));
            Ok(Self {
                meter,
                enumerator: en,
                requested: device_id_req.to_string(),
                bound_id,
                last_default_check: Instant::now(),
                broken: false,
            })
        }
    }

    /// True when the meter should be recreated: the selection changed, the
    /// device stopped responding, or (when following the default) Windows'
    /// default output changed.
    pub fn needs_rebuild(&mut self, requested: &str) -> bool {
        if self.broken || self.requested != requested {
            return true;
        }
        if self.requested.is_empty() && self.last_default_check.elapsed() >= DEFAULT_CHECK_INTERVAL {
            self.last_default_check = Instant::now();
            if let Some(id) = default_output_id(&self.enumerator) {
                return id != self.bound_id;
            }
        }
        false
    }

    /// 피크 레벨 → 0~100 정수 (원본 SyncLight 동일 로직)
    /// 노이즈 게이트: ≤0.01 → 0, 그 외 raw * 100
    pub fn peak_volume(&mut self) -> u8 {
        let raw = match unsafe { self.meter.GetPeakValue() } {
            Ok(v) => v,
            Err(_) => {
                // Device unplugged/disabled: ask for a rebuild.
                self.broken = true;
                0.0
            }
        };

        let level = if raw <= 0.01 { 0.0 } else { raw };

        (level * 100.0) as u8
    }
}

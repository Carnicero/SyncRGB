use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Config {
    pub device: DeviceConfig,
    pub capture: CaptureConfig,
    pub sync: SyncConfig,
    #[serde(default)]
    pub effect: EffectConfig,
    #[serde(default)]
    pub app: AppConfig,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct DeviceConfig {
    pub com_port: String,
    pub wire_map: String,
    pub display_size: u32,
    pub lamps_amount: u32,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct CaptureConfig {
    pub fps: u32,
    /// Legacy: monitor position in the list (used when monitor_name is empty).
    pub monitor: u32,
    pub sample_width: u32,
    /// Monitor GDI device name, e.g. `\\.\DISPLAY1`. Empty = use `monitor`.
    #[serde(default)]
    pub monitor_name: String,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct SyncConfig {
    pub speed: u32,
    pub brightness: u8,
    #[serde(default = "default_gamma")]
    pub gamma: f32,
    #[serde(default = "default_saturation")]
    pub saturation: f32,
    #[serde(default = "default_true")]
    pub light_compression: bool,
    #[serde(default = "default_true")]
    pub smoothing: bool,
    #[serde(default)]
    pub reverse: bool,
    #[serde(default = "default_edge_number")]
    pub edge_number: u8,
    /// LEDs per strip edge. All 0 = split `lamps_amount` automatically by
    /// the screen's aspect ratio. `leds_bottom` is used only with 4 edges.
    #[serde(default)]
    pub leds_left: u32,
    #[serde(default)]
    pub leds_top: u32,
    #[serde(default)]
    pub leds_right: u32,
    #[serde(default)]
    pub leds_bottom: u32,

    // ── Capture area / mapping ──
    /// Part of the screen to analyse.
    #[serde(default)]
    pub capture_area: CaptureArea,
    /// Custom area margins, % of the screen (used with capture_area = custom).
    #[serde(default)]
    pub area_margin_left: f32,
    #[serde(default)]
    pub area_margin_top: f32,
    #[serde(default)]
    pub area_margin_right: f32,
    #[serde(default)]
    pub area_margin_bottom: f32,
    /// Detect letterbox / pillarbox bars automatically (experimental).
    #[serde(default)]
    pub auto_black_bars: bool,
    /// How the area is turned into LED colors.
    #[serde(default)]
    pub mapping: MappingMode,
    /// Edges mode: how far in each LED looks, % of the area's smaller side.
    #[serde(default = "default_depth")]
    pub depth: f32,
    /// Radial mode: region shape.
    #[serde(default)]
    pub region_shape: RegionShape,
    /// Radial mode, custom shape: aspect ratio width : height.
    #[serde(default = "default_aspect_w")]
    pub region_aspect_w: f32,
    #[serde(default = "default_aspect_h")]
    pub region_aspect_h: f32,
    /// Radial mode: region size, % of the largest that fits.
    #[serde(default = "default_region_size")]
    pub region_size: f32,
    /// Radial mode: band each LED reads, % of the region radius (from its border inwards).
    #[serde(default = "default_radial_band")]
    pub radial_band: f32,
}

#[derive(Debug, Deserialize, Serialize, Clone, Copy, PartialEq, Default)]
#[serde(rename_all = "snake_case")]
pub enum CaptureArea {
    #[default]
    Full,
    Ratio16x9,
    Ratio21x9,
    Ratio32x9,
    Ratio4x3,
    Custom,
}

#[derive(Debug, Deserialize, Serialize, Clone, Copy, PartialEq, Default)]
#[serde(rename_all = "snake_case")]
pub enum MappingMode {
    #[default]
    Edges,
    Radial,
    Average,
    Dominant,
}

#[derive(Debug, Deserialize, Serialize, Clone, Copy, PartialEq, Default)]
#[serde(rename_all = "snake_case")]
pub enum RegionShape {
    #[default]
    Circle,
    Square,
    Ratio4x3,
    Ratio16x9,
    Ratio21x9,
    Custom,
}

/// LED 동작 모드
#[derive(Debug, Deserialize, Serialize, Clone, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum LedMode {
    Sync,
    Dynamic,
    Sound,
    Static,
    Off,
}

impl Default for LedMode {
    fn default() -> Self { Self::Sync }
}

/// 음악 반응 소스
#[derive(Debug, Deserialize, Serialize, Clone, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum RhythmSource {
    Controller,
    Computer,
}

impl Default for RhythmSource {
    fn default() -> Self { Self::Controller }
}

/// UI 언어
#[derive(Debug, Deserialize, Serialize, Clone, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Language {
    Auto,
    En,
    Ko,
    Pt,
}

impl Default for Language {
    fn default() -> Self { Self::Auto }
}

/// 소프트웨어 동적 효과 (단색)
#[derive(Debug, Deserialize, Serialize, Clone, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum SoftEffect {
    None,
    Breathe,
    Rotate,
}

impl Default for SoftEffect {
    fn default() -> Self { Self::None }
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct EffectConfig {
    #[serde(default)]
    pub mode: LedMode,
    #[serde(default)]
    pub dynamic_index: u8,
    #[serde(default)]
    pub sound_index: u8,
    #[serde(default)]
    pub color_r: u8,
    #[serde(default)]
    pub color_g: u8,
    #[serde(default = "default_255")]
    pub color_b: u8,
    #[serde(default = "default_50")]
    pub effect_speed: u8,
    #[serde(default)]
    pub rhythm_source: RhythmSource,
    #[serde(default)]
    pub soft_effect: SoftEffect,
    /// Output device for "Computer" rhythm. Empty = follow Windows default.
    #[serde(default)]
    pub audio_device: String,
    /// PC-audio effects: intensity (gain on the level), 0.25..3.0.
    #[serde(default = "default_audio_gain")]
    pub audio_gain: f32,
    /// PC-audio effects: frames per second sent to the strip, 10..50.
    #[serde(default = "default_audio_fps")]
    pub audio_fps: u32,
}

impl Default for EffectConfig {
    fn default() -> Self {
        Self {
            mode: LedMode::Sync,
            dynamic_index: 0,
            sound_index: 0,
            color_r: 0,
            color_g: 0,
            color_b: 255,
            effect_speed: 50,
            rhythm_source: RhythmSource::Controller,
            soft_effect: SoftEffect::None,
            audio_device: String::new(),
            audio_gain: default_audio_gain(),
            audio_fps: default_audio_fps(),
        }
    }
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct AppConfig {
    #[serde(default)]
    pub autostart: bool,
    #[serde(default)]
    pub show_console: bool,
    #[serde(default)]
    pub language: Language,
    #[serde(default)]
    pub turn_off_on_sleep: bool,
    #[serde(default)]
    pub turn_off_on_black: bool,
    /// Closing the settings window also quits SyncRGB (and turns the LEDs off).
    #[serde(default)]
    pub quit_on_settings_close: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            autostart: false,
            show_console: false,
            language: Language::Auto,
            turn_off_on_sleep: false,
            turn_off_on_black: false,
            quit_on_settings_close: false,
        }
    }
}

fn default_gamma() -> f32 { 1.0 }
fn default_saturation() -> f32 { 1.0 }
fn default_true() -> bool { true }
fn default_edge_number() -> u8 { 3 }
fn default_depth() -> f32 { 8.0 }
fn default_aspect_w() -> f32 { 16.0 }
fn default_aspect_h() -> f32 { 9.0 }
fn default_region_size() -> f32 { 60.0 }
fn default_radial_band() -> f32 { 35.0 }
fn default_255() -> u8 { 255 }
fn default_50() -> u8 { 50 }
fn default_audio_gain() -> f32 { 1.0 }
fn default_audio_fps() -> u32 { 25 }

impl SyncConfig {
    pub fn edge_leds(&self) -> crate::color::extractor::EdgeLeds {
        crate::color::extractor::EdgeLeds {
            left: self.leds_left,
            top: self.leds_top,
            right: self.leds_right,
            bottom: if self.edge_number >= 4 { self.leds_bottom } else { 0 },
        }
    }

    pub fn area(&self) -> crate::color::extractor::Area {
        use crate::color::extractor::Area;
        match self.capture_area {
            CaptureArea::Full => Area::Full,
            CaptureArea::Ratio16x9 => Area::Aspect(16.0 / 9.0),
            CaptureArea::Ratio21x9 => Area::Aspect(21.0 / 9.0),
            CaptureArea::Ratio32x9 => Area::Aspect(32.0 / 9.0),
            CaptureArea::Ratio4x3 => Area::Aspect(4.0 / 3.0),
            CaptureArea::Custom => Area::Margins {
                l: self.area_margin_left / 100.0,
                t: self.area_margin_top / 100.0,
                r: self.area_margin_right / 100.0,
                b: self.area_margin_bottom / 100.0,
            },
        }
    }

    pub fn shape(&self) -> crate::color::extractor::Shape {
        use crate::color::extractor::Shape;
        match self.region_shape {
            RegionShape::Circle => Shape::Circle,
            RegionShape::Square => Shape::Rect(1.0),
            RegionShape::Ratio4x3 => Shape::Rect(4.0 / 3.0),
            RegionShape::Ratio16x9 => Shape::Rect(16.0 / 9.0),
            RegionShape::Ratio21x9 => Shape::Rect(21.0 / 9.0),
            RegionShape::Custom => Shape::Rect(self.region_aspect_w.max(0.1) / self.region_aspect_h.max(0.1)),
        }
    }

    /// True when the user set the LED count per edge manually.
    pub fn has_manual_edges(&self) -> bool {
        self.edge_leds().total() > 0
    }

    pub fn interval_ms(&self) -> u64 {
        self.speed as u64 + 20
    }
}

impl Config {
    /// LEDs actually driven: the per-edge sum when set, else `lamps_amount`.
    pub fn effective_lamps(&self) -> u32 {
        if self.sync.has_manual_edges() {
            self.sync.edge_leds().total().min(254)
        } else {
            self.device.lamps_amount
        }
    }

    /// Settings for the screen -> LED color extractor.
    pub fn extract_settings(&self) -> crate::color::extractor::ExtractSettings {
        use crate::color::extractor::{ExtractSettings, Mapping};
        let s = &self.sync;
        ExtractSettings {
            lamp_count: self.effective_lamps(),
            edge_number: s.edge_number,
            reverse: s.reverse,
            edges: s.edge_leds(),
            smoothing: s.smoothing,
            area: s.area(),
            auto_bars: s.auto_black_bars,
            mapping: match s.mapping {
                MappingMode::Edges => Mapping::Edges,
                MappingMode::Radial => Mapping::Radial,
                MappingMode::Average => Mapping::Average,
                MappingMode::Dominant => Mapping::Dominant,
            },
            depth: (s.depth / 100.0).clamp(0.005, 0.5),
            shape: s.shape(),
            region_size: (s.region_size / 100.0).clamp(0.05, 1.0),
            radial_band: (s.radial_band / 100.0).clamp(0.02, 1.0),
        }
    }

    pub fn load(path: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        let content = std::fs::read_to_string(path)?;
        let config: Config = toml::from_str(&content)?;
        Ok(config)
    }

    pub fn load_or_default() -> Self {
        let exe_dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.to_path_buf()));

        let candidates = [
            exe_dir.as_ref().map(|d| d.join("config.toml")),
            Some(Path::new("config.toml").to_path_buf()),
        ];

        for candidate in candidates.iter().flatten() {
            if candidate.exists() {
                match Self::load(candidate) {
                    Ok(cfg) => {
                        log::debug!("설정 로드 완료: {}", candidate.display());
                        return cfg;
                    }
                    Err(e) => {
                        log::warn!("설정 파일 파싱 실패 ({}): {}", candidate.display(), e);
                    }
                }
            }
        }

        log::info!("config.toml 없음, 기본 설정 사용");
        Self::default()
    }

    pub fn config_path() -> PathBuf {
        let exe_dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.to_path_buf()));

        if let Some(ref dir) = exe_dir {
            let path = dir.join("config.toml");
            if path.exists() {
                return path;
            }
        }

        let cwd_path = PathBuf::from("config.toml");
        if cwd_path.exists() {
            return cwd_path;
        }

        exe_dir
            .map(|d| d.join("config.toml"))
            .unwrap_or_else(|| PathBuf::from("config.toml"))
    }

    pub fn save(&self, path: &Path) -> Result<(), Box<dyn std::error::Error>> {
        let header = "# SyncRGB 설정 파일\n\n";
        let content = toml::to_string_pretty(self)?;
        std::fs::write(path, format!("{}{}", header, content))?;
        Ok(())
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            device: DeviceConfig {
                com_port: "auto".into(),
                wire_map: "RGB".into(),
                display_size: 27,
                lamps_amount: 65,
            },
            capture: CaptureConfig {
                fps: 30,
                monitor: 0,
                sample_width: 50,
                monitor_name: String::new(),
            },
            sync: SyncConfig {
                speed: 0,
                brightness: 255,
                gamma: 1.0,
                saturation: 1.0,
                light_compression: true,
                smoothing: true,
                reverse: false,
                edge_number: 3,
                leds_left: 0,
                leds_top: 0,
                leds_right: 0,
                leds_bottom: 0,
                capture_area: CaptureArea::Full,
                area_margin_left: 0.0,
                area_margin_top: 0.0,
                area_margin_right: 0.0,
                area_margin_bottom: 0.0,
                auto_black_bars: false,
                mapping: MappingMode::Edges,
                depth: default_depth(),
                region_shape: RegionShape::Circle,
                region_aspect_w: default_aspect_w(),
                region_aspect_h: default_aspect_h(),
                region_size: default_region_size(),
                radial_band: default_radial_band(),
            },
            effect: EffectConfig::default(),
            app: AppConfig::default(),
        }
    }
}

// ── 자동 시작 (레지스트리) ──

const REG_RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const REG_APPROVED_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
const REG_VALUE_NAME: &str = "SyncRGB";

pub fn set_autostart(enable: bool) -> Result<(), Box<dyn std::error::Error>> {
    use winreg::enums::*;
    use winreg::RegKey;

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);

    if enable {
        let exe = std::env::current_exe()?;
        // Run 키에 등록
        let run_key = hkcu.open_subkey_with_flags(REG_RUN_KEY, KEY_WRITE)?;
        run_key.set_value(REG_VALUE_NAME, &exe.to_string_lossy().as_ref())?;
        // StartupApproved에 활성화 상태로 등록 (0x02 = enabled)
        if let Ok(approved_key) = hkcu.open_subkey_with_flags(REG_APPROVED_KEY, KEY_WRITE) {
            let enabled = winreg::RegValue {
                vtype: RegType::REG_BINARY,
                bytes: vec![0x02, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            };
            approved_key.set_raw_value(REG_VALUE_NAME, &enabled).ok();
        }
        log::info!("자동 시작 등록 완료 (레지스트리 + StartupApproved)");
    } else {
        if let Ok(run_key) = hkcu.open_subkey_with_flags(REG_RUN_KEY, KEY_WRITE) {
            run_key.delete_value(REG_VALUE_NAME).ok();
        }
        if let Ok(approved_key) = hkcu.open_subkey_with_flags(REG_APPROVED_KEY, KEY_WRITE) {
            approved_key.delete_value(REG_VALUE_NAME).ok();
        }
        log::info!("자동 시작 해제 완료");
    }

    // 기존 Task Scheduler 항목 정리
    cleanup_legacy_task();

    Ok(())
}

pub fn is_autostart_enabled() -> bool {
    use winreg::enums::*;
    use winreg::RegKey;

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let has_run = hkcu.open_subkey(REG_RUN_KEY)
        .and_then(|key| key.get_value::<String, _>(REG_VALUE_NAME))
        .is_ok();
    if !has_run { return false; }

    // StartupApproved에서 비활성화(0x01) 여부 확인
    if let Ok(approved) = hkcu.open_subkey(REG_APPROVED_KEY) {
        if let Ok(val) = approved.get_raw_value(REG_VALUE_NAME) {
            if !val.bytes.is_empty() && val.bytes[0] & 0x01 != 0 && val.bytes[0] & 0x02 == 0 {
                return false; // 사용자가 작업 관리자에서 비활성화
            }
        }
    }
    true
}

/// 기존 Task Scheduler 항목 정리 (마이그레이션)
fn cleanup_legacy_task() {
    use std::os::windows::process::CommandExt;
    let _ = std::process::Command::new("schtasks")
        .args(["/delete", "/tn", "SyncRGB", "/f"])
        .creation_flags(0x08000000) // CREATE_NO_WINDOW
        .output();
}

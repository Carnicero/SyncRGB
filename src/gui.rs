use eframe::egui;
use std::path::PathBuf;

use crate::config::{self, CaptureArea, Config, LedMode, MappingMode, RegionShape, RhythmSource, SoftEffect};

const WIRE_MAPS: &[&str] = &["RGB", "RBG", "GRB", "GBR", "BRG", "BGR"];

// ── 다국어 (Locale) ──

pub struct Locale {
    pub tab_sync: &'static str,
    pub tab_dynamic: &'static str,
    pub tab_sound: &'static str,
    pub tab_static: &'static str,
    pub led_on: &'static str,
    pub led_off: &'static str,
    pub led_off_msg: &'static str,
    pub led_off_hint: &'static str,
    pub brightness: &'static str,
    pub settings: &'static str,
    pub applied: &'static str,
    pub save_failed_prefix: &'static str,
    pub failed_keyword: &'static str,
    pub sync_speed: &'static str,
    pub speed_fastest: &'static str,
    pub speed_fast: &'static str,
    pub speed_normal: &'static str,
    pub speed_slow: &'static str,
    pub color_processing: &'static str,
    pub saturation: &'static str,
    pub gamma: &'static str,
    pub light_compression: &'static str,
    pub smoothing: &'static str,
    pub led_layout: &'static str,
    pub direction: &'static str,
    pub dir_ltr: &'static str,
    pub dir_rtl: &'static str,
    pub edges: &'static str,
    pub edges_3: &'static str,
    pub edges_4: &'static str,
    pub leds_per_edge: &'static str,
    pub leds_per_edge_hint: &'static str,
    pub edge_left: &'static str,
    pub edge_top: &'static str,
    pub edge_right: &'static str,
    pub edge_bottom: &'static str,
    pub pattern_hint: &'static str,
    pub effect_speed: &'static str,
    pub sound_source: &'static str,
    pub source_controller: &'static str,
    pub source_computer: &'static str,
    pub audio_device: &'static str,
    pub audio_device_default: &'static str,
    pub audio_device_refresh: &'static str,
    pub audio_intensity: &'static str,
    pub audio_fps: &'static str,
    pub color_adjust: &'static str,
    pub quick_select: &'static str,
    pub static_animation: &'static str,
    pub anim_none: &'static str,
    pub anim_breathe: &'static str,
    pub anim_rotate: &'static str,
    pub speed: &'static str,
    pub device: &'static str,
    pub led_count: &'static str,
    pub monitor_label: &'static str,
    pub capture_fps: &'static str,
    pub app_section: &'static str,
    pub autostart: &'static str,
    pub autostart_failed_prefix: &'static str,
    pub save_settings: &'static str,
    pub dynamic_effects: &'static [&'static str],
    pub sound_effects: &'static [&'static str],
    pub color_presets: &'static [(&'static str, [u8; 3])],
    pub tray_pause: &'static str,
    pub tray_resume: &'static str,
    pub tray_settings: &'static str,
    pub tray_reset_usb: &'static str,
    pub tray_quit: &'static str,
    pub tray_paused_tooltip: &'static str,
    pub language_label: &'static str,
    pub lang_auto: &'static str,
    pub turn_off_on_sleep: &'static str,
    pub turn_off_on_black: &'static str,
    pub capture_section: &'static str,
    pub capture_area: &'static str,
    pub area_full: &'static str,
    pub area_custom: &'static str,
    pub margins: &'static str,
    pub auto_bars: &'static str,
    pub experimental: &'static str,
    pub auto_bars_hint: &'static str,
    pub mapping_label: &'static str,
    pub map_edges: &'static str,
    pub map_radial: &'static str,
    pub map_average: &'static str,
    pub map_dominant: &'static str,
    pub dominant_hint: &'static str,
    pub depth: &'static str,
    pub region_shape: &'static str,
    pub shape_circle: &'static str,
    pub shape_square: &'static str,
    pub region_size: &'static str,
    pub radial_band: &'static str,
    pub aspect_label: &'static str,
    pub preview_hint: &'static str,
    pub quit_app: &'static str,
    pub quit_on_close: &'static str,
    pub quit_not_running: &'static str,
    pub live_section: &'static str,
    pub st_ok: &'static str,
    pub st_fallback: &'static str,
    pub st_waiting: &'static str,
    pub st_idle: &'static str,
    pub st_starting: &'static str,
    pub st_not_running: &'static str,
    pub monitor_primary: &'static str,
    pub monitor_missing: &'static str,
}

static KO: Locale = Locale {
    tab_sync: "화면 동기화",
    tab_dynamic: "동적 효과",
    tab_sound: "음악 반응",
    tab_static: "단색",
    led_on: "LED ON",
    led_off: "LED OFF",
    led_off_msg: "LED가 꺼져 있습니다",
    led_off_hint: "모드 탭을 클릭하면 LED가 자동으로 켜집니다",
    brightness: "밝기:",
    settings: "설정",
    applied: "적용됨",
    save_failed_prefix: "저장 실패: ",
    failed_keyword: "실패",
    sync_speed: "동기화 속도",
    speed_fastest: "극빠름",
    speed_fast: "빠름",
    speed_normal: "보통",
    speed_slow: "느림",
    color_processing: "색상 처리",
    saturation: "채도",
    gamma: "감마",
    light_compression: "광량 압축 (USB 전력 최적화)",
    smoothing: "부드러운 전환 (스무딩)",
    led_layout: "LED 배치",
    direction: "방향:",
    dir_ltr: "왼쪽 → 오른쪽",
    dir_rtl: "오른쪽 → 왼쪽",
    edges: "변 수:",
    edges_3: "3면 (상/좌/우)",
    edges_4: "4면",
    leds_per_edge: "변별 LED 개수:",
    leds_per_edge_hint: "모두 0 = 화면 비율로 자동 분배",
    edge_left: "좌",
    edge_top: "상",
    edge_right: "우",
    edge_bottom: "하",
    pattern_hint: "패턴을 선택하면 즉시 적용됩니다",
    effect_speed: "효과 속도",
    sound_source: "음악 소스",
    source_controller: "컨트롤러 (내장 마이크)",
    source_computer: "컴퓨터 (PC 오디오)",
    audio_device: "출력 장치:",
    audio_device_default: "Windows 기본 장치 (자동 전환)",
    audio_device_refresh: "새로고침",
    audio_intensity: "강도",
    audio_fps: "업데이트 (fps)",
    color_adjust: "색상 조절",
    quick_select: "빠른 선택",
    static_animation: "단색 애니메이션",
    anim_none: "없음",
    anim_breathe: "숨쉬기",
    anim_rotate: "회전",
    speed: "속도",
    device: "디바이스",
    led_count: "LED 개수:",
    monitor_label: "모니터:",
    capture_fps: "캡처 FPS:",
    app_section: "앱",
    autostart: "Windows 시작 시 자동 실행",
    autostart_failed_prefix: "자동 시작 실패: ",
    save_settings: "  설정 저장  ",
    dynamic_effects: &[
        "무지개 흐름", "숨쉬기", "컬러 체이스",
        "유성", "반짝이", "그라데이션", "마키",
    ],
    sound_effects: &[
        "리듬 웨이브", "리듬 펄스", "리듬 스펙트럼",
        "리듬 플래시", "리듬 그라데이션", "리듬 체이스", "리듬 레인보우",
    ],
    color_presets: &[
        ("빨강", [255, 0, 0]),
        ("주황", [255, 120, 0]),
        ("노랑", [255, 255, 0]),
        ("초록", [0, 255, 0]),
        ("시안", [0, 255, 255]),
        ("파랑", [0, 0, 255]),
        ("보라", [150, 0, 255]),
        ("핑크", [255, 0, 150]),
        ("흰색", [255, 255, 255]),
        ("웜 화이트", [255, 180, 100]),
    ],
    tray_pause: "일시정지",
    tray_resume: "재개",
    tray_settings: "설정",
    tray_reset_usb: "디바이스 USB 리셋",
    tray_quit: "종료",
    tray_paused_tooltip: "SyncRGB (일시정지)",
    language_label: "언어",
    lang_auto: "자동",
    turn_off_on_sleep: "모니터 절전 시 LED 끄기",
    turn_off_on_black: "검정 화면 시 LED 끄기",
    capture_section: "캡처 영역",
    capture_area: "영역:",
    area_full: "전체 화면",
    area_custom: "사용자 지정",
    margins: "여백 (%)",
    auto_bars: "검은 여백 자동 감지",
    experimental: "실험적",
    auto_bars_hint: "어두운 장면이나 여백 속 자막에서 오인식할 수 있습니다",
    mapping_label: "방식:",
    map_edges: "가장자리",
    map_radial: "중앙 (방사형)",
    map_average: "평균 색",
    map_dominant: "주요 색",
    dominant_hint: "가장 무거운 방식 (실제로는 여전히 가벼움)",
    depth: "깊이 (%)",
    region_shape: "모양:",
    shape_circle: "원",
    shape_square: "정사각형",
    region_size: "크기 (%)",
    radial_band: "읽는 범위 (%)",
    aspect_label: "비율:",
    preview_hint: "미리보기: 파랑 = 캡처 영역, 주황 = 읽는 부분",
    quit_app: "SyncRGB 종료 (LED 끄기)",
    quit_on_close: "이 창을 닫으면 SyncRGB도 종료",
    quit_not_running: "실행 중인 SyncRGB를 찾을 수 없습니다",
    live_section: "실시간 미리보기",
    st_ok: "캡처 중",
    st_fallback: "설정한 모니터를 찾을 수 없어 주 모니터를 사용 중",
    st_waiting: "화면을 기다리는 중… (2초마다 재시도)",
    st_idle: "일시정지됨",
    st_starting: "시작 중…",
    st_not_running: "SyncRGB가 실행 중이 아닙니다",
    monitor_primary: "주 모니터",
    monitor_missing: "연결되지 않음",
};

static EN: Locale = Locale {
    tab_sync: "Screen Sync",
    tab_dynamic: "Dynamic Effects",
    tab_sound: "Sound Reactive",
    tab_static: "Static Color",
    led_on: "LED ON",
    led_off: "LED OFF",
    led_off_msg: "LEDs are turned off",
    led_off_hint: "Click a mode tab to turn LEDs on",
    brightness: "Brightness:",
    settings: "Settings",
    applied: "Applied",
    save_failed_prefix: "Save failed: ",
    failed_keyword: "failed",
    sync_speed: "Sync Speed",
    speed_fastest: "Fastest",
    speed_fast: "Fast",
    speed_normal: "Normal",
    speed_slow: "Slow",
    color_processing: "Color Processing",
    saturation: "Saturation",
    gamma: "Gamma",
    light_compression: "Light Compression (USB power opt.)",
    smoothing: "Smooth Transition (Smoothing)",
    led_layout: "LED Layout",
    direction: "Direction:",
    dir_ltr: "Left → Right",
    dir_rtl: "Right → Left",
    edges: "Edges:",
    edges_3: "3 sides (Top/Left/Right)",
    edges_4: "4 sides",
    leds_per_edge: "LEDs per edge:",
    leds_per_edge_hint: "All 0 = split automatically by screen aspect ratio",
    edge_left: "Left",
    edge_top: "Top",
    edge_right: "Right",
    edge_bottom: "Bottom",
    pattern_hint: "Select a pattern to apply instantly",
    effect_speed: "Effect Speed",
    sound_source: "Sound Source",
    source_controller: "Controller (Built-in Mic)",
    source_computer: "Computer (PC Audio)",
    audio_device: "Output device:",
    audio_device_default: "Windows default (follows changes)",
    audio_device_refresh: "Refresh",
    audio_intensity: "Intensity",
    audio_fps: "Update rate (fps)",
    color_adjust: "Color Adjustment",
    quick_select: "Quick Select",
    static_animation: "Static Animation",
    anim_none: "None",
    anim_breathe: "Breathe",
    anim_rotate: "Rotate",
    speed: "Speed",
    device: "Device",
    led_count: "LED Count:",
    monitor_label: "Monitor:",
    capture_fps: "Capture FPS:",
    app_section: "App",
    autostart: "Start with Windows",
    autostart_failed_prefix: "Autostart failed: ",
    save_settings: "  Save Settings  ",
    dynamic_effects: &[
        "Rainbow Flow", "Breathing", "Color Chase",
        "Meteor", "Sparkle", "Gradient", "Marquee",
    ],
    sound_effects: &[
        "Rhythm Wave", "Rhythm Pulse", "Rhythm Spectrum",
        "Rhythm Flash", "Rhythm Gradient", "Rhythm Chase", "Rhythm Rainbow",
    ],
    color_presets: &[
        ("Red", [255, 0, 0]),
        ("Orange", [255, 120, 0]),
        ("Yellow", [255, 255, 0]),
        ("Green", [0, 255, 0]),
        ("Cyan", [0, 255, 255]),
        ("Blue", [0, 0, 255]),
        ("Purple", [150, 0, 255]),
        ("Pink", [255, 0, 150]),
        ("White", [255, 255, 255]),
        ("Warm White", [255, 180, 100]),
    ],
    tray_pause: "Pause",
    tray_resume: "Resume",
    tray_settings: "Settings",
    tray_reset_usb: "Reset device USB",
    tray_quit: "Quit",
    tray_paused_tooltip: "SyncRGB (Paused)",
    language_label: "Language",
    lang_auto: "Auto",
    turn_off_on_sleep: "Turn off LEDs on monitor sleep",
    turn_off_on_black: "Turn off LEDs on black screen",
    capture_section: "Capture Area",
    capture_area: "Area:",
    area_full: "Full screen",
    area_custom: "Custom",
    margins: "Margins (%)",
    auto_bars: "Detect black bars automatically",
    experimental: "Experimental",
    auto_bars_hint: "May misfire on dark scenes or subtitles inside the bars",
    mapping_label: "Mode:",
    map_edges: "Edges",
    map_radial: "Center (radial)",
    map_average: "Average color",
    map_dominant: "Dominant color",
    dominant_hint: "Heaviest mode (still light in practice)",
    depth: "Depth (%)",
    region_shape: "Shape:",
    shape_circle: "Circle",
    shape_square: "Square",
    region_size: "Size (%)",
    radial_band: "Band read (%)",
    aspect_label: "Ratio:",
    preview_hint: "Preview: blue = capture area, orange = what the LEDs read",
    quit_app: "Quit SyncRGB (LEDs off)",
    quit_on_close: "Closing this window also quits SyncRGB",
    quit_not_running: "No running SyncRGB found",
    live_section: "Live Preview",
    st_ok: "Capturing",
    st_fallback: "Selected monitor not found — using the primary monitor",
    st_waiting: "Waiting for the screen… (retrying every 2 s)",
    st_idle: "Paused",
    st_starting: "Starting…",
    st_not_running: "SyncRGB is not running",
    monitor_primary: "primary",
    monitor_missing: "not connected",
};

static PT: Locale = Locale {
    tab_sync: "Sincronizar tela",
    tab_dynamic: "Efeitos dinâmicos",
    tab_sound: "Reagir ao som",
    tab_static: "Cor fixa",
    led_on: "LED ON",
    led_off: "LED OFF",
    led_off_msg: "Os LEDs estão desligados",
    led_off_hint: "Clique numa aba de modo para ligar os LEDs",
    brightness: "Brilho:",
    settings: "Configurações",
    applied: "Aplicado",
    save_failed_prefix: "Falha ao salvar: ",
    failed_keyword: "falha",
    sync_speed: "Velocidade de sincronização",
    speed_fastest: "Máxima",
    speed_fast: "Rápida",
    speed_normal: "Normal",
    speed_slow: "Lenta",
    color_processing: "Processamento de cor",
    saturation: "Saturação",
    gamma: "Gama",
    light_compression: "Compressão de luz (economia de energia USB)",
    smoothing: "Transição suave",
    led_layout: "Disposição dos LEDs",
    direction: "Direção:",
    dir_ltr: "Esquerda → Direita",
    dir_rtl: "Direita → Esquerda",
    edges: "Lados:",
    edges_3: "3 lados (topo/esq./dir.)",
    edges_4: "4 lados",
    leds_per_edge: "LEDs por lado:",
    leds_per_edge_hint: "Tudo 0 = dividir automaticamente pela proporção da tela",
    edge_left: "Esq.",
    edge_top: "Topo",
    edge_right: "Dir.",
    edge_bottom: "Base",
    pattern_hint: "Escolha um padrão para aplicar na hora",
    effect_speed: "Velocidade do efeito",
    sound_source: "Fonte de som",
    source_controller: "Controlador (microfone embutido)",
    source_computer: "Computador (áudio do PC)",
    audio_device: "Dispositivo de saída:",
    audio_device_default: "Padrão do Windows (segue mudanças)",
    audio_device_refresh: "Atualizar",
    audio_intensity: "Intensidade",
    audio_fps: "Atualização (fps)",
    color_adjust: "Ajuste de cor",
    quick_select: "Seleção rápida",
    static_animation: "Animação da cor fixa",
    anim_none: "Nenhuma",
    anim_breathe: "Respirar",
    anim_rotate: "Girar",
    speed: "Velocidade",
    device: "Dispositivo",
    led_count: "Quantidade de LEDs:",
    monitor_label: "Monitor:",
    capture_fps: "FPS de captura:",
    app_section: "Aplicativo",
    autostart: "Iniciar com o Windows",
    autostart_failed_prefix: "Falha ao configurar início automático: ",
    save_settings: "  Salvar configurações  ",
    dynamic_effects: &[
        "Fluxo arco-íris", "Respiração", "Perseguição de cor",
        "Meteoro", "Brilhos", "Degradê", "Letreiro",
    ],
    sound_effects: &[
        "Ritmo onda", "Ritmo pulso", "Ritmo espectro",
        "Ritmo flash", "Ritmo degradê", "Ritmo perseguição", "Ritmo arco-íris",
    ],
    color_presets: &[
        ("Vermelho", [255, 0, 0]),
        ("Laranja", [255, 120, 0]),
        ("Amarelo", [255, 255, 0]),
        ("Verde", [0, 255, 0]),
        ("Ciano", [0, 255, 255]),
        ("Azul", [0, 0, 255]),
        ("Roxo", [150, 0, 255]),
        ("Rosa", [255, 0, 150]),
        ("Branco", [255, 255, 255]),
        ("Branco quente", [255, 180, 100]),
    ],
    tray_pause: "Pausar",
    tray_resume: "Retomar",
    tray_settings: "Configurações",
    tray_reset_usb: "Reiniciar USB do dispositivo",
    tray_quit: "Sair",
    tray_paused_tooltip: "SyncRGB (pausado)",
    language_label: "Idioma",
    lang_auto: "Automático",
    turn_off_on_sleep: "Desligar LEDs quando o monitor dormir",
    turn_off_on_black: "Desligar LEDs com tela preta",
    capture_section: "Área de captura",
    capture_area: "Área:",
    area_full: "Tela inteira",
    area_custom: "Personalizada",
    margins: "Margens (%)",
    auto_bars: "Detectar barras pretas automaticamente",
    experimental: "Experimental",
    auto_bars_hint: "Pode errar em cenas escuras ou com legendas dentro das barras",
    mapping_label: "Modo:",
    map_edges: "Bordas",
    map_radial: "Centro (radial)",
    map_average: "Cor média",
    map_dominant: "Cor dominante",
    dominant_hint: "O modo mais pesado (ainda leve na prática)",
    depth: "Profundidade (%)",
    region_shape: "Forma:",
    shape_circle: "Círculo",
    shape_square: "Quadrado",
    region_size: "Tamanho (%)",
    radial_band: "Faixa lida (%)",
    aspect_label: "Proporção:",
    preview_hint: "Prévia: azul = área de captura, laranja = o que os LEDs leem",
    quit_app: "Sair do SyncRGB (apaga os LEDs)",
    quit_on_close: "Fechar esta janela também encerra o SyncRGB",
    quit_not_running: "Nenhum SyncRGB em execução encontrado",
    live_section: "Pré-visualização ao vivo",
    st_ok: "Capturando",
    st_fallback: "Monitor selecionado não encontrado — usando o principal",
    st_waiting: "Aguardando a tela… (nova tentativa a cada 2 s)",
    st_idle: "Pausado",
    st_starting: "Iniciando…",
    st_not_running: "O SyncRGB não está em execução",
    monitor_primary: "principal",
    monitor_missing: "não conectado",
};

pub fn resolve_locale(lang: &crate::config::Language) -> &'static Locale {
    use crate::config::Language;
    match lang {
        Language::Ko => &KO,
        Language::En => &EN,
        Language::Pt => &PT,
        Language::Auto => {
            use windows::Win32::Globalization::GetUserDefaultUILanguage;
            let lang_id = unsafe { GetUserDefaultUILanguage() };
            match lang_id & 0x3FF {
                0x12 => &KO, // LANG_KOREAN
                0x16 => &PT, // LANG_PORTUGUESE
                _ => &EN,
            }
        }
    }
}

pub fn detect_locale() -> &'static Locale {
    let config = crate::config::Config::load_or_default();
    resolve_locale(&config.app.language)
}

/// 설정 GUI를 별도 프로세스로 실행
pub fn open_settings() {
    if let Ok(exe) = std::env::current_exe() {
        if let Err(e) = std::process::Command::new(exe).arg("--settings").spawn() {
            log::error!("Failed to open settings GUI: {}", e);
        }
    }
}

/// RGB 스펙트럼 링 아이콘 RGBA 데이터 생성
pub fn generate_rgb_icon(size: u32) -> Vec<u8> {
    let mut rgba = vec![0u8; (size * size * 4) as usize];
    let c = size as f32 / 2.0;
    let outer_r = c - 0.5;
    let inner_r = outer_r * 0.5;
    let aa = if size <= 16 { 0.8 } else { 1.2 };

    for y in 0..size {
        for x in 0..size {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;
            let dx = px - c;
            let dy = py - c;
            let dist = (dx * dx + dy * dy).sqrt();
            let idx = ((y * size + x) * 4) as usize;

            let outer_mask = icon_smoothstep(outer_r + aa, outer_r - aa, dist);
            let inner_mask = icon_smoothstep(inner_r - aa, inner_r + aa, dist);
            let alpha = outer_mask * inner_mask;

            if alpha > 0.001 {
                let angle = dx.atan2(-dy);
                let hue = (angle.to_degrees() + 360.0) % 360.0;
                let (r, g, b) = icon_hsl_to_rgb(hue, 1.0, 0.5);
                rgba[idx] = r;
                rgba[idx + 1] = g;
                rgba[idx + 2] = b;
                rgba[idx + 3] = (alpha * 255.0) as u8;
            }
        }
    }
    rgba
}

fn icon_smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn icon_hsl_to_rgb(h: f32, s: f32, l: f32) -> (u8, u8, u8) {
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = l - c / 2.0;
    let (r1, g1, b1) = if h < 60.0 {
        (c, x, 0.0)
    } else if h < 120.0 {
        (x, c, 0.0)
    } else if h < 180.0 {
        (0.0, c, x)
    } else if h < 240.0 {
        (0.0, x, c)
    } else if h < 300.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };
    (
        ((r1 + m) * 255.0) as u8,
        ((g1 + m) * 255.0) as u8,
        ((b1 + m) * 255.0) as u8,
    )
}

/// --settings 모드 진입점
pub fn run_settings_window() {
    let locale = detect_locale();
    let config_path = Config::config_path();
    let config = Config::load(&config_path).unwrap_or_default();
    let app = SettingsGui::new(config, config_path, locale);

    let icon_data = generate_rgb_icon(32);
    let icon = egui::IconData { rgba: icon_data, width: 32, height: 32 };

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([500.0, 620.0])
            .with_min_inner_size([460.0, 480.0])
            .with_resizable(true)
            .with_icon(icon),
        ..Default::default()
    };

    if let Err(e) = eframe::run_native(
        "SyncRGB",
        options,
        Box::new(|cc| {
            setup_fonts(&cc.egui_ctx);
            setup_style(&cc.egui_ctx);
            Ok(Box::new(app))
        }),
    ) {
        eprintln!("GUI failed: {}", e);
    }
}

fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    if let Ok(data) = std::fs::read("C:\\Windows\\Fonts\\malgun.ttf") {
        fonts.font_data.insert("malgun".into(), egui::FontData::from_owned(data).into());
        fonts.families.get_mut(&egui::FontFamily::Proportional).unwrap().insert(0, "malgun".into());
    }
    ctx.set_fonts(fonts);
}

fn setup_style(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    style.spacing.button_padding = egui::vec2(12.0, 6.0);
    style.visuals.widgets.inactive.rounding = egui::Rounding::same(6.0);
    style.visuals.widgets.hovered.rounding = egui::Rounding::same(6.0);
    style.visuals.widgets.active.rounding = egui::Rounding::same(6.0);
    ctx.set_style(style);
}

// ── 모드 탭 ──

#[derive(PartialEq, Clone, Copy)]
enum Tab {
    Sync,
    Dynamic,
    Sound,
    Static,
}

impl Tab {
    fn to_mode(self) -> LedMode {
        match self {
            Tab::Sync => LedMode::Sync,
            Tab::Dynamic => LedMode::Dynamic,
            Tab::Sound => LedMode::Sound,
            Tab::Static => LedMode::Static,
        }
    }

    fn from_mode(mode: &LedMode) -> Self {
        match mode {
            LedMode::Sync => Tab::Sync,
            LedMode::Dynamic => Tab::Dynamic,
            LedMode::Sound => Tab::Sound,
            LedMode::Static => Tab::Static,
            LedMode::Off => Tab::Sync,
        }
    }
}

// ── GUI 상태 ──

struct SettingsGui {
    config: Config,
    config_path: PathBuf,
    status_msg: String,
    status_time: f64,
    tab: Tab,
    led_on: bool,
    autostart: bool,
    show_settings: bool,
    locale: &'static Locale,
    /// Output devices for the "Computer" sound source (None = not loaded yet).
    audio_devices: Option<Vec<crate::audio::OutputDevice>>,
    /// Monitors for the picker (None = not loaded yet).
    monitors: Option<Vec<crate::capture::dxgi::MonitorInfo>>,
    /// Live status from the running app, refreshed ~4x/s.
    live: Option<crate::status::Snapshot>,
    live_read_at: f64,
    live_tex: Option<egui::TextureHandle>,
}

impl SettingsGui {
    fn new(config: Config, config_path: PathBuf, locale: &'static Locale) -> Self {
        let tab = Tab::from_mode(&config.effect.mode);
        let led_on = config.effect.mode != LedMode::Off;
        let autostart = config::is_autostart_enabled();
        Self {
            config, config_path,
            status_msg: String::new(), status_time: 0.0,
            tab, led_on, autostart,
            show_settings: false,
            locale,
            audio_devices: None,
            monitors: None,
            live: None,
            live_read_at: -1.0,
            live_tex: None,
        }
    }

    fn save_and_apply(&mut self, time: f64) {
        self.config.effect.mode = if self.led_on {
            self.tab.to_mode()
        } else {
            LedMode::Off
        };

        match self.config.save(&self.config_path) {
            Ok(()) => self.status_msg = self.locale.applied.into(),
            Err(e) => self.status_msg = format!("{}{}", self.locale.save_failed_prefix, e),
        }
        self.status_time = time;
    }
}

// ── eframe 메인 루프 ──

impl eframe::App for SettingsGui {
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if self.config.app.quit_on_settings_close {
            crate::request_app_quit();
        }
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let accent = egui::Color32::from_rgb(0, 180, 255);
        let locale = self.locale;

        // ── 상단 헤더 ──
        egui::TopBottomPanel::top("header").show(ctx, |ui| {
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                // RGB 스펙트럼 링 아이콘
                let (rect, _) = ui.allocate_exact_size(egui::vec2(26.0, 26.0), egui::Sense::hover());
                let c = rect.center();
                let segments = 24;
                let ring_outer = 11.0f32;
                let ring_inner = 6.0f32;
                for i in 0..segments {
                    let a0 = (i as f32 / segments as f32) * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
                    let a1 = ((i + 1) as f32 / segments as f32) * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
                    let hue = (i as f32 / segments as f32) * 360.0;
                    let (r, g, b) = icon_hsl_to_rgb(hue, 1.0, 0.5);
                    ui.painter().add(egui::Shape::convex_polygon(
                        vec![
                            egui::pos2(c.x + ring_inner * a0.cos(), c.y + ring_inner * a0.sin()),
                            egui::pos2(c.x + ring_outer * a0.cos(), c.y + ring_outer * a0.sin()),
                            egui::pos2(c.x + ring_outer * a1.cos(), c.y + ring_outer * a1.sin()),
                            egui::pos2(c.x + ring_inner * a1.cos(), c.y + ring_inner * a1.sin()),
                        ],
                        egui::Color32::from_rgb(r, g, b),
                        egui::Stroke::NONE,
                    ));
                }

                ui.heading(egui::RichText::new("SyncRGB").strong().size(20.0));

                // LED 켜기/끄기 토글
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let (label, color) = if self.led_on {
                        (locale.led_on, egui::Color32::from_rgb(80, 220, 80))
                    } else {
                        (locale.led_off, egui::Color32::from_rgb(160, 160, 160))
                    };
                    let btn = egui::Button::new(
                        egui::RichText::new(label).color(color).strong().size(13.0),
                    );
                    if ui.add(btn).clicked() {
                        self.led_on = !self.led_on;
                        self.save_and_apply(ui.input(|i| i.time));
                    }
                });
            });

            ui.add_space(6.0);

            // ── 모드 탭 바 ──
            ui.horizontal(|ui| {
                let tabs = [
                    (Tab::Sync, locale.tab_sync),
                    (Tab::Dynamic, locale.tab_dynamic),
                    (Tab::Sound, locale.tab_sound),
                    (Tab::Static, locale.tab_static),
                ];
                for (t, label) in tabs {
                    let selected = self.tab == t && self.led_on;
                    let text = if selected {
                        egui::RichText::new(label).strong().size(14.0).color(accent)
                    } else {
                        egui::RichText::new(label).size(14.0)
                    };
                    if ui.selectable_label(selected, text).clicked() {
                        if !self.led_on { self.led_on = true; }
                        self.tab = t;
                        self.save_and_apply(ui.input(|i| i.time));
                    }
                }
            });
            ui.separator();
        });

        // ── 하단 바: 밝기 + 설정 ──
        egui::TopBottomPanel::bottom("footer").show(ctx, |ui| {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(locale.brightness);
                let mut b = self.config.sync.brightness as f32;
                let resp = ui.add(egui::Slider::new(&mut b, 5.0..=255.0).show_value(false));
                self.config.sync.brightness = b as u8;
                ui.label(format!("{}", self.config.sync.brightness));
                if resp.drag_stopped() {
                    self.save_and_apply(ui.input(|i| i.time));
                }

                ui.separator();

                if ui.button(locale.settings).clicked() {
                    self.show_settings = !self.show_settings;
                }

                // 상태 메시지
                if !self.status_msg.is_empty() {
                    let elapsed = ui.input(|i| i.time) - self.status_time;
                    if elapsed < 2.0 {
                        let color = if self.status_msg.contains(locale.failed_keyword) {
                            egui::Color32::from_rgb(255, 100, 100)
                        } else {
                            egui::Color32::from_rgb(80, 200, 80)
                        };
                        ui.label(egui::RichText::new(&self.status_msg).color(color).size(12.0));
                    }
                }
            });
            ui.add_space(4.0);
        });

        // ── 메인 콘텐츠 ──
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                if !self.led_on {
                    ui.add_space(60.0);
                    ui.vertical_centered(|ui| {
                        ui.label(egui::RichText::new(locale.led_off_msg).size(18.0).weak());
                        ui.add_space(8.0);
                        ui.label(locale.led_off_hint);
                    });
                } else {
                    match self.tab {
                        Tab::Sync => self.draw_sync_tab(ui),
                        Tab::Dynamic => self.draw_dynamic_tab(ui),
                        Tab::Sound => self.draw_sound_tab(ui),
                        Tab::Static => self.draw_static_tab(ui),
                    }
                }

                if self.show_settings {
                    ui.add_space(12.0);
                    ui.separator();
                    self.draw_settings_section(ui);
                }
            });
        });
    }
}

// ── 각 탭 UI ──

impl SettingsGui {
    fn draw_sync_tab(&mut self, ui: &mut egui::Ui) {
        let locale = self.locale;
        ui.add_space(4.0);

        self.draw_live_preview(ui);

        section(ui, locale.sync_speed, |ui| {
            ui.horizontal(|ui| {
                for &(val, label) in &[
                    (0u32, locale.speed_fastest),
                    (10, locale.speed_fast),
                    (20, locale.speed_normal),
                    (100, locale.speed_slow),
                ] {
                    let selected = self.config.sync.speed == val;
                    let text = if selected {
                        egui::RichText::new(label).strong()
                    } else {
                        egui::RichText::new(label)
                    };
                    if ui.selectable_label(selected, text).clicked() {
                        self.config.sync.speed = val;
                        self.save_and_apply(ui.input(|i| i.time));
                    }
                }
            });
        });

        section(ui, locale.color_processing, |ui| {
            let mut changed = false;
            if ui.add(egui::Slider::new(&mut self.config.sync.saturation, 0.0..=3.0).text(locale.saturation)).drag_stopped() { changed = true; }
            if ui.add(egui::Slider::new(&mut self.config.sync.gamma, 0.1..=3.0).text(locale.gamma)).drag_stopped() { changed = true; }
            if ui.checkbox(&mut self.config.sync.light_compression, locale.light_compression).changed() { changed = true; }
            if ui.checkbox(&mut self.config.sync.smoothing, locale.smoothing).changed() { changed = true; }
            if changed { self.save_and_apply(ui.input(|i| i.time)); }
        });

        section(ui, locale.led_layout, |ui| {
            let mut changed = false;
            ui.horizontal(|ui| {
                ui.label(locale.direction);
                if ui.selectable_value(&mut self.config.sync.reverse, false, locale.dir_ltr).changed() { changed = true; }
                if ui.selectable_value(&mut self.config.sync.reverse, true, locale.dir_rtl).changed() { changed = true; }
            });
            ui.horizontal(|ui| {
                ui.label(locale.edges);
                if ui.selectable_value(&mut self.config.sync.edge_number, 3, locale.edges_3).changed() { changed = true; }
                if ui.selectable_value(&mut self.config.sync.edge_number, 4, locale.edges_4).changed() { changed = true; }
            });
            ui.label(locale.leds_per_edge);
            ui.horizontal(|ui| {
                let edge = |ui: &mut egui::Ui, label: &str, v: &mut u32| {
                    ui.label(label);
                    ui.add(egui::DragValue::new(v).range(0..=254)).changed()
                };
                if edge(ui, locale.edge_left, &mut self.config.sync.leds_left) { changed = true; }
                if edge(ui, locale.edge_top, &mut self.config.sync.leds_top) { changed = true; }
                if edge(ui, locale.edge_right, &mut self.config.sync.leds_right) { changed = true; }
                if self.config.sync.edge_number >= 4 {
                    if edge(ui, locale.edge_bottom, &mut self.config.sync.leds_bottom) { changed = true; }
                }
            });
            let total = self.config.sync.edge_leds().total();
            if total > 0 {
                ui.label(egui::RichText::new(format!("= {} LEDs", total)).size(12.0).weak());
                // Keep the device LED count in step with the per-edge layout.
                if changed && total <= 254 {
                    self.config.device.lamps_amount = total;
                }
            } else {
                ui.label(egui::RichText::new(locale.leds_per_edge_hint).size(12.0).weak());
            }
            if changed { self.save_and_apply(ui.input(|i| i.time)); }
        });

        self.draw_capture_section(ui);
    }

    /// Capture area, black-bar detection and mapping mode, with a preview.
    fn draw_capture_section(&mut self, ui: &mut egui::Ui) {
        let locale = self.locale;
        section(ui, locale.capture_section, |ui| {
            let mut changed = false;
            let sync = &mut self.config.sync;

            // ── Area ──
            ui.horizontal(|ui| {
                ui.label(locale.capture_area);
                let label = |a: CaptureArea| match a {
                    CaptureArea::Full => locale.area_full,
                    CaptureArea::Ratio16x9 => "16:9",
                    CaptureArea::Ratio21x9 => "21:9",
                    CaptureArea::Ratio32x9 => "32:9",
                    CaptureArea::Ratio4x3 => "4:3",
                    CaptureArea::Custom => locale.area_custom,
                };
                egui::ComboBox::from_id_salt("capture_area")
                    .selected_text(label(sync.capture_area))
                    .show_ui(ui, |ui| {
                        for a in [CaptureArea::Full, CaptureArea::Ratio16x9, CaptureArea::Ratio21x9,
                                  CaptureArea::Ratio32x9, CaptureArea::Ratio4x3, CaptureArea::Custom] {
                            if ui.selectable_value(&mut sync.capture_area, a, label(a)).changed() { changed = true; }
                        }
                    });
            });
            if sync.capture_area == CaptureArea::Custom {
                ui.label(locale.margins);
                ui.horizontal(|ui| {
                    for (l, v) in [
                        (locale.edge_left, &mut sync.area_margin_left),
                        (locale.edge_top, &mut sync.area_margin_top),
                        (locale.edge_right, &mut sync.area_margin_right),
                        (locale.edge_bottom, &mut sync.area_margin_bottom),
                    ] {
                        ui.label(l);
                        if ui.add(egui::DragValue::new(v).range(0.0..=45.0).speed(0.25).suffix("%")).changed() { changed = true; }
                    }
                });
            }

            // ── Automatic black bars ──
            ui.horizontal(|ui| {
                if ui.checkbox(&mut sync.auto_black_bars, locale.auto_bars).changed() { changed = true; }
                ui.label(egui::RichText::new(locale.experimental).size(11.0).color(egui::Color32::from_rgb(230, 160, 40)));
            });
            if sync.auto_black_bars {
                ui.label(egui::RichText::new(locale.auto_bars_hint).size(11.0).weak());
            }

            ui.separator();

            // ── Mapping ──
            ui.horizontal_wrapped(|ui| {
                ui.label(locale.mapping_label);
                for (m, l) in [
                    (MappingMode::Edges, locale.map_edges),
                    (MappingMode::Radial, locale.map_radial),
                    (MappingMode::Average, locale.map_average),
                    (MappingMode::Dominant, locale.map_dominant),
                ] {
                    if ui.selectable_value(&mut sync.mapping, m, l).changed() { changed = true; }
                }
            });

            match sync.mapping {
                MappingMode::Edges => {
                    if ui.add(egui::Slider::new(&mut sync.depth, 1.0..=50.0).step_by(0.5).text(locale.depth)).drag_stopped() { changed = true; }
                }
                MappingMode::Radial => {
                    ui.horizontal(|ui| {
                        ui.label(locale.region_shape);
                        let label = |sh: RegionShape| match sh {
                            RegionShape::Circle => locale.shape_circle,
                            RegionShape::Square => locale.shape_square,
                            RegionShape::Ratio4x3 => "4:3",
                            RegionShape::Ratio16x9 => "16:9",
                            RegionShape::Ratio21x9 => "21:9",
                            RegionShape::Custom => locale.area_custom,
                        };
                        egui::ComboBox::from_id_salt("region_shape")
                            .selected_text(label(sync.region_shape))
                            .show_ui(ui, |ui| {
                                for sh in [RegionShape::Circle, RegionShape::Square, RegionShape::Ratio4x3,
                                           RegionShape::Ratio16x9, RegionShape::Ratio21x9, RegionShape::Custom] {
                                    if ui.selectable_value(&mut sync.region_shape, sh, label(sh)).changed() { changed = true; }
                                }
                            });
                        if sync.region_shape == RegionShape::Custom {
                            ui.label(locale.aspect_label);
                            if ui.add(egui::DragValue::new(&mut sync.region_aspect_w).range(1.0..=64.0).speed(0.1)).changed() { changed = true; }
                            ui.label(":");
                            if ui.add(egui::DragValue::new(&mut sync.region_aspect_h).range(1.0..=64.0).speed(0.1)).changed() { changed = true; }
                        }
                    });
                    if ui.add(egui::Slider::new(&mut sync.region_size, 10.0..=100.0).step_by(1.0).text(locale.region_size)).drag_stopped() { changed = true; }
                    if ui.add(egui::Slider::new(&mut sync.radial_band, 5.0..=100.0).step_by(1.0).text(locale.radial_band)).drag_stopped() { changed = true; }
                }
                MappingMode::Average => {}
                MappingMode::Dominant => {
                    ui.label(egui::RichText::new(locale.dominant_hint).size(11.0).weak());
                }
            }

            // ── Preview ──
            ui.add_space(6.0);
            let monitor = ui.ctx().input(|i| i.viewport().monitor_size).unwrap_or(egui::vec2(16.0, 9.0));
            let aspect = (monitor.x / monitor.y.max(1.0)).clamp(1.0, 4.0);
            let w = ui.available_width().min(380.0);
            let (resp, painter) = ui.allocate_painter(egui::vec2(w, w / aspect), egui::Sense::hover());
            draw_capture_preview(&painter, resp.rect, &self.config);
            ui.label(egui::RichText::new(locale.preview_hint).size(11.0).weak());

            if changed { self.save_and_apply(ui.input(|i| i.time)); }
        });
    }

    /// What the running app is capturing: monitor, state, fps, a thumbnail
    /// with the analysed area, and the LED colors around it.
    fn draw_live_preview(&mut self, ui: &mut egui::Ui) {
        let locale = self.locale;
        let now = ui.input(|i| i.time);
        if now - self.live_read_at >= 0.25 || self.live_read_at < 0.0 {
            self.live_read_at = now;
            self.live = crate::status::read();
            if let Some(ref snap) = self.live {
                if snap.preview_w > 0 && snap.preview_h > 0 && snap.pixels.len() == snap.preview_w * snap.preview_h * 3 {
                    let img = egui::ColorImage::from_rgb([snap.preview_w, snap.preview_h], &snap.pixels);
                    match self.live_tex.as_mut() {
                        Some(t) => t.set(img, egui::TextureOptions::LINEAR),
                        None => self.live_tex = Some(ui.ctx().load_texture("live_preview", img, egui::TextureOptions::LINEAR)),
                    }
                }
            }
        }
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(250));

        section(ui, locale.live_section, |ui| {
            use crate::status::CaptureState;
            let warn = egui::Color32::from_rgb(230, 160, 40);
            let ok = egui::Color32::from_rgb(80, 220, 80);
            let Some(snap) = self.live.as_ref() else {
                ui.colored_label(warn, locale.st_not_running);
                return;
            };
            let (text, color) = match snap.state {
                CaptureState::Ok => (locale.st_ok, ok),
                CaptureState::Fallback => (locale.st_fallback, warn),
                CaptureState::Waiting => (locale.st_waiting, warn),
                CaptureState::Idle => (locale.st_idle, egui::Color32::GRAY),
                CaptureState::Starting => (locale.st_starting, egui::Color32::GRAY),
            };
            ui.horizontal_wrapped(|ui| {
                ui.colored_label(color, "●");
                ui.label(egui::RichText::new(text).strong());
                if !snap.monitor.is_empty() {
                    ui.label(format!("— {}", snap.monitor));
                }
                if snap.state == CaptureState::Ok || snap.state == CaptureState::Fallback {
                    ui.label(egui::RichText::new(format!("{:.0} fps", snap.fps)).weak());
                }
            });
            if snap.state == CaptureState::Waiting && !snap.message.is_empty() {
                ui.label(egui::RichText::new(&snap.message).size(11.0).weak());
            }

            let Some(tex) = self.live_tex.as_ref() else { return };
            if snap.preview_w == 0 { return; }
            // Image with a margin around it for the LED ring.
            let margin = 10.0;
            let max_w = ui.available_width().min(420.0) - 2.0 * margin;
            let aspect = snap.preview_w as f32 / snap.preview_h as f32;
            let img_size = egui::vec2(max_w, max_w / aspect);
            let (resp, painter) = ui.allocate_painter(img_size + egui::vec2(2.0 * margin, 2.0 * margin), egui::Sense::hover());
            let img = egui::Rect::from_min_size(resp.rect.min + egui::vec2(margin, margin), img_size);
            painter.image(tex.id(), img, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), egui::Color32::WHITE);

            // Analysed area (after capture area + black-bar detection).
            let a = snap.area;
            let area = egui::Rect::from_min_max(
                img.min + egui::vec2(a[0] * img.width(), a[1] * img.height()),
                img.min + egui::vec2(a[2] * img.width(), a[3] * img.height()),
            );
            painter.rect_stroke(area, 0.0, egui::Stroke::new(1.5_f32, egui::Color32::from_rgb(70, 140, 255)));

            // LED colors around the picture, at their positions on the strip.
            let s = self.config.extract_settings();
            let edges = crate::color::extractor::resolve_edges(s.edges, s.lamp_count, s.edge_number, snap.width, snap.height);
            let points = crate::color::extractor::led_border_points(edges, s.edge_number, s.reverse);
            let outer = img.expand(margin * 0.5);
            for (i, (x, y)) in points.iter().enumerate() {
                let Some(&(r, g, b)) = snap.leds.get(i) else { break };
                let p = egui::pos2(outer.min.x + x * outer.width(), outer.min.y + y * outer.height());
                painter.circle_filled(p, 3.5, egui::Color32::from_rgb(r, g, b));
            }
        });
    }

    fn draw_dynamic_tab(&mut self, ui: &mut egui::Ui) {
        let locale = self.locale;
        ui.add_space(4.0);
        ui.label(egui::RichText::new(locale.pattern_hint).size(12.0).weak());
        ui.add_space(4.0);

        let cols = 3;
        let colors = [
            egui::Color32::from_rgb(255, 50, 50),
            egui::Color32::from_rgb(50, 200, 50),
            egui::Color32::from_rgb(50, 100, 255),
            egui::Color32::from_rgb(255, 165, 0),
            egui::Color32::from_rgb(200, 50, 200),
            egui::Color32::from_rgb(0, 200, 200),
            egui::Color32::from_rgb(255, 215, 0),
        ];

        egui::Grid::new("dynamic_grid").num_columns(cols).spacing([10.0, 10.0]).show(ui, |ui| {
            for (i, name) in locale.dynamic_effects.iter().enumerate() {
                let selected = self.config.effect.dynamic_index == i as u8;
                if effect_button(ui, name, colors[i], selected) {
                    self.config.effect.dynamic_index = i as u8;
                    self.save_and_apply(ui.input(|i| i.time));
                }
                if (i + 1) % cols == 0 { ui.end_row(); }
            }
        });

        ui.add_space(12.0);
        section(ui, locale.effect_speed, |ui| {
            let resp = ui.add(egui::Slider::new(&mut self.config.effect.effect_speed, 0..=100));
            if resp.drag_stopped() {
                self.save_and_apply(ui.input(|i| i.time));
            }
        });
    }

    fn draw_sound_tab(&mut self, ui: &mut egui::Ui) {
        let locale = self.locale;
        ui.add_space(4.0);

        section(ui, locale.sound_source, |ui| {
            ui.horizontal(|ui| {
                let mut changed = false;
                if ui.selectable_value(&mut self.config.effect.rhythm_source, RhythmSource::Controller, locale.source_controller).changed() { changed = true; }
                if ui.selectable_value(&mut self.config.effect.rhythm_source, RhythmSource::Computer, locale.source_computer).changed() { changed = true; }
                if changed { self.save_and_apply(ui.input(|i| i.time)); }
            });

            if self.config.effect.rhythm_source == RhythmSource::Computer {
                if self.audio_devices.is_none() {
                    self.audio_devices = Some(crate::audio::list_output_devices());
                }
                let devices = self.audio_devices.clone().unwrap_or_default();
                let current = self.config.effect.audio_device.clone();
                let selected_text = if current.is_empty() {
                    locale.audio_device_default.to_string()
                } else {
                    devices.iter().find(|d| d.id == current)
                        .map(|d| d.name.clone())
                        .unwrap_or_else(|| format!("{} (?)", locale.audio_device_default))
                };
                let mut changed = false;
                ui.horizontal(|ui| {
                    ui.label(locale.audio_device);
                    egui::ComboBox::from_id_salt("audio_device")
                        .selected_text(selected_text)
                        .width(260.0)
                        .show_ui(ui, |ui| {
                            if ui.selectable_value(&mut self.config.effect.audio_device, String::new(), locale.audio_device_default).changed() { changed = true; }
                            for d in &devices {
                                if ui.selectable_value(&mut self.config.effect.audio_device, d.id.clone(), &d.name).changed() { changed = true; }
                            }
                        });
                    if ui.button(locale.audio_device_refresh).clicked() {
                        self.audio_devices = Some(crate::audio::list_output_devices());
                    }
                });
                if ui.add(egui::Slider::new(&mut self.config.effect.audio_gain, 0.25..=3.0)
                    .step_by(0.05).text(locale.audio_intensity)).drag_stopped() { changed = true; }
                if ui.add(egui::Slider::new(&mut self.config.effect.audio_fps, 10..=50)
                    .text(locale.audio_fps)).drag_stopped() { changed = true; }
                if changed { self.save_and_apply(ui.input(|i| i.time)); }
            }
        });

        ui.label(egui::RichText::new(locale.pattern_hint).size(12.0).weak());
        ui.add_space(4.0);

        let cols = 3;
        let colors = [
            egui::Color32::from_rgb(255, 80, 80),
            egui::Color32::from_rgb(80, 255, 80),
            egui::Color32::from_rgb(80, 80, 255),
            egui::Color32::from_rgb(255, 200, 50),
            egui::Color32::from_rgb(200, 80, 255),
            egui::Color32::from_rgb(80, 220, 220),
            egui::Color32::from_rgb(255, 100, 200),
        ];

        egui::Grid::new("sound_grid").num_columns(cols).spacing([10.0, 10.0]).show(ui, |ui| {
            for (i, name) in locale.sound_effects.iter().enumerate() {
                let selected = self.config.effect.sound_index == i as u8;
                if effect_button(ui, name, colors[i], selected) {
                    self.config.effect.sound_index = i as u8;
                    self.save_and_apply(ui.input(|i| i.time));
                }
                if (i + 1) % cols == 0 { ui.end_row(); }
            }
        });
    }

    fn draw_static_tab(&mut self, ui: &mut egui::Ui) {
        let locale = self.locale;
        ui.add_space(4.0);

        // 색상 미리보기
        let preview_w = ui.available_width().min(420.0);
        let (rect, _) = ui.allocate_exact_size(egui::vec2(preview_w, 50.0), egui::Sense::hover());
        let color = egui::Color32::from_rgb(
            self.config.effect.color_r, self.config.effect.color_g, self.config.effect.color_b,
        );
        ui.painter().rect_filled(rect, 8.0, color);
        let hex = format!("#{:02X}{:02X}{:02X}",
            self.config.effect.color_r, self.config.effect.color_g, self.config.effect.color_b);
        let text_c = if (self.config.effect.color_r as u16 + self.config.effect.color_g as u16 + self.config.effect.color_b as u16) > 384 {
            egui::Color32::BLACK
        } else {
            egui::Color32::WHITE
        };
        ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, &hex,
            egui::FontId::proportional(15.0), text_c);

        ui.add_space(10.0);

        // RGB 슬라이더
        let mut color_changed = false;
        section(ui, locale.color_adjust, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("R").color(egui::Color32::from_rgb(255, 80, 80)).strong());
                if ui.add(egui::Slider::new(&mut self.config.effect.color_r, 0..=255)).drag_stopped() { color_changed = true; }
            });
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("G").color(egui::Color32::from_rgb(80, 200, 80)).strong());
                if ui.add(egui::Slider::new(&mut self.config.effect.color_g, 0..=255)).drag_stopped() { color_changed = true; }
            });
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("B").color(egui::Color32::from_rgb(80, 120, 255)).strong());
                if ui.add(egui::Slider::new(&mut self.config.effect.color_b, 0..=255)).drag_stopped() { color_changed = true; }
            });
        });

        // 프리셋 색상
        section(ui, locale.quick_select, |ui| {
            ui.horizontal_wrapped(|ui| {
                for &(name, [r, g, b]) in locale.color_presets {
                    let btn_color = egui::Color32::from_rgb(r, g, b);
                    let (rect, resp) = ui.allocate_exact_size(egui::vec2(38.0, 26.0), egui::Sense::click());
                    ui.painter().rect_filled(rect, 4.0, btn_color);
                    let is_sel = self.config.effect.color_r == r
                        && self.config.effect.color_g == g
                        && self.config.effect.color_b == b;
                    if resp.hovered() || is_sel {
                        let sc = if is_sel { egui::Color32::from_rgb(0, 180, 255) } else { egui::Color32::WHITE };
                        ui.painter().rect_stroke(rect, 4.0, egui::Stroke::new(2.0_f32, sc));
                    }
                    if resp.clicked() {
                        self.config.effect.color_r = r;
                        self.config.effect.color_g = g;
                        self.config.effect.color_b = b;
                        color_changed = true;
                    }
                    resp.on_hover_text(name);
                }
            });
        });

        if color_changed {
            self.save_and_apply(ui.input(|i| i.time));
        }

        // 소프트웨어 동적 효과
        section(ui, locale.static_animation, |ui| {
            ui.horizontal(|ui| {
                let mut changed = false;
                if ui.selectable_value(&mut self.config.effect.soft_effect, SoftEffect::None, locale.anim_none).changed() { changed = true; }
                if ui.selectable_value(&mut self.config.effect.soft_effect, SoftEffect::Breathe, locale.anim_breathe).changed() { changed = true; }
                if ui.selectable_value(&mut self.config.effect.soft_effect, SoftEffect::Rotate, locale.anim_rotate).changed() { changed = true; }
                if changed { self.save_and_apply(ui.input(|i| i.time)); }
            });
            if self.config.effect.soft_effect != SoftEffect::None {
                let resp = ui.add(egui::Slider::new(&mut self.config.effect.effect_speed, 5..=100).text(locale.speed));
                if resp.drag_stopped() {
                    self.save_and_apply(ui.input(|i| i.time));
                }
            }
        });
    }

    fn draw_settings_section(&mut self, ui: &mut egui::Ui) {
        let locale = self.locale;

        section(ui, locale.device, |ui| {
            ui.horizontal(|ui| {
                ui.label(locale.led_count);
                ui.add(egui::DragValue::new(&mut self.config.device.lamps_amount).range(1..=254));
            });
            egui::ComboBox::from_label("Wire Map")
                .selected_text(&self.config.device.wire_map)
                .show_ui(ui, |ui| {
                    for &wm in WIRE_MAPS {
                        ui.selectable_value(&mut self.config.device.wire_map, wm.to_string(), wm);
                    }
                });
            ui.horizontal(|ui| {
                ui.label(locale.monitor_label);
                if self.monitors.is_none() {
                    self.monitors = Some(crate::capture::dxgi::list_monitors());
                }
                let monitors = self.monitors.clone().unwrap_or_default();
                let label = |m: &crate::capture::dxgi::MonitorInfo| {
                    if m.primary { format!("{} — {}", m.label(), locale.monitor_primary) } else { m.label() }
                };
                let cap = &mut self.config.capture;
                // Current selection: by name, else legacy index.
                let current = if cap.monitor_name.is_empty() {
                    monitors.get(cap.monitor as usize).map(|m| m.device_name.clone()).unwrap_or_default()
                } else {
                    cap.monitor_name.clone()
                };
                let selected_text = monitors
                    .iter()
                    .find(|m| m.device_name.eq_ignore_ascii_case(&current))
                    .map(|m| label(m))
                    .unwrap_or_else(|| format!("{} ({})", current.trim_start_matches(r"\\.\"), locale.monitor_missing));
                egui::ComboBox::from_id_salt("monitor_pick")
                    .selected_text(selected_text)
                    .width(300.0)
                    .show_ui(ui, |ui| {
                        for (i, m) in monitors.iter().enumerate() {
                            let sel = m.device_name.eq_ignore_ascii_case(&current);
                            if ui.selectable_label(sel, label(m)).clicked() {
                                cap.monitor_name = m.device_name.clone();
                                cap.monitor = i as u32;
                            }
                        }
                    });
                if ui.button(locale.audio_device_refresh).clicked() {
                    self.monitors = Some(crate::capture::dxgi::list_monitors());
                }
            });
            ui.horizontal(|ui| {
                ui.label(locale.capture_fps);
                ui.add(egui::DragValue::new(&mut self.config.capture.fps).range(10..=60));
            });
        });

        section(ui, locale.app_section, |ui| {
            ui.horizontal(|ui| {
                ui.label(locale.language_label);
                let lang = &mut self.config.app.language;
                let mut changed = false;
                if ui.selectable_value(lang, config::Language::Auto, locale.lang_auto).changed() { changed = true; }
                if ui.selectable_value(lang, config::Language::En, "English").changed() { changed = true; }
                if ui.selectable_value(lang, config::Language::Ko, "한국어").changed() { changed = true; }
                if ui.selectable_value(lang, config::Language::Pt, "Português").changed() { changed = true; }
                if changed {
                    self.locale = resolve_locale(&self.config.app.language);
                    self.save_and_apply(ui.input(|i| i.time));
                }
            });
            if ui.checkbox(&mut self.autostart, locale.autostart).changed() {
                if let Err(e) = config::set_autostart(self.autostart) {
                    self.status_msg = format!("{}{}", locale.autostart_failed_prefix, e);
                }
            }
            if ui.checkbox(&mut self.config.app.turn_off_on_sleep, locale.turn_off_on_sleep).changed() {
                self.save_and_apply(ui.input(|i| i.time));
            }
            if ui.checkbox(&mut self.config.app.turn_off_on_black, locale.turn_off_on_black).changed() {
                self.save_and_apply(ui.input(|i| i.time));
            }
            if ui.checkbox(&mut self.config.app.quit_on_settings_close, locale.quit_on_close).changed() {
                self.save_and_apply(ui.input(|i| i.time));
            }
            ui.add_space(4.0);
            let quit = egui::Button::new(egui::RichText::new(locale.quit_app).size(13.0))
                .fill(egui::Color32::from_rgb(170, 50, 50));
            if ui.add(quit).clicked() {
                if crate::request_app_quit() {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                } else {
                    self.status_msg = locale.quit_not_running.into();
                    self.status_time = ui.input(|i| i.time);
                }
            }
        });

        ui.horizontal(|ui| {
            let btn = egui::Button::new(egui::RichText::new(locale.save_settings).size(13.0))
                .fill(egui::Color32::from_rgb(0, 140, 210));
            if ui.add(btn).clicked() {
                self.save_and_apply(ui.input(|i| i.time));
            }
        });
    }
}

// ── 공용 위젯 ──

fn section(ui: &mut egui::Ui, title: &str, content: impl FnOnce(&mut egui::Ui)) {
    ui.group(|ui| {
        ui.label(egui::RichText::new(title).strong().size(13.0));
        ui.separator();
        content(ui);
    });
    ui.add_space(4.0);
}

fn effect_button(ui: &mut egui::Ui, name: &str, color: egui::Color32, selected: bool) -> bool {
    let size = egui::vec2(130.0, 48.0);
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());

    let bg = if selected {
        color.linear_multiply(0.3)
    } else if resp.hovered() {
        color.linear_multiply(0.15)
    } else {
        egui::Color32::from_gray(40)
    };

    ui.painter().rect_filled(rect, 8.0, bg);
    if selected {
        ui.painter().rect_stroke(rect, 8.0, egui::Stroke::new(2.0_f32, color));
    }

    // 상단 색상 바
    let bar = egui::Rect::from_min_size(rect.min, egui::vec2(rect.width(), 3.0));
    ui.painter().rect_filled(
        bar,
        egui::Rounding { nw: 8.0, ne: 8.0, sw: 0.0, se: 0.0 },
        color,
    );

    let text_color = if selected { color } else { egui::Color32::from_gray(200) };
    ui.painter().text(
        rect.center() + egui::vec2(0.0, 2.0),
        egui::Align2::CENTER_CENTER,
        name,
        egui::FontId::proportional(12.0),
        text_color,
    );

    resp.clicked()
}

/// Schematic preview of the capture settings inside `screen` (the monitor).
fn draw_capture_preview(painter: &egui::Painter, screen: egui::Rect, cfg: &Config) {
    use crate::color::extractor::{area_rect, radial_region, Shape};
    let blue = egui::Color32::from_rgb(70, 140, 255);
    let orange = egui::Color32::from_rgb(255, 150, 40);
    let fill = egui::Color32::from_rgba_unmultiplied(255, 150, 40, 70);

    painter.rect_filled(screen, 4.0, egui::Color32::from_gray(20));
    painter.rect_stroke(screen, 4.0, egui::Stroke::new(1.0_f32, egui::Color32::from_gray(110)));

    let s = cfg.extract_settings();
    let a = area_rect(s.area, screen.width(), screen.height());
    let area = egui::Rect::from_min_max(
        screen.min + egui::vec2(a.x0, a.y0),
        screen.min + egui::vec2(a.x1, a.y1),
    );
    painter.rect_stroke(area, 0.0, egui::Stroke::new(1.5_f32, blue));

    match cfg.sync.mapping {
        MappingMode::Edges => {
            let d = (s.depth * area.width().min(area.height())).max(1.0);
            let mut bands = vec![
                egui::Rect::from_min_max(area.min, egui::pos2(area.max.x, area.min.y + d)),
                egui::Rect::from_min_max(area.min, egui::pos2(area.min.x + d, area.max.y)),
                egui::Rect::from_min_max(egui::pos2(area.max.x - d, area.min.y), area.max),
            ];
            if cfg.sync.edge_number >= 4 {
                bands.push(egui::Rect::from_min_max(egui::pos2(area.min.x, area.max.y - d), area.max));
            }
            for b in bands {
                painter.rect_filled(b, 0.0, fill);
            }
        }
        MappingMode::Radial => {
            let (hw, hh) = radial_region(a, s.shape, s.region_size);
            let c = area.center();
            let inner = 1.0 - s.radial_band;
            match s.shape {
                Shape::Circle => {
                    painter.circle_filled(c, hw, fill);
                    if inner > 0.0 {
                        painter.circle_filled(c, hw * inner, egui::Color32::from_gray(20));
                    }
                    painter.circle_stroke(c, hw, egui::Stroke::new(1.5_f32, orange));
                }
                Shape::Rect(_) => {
                    let outer = egui::Rect::from_center_size(c, egui::vec2(hw * 2.0, hh * 2.0));
                    painter.rect_filled(outer, 0.0, fill);
                    if inner > 0.0 {
                        let r = egui::Rect::from_center_size(c, egui::vec2(hw * 2.0 * inner, hh * 2.0 * inner));
                        painter.rect_filled(r, 0.0, egui::Color32::from_gray(20));
                    }
                    painter.rect_stroke(outer, 0.0, egui::Stroke::new(1.5_f32, orange));
                }
            }
        }
        MappingMode::Average | MappingMode::Dominant => {
            painter.rect_filled(area, 0.0, fill);
        }
    }
}

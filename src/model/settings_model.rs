use serde::{Deserialize, Deserializer, Serialize};

use crate::ocr::OcrResult;

use super::{
    AudioSensePreset, AudioSettings, CrosshairStyle, EspPreset, GeometryPreset, HotkeyBinding,
    MacroFolder, MacroGroup, MacroPreset, MasterPreset, MemoryValueType, MousePathPreset, MouseSensitivityPreset,
    OcrPreset, PinPreset, ProfileRecord, RgbaColor, VisionPreset, VisionSettings,
    WindowExpandControls, WindowFocusPreset, WindowLayout, WindowPreset, ZoomPreset,
    default_focus_highlight_color, default_hud_border_color, default_hud_border_thickness,
    default_key_sound_volume, default_macro_keyboard_key_press_delay_ms,
    default_macro_mouse_click_delay_ms, default_ocr_language_code, default_protractor_center_x,
    default_protractor_center_y, default_protractor_needle1_angle,
    default_protractor_needle2_angle, default_protractor_scale, default_protractor_thickness,
    default_quick_key_display_size, default_quick_key_display_x, default_quick_key_display_y,
    default_screen_draw_brush_size, default_screen_draw_color, default_screen_draw_freeze,
    default_screen_draw_smoothing_amount, default_timer_progress_border_color,
    default_timer_progress_border_thickness, default_timer_progress_smoothness_fps, default_true,
};

fn default_focus_mode_dim_percent() -> u8 {
    60
}

fn default_window_opacity_percent() -> u8 {
    75
}

fn default_quick_video_output_dir() -> String {
    directories::UserDirs::new()
        .and_then(|dirs| dirs.video_dir().map(|path| path.join("MacroNest")))
        .unwrap_or_else(|| std::path::PathBuf::from("MacroNest Videos"))
        .to_string_lossy()
        .into_owned()
}

fn default_quick_video_record_fps() -> u32 {
    60
}

fn default_memory_pinned_ui_scale() -> f32 {
    1.0
}

fn default_memory_dump_range_count() -> usize {
    500
}

fn default_quick_fps_overlay_font_size() -> f32 {
    20.0
}

fn default_quick_fps_overlay_color() -> RgbaColor {
    RgbaColor {
        r: 50,
        g: 255,
        b: 50,
        a: 255,
    }
}

fn default_quick_fps_overlay_format() -> String {
    "{fps} FPS".to_string()
}

fn default_quick_fps_overlay_show_bg() -> bool {
    true
}

fn default_quick_fps_overlay_bg_opacity() -> f32 {
    0.75
}

fn default_quick_fps_overlay_offset() -> i32 {
    14
}

fn default_quick_fps_overlay_custom_x() -> i32 {
    100
}

fn default_quick_fps_overlay_custom_y() -> i32 {
    100
}

fn default_quick_mouse_mirror_move_interval_ms() -> u32 {
    8
}

fn default_mouse_mirror_area_rect_val() -> f32 {
    0.1
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MouseMirrorExcludedArea {
    pub name: String,
    pub x: f32,
    pub y: f32,
    #[serde(default = "default_mouse_mirror_area_rect_val")]
    pub width: f32,
    #[serde(default = "default_mouse_mirror_area_rect_val")]
    pub height: f32,
    #[serde(default = "default_true")]
    pub normalized: bool,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

impl Default for MouseMirrorExcludedArea {
    fn default() -> Self {
        Self {
            name: "Area 1".to_owned(),
            x: 0.0,
            y: 0.0,
            width: 0.1,
            height: 0.1,
            normalized: true,
            enabled: true,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MouseMirrorPreset {
    pub id: u32,
    pub name: String,
    #[serde(default = "default_true")]
    pub block_drag_entering: bool,
    pub excluded_areas: Vec<MouseMirrorExcludedArea>,
}

impl MouseMirrorPreset {
    pub fn new(id: u32) -> Self {
        Self {
            id,
            name: format!("Preset {id}"),
            block_drag_entering: true,
            excluded_areas: Vec::new(),
        }
    }
}

impl Default for MouseMirrorPreset {
    fn default() -> Self {
        Self::new(1)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum MemoryDumpStride {
    #[default]
    Auto,
    Bytes4,
    Bytes8,
    Bytes1,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum MemoryDumpDirection {
    #[default]
    Surrounding,
    Forward,
    Backward,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
enum GlobalConstantStoredValue {
    Text(String),
    Int(i64),
    Float(f64),
    Bool(bool),
}

fn deserialize_global_constants<'de, D>(deserializer: D) -> Result<Vec<(String, String)>, D::Error>
where
    D: Deserializer<'de>,
{
    let values = Vec::<(String, GlobalConstantStoredValue)>::deserialize(deserializer)?;
    Ok(values
        .into_iter()
        .map(|(name, value)| {
            let value = match value {
                GlobalConstantStoredValue::Text(text) => text,
                GlobalConstantStoredValue::Int(number) => number.to_string(),
                GlobalConstantStoredValue::Float(number) => number.to_string(),
                GlobalConstantStoredValue::Bool(flag) => {
                    if flag {
                        "1".to_owned()
                    } else {
                        "0".to_owned()
                    }
                }
            };
            (name, value)
        })
        .collect())
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct CustomTableRow {
    pub id: u32,
    pub enabled: bool,
    pub name: String,
    #[serde(default)]
    pub base_address: String,
    pub values: Vec<String>,
}

impl Default for CustomTableRow {
    fn default() -> Self {
        Self {
            id: 1,
            enabled: true,
            name: String::new(),
            base_address: String::new(),
            values: Vec::new(),
        }
    }
}

fn default_custom_table_value_type() -> MemoryValueType {
    MemoryValueType::F32
}

fn default_table_row_prefix() -> String {
    "a".to_string()
}

pub fn split_prefix_and_number(s: &str) -> (&str, Option<u32>) {
    let s = s.trim();
    if let Some(digit_start) = s.rfind(|c: char| !c.is_ascii_digit()) {
        let prefix = &s[..=digit_start];
        let num_str = &s[digit_start + 1..];
        let num = num_str.parse::<u32>().ok();
        (prefix, num)
    } else if let Ok(num) = s.parse::<u32>() {
        ("", Some(num))
    } else {
        (s, None)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct CustomTable {
    pub id: u32,
    pub name: String,
    pub enabled: bool,
    #[serde(default)]
    pub collapsed: bool,
    #[serde(default = "default_custom_table_value_type")]
    pub value_type: MemoryValueType,
    pub columns: Vec<String>,
    #[serde(default)]
    pub column_offsets: Vec<String>,
    pub rows: Vec<CustomTableRow>,
    #[serde(default = "default_table_row_prefix")]
    pub row_prefix: String,
}

impl Default for CustomTable {
    fn default() -> Self {
        Self {
            id: 1,
            name: "Table 1".to_string(),
            enabled: true,
            collapsed: false,
            value_type: MemoryValueType::F32,
            columns: vec!["val".to_string()],
            column_offsets: vec!["0x0".to_string()],
            rows: Vec::new(),
            row_prefix: "a".to_string(),
        }
    }
}

impl CustomTable {
    pub fn current_prefix(&self) -> &str {
        if let Some(first_row) = self.rows.first() {
            let (prefix, _) = split_prefix_and_number(&first_row.name);
            if !prefix.is_empty() {
                return prefix;
            }
        }
        if !self.row_prefix.is_empty() {
            &self.row_prefix
        } else {
            "a"
        }
    }
}

pub fn parse_offset(s: &str) -> Option<i64> {
    let s = s.trim();
    if s.is_empty() {
        return Some(0);
    }
    let (sign, rest) = if let Some(stripped) = s.strip_prefix('+') {
        (1i64, stripped.trim())
    } else if let Some(stripped) = s.strip_prefix('-') {
        (-1i64, stripped.trim())
    } else {
        (1i64, s)
    };

    let rest = rest.trim_end_matches(['h', 'H']);
    let val = if let Some(hex_str) = rest.strip_prefix("0x").or_else(|| rest.strip_prefix("0X")) {
        i64::from_str_radix(hex_str, 16).ok()?
    } else if rest.chars().any(|c| matches!(c, 'a'..='f' | 'A'..='F')) {
        i64::from_str_radix(rest, 16).ok()?
    } else {
        rest.parse::<i64>().or_else(|_| i64::from_str_radix(rest, 16)).ok()?
    };
    Some(sign * val)
}

pub fn add_offset_to_address(base: &str, offset: i64) -> String {
    let trimmed = base.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if offset == 0 {
        return trimmed.to_string();
    }

    let is_hex_prefix = trimmed.starts_with("0x") || trimmed.starts_with("0X");
    let num_part = if is_hex_prefix { &trimmed[2..] } else { trimmed };
    if let Ok(addr) = u64::from_str_radix(num_part, 16) {
        let new_addr = if offset >= 0 {
            addr.wrapping_add(offset as u64)
        } else {
            addr.wrapping_sub((-offset) as u64)
        };
        return format!("0x{:X}", new_addr);
    }

    if let Some((prefix, last_offset)) = trimmed.rsplit_once('+') {
        if let Some(existing_off) = parse_offset(last_offset) {
            let total_off = existing_off + offset;
            if total_off >= 0 {
                return format!("{}+0x{:X}", prefix.trim(), total_off);
            } else {
                return format!("{}-0x{:X}", prefix.trim(), -total_off);
            }
        }
    }

    if let Some((prefix, last_offset)) = trimmed.rsplit_once('-') {
        if let Some(existing_off) = parse_offset(last_offset) {
            let total_off = -existing_off + offset;
            if total_off >= 0 {
                return format!("{}+0x{:X}", prefix.trim(), total_off);
            } else {
                return format!("{}-0x{:X}", prefix.trim(), -total_off);
            }
        }
    }

    if offset >= 0 {
        format!("{trimmed}+0x{:X}", offset)
    } else {
        format!("{trimmed}-0x{:X}", -offset)
    }
}

pub fn parse_pointer_line(line: &str) -> Option<(String, String)> {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return None;
    }
    let clean = trimmed.trim_start_matches(|c: char| c == '-' || c == '*' || c == '•').trim();
    if clean.is_empty() {
        return None;
    }

    let tokens: Vec<&str> = if clean.contains('\t') {
        clean.split('\t').map(|s| s.trim()).filter(|s| !s.is_empty()).collect()
    } else if clean.contains(',') {
        clean.split(',').map(|s| s.trim()).filter(|s| !s.is_empty()).collect()
    } else {
        clean.split_whitespace().collect()
    };

    if tokens.is_empty() {
        return None;
    }

    if tokens.len() == 1 {
        return Some((String::new(), tokens[0].to_string()));
    }

    let looks_like_pointer = |s: &str| -> bool {
        let s = s.trim().trim_matches(|c: char| c == ':' || c == '=' || c == ';');
        if s.starts_with("0x") || s.starts_with("0X") || s.starts_with('[') || s.contains('+') || s.contains("dll") || s.contains("exe") {
            return true;
        }
        if s.len() >= 6 && s.chars().all(|c| c.is_ascii_hexdigit()) {
            return true;
        }
        false
    };

    if looks_like_pointer(tokens[1]) {
        let name = tokens[0].trim_matches(|c: char| c == ':' || c == '=').to_string();
        let addr = tokens[1].to_string();
        Some((name, addr))
    } else if looks_like_pointer(tokens[0]) {
        let addr = tokens[0].to_string();
        let name = tokens[1].trim_matches(|c: char| c == ':' || c == '=').to_string();
        Some((name, addr))
    } else {
        Some((tokens[0].to_string(), tokens[1].to_string()))
    }
}

fn default_custom_table_id() -> u32 {
    1
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum QuickKeyDisplayMode {
    Normal,
    #[default]
    Mascot,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum QuickScreenDrawTool {
    #[default]
    Brush,
    Line,
    Arrow,
    Rectangle,
    Ellipse,
    Circle,
    Polygon,
    Text,
    Highlight,
    Blur,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum QuickVideoRecordMode {
    #[default]
    FullScreen,
    FocusedWindow,
    SelectedWindow,
    GameCapture,
    Region,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash, Default)]
pub enum MascotStyle {
    #[default]
    #[serde(alias = "Custom")]
    Hachiware,
    ChiikawaClassic,
    #[serde(alias = "Gugugaga")]
    Chiikawa,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum AppPanel {
    #[default]
    Crosshair,
    WindowPresets,
    Pin,
    Mouse,
    #[serde(alias = "ImageSearch")]
    Vision,
    AudioSense,
    Zoom,
    Modes,
    Macros,
    #[serde(alias = "Custom")]
    Commands,
    #[serde(alias = "Bindings")]
    Sound,
    Media,
    #[serde(alias = "Toolbox", alias = "Settings")]
    Hud,
    Ocr,
    Geometry,
    Esp,
    Timer,
    #[serde(alias = "Network")]
    Memory,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum UiLanguage {
    #[default]
    English,
    Icon,
    Vietnamese,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum VietnameseInputMode {
    #[default]
    Telex,
    Vni,
    Off,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum UiThemeMode {
    Dark,
    #[default]
    Light,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum FocusHighlightDecoration {
    #[default]
    #[serde(alias = "CyberMech")]
    Plain,
    Rainbow,
    FloralWood,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct HudPreset {
    pub id: u32,
    pub name: String,
    pub collapsed: bool,
    pub preview_enabled: bool,
    pub text: String,
    pub font_size: f32,
    pub background_opacity: f32,
    pub rounded_background: bool,
    #[serde(default)]
    pub border_enabled: bool,
    #[serde(default = "default_hud_border_color")]
    pub border_color: RgbaColor,
    #[serde(default = "default_hud_border_thickness")]
    pub border_thickness: f32,
    pub text_color: RgbaColor,
    pub background_color: RgbaColor,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl HudPreset {
    pub fn new(id: u32) -> Self {
        Self {
            id,
            name: format!("HUD {id}"),
            collapsed: true,
            preview_enabled: false,
            text: "HUD text".to_owned(),
            font_size: 28.0,
            background_opacity: 0.72,
            rounded_background: true,
            border_enabled: false,
            border_color: default_hud_border_color(),
            border_thickness: default_hud_border_thickness(),
            text_color: RgbaColor {
                r: 244,
                g: 244,
                b: 244,
                a: 255,
            },
            background_color: RgbaColor {
                r: 34,
                g: 34,
                b: 34,
                a: 255,
            },
            x: 660,
            y: 36,
            width: 600,
            height: 80,
        }
    }

    pub fn default_step_preview() -> Self {
        let mut preset = Self::new(0);
        preset.name = "Default HUD".to_owned();
        preset.collapsed = false;
        preset.preview_enabled = true;
        preset.x = 660;
        preset.y = 500;
        preset
    }
}

impl Default for HudPreset {
    fn default() -> Self {
        Self::new(1)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct TimerPreset {
    pub id: u32,
    pub name: String,
    pub collapsed: bool,
    pub preview_enabled: bool,
    #[serde(default = "default_true")]
    pub show_overlay: bool,
    pub show_minutes: bool,
    pub show_seconds: bool,
    pub show_ms: bool,
    pub text_color: RgbaColor,
    pub background_color: RgbaColor,
    pub background_opacity: f32,
    pub rounded_background: bool,
    pub font_size: f32,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub is_countdown: bool,
    pub duration_secs: u32,
    pub show_text: bool,
    pub show_progress_bar: bool,
    pub progress_color: RgbaColor,
    pub progress_height: u32,
    #[serde(default = "default_true")]
    pub progress_border_enabled: bool,
    #[serde(default = "default_timer_progress_border_color")]
    pub progress_border_color: RgbaColor,
    #[serde(default = "default_timer_progress_border_thickness")]
    pub progress_border_thickness: f32,
    #[serde(default = "default_timer_progress_smoothness_fps")]
    pub progress_smoothness_fps: u32,
}

impl TimerPreset {
    pub fn new(id: u32) -> Self {
        Self {
            id,
            name: format!("Timer {id}"),
            collapsed: true,
            preview_enabled: false,
            show_overlay: false,
            show_minutes: true,
            show_seconds: true,
            show_ms: true,
            text_color: RgbaColor {
                r: 244,
                g: 244,
                b: 244,
                a: 255,
            },
            background_color: RgbaColor {
                r: 34,
                g: 34,
                b: 34,
                a: 255,
            },
            background_opacity: 0.72,
            rounded_background: true,
            font_size: 28.0,
            x: 660,
            y: 136,
            width: 250,
            height: 60,
            is_countdown: false,
            duration_secs: 10,
            show_text: true,
            show_progress_bar: false,
            progress_color: RgbaColor {
                r: 0,
                g: 191,
                b: 255,
                a: 255,
            },
            progress_height: 10,
            progress_border_enabled: true,
            progress_border_color: RgbaColor {
                r: 255,
                g: 255,
                b: 255,
                a: 255,
            },
            progress_border_thickness: 1.0,
            progress_smoothness_fps: 30,
        }
    }
}

impl Default for TimerPreset {
    fn default() -> Self {
        Self::new(1)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct CommandPreset {
    pub id: u32,
    pub name: String,
    pub enabled: bool,
    pub collapsed: bool,
    pub hotkey: Option<HotkeyBinding>,
    pub target_window_title: Option<String>,
    pub extra_target_window_titles: Vec<String>,
    pub match_duplicate_window_titles: bool,
    pub use_powershell: bool,
    pub command: String,
    #[serde(skip)]
    pub run_output: Option<String>,
}

impl CommandPreset {
    pub fn new(id: u32) -> Self {
        Self {
            id,
            name: format!("Command {id}"),
            enabled: true,
            collapsed: true,
            hotkey: None,
            target_window_title: None,
            extra_target_window_titles: Vec::new(),
            match_duplicate_window_titles: true,
            use_powershell: false,
            command: String::new(),
            run_output: None,
        }
    }
}

impl Default for CommandPreset {
    fn default() -> Self {
        Self::new(1)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct AiSettings {
    pub api_key: String,
    pub show_api_key: bool,
    pub system_instruction: String,
    pub prompt: String,
    pub model: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct GroqSettings {
    pub api_key: String,
    #[serde(skip)]
    pub show_api_key: bool,
    pub enabled: bool,
    pub details_open: bool,
    pub gemini_api_key: String,
    #[serde(skip)]
    pub show_gemini_api_key: bool,
    pub ai_response_system_prompt: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum AiResponseProvider {
    #[default]
    Groq,
    GeminiLive,
}

impl Default for AiSettings {
    fn default() -> Self {
        Self {
            api_key: String::new(),
            show_api_key: false,
            system_instruction: "Convert the user's request into a JSON array of MacroNest macro steps. Each step must have at least: key, action, delay_ms. Use only supported MacroAction names. To build a toggle macro (alternating between two states on each trigger press), generate a 6-step pattern: Group 1 (State A): Step 1 (Action A, enabled: true), Step 3 (DisableStep for steps 1,3,4, enabled: true), Step 4 (EnableStep for steps 2,5,6, enabled: true). Group 2 (State B): Step 2 (Action B, enabled: false), Step 5 (EnableStep for steps 1,3,4, enabled: false), Step 6 (DisableStep for steps 2,5,6, enabled: false). Prefer KeyPress for taps, KeyDown/KeyUp for holds, TypeText for literal text, and MouseMoveAbsolute for exact coordinates. Return JSON only.".to_owned(),
            prompt: String::new(),
            model: "gemini-2.5-flash".to_owned(),
            enabled: true,
        }
    }
}

impl Default for GroqSettings {
    fn default() -> Self {
        Self {
            api_key: String::new(),
            show_api_key: false,
            enabled: false,
            details_open: false,
            gemini_api_key: String::new(),
            show_gemini_api_key: false,
            ai_response_system_prompt: "Provide a concise, direct answer in the user's language. Do not add greetings or markdown unless requested.".to_owned(),
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum MemoryDebuggerMethod {
    #[default]
    Windows,
    Veh,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum MemoryDebuggerArchitecture {
    #[default]
    Auto,
    X86,
    X64,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum MemoryAobDirection {
    #[default]
    After,
    Before,
    Both,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct MemoryCodeEntry {
    pub name: String,
    pub module: String,
    pub offset: usize,
    pub instruction: String,
    #[serde(default)]
    pub aob_signature: String,
    #[serde(default)]
    pub aob_target_offset: usize,
    pub writes: bool,
    #[serde(default)]
    pub original_bytes: Option<Vec<u8>>,
    #[serde(default)]
    pub patch_bytes: Option<Vec<u8>>,
    #[serde(default)]
    pub replaced: bool,
    #[serde(default)]
    pub highlighted: bool,
    #[serde(default)]
    pub target_address: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct MemoryPointerEntry {
    pub name: String,
    #[serde(default)]
    pub group: String,
    #[serde(default)]
    pub hexadecimal: bool,
    #[serde(default)]
    pub app_name: String,
    pub module: String,
    pub module_offset: usize,
    pub offsets: Vec<isize>,
    pub value_type: String,
    #[serde(default)]
    pub absolute_address: Option<usize>,
    #[serde(default)]
    pub code_module: String,
    #[serde(default)]
    pub code_offset: usize,
    #[serde(default)]
    pub code_address_offset: isize,
    #[serde(default)]
    pub runtime_address: Option<usize>,
    #[serde(default)]
    pub runtime_process_id: Option<u32>,
    /// Value observed at the tracked field when the alias was saved.  It is
    /// used to choose the right object when the code instruction touches many
    /// objects after a process restart.
    #[serde(default)]
    pub tracked_value: String,
    /// ASLR-safe signature of the object touched by the tracked instruction.
    /// This is preferred over `tracked_value`, which is expected to change.
    #[serde(default)]
    pub tracked_signature: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppState {
    pub active_style: CrosshairStyle,
    pub profiles: Vec<ProfileRecord>,
    pub selected_profile: Option<String>,
    pub show_window: bool,
    pub active_panel: AppPanel,
    pub memory_scan_hotkeys: Vec<(String, HotkeyBinding)>,
    #[serde(default)]
    pub memory_hotkey_require_target_focus: bool,
    pub memory_debugger_method: MemoryDebuggerMethod,
    pub memory_debugger_architecture: MemoryDebuggerArchitecture,
    #[serde(default)]
    pub memory_aob_direction: MemoryAobDirection,
    pub memory_pointer_scan_depth: usize,
    pub memory_pointer_scan_offset: String,
    pub memory_pointer_scan_memory_mb: usize,
    pub memory_pointer_scan_result_limit: usize,
    #[serde(default)]
    pub memory_pointer_must_end_with_enabled: bool,
    #[serde(default)]
    pub memory_pointer_must_end_with_offsets: String,
    #[serde(default = "default_true")]
    pub memory_pointer_strict_multi_scan: bool,
    #[serde(default = "default_true")]
    pub memory_pointer_exhaustive_scan: bool,
    pub memory_camera_x: String,
    pub memory_camera_y: String,
    pub memory_camera_z: String,
    pub memory_camera_viewport_width: String,
    pub memory_camera_viewport_height: String,
    pub memory_code_list: Vec<MemoryCodeEntry>,
    pub memory_pointer_list: Vec<MemoryPointerEntry>,
    #[serde(default = "default_memory_pinned_ui_scale")]
    pub memory_pinned_ui_scale: f32,
    #[serde(default = "default_memory_dump_range_count")]
    pub memory_dump_range_count: usize,
    #[serde(default)]
    pub memory_dump_stride: MemoryDumpStride,
    #[serde(default)]
    pub memory_dump_direction: MemoryDumpDirection,
    pub ui_language: UiLanguage,
    pub vietnamese_input_enabled: bool,
    pub vietnamese_input_mode: VietnameseInputMode,
    pub ui_theme: UiThemeMode,
    pub start_with_windows: bool,
    pub start_hidden_to_tray: bool,
    pub window_presets: Vec<WindowPreset>,
    pub next_preset_id: u32,
    #[serde(default)]
    pub window_layouts: Vec<WindowLayout>,
    #[serde(default)]
    pub next_window_layout_id: u32,
    pub window_expand_controls: WindowExpandControls,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub window_focus_presets: Vec<WindowFocusPreset>,
    pub next_window_focus_preset_id: u32,
    pub pin_presets: Vec<PinPreset>,
    pub next_pin_preset_id: u32,
    pub mouse_path_presets: Vec<MousePathPreset>,
    pub next_mouse_path_preset_id: u32,
    pub mouse_sensitivity_presets: Vec<MouseSensitivityPreset>,
    pub next_mouse_sensitivity_preset_id: u32,
    pub keyboard_arrow_mouse_enabled: bool,
    pub keyboard_arrow_mouse_step_px: u32,
    pub mouse_sensitivity_restore_on_exit: bool,
    pub mouse_sensitivity_restore_speed: u32,
    pub zoom_presets: Vec<ZoomPreset>,
    pub next_zoom_preset_id: u32,
    #[serde(alias = "toolbox_presets")]
    pub hud_presets: Vec<HudPreset>,
    #[serde(alias = "next_toolbox_preset_id")]
    pub next_hud_preset_id: u32,
    #[serde(alias = "custom_presets")]
    pub command_presets: Vec<CommandPreset>,
    #[serde(alias = "next_custom_preset_id")]
    pub next_command_preset_id: u32,
    pub master_presets: Vec<MasterPreset>,
    pub selected_master_preset_id: Option<u32>,
    pub next_master_preset_id: u32,
    pub macro_folders: Vec<MacroFolder>,
    pub next_macro_folder_id: u32,
    pub macro_groups: Vec<MacroGroup>,
    pub next_macro_group_id: u32,
    pub macro_presets: Vec<MacroPreset>,
    pub next_macro_preset_id: u32,
    #[serde(default)]
    pub geometry_presets: Vec<GeometryPreset>,
    #[serde(default)]
    pub next_geometry_preset_id: u32,
    #[serde(default)]
    pub esp_presets: Vec<EspPreset>,
    #[serde(default)]
    pub next_esp_preset_id: u32,
    pub macros_master_enabled: bool,
    #[serde(default)]
    pub windows_key_locked: bool,
    #[serde(default)]
    pub native_focus_highlight_enabled: bool,
    #[serde(default = "default_focus_highlight_color")]
    pub focus_highlight_color: RgbaColor,
    #[serde(default)]
    pub focus_highlight_decoration: FocusHighlightDecoration,
    #[serde(default, alias = "focus_highlight_rainbow", skip_serializing)]
    pub focus_highlight_rainbow_legacy: bool,
    #[serde(default)]
    pub focus_mode_enabled: bool,
    #[serde(default = "default_true")]
    pub focus_mode_follow_focused_window: bool,
    #[serde(default)]
    pub focus_mode_target_window: String,
    #[serde(default = "default_focus_mode_dim_percent")]
    pub focus_mode_dim_percent: u8,
    #[serde(default)]
    pub focus_mode_include_taskbar: bool,
    #[serde(default)]
    pub window_opacity_enabled: bool,
    #[serde(default = "default_true")]
    pub window_opacity_follow_focused_window: bool,
    #[serde(default)]
    pub window_opacity_target_window: String,
    #[serde(default = "default_window_opacity_percent")]
    pub window_opacity_percent: u8,
    #[serde(default)]
    pub interactive_window_pin_enabled: bool,
    #[serde(default)]
    pub protractor_enabled: bool,
    #[serde(default = "default_protractor_scale")]
    pub protractor_scale: f32,
    #[serde(default = "default_protractor_needle1_angle")]
    pub protractor_needle1_angle: f32,
    #[serde(default = "default_protractor_needle2_angle")]
    pub protractor_needle2_angle: f32,
    #[serde(default = "default_protractor_center_x")]
    pub protractor_center_x: i32,
    #[serde(default = "default_protractor_center_y")]
    pub protractor_center_y: i32,
    #[serde(default = "default_protractor_thickness")]
    pub protractor_thickness: f32,
    pub macros_master_hotkey: Option<HotkeyBinding>,
    #[serde(default = "default_true")]
    pub macro_infinite_loop_warning_enabled: bool,
    #[serde(alias = "image_search_presets")]
    pub vision_presets: Vec<VisionPreset>,
    #[serde(alias = "next_image_search_preset_id")]
    pub next_vision_preset_id: u32,
    #[serde(default)]
    pub audio_sense_presets: Vec<AudioSensePreset>,
    #[serde(default)]
    pub next_audio_sense_preset_id: u32,
    #[serde(default)]
    pub timer_presets: Vec<TimerPreset>,
    #[serde(default)]
    pub next_timer_preset_id: u32,
    pub ai_settings: AiSettings,
    pub groq_settings: GroqSettings,
    pub audio_settings: AudioSettings,
    #[serde(alias = "image_search_settings")]
    pub vision_settings: VisionSettings,
    #[serde(default = "default_macro_mouse_click_delay_ms")]
    pub macro_mouse_click_delay_ms: u32,
    #[serde(default = "default_macro_keyboard_key_press_delay_ms")]
    pub macro_keyboard_key_press_delay_ms: u32,
    #[serde(default, deserialize_with = "deserialize_global_constants")]
    pub global_constants: Vec<(String, String)>,
    #[serde(default)]
    pub disabled_global_constants: std::collections::HashSet<String>,
    #[serde(default)]
    pub custom_tables: Vec<CustomTable>,
    #[serde(default = "default_custom_table_id")]
    pub next_custom_table_id: u32,
    #[serde(default)]
    pub ocr_presets: Vec<OcrPreset>,
    #[serde(default = "default_ocr_language_code")]
    pub ocr_language: String,
    #[serde(default)]
    pub next_ocr_preset_id: u32,
    #[serde(default)]
    pub ocr_test_x: i32,
    #[serde(default)]
    pub ocr_test_y: i32,
    #[serde(default)]
    pub ocr_test_width: i32,
    #[serde(default)]
    pub ocr_test_height: i32,
    #[serde(skip)]
    pub ocr_test_running: bool,
    #[serde(skip)]
    pub ocr_test_error: Option<String>,
    #[serde(skip)]
    pub ocr_test_result: Option<OcrResult>,
    #[serde(default = "default_true")]
    pub quick_actions_copy_x: bool,
    #[serde(default = "default_true")]
    pub quick_actions_copy_y: bool,
    #[serde(default = "default_true")]
    pub quick_actions_copy_color: bool,
    #[serde(default = "default_true")]
    pub quick_actions_copy_ruler: bool,
    #[serde(skip)]
    pub resource_monitor_overlay_enabled: bool,
    #[serde(default)]
    pub quick_key_display_enabled: bool,
    #[serde(default = "default_quick_key_display_x")]
    pub quick_key_display_x: i32,
    #[serde(default = "default_quick_key_display_y")]
    pub quick_key_display_y: i32,
    #[serde(default = "default_quick_key_display_size")]
    pub quick_key_display_size: f32,
    #[serde(default)]
    pub quick_key_display_mode: QuickKeyDisplayMode,
    #[serde(default)]
    pub quick_key_display_mascot_style: MascotStyle,
    #[serde(default)]
    pub quick_key_display_mascot_styles: Vec<MascotStyle>,
    #[serde(default)]
    pub quick_key_display_mascot_positions: Vec<(MascotStyle, i32, i32)>,
    #[serde(default)]
    pub quick_screen_draw_enabled: bool,
    #[serde(default)]
    pub quick_screen_draw_hotkey: Option<HotkeyBinding>,
    #[serde(default = "default_screen_draw_color")]
    pub quick_screen_draw_color: RgbaColor,
    #[serde(default = "default_screen_draw_brush_size")]
    pub quick_screen_draw_brush_size: f32,
    #[serde(default)]
    pub quick_screen_draw_smoothing: bool,
    #[serde(default = "default_screen_draw_smoothing_amount")]
    pub quick_screen_draw_smoothing_amount: f32,
    #[serde(default)]
    pub quick_screen_draw_fill: bool,
    #[serde(default = "default_screen_draw_freeze")]
    pub quick_screen_draw_freeze: bool,
    #[serde(default)]
    pub quick_screen_draw_tool: QuickScreenDrawTool,
    #[serde(default)]
    pub quick_screen_draw_text_border: bool,
    #[serde(default)]
    pub quick_video_record_enabled: bool,
    #[serde(default)]
    pub quick_video_record_hotkey: Option<HotkeyBinding>,
    #[serde(default)]
    pub quick_video_record_mode: QuickVideoRecordMode,
    #[serde(default)]
    pub quick_video_record_target_window: String,
    #[serde(default)]
    pub quick_video_record_region: Option<(i32, i32, i32, i32)>,
    #[serde(default = "default_quick_video_output_dir")]
    pub quick_video_record_output_dir: String,
    #[serde(default = "default_quick_video_record_fps")]
    pub quick_video_record_fps: u32,
    #[serde(default = "default_true")]
    pub quick_video_copy_after_recording: bool,
    #[serde(default = "default_true")]
    pub quick_video_audio_system: bool,
    #[serde(default)]
    pub quick_video_audio_mic: bool,
    #[serde(default)]
    pub quick_video_audio_app_windows: Vec<String>,
    #[serde(default)]
    pub quick_video_switch_on_focus: bool,
    #[serde(default)]
    pub quick_video_switch_windows: Vec<String>,
    #[serde(default)]
    pub quick_video_switch_match_duplicate: bool,
    #[serde(default)]
    pub quick_key_sound_enabled: bool,
    #[serde(default)]
    pub quick_key_sound_style: u32,
    #[serde(default = "default_key_sound_volume")]
    pub quick_key_sound_volume: f32,
    #[serde(default)]
    pub quick_ocr_enabled: bool,
    #[serde(default)]
    pub quick_ocr_hotkey: Option<HotkeyBinding>,
    #[serde(default = "default_ocr_language_code")]
    pub quick_ocr_language: String,
    #[serde(default = "default_screen_draw_freeze")]
    pub quick_ocr_freeze: bool,
    #[serde(default)]
    pub quick_fps_overlay_enabled: bool,
    #[serde(default)]
    pub quick_fps_overlay_target_window: String,
    #[serde(default)]
    pub quick_fps_overlay_position: u8,
    #[serde(default = "default_quick_fps_overlay_font_size")]
    pub quick_fps_overlay_font_size: f32,
    #[serde(default = "default_quick_fps_overlay_color")]
    pub quick_fps_overlay_color: RgbaColor,
    #[serde(default = "default_quick_fps_overlay_format")]
    pub quick_fps_overlay_format: String,
    #[serde(default = "default_quick_fps_overlay_show_bg")]
    pub quick_fps_overlay_show_bg: bool,
    #[serde(default = "default_quick_fps_overlay_bg_opacity")]
    pub quick_fps_overlay_bg_opacity: f32,
    #[serde(default = "default_quick_fps_overlay_offset")]
    pub quick_fps_overlay_offset_x: i32,
    #[serde(default = "default_quick_fps_overlay_offset")]
    pub quick_fps_overlay_offset_y: i32,
    #[serde(default = "default_quick_fps_overlay_custom_x")]
    pub quick_fps_overlay_custom_x: i32,
    #[serde(default = "default_quick_fps_overlay_custom_y")]
    pub quick_fps_overlay_custom_y: i32,
    #[serde(default)]
    pub quick_mouse_mirror_enabled: bool,
    #[serde(default)]
    pub quick_mouse_mirror_hotkey: Option<HotkeyBinding>,
    #[serde(default)]
    pub quick_mouse_mirror_source_window: String,
    #[serde(default)]
    pub quick_mouse_mirror_target_windows: Vec<String>,
    #[serde(default)]
    pub quick_mouse_mirror_auto_same_title: bool,
    #[serde(default = "default_true")]
    pub quick_mouse_mirror_scale_coords: bool,
    #[serde(default)]
    pub quick_mouse_mirror_hover: bool,
    #[serde(default = "default_true")]
    pub quick_mouse_mirror_right_middle: bool,
    #[serde(default = "default_true")]
    pub quick_mouse_mirror_scroll: bool,
    #[serde(default)]
    pub quick_mouse_mirror_keyboard: bool,
    #[serde(default = "default_true")]
    pub quick_mouse_mirror_require_source_focus: bool,
    #[serde(default = "default_quick_mouse_mirror_move_interval_ms")]
    pub quick_mouse_mirror_move_interval_ms: u32,
    #[serde(default)]
    pub quick_mouse_mirror_bidirectional: bool,
    #[serde(default)]
    pub quick_mouse_mirror_active_preset_id: Option<u32>,
    #[serde(default)]
    pub quick_mouse_mirror_presets: Vec<MouseMirrorPreset>,
}

impl AppState {
    pub fn reset_session_preset_visibility(&mut self) -> bool {
        let mut changed = false;

        for profile in &mut self.profiles {
            if !profile.collapsed {
                profile.collapsed = true;
                changed = true;
            }
        }

        for preset in &mut self.window_presets {
            if !preset.collapsed {
                preset.collapsed = true;
                changed = true;
            }
            if preset.preview_enabled {
                preset.preview_enabled = false;
                changed = true;
            }
        }

        for layout in &mut self.window_layouts {
            if !layout.collapsed {
                layout.collapsed = true;
                changed = true;
            }
        }

        for preset in &mut self.window_focus_presets {
            if !preset.collapsed {
                preset.collapsed = true;
                changed = true;
            }
        }

        for preset in &mut self.pin_presets {
            if !preset.collapsed {
                preset.collapsed = true;
                changed = true;
            }
            if preset.preview_enabled {
                preset.preview_enabled = false;
                changed = true;
            }
        }

        for preset in &mut self.mouse_path_presets {
            if !preset.collapsed {
                preset.collapsed = true;
                changed = true;
            }
        }

        for preset in &mut self.mouse_sensitivity_presets {
            if !preset.collapsed {
                preset.collapsed = true;
                changed = true;
            }
        }

        for preset in &mut self.zoom_presets {
            if !preset.collapsed {
                preset.collapsed = true;
                changed = true;
            }
            if preset.preview_enabled {
                preset.preview_enabled = false;
                changed = true;
            }
        }

        for preset in &mut self.hud_presets {
            if !preset.collapsed {
                preset.collapsed = true;
                changed = true;
            }
            if preset.preview_enabled {
                preset.preview_enabled = false;
                changed = true;
            }
        }

        for preset in &mut self.command_presets {
            if !preset.collapsed {
                preset.collapsed = true;
                changed = true;
            }
        }

        for preset in &mut self.master_presets {
            if !preset.collapsed {
                preset.collapsed = true;
                changed = true;
            }
        }

        for folder in &mut self.macro_folders {
            if !folder.collapsed {
                folder.collapsed = true;
                changed = true;
            }
        }

        for group in &mut self.macro_groups {
            if !group.collapsed {
                group.collapsed = true;
                changed = true;
            }
            for preset in &mut group.presets {
                if !preset.collapsed {
                    preset.collapsed = true;
                    changed = true;
                }
            }
        }

        for preset in &mut self.macro_presets {
            if !preset.collapsed {
                preset.collapsed = true;
                changed = true;
            }
        }

        for preset in &mut self.geometry_presets {
            if !preset.collapsed {
                preset.collapsed = true;
                changed = true;
            }
        }

        for preset in &mut self.esp_presets {
            if !preset.collapsed {
                preset.collapsed = true;
                changed = true;
            }
        }

        for preset in &mut self.vision_presets {
            if !preset.collapsed {
                preset.collapsed = true;
                changed = true;
            }
            if preset.show_search_region_overlay {
                preset.show_search_region_overlay = false;
                changed = true;
            }
        }

        for preset in &mut self.audio_sense_presets {
            if !preset.collapsed {
                preset.collapsed = true;
                changed = true;
            }
        }

        for preset in &mut self.timer_presets {
            if !preset.collapsed {
                preset.collapsed = true;
                changed = true;
            }
            if preset.preview_enabled {
                preset.preview_enabled = false;
                changed = true;
            }
        }

        for preset in &mut self.ocr_presets {
            if !preset.collapsed {
                preset.collapsed = true;
                changed = true;
            }
            if preset.preview_enabled {
                preset.preview_enabled = false;
                changed = true;
            }
        }

        for preset in &mut self.audio_settings.library {
            if !preset.collapsed {
                preset.collapsed = true;
                changed = true;
            }
        }

        for preset in &mut self.audio_settings.presets {
            if !preset.collapsed {
                preset.collapsed = true;
                changed = true;
            }
        }

        if self.interactive_window_pin_enabled {
            self.interactive_window_pin_enabled = false;
            changed = true;
        }

        changed
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            active_style: CrosshairStyle {
                enabled: false,
                ..CrosshairStyle::default()
            },
            profiles: Vec::new(),
            selected_profile: None,
            show_window: true,
            active_panel: AppPanel::Macros,
            memory_scan_hotkeys: Vec::new(),
            memory_hotkey_require_target_focus: false,
            memory_debugger_method: MemoryDebuggerMethod::Windows,
            memory_debugger_architecture: MemoryDebuggerArchitecture::Auto,
            memory_aob_direction: MemoryAobDirection::After,
            memory_pointer_scan_depth: 5,
            memory_pointer_scan_offset: "1000".to_owned(),
            memory_pointer_scan_memory_mb: 1024,
            memory_pointer_scan_result_limit: 256,
            memory_pointer_must_end_with_enabled: false,
            memory_pointer_must_end_with_offsets: String::new(),
            memory_pointer_strict_multi_scan: true,
            memory_pointer_exhaustive_scan: true,
            memory_camera_x: String::new(),
            memory_camera_y: String::new(),
            memory_camera_z: String::new(),
            memory_camera_viewport_width: "1920".to_owned(),
            memory_camera_viewport_height: "1080".to_owned(),
            memory_code_list: Vec::new(),
            memory_pointer_list: Vec::new(),
            memory_pinned_ui_scale: 1.0,
            memory_dump_range_count: 500,
            memory_dump_stride: MemoryDumpStride::Auto,
            memory_dump_direction: MemoryDumpDirection::Surrounding,
            ui_language: UiLanguage::English,
            vietnamese_input_enabled: false,
            vietnamese_input_mode: VietnameseInputMode::Telex,
            ui_theme: UiThemeMode::Dark,
            start_with_windows: false,
            start_hidden_to_tray: false,
            window_presets: Vec::new(),
            next_preset_id: 1,
            window_layouts: Vec::new(),
            next_window_layout_id: 1,
            window_expand_controls: WindowExpandControls::default(),
            window_focus_presets: Vec::new(),
            next_window_focus_preset_id: 1,
            pin_presets: Vec::new(),
            next_pin_preset_id: 1,
            mouse_path_presets: Vec::new(),
            next_mouse_path_preset_id: 1,
            mouse_sensitivity_presets: Vec::new(),
            next_mouse_sensitivity_preset_id: 1,
            keyboard_arrow_mouse_enabled: false,
            keyboard_arrow_mouse_step_px: 4,
            mouse_sensitivity_restore_on_exit: false,
            mouse_sensitivity_restore_speed: 6,
            zoom_presets: Vec::new(),
            next_zoom_preset_id: 1,
            hud_presets: Vec::new(),
            next_hud_preset_id: 1,
            command_presets: Vec::new(),
            next_command_preset_id: 1,
            master_presets: Vec::new(),
            selected_master_preset_id: None,
            next_master_preset_id: 1,
            macro_folders: Vec::new(),
            next_macro_folder_id: 1,
            macro_groups: Vec::new(),
            next_macro_group_id: 1,
            macro_presets: Vec::new(),
            next_macro_preset_id: 1,
            geometry_presets: Vec::new(),
            next_geometry_preset_id: 1,
            esp_presets: Vec::new(),
            next_esp_preset_id: 1,
            macros_master_enabled: true,
            windows_key_locked: false,
            native_focus_highlight_enabled: false,
            focus_highlight_color: default_focus_highlight_color(),
            focus_highlight_decoration: FocusHighlightDecoration::Plain,
            focus_highlight_rainbow_legacy: false,
            focus_mode_enabled: false,
            focus_mode_follow_focused_window: true,
            focus_mode_target_window: String::new(),
            focus_mode_dim_percent: default_focus_mode_dim_percent(),
            focus_mode_include_taskbar: false,
            window_opacity_enabled: false,
            window_opacity_follow_focused_window: true,
            window_opacity_target_window: String::new(),
            window_opacity_percent: default_window_opacity_percent(),
            interactive_window_pin_enabled: false,
            protractor_enabled: false,
            protractor_scale: 1.0,
            protractor_needle1_angle: 0.0,
            protractor_needle2_angle: 90.0,
            protractor_center_x: 500,
            protractor_center_y: 500,
            protractor_thickness: 2.0,
            macros_master_hotkey: None,
            macro_infinite_loop_warning_enabled: true,
            vision_presets: vec![VisionPreset::default()],
            next_vision_preset_id: 2,
            audio_sense_presets: Vec::new(),
            next_audio_sense_preset_id: 1,
            timer_presets: Vec::new(),
            next_timer_preset_id: 1,
            ai_settings: AiSettings::default(),
            groq_settings: GroqSettings::default(),
            audio_settings: AudioSettings::default(),
            vision_settings: VisionSettings::default(),
            macro_mouse_click_delay_ms: 0,
            macro_keyboard_key_press_delay_ms: 0,
            global_constants: Vec::new(),
            disabled_global_constants: std::collections::HashSet::new(),
            custom_tables: Vec::new(),
            next_custom_table_id: 1,
            ocr_presets: Vec::new(),
            ocr_language: default_ocr_language_code(),
            next_ocr_preset_id: 1,
            ocr_test_x: 0,
            ocr_test_y: 0,
            ocr_test_width: 320,
            ocr_test_height: 180,
            ocr_test_running: false,
            ocr_test_error: None,
            ocr_test_result: None,
            quick_actions_copy_x: true,
            quick_actions_copy_y: true,
            quick_actions_copy_color: true,
            quick_actions_copy_ruler: true,
            resource_monitor_overlay_enabled: false,
            quick_key_display_enabled: false,
            quick_key_display_x: default_quick_key_display_x(),
            quick_key_display_y: default_quick_key_display_y(),
            quick_key_display_size: default_quick_key_display_size(),
            quick_key_display_mode: QuickKeyDisplayMode::Mascot,
            quick_key_display_mascot_style: MascotStyle::Hachiware,
            quick_key_display_mascot_styles: vec![MascotStyle::Hachiware],
            quick_key_display_mascot_positions: Vec::new(),
            quick_screen_draw_enabled: false,
            quick_screen_draw_hotkey: None,
            quick_screen_draw_color: default_screen_draw_color(),
            quick_screen_draw_brush_size: default_screen_draw_brush_size(),
            quick_screen_draw_smoothing: false,
            quick_screen_draw_smoothing_amount: default_screen_draw_smoothing_amount(),
            quick_screen_draw_fill: false,
            quick_screen_draw_freeze: default_screen_draw_freeze(),
            quick_screen_draw_tool: QuickScreenDrawTool::Brush,
            quick_screen_draw_text_border: false,
            quick_video_record_enabled: false,
            quick_video_record_hotkey: None,
            quick_video_record_mode: QuickVideoRecordMode::FullScreen,
            quick_video_record_target_window: String::new(),
            quick_video_record_region: None,
            quick_video_record_output_dir: default_quick_video_output_dir(),
            quick_video_record_fps: default_quick_video_record_fps(),
            quick_video_copy_after_recording: true,
            quick_video_audio_system: true,
            quick_video_audio_mic: false,
            quick_video_audio_app_windows: Vec::new(),
            quick_video_switch_on_focus: false,
            quick_video_switch_windows: Vec::new(),
            quick_video_switch_match_duplicate: false,
            quick_key_sound_enabled: false,
            quick_key_sound_style: 2,
            quick_key_sound_volume: default_key_sound_volume(),
            quick_ocr_enabled: false,
            quick_ocr_hotkey: None,
            quick_ocr_language: default_ocr_language_code(),
            quick_ocr_freeze: default_screen_draw_freeze(),
            quick_fps_overlay_enabled: false,
            quick_fps_overlay_target_window: String::new(),
            quick_fps_overlay_position: 0,
            quick_fps_overlay_font_size: default_quick_fps_overlay_font_size(),
            quick_fps_overlay_color: default_quick_fps_overlay_color(),
            quick_fps_overlay_format: default_quick_fps_overlay_format(),
            quick_fps_overlay_show_bg: default_quick_fps_overlay_show_bg(),
            quick_fps_overlay_bg_opacity: default_quick_fps_overlay_bg_opacity(),
            quick_fps_overlay_offset_x: default_quick_fps_overlay_offset(),
            quick_fps_overlay_offset_y: default_quick_fps_overlay_offset(),
            quick_fps_overlay_custom_x: default_quick_fps_overlay_custom_x(),
            quick_fps_overlay_custom_y: default_quick_fps_overlay_custom_y(),
            quick_mouse_mirror_enabled: false,
            quick_mouse_mirror_hotkey: None,
            quick_mouse_mirror_source_window: String::new(),
            quick_mouse_mirror_target_windows: Vec::new(),
            quick_mouse_mirror_auto_same_title: false,
            quick_mouse_mirror_scale_coords: true,
            quick_mouse_mirror_hover: false,
            quick_mouse_mirror_right_middle: true,
            quick_mouse_mirror_scroll: true,
            quick_mouse_mirror_keyboard: false,
            quick_mouse_mirror_require_source_focus: true,
            quick_mouse_mirror_move_interval_ms: default_quick_mouse_mirror_move_interval_ms(),
            quick_mouse_mirror_bidirectional: false,
            quick_mouse_mirror_active_preset_id: None,
            quick_mouse_mirror_presets: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::AppState;

    #[test]
    fn app_state_defaults_quick_fps_overlay() {
        let state = AppState::default();
        assert!(!state.quick_fps_overlay_enabled);
        assert_eq!(state.quick_fps_overlay_target_window, "");
        assert_eq!(state.quick_fps_overlay_position, 0);
        assert_eq!(state.quick_fps_overlay_font_size, 20.0);
        assert_eq!(state.quick_fps_overlay_format, "{fps} FPS");
        assert_eq!(state.quick_fps_overlay_color.r, 50);
        assert_eq!(state.quick_fps_overlay_color.g, 255);
        assert_eq!(state.quick_fps_overlay_color.b, 50);
        assert!(state.quick_fps_overlay_show_bg);
        assert_eq!(state.quick_fps_overlay_bg_opacity, 0.75);
        assert_eq!(state.quick_fps_overlay_offset_x, 14);
        assert_eq!(state.quick_fps_overlay_offset_y, 14);
        assert_eq!(state.quick_fps_overlay_custom_x, 100);
        assert_eq!(state.quick_fps_overlay_custom_y, 100);
    }

    #[test]
    fn app_state_defaults_quick_mouse_mirror() {
        let state: AppState = serde_json::from_value(json!({})).expect("default app state");
        assert!(!state.quick_mouse_mirror_enabled);
        assert!(state.quick_mouse_mirror_hotkey.is_none());
        assert_eq!(state.quick_mouse_mirror_source_window, "");
        assert!(state.quick_mouse_mirror_target_windows.is_empty());
        assert!(!state.quick_mouse_mirror_auto_same_title);
        assert!(state.quick_mouse_mirror_scale_coords);
        assert!(!state.quick_mouse_mirror_hover);
        assert!(state.quick_mouse_mirror_right_middle);
        assert!(state.quick_mouse_mirror_scroll);
        assert!(!state.quick_mouse_mirror_keyboard);
        assert!(state.quick_mouse_mirror_require_source_focus);
        assert_eq!(state.quick_mouse_mirror_move_interval_ms, 8);
        assert!(!state.quick_mouse_mirror_bidirectional);
        assert!(state.quick_mouse_mirror_active_preset_id.is_none());
        assert!(state.quick_mouse_mirror_presets.is_empty());
    }

    #[test]
    fn app_state_defaults_memory_pinned_ui_scale() {
        let state: AppState = serde_json::from_value(json!({})).expect("default app state");
        assert!((state.memory_pinned_ui_scale - 1.0).abs() < f32::EPSILON);
        assert_eq!(state.memory_dump_range_count, 500);
        assert_eq!(state.memory_dump_stride, super::MemoryDumpStride::Auto);
        assert_eq!(state.memory_dump_direction, super::MemoryDumpDirection::Surrounding);
        assert!(!state.quick_video_switch_match_duplicate);
    }

    #[test]
    fn app_state_deserializes_legacy_alias_fields() {
        let state: AppState = serde_json::from_value(json!({
            "toolbox_presets": [{ "id": 7, "name": "HUD 7" }],
            "next_toolbox_preset_id": 8,
            "custom_presets": [{ "id": 9, "name": "Command 9" }],
            "next_custom_preset_id": 10,
            "focus_highlight_rainbow": true
        }))
        .expect("legacy app state aliases should deserialize");

        assert_eq!(state.hud_presets.len(), 1);
        assert_eq!(state.hud_presets[0].id, 7);
        assert_eq!(state.next_hud_preset_id, 8);
        assert_eq!(state.command_presets.len(), 1);
        assert_eq!(state.command_presets[0].id, 9);
        assert_eq!(state.next_command_preset_id, 10);
        assert!(state.focus_highlight_rainbow_legacy);
    }

    #[test]
    fn app_state_maps_legacy_cyber_mech_focus_highlight_to_plain() {
        let state: AppState = serde_json::from_value(json!({
            "focus_highlight_decoration": "CyberMech"
        }))
        .expect("legacy CyberMech decoration should deserialize");

        assert_eq!(
            state.focus_highlight_decoration,
            super::FocusHighlightDecoration::Plain
        );
    }

    #[test]
    fn app_state_deserializes_numeric_and_text_global_constants() {
        let state: AppState = serde_json::from_value(json!({
            "global_constants": [
                ["HP", 123],
                ["NAME", "hello123"]
            ]
        }))
        .expect("global constants should accept legacy numbers and text");

        assert_eq!(
            state.global_constants,
            vec![
                ("HP".to_owned(), "123".to_owned()),
                ("NAME".to_owned(), "hello123".to_owned())
            ]
        );
    }

    #[test]
    fn app_state_custom_tables_and_disabled_constants_roundtrip() {
        let mut state = AppState::default();
        state.disabled_global_constants.insert("HP".to_string());
        state.custom_tables.push(super::CustomTable {
            id: 1,
            name: "Objects_3D".to_string(),
            enabled: true,
            collapsed: false,
            value_type: super::MemoryValueType::F32,
            columns: vec!["x".to_string(), "y".to_string(), "z".to_string()],
            column_offsets: vec!["0x0".to_string(), "0x4".to_string(), "0x8".to_string()],
            rows: vec![super::CustomTableRow {
                id: 1,
                enabled: true,
                name: "Ore_1".to_string(),
                base_address: "0x140000".to_string(),
                values: vec!["100.5".to_string(), "200.0".to_string(), "-50.2".to_string()],
            }],
            row_prefix: "Ore_".to_string(),
        });

        let json = serde_json::to_value(&state).expect("serialize");
        let deserialized: AppState = serde_json::from_value(json).expect("deserialize");

        assert!(deserialized.disabled_global_constants.contains("HP"));
        assert_eq!(deserialized.custom_tables.len(), 1);
        assert_eq!(deserialized.custom_tables[0].name, "Objects_3D");
        assert_eq!(deserialized.custom_tables[0].value_type, super::MemoryValueType::F32);
        assert_eq!(deserialized.custom_tables[0].column_offsets.len(), 3);
        assert_eq!(deserialized.custom_tables[0].rows[0].name, "Ore_1");
        assert_eq!(deserialized.custom_tables[0].rows[0].base_address, "0x140000");
        assert_eq!(deserialized.custom_tables[0].rows[0].values[0], "100.5");
        assert_eq!(deserialized.custom_tables[0].row_prefix, "Ore_");
        assert_eq!(deserialized.custom_tables[0].current_prefix(), "Ore_");
    }

    #[test]
    fn split_prefix_and_number_and_table_prefix_tests() {
        assert_eq!(super::split_prefix_and_number("a1"), ("a", Some(1)));
        assert_eq!(super::split_prefix_and_number("a36"), ("a", Some(36)));
        assert_eq!(super::split_prefix_and_number("b1"), ("b", Some(1)));
        assert_eq!(super::split_prefix_and_number("b"), ("b", None));
        assert_eq!(super::split_prefix_and_number("hunter_1"), ("hunter_", Some(1)));
        assert_eq!(super::split_prefix_and_number("target"), ("target", None));
        assert_eq!(super::split_prefix_and_number("12"), ("", Some(12)));
        assert_eq!(super::split_prefix_and_number(""), ("", None));

        let mut table = super::CustomTable::default();
        assert_eq!(table.current_prefix(), "a");

        table.row_prefix = "b".to_string();
        assert_eq!(table.current_prefix(), "b");

        table.rows.push(super::CustomTableRow {
            id: 1,
            enabled: true,
            name: "c1".to_string(),
            ..Default::default()
        });
        assert_eq!(table.current_prefix(), "c");
    }

    #[test]
    fn reset_session_preset_visibility_collapses_and_hides_session_previews() {
        let mut state = AppState::default();
        state.profiles.push(super::ProfileRecord {
            collapsed: false,
            ..Default::default()
        });
        state.window_presets.push(super::WindowPreset {
            collapsed: false,
            preview_enabled: true,
            ..Default::default()
        });
        state.window_layouts.push(super::WindowLayout {
            collapsed: false,
            ..Default::default()
        });
        state.window_focus_presets.push(super::WindowFocusPreset {
            collapsed: false,
            ..Default::default()
        });
        state.pin_presets.push(super::PinPreset {
            collapsed: false,
            preview_enabled: true,
            ..Default::default()
        });
        state.mouse_path_presets.push(super::MousePathPreset {
            collapsed: false,
            ..Default::default()
        });
        state
            .mouse_sensitivity_presets
            .push(super::MouseSensitivityPreset {
                collapsed: false,
                ..Default::default()
            });
        state.zoom_presets.push(super::ZoomPreset {
            collapsed: false,
            preview_enabled: true,
            ..Default::default()
        });
        state.hud_presets.push(super::HudPreset {
            collapsed: false,
            preview_enabled: true,
            ..Default::default()
        });
        state.command_presets.push(super::CommandPreset {
            collapsed: false,
            ..Default::default()
        });
        state.master_presets.push(super::MasterPreset {
            collapsed: false,
            ..Default::default()
        });
        state.macro_folders.push(super::MacroFolder {
            collapsed: false,
            ..Default::default()
        });
        state.macro_groups.push(super::MacroGroup {
            collapsed: false,
            presets: vec![super::MacroPreset {
                collapsed: false,
                ..Default::default()
            }],
            ..Default::default()
        });
        state.macro_presets.push(super::MacroPreset {
            collapsed: false,
            ..Default::default()
        });
        state.geometry_presets.push(super::GeometryPreset {
            collapsed: false,
            ..Default::default()
        });
        state.vision_presets.push(super::VisionPreset {
            collapsed: false,
            show_search_region_overlay: true,
            ..Default::default()
        });
        state.audio_sense_presets.push(super::AudioSensePreset {
            collapsed: false,
            ..Default::default()
        });
        state.timer_presets.push(super::TimerPreset {
            collapsed: false,
            preview_enabled: true,
            ..Default::default()
        });
        state.ocr_presets.push(super::OcrPreset {
            collapsed: false,
            preview_enabled: true,
            ..Default::default()
        });
        state
            .audio_settings
            .library
            .push(crate::model::SoundLibraryItem {
                collapsed: false,
                ..Default::default()
            });
        state
            .audio_settings
            .presets
            .push(crate::model::SoundPreset {
                collapsed: false,
                ..Default::default()
            });

        assert!(state.reset_session_preset_visibility());

        assert!(state.profiles.iter().all(|preset| preset.collapsed));
        assert!(
            state
                .window_presets
                .iter()
                .all(|preset| preset.collapsed && !preset.preview_enabled)
        );
        assert!(state.window_layouts.iter().all(|preset| preset.collapsed));
        assert!(
            state
                .window_focus_presets
                .iter()
                .all(|preset| preset.collapsed)
        );
        assert!(
            state
                .pin_presets
                .iter()
                .all(|preset| preset.collapsed && !preset.preview_enabled)
        );
        assert!(
            state
                .mouse_path_presets
                .iter()
                .all(|preset| preset.collapsed)
        );
        assert!(
            state
                .mouse_sensitivity_presets
                .iter()
                .all(|preset| preset.collapsed)
        );
        assert!(
            state
                .zoom_presets
                .iter()
                .all(|preset| preset.collapsed && !preset.preview_enabled)
        );
        assert!(
            state
                .hud_presets
                .iter()
                .all(|preset| preset.collapsed && !preset.preview_enabled)
        );
        assert!(state.command_presets.iter().all(|preset| preset.collapsed));
        assert!(state.master_presets.iter().all(|preset| preset.collapsed));
        assert!(state.macro_folders.iter().all(|preset| preset.collapsed));
        assert!(state.macro_groups.iter().all(|preset| {
            preset.collapsed
                && preset
                    .presets
                    .iter()
                    .all(|macro_preset| macro_preset.collapsed)
        }));
        assert!(state.macro_presets.iter().all(|preset| preset.collapsed));
        assert!(state.geometry_presets.iter().all(|preset| preset.collapsed));
        assert!(
            state
                .vision_presets
                .iter()
                .all(|preset| preset.collapsed && !preset.show_search_region_overlay)
        );
        assert!(
            state
                .audio_sense_presets
                .iter()
                .all(|preset| preset.collapsed)
        );
        assert!(
            state
                .timer_presets
                .iter()
                .all(|preset| preset.collapsed && !preset.preview_enabled)
        );
        assert!(
            state
                .ocr_presets
                .iter()
                .all(|preset| preset.collapsed && !preset.preview_enabled)
        );
        assert!(
            state
                .audio_settings
                .library
                .iter()
                .all(|preset| preset.collapsed)
        );
        assert!(
            state
                .audio_settings
                .presets
                .iter()
                .all(|preset| preset.collapsed)
        );
    }

    #[test]
    fn test_parse_offset_and_address_math() {
        assert_eq!(super::parse_offset("0x0"), Some(0));
        assert_eq!(super::parse_offset("+0x4"), Some(4));
        assert_eq!(super::parse_offset("0x28"), Some(40));
        assert_eq!(super::parse_offset("-0x10"), Some(-16));
        assert_eq!(super::parse_offset("8"), Some(8));
        assert_eq!(super::parse_offset(""), Some(0));

        assert_eq!(super::add_offset_to_address("0x14050000", 0), "0x14050000");
        assert_eq!(super::add_offset_to_address("0x14050000", 4), "0x14050004");
        assert_eq!(super::add_offset_to_address("0x14050000", 0x28), "0x14050028");
        assert_eq!(super::add_offset_to_address("game.exe+0x500", 0x28), "game.exe+0x528");
        assert_eq!(super::add_offset_to_address("[0x1400]+0x10", 4), "[0x1400]+0x14");
    }

    #[test]
    fn test_parse_pointer_line() {
        assert_eq!(
            super::parse_pointer_line("0x14050000"),
            Some((String::new(), "0x14050000".to_string()))
        );
        assert_eq!(
            super::parse_pointer_line("Enemy1 0x14050000"),
            Some(("Enemy1".to_string(), "0x14050000".to_string()))
        );
        assert_eq!(
            super::parse_pointer_line("0x14050000 Enemy1"),
            Some(("Enemy1".to_string(), "0x14050000".to_string()))
        );
        assert_eq!(
            super::parse_pointer_line("Boss: 0x7FF7B000"),
            Some(("Boss".to_string(), "0x7FF7B000".to_string()))
        );
        assert_eq!(
            super::parse_pointer_line("game.exe+0x500000"),
            Some((String::new(), "game.exe+0x500000".to_string()))
        );
    }

    #[test]
    fn test_custom_table_offsets_and_backward_compatibility() {
        // Verify hex address calculation for 3D coordinates (x, y, z with offsets 0x0, 0x8, 0x4)
        let base = "0x233AE388958";
        assert_eq!(super::add_offset_to_address(base, 0), "0x233AE388958");
        assert_eq!(super::add_offset_to_address(base, 0x8), "0x233AE388960");
        assert_eq!(super::add_offset_to_address(base, 0x4), "0x233AE38895C");

        // Verify backward compatibility: missing base_address and value_type deserialize cleanly
        let json_old = r#"{
            "id": 1,
            "name": "the red church",
            "enabled": true,
            "columns": ["x", "y", "z"],
            "column_offsets": ["0x0", "0x8", "0x4"],
            "rows": [
                {
                    "id": 1,
                    "enabled": true,
                    "name": "0x233AE388958",
                    "values": ["0", "0x8", "0x4"]
                }
            ]
        }"#;

        let table: super::CustomTable = serde_json::from_str(json_old).expect("deserialize old table");
        assert_eq!(table.value_type, super::MemoryValueType::F32);
        assert_eq!(table.rows[0].base_address, "");
        assert_eq!(table.rows[0].name, "0x233AE388958");
    }
}


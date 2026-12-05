use std::collections::HashMap;
use serde::{Deserialize, Serialize};

use super::{MemoryValueType, RgbaColor};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum EspMarkerKind {
    #[default]
    Dot,
    Box,
    Box3D,
    None,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum EspMarkerSource {
    #[default]
    Geometry,
    Text,
    Svg,
    Image,
    None,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum EspAngleUnit {
    #[default]
    Degrees,
    Radians,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum EspPitchInput {
    #[default]
    Angle,
    SineComponent,
    TangentComponent,
}


#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum EspOrientationSource {
    #[default]
    Angles,
    #[serde(alias = "ForwardVector")]
    DirectionPairPitch,
    ViewProjMatrix,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum EspFovMode {
    #[default]
    HorizontalDeg,
    VerticalDeg,
    VerticalRad,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum EspRenderMode {
    #[default]
    ExternalOverlay,
    InGameHook,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum EspAutoScanMode {
    #[default]
    Stride,
    MultiStride,
    HitOrder,
    AllHits,
    ManualAddresses,
}

fn default_entity_auto_hit_step() -> u32 {
    1
}

fn default_entity_auto_scan_duration_secs() -> f32 {
    1.0
}

fn default_entity_auto_continuous_interval_secs() -> f32 {
    1.0
}

fn default_entity_motionless_timeout_secs() -> f32 {
    3.0
}

fn default_entity_distance_max() -> f32 {
    100.0
}

fn default_selected_permutation() -> usize {
    1
}

fn default_distance_font_size() -> f32 {
    14.0
}

fn default_entity_stride_level() -> u32 {
    1
}

fn default_world_box_extent() -> f32 {
    1.0
}

fn default_world_box_height() -> f32 {
    1.2
}

fn default_entity_label_offset() -> i64 {
    0x0C
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct EspPreset {
    pub id: u32,
    pub name: String,
    pub enabled: bool,
    pub collapsed: bool,
    pub target_window: String,
    pub target_x: String,
    pub target_y: String,
    pub target_z: String,
    pub entity_list_enabled: bool,
    pub entity_root: String,
    pub entity_x_offset: i64,
    pub entity_y_offset: i64,
    pub entity_z_offset: i64,
    pub entity_stride: u32,
    #[serde(default = "default_entity_stride_level")]
    pub entity_stride_level: u32,
    pub entity_root_step: Option<u32>,
    pub entity_root_step_multiplier: u32,
    pub entity_count: u32,
    pub entity_auto_code_module: String,
    pub entity_auto_code_offset: usize,
    pub entity_auto_capture_count: u32,
    pub entity_auto_hit_order: bool,
    #[serde(default)]
    pub entity_auto_scan_mode: EspAutoScanMode,
    #[serde(default)]
    pub entity_auto_continuous: bool,
    #[serde(default = "default_entity_auto_scan_duration_secs")]
    pub entity_auto_scan_duration_secs: f32,
    #[serde(default = "default_entity_auto_continuous_interval_secs")]
    pub entity_auto_continuous_interval_secs: f32,
    #[serde(default)]
    pub entity_multi_strides: String,
    #[serde(default)]
    pub entity_manual_addresses: String,
    #[serde(default = "default_entity_auto_hit_step")]
    pub entity_auto_hit_step: u32,
    #[serde(default)]
    pub entity_hit_order_merge_pairs: bool,
    #[serde(default)]
    pub entity_hit_order_drop_nearest: bool,
    pub entity_hit_order_addresses: Vec<usize>,
    #[serde(default)]
    pub entity_blacklisted_addresses: Vec<usize>,
    #[serde(default)]
    pub entity_exclude_near_preset_enabled: bool,
    #[serde(default)]
    pub entity_exclude_near_preset_id: Option<u32>,
    #[serde(default)]
    pub entity_exclude_near_max_distance: f32,
    #[serde(default)]
    pub entity_filter_motionless_enabled: bool,
    #[serde(default = "default_entity_motionless_timeout_secs")]
    pub entity_motionless_timeout_secs: f32,
    #[serde(default)]
    pub entity_filter_motionless_permanent: bool,
    #[serde(default)]
    pub entity_distance_filter_enabled: bool,
    #[serde(default)]
    pub entity_distance_min: f32,
    #[serde(default = "default_entity_distance_max")]
    pub entity_distance_max: f32,
    pub entity_auto_hud_enabled: bool,
    pub entity_auto_hud_preset_id: Option<u32>,
    pub entity_aabb_center: bool,
    #[serde(default)]
    pub entity_aabb_draw_box: bool,
    pub entity_aabb_pair_offset: i64,
    #[serde(default)]
    pub custom_entity_colors: HashMap<u32, RgbaColor>,
    pub camera_x: String,
    pub camera_y: String,
    pub camera_z: String,
    pub camera_yaw: String,
    pub camera_pitch: String,
    pub orientation_source: EspOrientationSource,
    #[serde(default)]
    pub view_proj_matrix: String,
    #[serde(alias = "camera_forward_x")]
    pub camera_direction_a: String,
    #[serde(alias = "camera_forward_z")]
    pub camera_direction_b: String,
    pub direction_multiplier: f32,
    #[serde(alias = "swap_forward_horizontal")]
    pub swap_direction_pair: bool,
    #[serde(alias = "invert_forward_x")]
    pub invert_direction_a: bool,
    #[serde(alias = "invert_forward_z")]
    pub invert_direction_b: bool,
    pub value_type: MemoryValueType,
    pub yaw_unit: EspAngleUnit,
    pub pitch_unit: EspAngleUnit,
    pub pitch_input: EspPitchInput,
    pub pitch_multiplier: f32,
    pub yaw_multiplier: f32,
    pub invert_camera_yaw: bool,
    pub invert_camera_pitch: bool,
    pub invert_vertical: bool,
    pub invert_yaw: bool,
    pub invert_pitch: bool,
    pub yaw_offset_degrees: f32,
    pub pitch_offset_degrees: f32,
    pub target_vertical_offset: f32,
    pub height_scale: f32,
    pub screen_offset_x: f32,
    pub screen_offset_y: f32,
    pub horizontal_fov: f32,
    #[serde(default)]
    pub fov_mode: EspFovMode,
    #[serde(default)]
    pub render_mode: EspRenderMode,
    pub vertical_projection_multiplier: f32,
    pub horizontal_projection_multiplier: f32,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub horizontal_fov_expr: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub yaw_offset_degrees_expr: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub pitch_offset_degrees_expr: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub pitch_multiplier_expr: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub direction_multiplier_expr: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub target_vertical_offset_expr: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub height_scale_expr: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub horizontal_projection_multiplier_expr: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub vertical_projection_multiplier_expr: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub screen_offset_x_expr: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub screen_offset_y_expr: String,
    pub marker_source: EspMarkerSource,
    pub marker: EspMarkerKind,
    #[serde(default)]
    pub entity_label_enabled: bool,
    #[serde(default = "default_entity_label_offset")]
    pub entity_label_offset: i64,
    #[serde(default)]
    pub entity_label_value_type: MemoryValueType,
    #[serde(default)]
    pub entity_label_format: String,
    /// Image file path. Kept under its original key for saved-preset compatibility.
    pub marker_asset_path: String,
    /// Inline SVG or an SVG file path. Separate from image paths so changing marker type is lossless.
    pub marker_svg_source: String,
    pub marker_text: String,
    pub text_offset_x: f32,
    pub text_offset_y: f32,
    pub text_font_size: f32,
    pub text_opacity: f32,
    pub scale_with_distance: bool,
    pub distance_reference: f32,
    pub distance_scale_strength_percent: f32,
    pub marker_size_offset_percent: f32,
    pub marker_billboard_3d: bool,
    pub marker_offset_x: f32,
    pub marker_offset_y: f32,
    pub dot_radius: f32,
    pub box_width: f32,
    pub box_height: f32,
    #[serde(default = "default_world_box_extent")]
    pub world_box_width: f32,
    #[serde(default = "default_world_box_height")]
    pub world_box_height: f32,
    #[serde(default = "default_world_box_extent")]
    pub world_box_depth: f32,
    pub svg_width: f32,
    pub svg_height: f32,
    pub image_width: f32,
    pub image_height: f32,
    pub thickness: f32,
    pub filled: bool,
    pub color: RgbaColor,
    pub show_tracer: bool,
    #[serde(default)]
    pub tracer_from_top: bool,
    #[serde(default)]
    pub clamp_offscreen_tracer: bool,
    pub show_distance: bool,
    #[serde(default = "default_distance_font_size")]
    pub distance_font_size: f32,
    pub debug_mode: bool,
    #[serde(default)]
    pub probe_base_addresses: Vec<usize>,
    #[serde(default)]
    pub permutation_debug_mode: bool,
    #[serde(default = "default_selected_permutation")]
    pub selected_permutation: usize,
    pub target_audio_enabled: bool,
    pub target_audio_path: String,
    pub target_audio_loop: bool,
    pub target_audio_volume: f32,
    pub target_audio_full_volume_distance: f32,
    pub target_audio_max_distance: f32,
    pub update_interval_ms: u32,
    pub motion_smoothing_ms: u32,
}

impl EspPreset {
    pub fn new(id: u32) -> Self {
        Self {
            id,
            name: format!("ESP {id}"),
            enabled: false,
            collapsed: false,
            target_window: String::new(),
            target_x: String::new(),
            target_y: String::new(),
            target_z: String::new(),
            entity_list_enabled: false,
            entity_root: String::new(),
            entity_x_offset: 0,
            entity_y_offset: 4,
            entity_z_offset: 8,
            entity_stride: 0x48,
            entity_stride_level: 1,
            entity_root_step: None,
            entity_root_step_multiplier: 1,
            entity_count: 32,
            entity_auto_code_module: String::new(),
            entity_auto_code_offset: 0,
            entity_auto_capture_count: 5,
            entity_auto_hit_order: false,
            entity_auto_scan_mode: EspAutoScanMode::Stride,
            entity_auto_continuous: false,
            entity_auto_scan_duration_secs: 1.0,
            entity_auto_continuous_interval_secs: 1.0,
            entity_multi_strides: String::new(),
            entity_manual_addresses: String::new(),
            entity_auto_hit_step: 1,
            entity_hit_order_merge_pairs: false,
            entity_hit_order_drop_nearest: false,
            entity_hit_order_addresses: Vec::new(),
            entity_blacklisted_addresses: Vec::new(),
            entity_exclude_near_preset_enabled: false,
            entity_exclude_near_preset_id: None,
            entity_exclude_near_max_distance: 0.0,
            entity_filter_motionless_enabled: false,
            entity_motionless_timeout_secs: 3.0,
            entity_filter_motionless_permanent: false,
            entity_distance_filter_enabled: false,
            entity_distance_min: 0.0,
            entity_distance_max: 100.0,
            entity_auto_hud_enabled: false,
            entity_auto_hud_preset_id: None,
            entity_aabb_center: false,
            entity_aabb_draw_box: false,
            entity_aabb_pair_offset: 0x0C,
            custom_entity_colors: HashMap::new(),
            camera_x: String::new(),
            camera_y: String::new(),
            camera_z: String::new(),
            camera_yaw: String::new(),
            camera_pitch: String::new(),
            orientation_source: EspOrientationSource::Angles,
            view_proj_matrix: String::new(),
            camera_direction_a: String::new(),
            camera_direction_b: String::new(),
            direction_multiplier: 1.0,
            swap_direction_pair: false,
            invert_direction_a: false,
            invert_direction_b: false,
            value_type: MemoryValueType::F32,
            yaw_unit: EspAngleUnit::Degrees,
            pitch_unit: EspAngleUnit::Radians,
            pitch_input: EspPitchInput::Angle,
            pitch_multiplier: 1.0,
            yaw_multiplier: 1.0,
            invert_camera_yaw: false,
            invert_camera_pitch: false,
            invert_vertical: false,
            invert_yaw: false,
            invert_pitch: false,
            yaw_offset_degrees: 0.0,
            pitch_offset_degrees: 0.0,
            target_vertical_offset: 0.0,
            height_scale: 1.0,
            screen_offset_x: 0.0,
            screen_offset_y: 0.0,
            horizontal_fov: 90.0,
            fov_mode: EspFovMode::HorizontalDeg,
            render_mode: EspRenderMode::ExternalOverlay,
            vertical_projection_multiplier: 1.0,
            horizontal_projection_multiplier: 1.0,
            horizontal_fov_expr: String::new(),
            yaw_offset_degrees_expr: String::new(),
            pitch_offset_degrees_expr: String::new(),
            pitch_multiplier_expr: String::new(),
            direction_multiplier_expr: String::new(),
            target_vertical_offset_expr: String::new(),
            height_scale_expr: String::new(),
            horizontal_projection_multiplier_expr: String::new(),
            vertical_projection_multiplier_expr: String::new(),
            screen_offset_x_expr: String::new(),
            screen_offset_y_expr: String::new(),
            marker_source: EspMarkerSource::Geometry,
            marker: EspMarkerKind::Dot,
            entity_label_enabled: false,
            entity_label_offset: 0x0C,
            entity_label_value_type: MemoryValueType::I32,
            entity_label_format: String::new(),
            marker_asset_path: String::new(),
            marker_svg_source: String::new(),
            marker_text: "Target".to_owned(),
            text_offset_x: 0.0,
            text_offset_y: 0.0,
            text_font_size: 18.0,
            text_opacity: 1.0,
            scale_with_distance: false,
            distance_reference: 100.0,
            distance_scale_strength_percent: 100.0,
            marker_size_offset_percent: 0.0,
            marker_billboard_3d: false,
            marker_offset_x: 0.0,
            marker_offset_y: 0.0,
            dot_radius: 7.0,
            box_width: 44.0,
            box_height: 88.0,
            world_box_width: 1.0,
            world_box_height: 1.2,
            world_box_depth: 1.0,
            svg_width: 44.0,
            svg_height: 88.0,
            image_width: 44.0,
            image_height: 88.0,
            thickness: 2.0,
            filled: false,
            color: RgbaColor {
                r: 0,
                g: 255,
                b: 170,
                a: 255,
            },
            show_tracer: false,
            tracer_from_top: false,
            clamp_offscreen_tracer: false,
            show_distance: false,
            distance_font_size: 14.0,
            debug_mode: false,
            probe_base_addresses: Vec::new(),
            permutation_debug_mode: false,
            selected_permutation: 1,
            target_audio_enabled: false,
            target_audio_path: String::new(),
            target_audio_loop: true,
            target_audio_volume: 1.0,
            target_audio_full_volume_distance: 5.0,
            target_audio_max_distance: 500.0,
            update_interval_ms: 1,
            motion_smoothing_ms: 1,
        }
    }

    pub fn migrate_marker_sources(&mut self) -> bool {
        let mut changed = false;
        if self.marker_source == EspMarkerSource::Svg
            && self.marker_svg_source.trim().is_empty()
            && !self.marker_asset_path.trim().is_empty()
        {
            self.marker_svg_source = std::mem::take(&mut self.marker_asset_path);
            changed = true;
        }
        if self.update_interval_ms == 33 {
            self.update_interval_ms = 1;
            changed = true;
        }
        if self.motion_smoothing_ms == 40 {
            self.motion_smoothing_ms = 1;
            changed = true;
        }
        changed
    }

    pub fn scan_mode(&self) -> EspAutoScanMode {
        if self.entity_auto_scan_mode != EspAutoScanMode::default() {
            self.entity_auto_scan_mode
        } else if self.entity_auto_hit_order {
            EspAutoScanMode::HitOrder
        } else {
            EspAutoScanMode::Stride
        }
    }
}

pub(crate) fn entity_field_address(
    root: usize,
    index: u32,
    stride: u32,
    offset: i64,
) -> Option<usize> {
    let entity = root.checked_add((index as usize).checked_mul(stride as usize)?)?;
    if offset >= 0 {
        entity.checked_add(offset as usize)
    } else {
        entity.checked_sub(offset.unsigned_abs() as usize)
    }
}

pub(crate) fn aabb_center_component(first: f32, second: f32) -> f32 {
    first + (second - first) * 0.5
}

pub(crate) fn shift_raw_entity_root(text: &str, stride: u32, slots: i32) -> Option<String> {
    let text = text.trim();
    let digits = text
        .strip_prefix("0x")
        .or_else(|| text.strip_prefix("0X"))
        .unwrap_or(text);
    if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    let address = usize::from_str_radix(digits, 16).ok()?;
    let offset = i64::from(stride).checked_mul(i64::from(slots))?;
    let address = entity_field_address(address, 0, 1, offset)?;
    Some(format!("0x{address:X}"))
}

pub(crate) fn shift_entity_root(
    text: &str,
    stride: u32,
    slots: i32,
    stride_level: u32,
) -> Option<String> {
    let trimmed = text.trim();
    if let Some(shifted_raw) = shift_raw_entity_root(trimmed, stride, slots) {
        return Some(shifted_raw);
    }

    if let (Some(open), Some(close)) = (trimmed.find('['), trimmed.rfind(']')) {
        if open < close {
            let prefix = trimmed[..open].trim();
            let inside = &trimmed[open + 1..close];
            let trailing = trimmed[close + 1..].trim();

            struct OffsetEntry {
                val: isize,
                is_varying: bool,
                has_0x: bool,
            }

            let cleaned = inside.replace("->", ",").replace('→', ",");
            let mut entries = Vec::new();
            let mut user_varying_idx = None;

            for part in cleaned.split([',', ';', ' ']).filter(|p| !p.trim().is_empty()) {
                let part = part.trim();
                let (is_varying, clean) = if let Some(stripped) =
                    part.strip_suffix('*').or_else(|| part.strip_prefix('*'))
                {
                    (true, stripped.trim())
                } else {
                    (false, part)
                };
                let is_negative = clean.starts_with('-');
                let clean_no_sign = clean.strip_prefix('-').or_else(|| clean.strip_prefix('+')).unwrap_or(clean);
                let has_0x = clean_no_sign.starts_with("0x") || clean_no_sign.starts_with("0X");
                let digits = clean_no_sign
                    .strip_prefix("0x")
                    .or_else(|| clean_no_sign.strip_prefix("0X"))
                    .unwrap_or(clean_no_sign);
                let abs_val = isize::from_str_radix(digits, 16).ok()?;
                let val = if is_negative {
                    abs_val.checked_neg()?
                } else {
                    abs_val
                };
                if is_varying && user_varying_idx.is_none() {
                    user_varying_idx = Some(entries.len());
                }
                entries.push(OffsetEntry {
                    val,
                    is_varying,
                    has_0x,
                });
            }

            if entries.is_empty() {
                return None;
            }

            let default_level_idx = (stride_level.saturating_sub(1) as usize)
                .min(entries.len().saturating_sub(1));
            let target_idx = user_varying_idx
                .unwrap_or(default_level_idx)
                .min(entries.len().saturating_sub(1));

            if slots != 0 {
                let delta = (stride as isize).checked_mul(slots as isize)?;
                let entry = &mut entries[target_idx];
                entry.val = entry.val.checked_add(delta)?;
            }

            let formatted_offsets = entries
                .iter()
                .map(|e| {
                    let hex = if e.val < 0 {
                        if e.has_0x {
                            format!("-0x{:X}", e.val.unsigned_abs())
                        } else {
                            format!("-{:X}", e.val.unsigned_abs())
                        }
                    } else if e.has_0x {
                        format!("0x{:X}", e.val)
                    } else {
                        format!("{:X}", e.val)
                    };
                    if e.is_varying {
                        format!("{hex}*")
                    } else {
                        hex
                    }
                })
                .collect::<Vec<_>>()
                .join(", ");

            let result = match (prefix.is_empty(), trailing.is_empty()) {
                (true, true) => format!("[{formatted_offsets}]"),
                (true, false) => format!("[{formatted_offsets}] {trailing}"),
                (false, true) => format!("{prefix} [{formatted_offsets}]"),
                (false, false) => format!("{prefix} [{formatted_offsets}] {trailing}"),
            };
            return Some(result);
        }
    }

    if let Some((module, offset_str)) = trimmed.split_once('+') {
        let module = module.trim();
        let offset_clean = offset_str.trim();
        if !module.is_empty() && !offset_clean.is_empty() && !offset_clean.contains('[') {
            let has_0x = offset_clean.starts_with("0x") || offset_clean.starts_with("0X");
            let digits = offset_clean
                .strip_prefix("0x")
                .or_else(|| offset_clean.strip_prefix("0X"))
                .unwrap_or(offset_clean);
            if let Ok(val) = usize::from_str_radix(digits, 16) {
                let delta = (stride as usize).checked_mul(slots.unsigned_abs() as usize)?;
                let new_val = if slots >= 0 {
                    val.checked_add(delta)?
                } else {
                    val.checked_sub(delta)?
                };
                let formatted = if has_0x {
                    format!("{module}+0x{new_val:X}")
                } else {
                    format!("{module}+{new_val:X}")
                };
                return Some(formatted);
            }
        }
    }

    None
}

#[cfg(test)]
pub(crate) fn entity_root_from_instruction_hits(
    hits: &[usize],
    required: u32,
    stride: u32,
) -> Result<usize, &'static str> {
    let (candidate, matched) = entity_instruction_hit_progress(hits, required, stride);
    if matched >= required.max(1) as usize {
        candidate.ok_or("no complete group matches the configured Stride")
    } else {
        Err("no complete group matches the configured Stride")
    }
}

pub(crate) fn entity_instruction_hit_progress(
    hits: &[usize],
    required: u32,
    stride: u32,
) -> (Option<usize>, usize) {
    let required = required.max(1) as usize;
    let stride = stride.max(1) as usize;
    let min_stride_consensus = 3.min(required);
    let mut hits = hits.to_vec();
    hits.sort_unstable();
    hits.dedup();
    let mut best = 0;
    let mut best_start = None;
    for &start in &hits {
        let mut matched = 1;
        while matched < required {
            let Some(address) = stride
                .checked_mul(matched)
                .and_then(|offset| start.checked_add(offset))
            else {
                break;
            };
            if hits.binary_search(&address).is_err() {
                break;
            }
            matched += 1;
        }
        if matched > best {
            best = matched;
            best_start = Some(start);
        }
        if matched == required {
            return (Some(start), required);
        }
    }
    let candidate = if best >= min_stride_consensus {
        best_start
    } else {
        None
    };
    (candidate, best.min(required))
}

#[cfg(test)]
pub(crate) fn entity_hits_in_capture_order(
    hits: &[usize],
    required: u32,
    hit_step: u32,
) -> Option<Vec<usize>> {
    let (selected, _) = entity_hits_in_capture_order_progress(hits, required, hit_step);
    if selected.len() >= required.max(1) as usize {
        Some(selected)
    } else {
        None
    }
}

pub(crate) fn entity_hits_in_capture_order_progress(
    hits: &[usize],
    required: u32,
    hit_step: u32,
) -> (Vec<usize>, usize) {
    let required = required.max(1) as usize;
    let hit_step = hit_step.max(1) as usize;
    let mut raw_unique = Vec::with_capacity(hits.len());
    for &address in hits {
        if address != 0 && !raw_unique.contains(&address) {
            raw_unique.push(address);
        }
    }
    if raw_unique.is_empty() {
        return (Vec::new(), 0);
    }
    if hit_step == 1 {
        let count = raw_unique.len().min(required);
        let selected = raw_unique.into_iter().take(required).collect::<Vec<_>>();
        return (selected, count);
    }
    // Sort by address so that within each min/max pair the min bound is always
    // at an even index (0, 2, 4, ...).  Without sorting, capture arrival order
    // is non-deterministic (different threads may fire max before min), causing
    // min_offset to flip between 0 and 1 and selecting a mix of min and max
    // bounds across entities, which places some entity markers at wrong positions.
    raw_unique.sort_unstable();
    let mut selected = Vec::with_capacity(required);
    let mut idx = 0;
    while idx < raw_unique.len() {
        selected.push(raw_unique[idx]);
        if selected.len() == required {
            break;
        }
        idx += hit_step;
    }
    let count = selected.len();
    (selected, count)
}

pub fn parse_multi_strides(input: &str) -> Vec<usize> {
    let mut strides = Vec::new();
    for part in input.split(|c: char| c == ',' || c == ';' || c.is_whitespace()) {
        let trimmed = part.trim();
        if trimmed.is_empty() {
            continue;
        }
        let parsed = if let Some(hex) = trimmed.strip_prefix("0x").or_else(|| trimmed.strip_prefix("0X")) {
            usize::from_str_radix(hex, 16).ok()
        } else if let Ok(val) = usize::from_str_radix(trimmed, 16) {
            Some(val)
        } else {
            trimmed.parse::<usize>().ok()
        };
        if let Some(stride) = parsed {
            if stride > 0 && !strides.contains(&stride) {
                strides.push(stride);
            }
        }
    }
    strides
}

pub fn parse_multiple_address_expressions(input: &str) -> Vec<String> {
    let mut results = Vec::new();
    let mut current = String::new();
    let mut bracket_depth: usize = 0;
    let mut in_quotes = false;
    let mut quote_char = '"';

    for c in input.chars() {
        if (c == '"' || c == '\'') && !in_quotes {
            in_quotes = true;
            quote_char = c;
            current.push(c);
        } else if in_quotes && c == quote_char {
            in_quotes = false;
            current.push(c);
        } else if in_quotes {
            current.push(c);
        } else if c == '[' {
            bracket_depth += 1;
            current.push(c);
        } else if c == ']' {
            bracket_depth = bracket_depth.saturating_sub(1);
            current.push(c);
        } else if c == '\n' || c == '\r' || ((c == ',' || c == ';') && bracket_depth == 0) {
            let trimmed = current.trim();
            if !trimmed.is_empty() {
                results.push(trimmed.to_string());
            }
            current.clear();
        } else {
            current.push(c);
        }
    }
    let trimmed = current.trim();
    if !trimmed.is_empty() {
        results.push(trimmed.to_string());
    }
    results
}

pub(crate) fn entity_multi_stride_hit_progress(
    hits: &[usize],
    required: u32,
    allowed_strides: &[usize],
) -> (Option<Vec<usize>>, usize) {
    let required = required.max(1) as usize;
    if allowed_strides.is_empty() {
        return (None, 0);
    }
    let mut hits = hits.to_vec();
    hits.sort_unstable();
    hits.dedup();

    let mut best_chain: Vec<usize> = Vec::new();

    for &start in &hits {
        let mut chain = vec![start];
        find_multi_stride_dfs(&hits, &mut chain, allowed_strides, required, &mut best_chain);
        if best_chain.len() >= required {
            best_chain.truncate(required);
            return (Some(best_chain.clone()), required);
        }
    }

    let count = best_chain.len().min(required);
    let candidate = if count >= 2.min(required) {
        Some(best_chain)
    } else {
        None
    };
    (candidate, count)
}

fn find_multi_stride_dfs(
    hits: &[usize],
    chain: &mut Vec<usize>,
    allowed_strides: &[usize],
    required: usize,
    best_chain: &mut Vec<usize>,
) {
    if chain.len() > best_chain.len() {
        *best_chain = chain.clone();
    }
    if chain.len() >= required {
        return;
    }
    let current = *chain.last().unwrap();
    for &stride in allowed_strides {
        if stride == 0 {
            continue;
        }
        if let Some(next) = current.checked_add(stride) {
            if hits.binary_search(&next).is_ok() && !chain.contains(&next) {
                chain.push(next);
                find_multi_stride_dfs(hits, chain, allowed_strides, required, best_chain);
                if best_chain.len() >= required {
                    return;
                }
                chain.pop();
            }
        }
    }
}

#[cfg(test)]
mod entity_address_tests {
    use super::{
        aabb_center_component, entity_field_address, entity_hits_in_capture_order,
        entity_instruction_hit_progress, entity_root_from_instruction_hits, shift_raw_entity_root,
    };

    #[test]
    fn calculates_positive_and_negative_entity_fields() {
        assert_eq!(entity_field_address(0x1000, 2, 0x48, 8), Some(0x1098));
        assert_eq!(entity_field_address(0x1000, 1, 0x48, -8), Some(0x1040));
        assert_eq!(entity_field_address(4, 0, 1, -8), None);
    }

    #[test]
    fn calculates_aabb_center_component() {
        assert_eq!(aabb_center_component(184.0, 194.0), 189.0);
        assert_eq!(aabb_center_component(-8.0, 2.0), -3.0);
    }

    #[test]
    fn shifts_raw_entity_root_text_by_whole_strides() {
        assert_eq!(
            shift_raw_entity_root("0x1000", 0x18, 2).as_deref(),
            Some("0x1030")
        );
        assert_eq!(
            shift_raw_entity_root("1000", 0x18, -2).as_deref(),
            Some("0xFD0")
        );
        assert_eq!(shift_raw_entity_root("game.exe+1000", 0x18, 1), None);
        assert_eq!(
            shift_raw_entity_root("0x1F009EAF340", 0x370, 1).as_deref(),
            Some("0x1F009EAF6B0")
        );
    }

    #[test]
    fn shifts_entity_root_with_pointers_and_levels() {
        use super::shift_entity_root;

        // Raw address fallback
        assert_eq!(
            shift_entity_root("0x1000", 0x18, 2, 1).as_deref(),
            Some("0x1030")
        );

        // Pointer expression at level 1 (default)
        assert_eq!(
            shift_entity_root("neox_engine.dll+87BAB10 [0, 2868, 274]", 8, 1, 1).as_deref(),
            Some("neox_engine.dll+87BAB10 [8, 2868, 274]")
        );

        // Pointer expression at level 2
        assert_eq!(
            shift_entity_root("neox_engine.dll+87BAB10 [0, 2868, 274]", 8, 1, 2).as_deref(),
            Some("neox_engine.dll+87BAB10 [0, 2870, 274]")
        );

        // Pointer expression at level 3
        assert_eq!(
            shift_entity_root("neox_engine.dll+87BAB10 [0, 2868, 274]", 8, 1, 3).as_deref(),
            Some("neox_engine.dll+87BAB10 [0, 2868, 27C]")
        );

        // Pointer expression decrement (slots = -1)
        assert_eq!(
            shift_entity_root("neox_engine.dll+87BAB10 [8, 2868, 274]", 8, -1, 1).as_deref(),
            Some("neox_engine.dll+87BAB10 [0, 2868, 274]")
        );

        // Pointer offsets can be decremented into negative values for pool scanning
        assert_eq!(
            shift_entity_root("neox_engine.dll+87BAB10 [0, 2868, 274]", 8, -1, 1).as_deref(),
            Some("neox_engine.dll+87BAB10 [-8, 2868, 274]")
        );
        assert_eq!(
            shift_entity_root("neox_engine.dll+87BAB10 [0, 2868, 0]", 0x370, -1, 3).as_deref(),
            Some("neox_engine.dll+87BAB10 [0, 2868, -370]")
        );
        assert_eq!(
            shift_entity_root("neox_engine.dll+87BAB10 [0, 2868, -370]", 0x370, 1, 3).as_deref(),
            Some("neox_engine.dll+87BAB10 [0, 2868, 0]")
        );

        // User varying with '*' overrides level selector and preserves '*'
        assert_eq!(
            shift_entity_root("neox_engine.dll+87BAB10 [0, 2868*, 274]", 8, 1, 1).as_deref(),
            Some("neox_engine.dll+87BAB10 [0, 2870*, 274]")
        );

        // Validation only (slots = 0) enables buttons
        assert_eq!(
            shift_entity_root("neox_engine.dll+87BAB10 [0, 2868, 274]", 8, 0, 1).as_deref(),
            Some("neox_engine.dll+87BAB10 [0, 2868, 274]")
        );

        // Module + offset syntax without brackets
        assert_eq!(
            shift_entity_root("game.exe+1000", 0x10, 1, 1).as_deref(),
            Some("game.exe+1010")
        );
    }

    #[test]
    fn instruction_hits_resolve_the_lowest_evenly_spaced_entity() {
        assert_eq!(
            entity_root_from_instruction_hits(
                &[0x5001, 0x1090, 0x1030, 0x7777, 0x1070, 0x1010, 0x1050],
                5,
                0x20,
            ),
            Ok(0x1010)
        );
        assert!(entity_root_from_instruction_hits(&[0x1010, 0x1030, 0x1080], 3, 0x20).is_err());
        assert_eq!(
            entity_instruction_hit_progress(&[0x9001, 0x1010, 0x1050, 0x1030], 5, 0x20),
            (Some(0x1010), 3)
        );
        assert_eq!(
            entity_instruction_hit_progress(&[0x9001, 0x1010, 0x1030], 5, 0x20),
            (None, 2)
        );
    }

    #[test]
    fn instruction_hits_keep_first_seen_order_without_stride_grouping() {
        assert_eq!(
            entity_hits_in_capture_order(&[0x3000, 0x1000, 0x3000, 0x2200], 3, 1),
            Some(vec![0x3000, 0x1000, 0x2200])
        );
        assert_eq!(
            entity_hits_in_capture_order(
                &[0x100C, 0x1000, 0x200C, 0x2000, 0x300C, 0x3000],
                3,
                2
            ),
            Some(vec![0x1000, 0x2000, 0x3000])
        );
        // Test IdentityV / NeoX 5 pairs out of order
        let hits = [
            0x29A9456B0F4, // E1 max
            0x29A9456B0E8, // E1 min
            0x29A9456B10C, // E2 max
            0x29A9456B100, // E2 min
            0x29A9456B124, // E3 max
            0x29A9456B118, // E3 min
            0x29A9456B130, // E4 min
            0x29A9456B13C, // E4 max
            0x29A9456B154, // E5 max
            0x29A9456B148, // E5 min
        ];
        assert_eq!(
            entity_hits_in_capture_order(&hits, 5, 2),
            Some(vec![
                0x29A9456B0E8,
                0x29A9456B100,
                0x29A9456B118,
                0x29A9456B130,
                0x29A9456B148
            ])
        );
    }

    #[test]
    fn multi_stride_chain_discovers_variable_struct_sizes() {
        let strides = super::parse_multi_strides("2260, 25D0");
        assert_eq!(strides, vec![0x2260, 0x25D0]);

        let hits = [
            0x9999, // noise
            0x27FB3103D80, // #1
            0x27FB3105FE0, // #2 (+0x2260)
            0x27FB31085B0, // #3 (+0x25D0)
            0x27FB310AB80, // #4 (+0x25D0)
            0x27FB310CDE0, // #5 (+0x2260)
            0x1111, // noise
        ];
        let (chain, count) = super::entity_multi_stride_hit_progress(&hits, 5, &strides);
        assert_eq!(count, 5);
        assert_eq!(
            chain,
            Some(vec![
                0x27FB3103D80,
                0x27FB3105FE0,
                0x27FB31085B0,
                0x27FB310AB80,
                0x27FB310CDE0,
            ])
        );
    }
}

impl Default for EspPreset {
    fn default() -> Self {
        Self::new(1)
    }
}

/// Formats a per-entity label string, substituting `{idx}`, `{val}`, and `{val:.0}`/`{val:.1}`/`{val:.2}`.
pub fn format_entity_label(
    template: &str,
    value: Option<(f32, MemoryValueType)>,
    entity_index: usize,
) -> String {
    let raw = template.trim();
    let mut out = if raw.is_empty() {
        "{val}".to_owned()
    } else {
        raw.to_owned()
    };
    if out.contains("{idx}") {
        out = out.replace("{idx}", &(entity_index + 1).to_string());
    }
    if out.contains("{str}") {
        return String::new();
    }
    if let Some((v, vt)) = value {
        if out.contains("{val:.0}") {
            out = out.replace("{val:.0}", &format!("{v:.0}"));
        }
        if out.contains("{val:.1}") {
            out = out.replace("{val:.1}", &format!("{v:.1}"));
        }
        if out.contains("{val:.2}") {
            out = out.replace("{val:.2}", &format!("{v:.2}"));
        }
        if out.contains("{val}") {
            let is_int = matches!(
                vt,
                MemoryValueType::I8 | MemoryValueType::I16 | MemoryValueType::I32 | MemoryValueType::I64
            );
            let s = if is_int || (v - v.round()).abs() < 1e-4 {
                format!("{:.0}", v.round())
            } else {
                let mut f = format!("{v:.2}");
                while f.ends_with('0') {
                    f.pop();
                }
                if f.ends_with('.') {
                    f.pop();
                }
                f
            };
            out = out.replace("{val}", &s);
        }
    }
    out
}

pub fn esp_marker_scale(preset: &EspPreset, distance: f32) -> f32 {
    let size_offset = 1.0 + preset.marker_size_offset_percent / 100.0;
    let perspective = if preset.scale_with_distance || preset.marker_billboard_3d {
        let ratio = preset.distance_reference.max(0.01) / distance.max(0.01);
        let strength = if preset.distance_scale_strength_percent.is_finite() {
            preset.distance_scale_strength_percent.clamp(0.0, 100.0) / 100.0
        } else {
            1.0
        };
        ratio.powf(strength)
    } else {
        1.0
    };
    // ponytail: keep malformed presets from producing invisible or enormous overlay surfaces.
    (perspective * size_offset).clamp(0.05, 20.0)
}

pub(crate) fn esp_spatial_audio_gain(preset: &EspPreset, distance: f32) -> f32 {
    let near = preset.target_audio_full_volume_distance.max(0.0);
    let far = preset.target_audio_max_distance.max(near + 0.01);
    let distance_gain = if distance <= near {
        1.0
    } else if distance >= far {
        0.0
    } else {
        let remaining = 1.0 - (distance - near) / (far - near);
        remaining * remaining
    };
    preset.target_audio_volume.clamp(0.0, 2.0) * distance_gain
}

pub(crate) fn esp_spatial_audio_pan(
    preset: &EspPreset,
    target: [f32; 3],
    camera: [f32; 3],
    yaw: f32,
) -> f32 {
    let delta = [
        target[0] - camera[0],
        target[1] - camera[1],
        target[2] - camera[2],
    ];
    let (mut forward_a, mut forward_b) = (delta[0], delta[1]);
    if preset.swap_direction_pair {
        std::mem::swap(&mut forward_a, &mut forward_b);
    }
    if preset.invert_direction_a {
        forward_a = -forward_a;
    }
    if preset.invert_direction_b {
        forward_b = -forward_b;
    }
    if forward_a.hypot(forward_b) <= f32::EPSILON {
        return 0.0;
    }
    let mut camera_yaw = esp_angle_to_radians(yaw, preset.yaw_unit);
    if preset.invert_camera_yaw {
        camera_yaw = -camera_yaw;
    }
    camera_yaw += preset.yaw_offset_degrees.to_radians();
    let mut yaw_delta = wrap_angle(forward_b.atan2(forward_a) - camera_yaw);
    if preset.invert_yaw {
        yaw_delta = -yaw_delta;
    }
    // Sine preserves left/right even when the target is outside the visible FOV or behind.
    yaw_delta.sin().clamp(-1.0, 1.0)
}

#[derive(Debug, Clone, Copy)]
pub struct EspCalibrationSample {
    pub bearing_yaw: f32,
    pub bearing_pitch: f32,
    pub camera_yaw: f32,
    pub camera_pitch: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct EspCalibrationResult {
    pub invert_camera_yaw: bool,
    pub invert_yaw: bool,
    pub yaw_offset_degrees: f32,
    pub invert_pitch: bool,
    pub pitch_offset_degrees: f32,
    pub yaw_error_degrees: f32,
    pub pitch_error_degrees: f32,
}

fn esp_angle_to_radians(value: f32, unit: EspAngleUnit) -> f32 {
    match unit {
        EspAngleUnit::Degrees => value.to_radians(),
        EspAngleUnit::Radians => value,
    }
}

fn esp_angle_from_radians(value: f32, unit: EspAngleUnit) -> f32 {
    match unit {
        EspAngleUnit::Degrees => value.to_degrees(),
        EspAngleUnit::Radians => value,
    }
}

fn esp_pitch_to_radians(preset: &EspPreset, pitch: f32) -> f32 {
    let multiplier = if preset.pitch_multiplier.is_finite() {
        preset.pitch_multiplier
    } else {
        1.0
    };
    let pitch = match preset.pitch_input {
        EspPitchInput::Angle => esp_angle_to_radians(pitch, preset.pitch_unit),
        EspPitchInput::SineComponent => pitch.clamp(-1.0, 1.0).asin(),
        EspPitchInput::TangentComponent => pitch.atan(),
    };
    pitch * multiplier
}

pub(crate) fn esp_orientation_from_direction_pair(
    preset: &EspPreset,
    mut direction: [f32; 2],
    pitch: f32,
) -> Option<(f32, f32)> {
    if preset.invert_direction_a {
        direction[0] = -direction[0];
    }
    if preset.invert_direction_b {
        direction[1] = -direction[1];
    }
    if preset.swap_direction_pair {
        direction.swap(0, 1);
    }
    let mult = if preset.direction_multiplier.is_finite() && preset.direction_multiplier != 0.0 {
        preset.direction_multiplier
    } else {
        1.0
    };
    // Only the B/A ratio affects atan2; multiplying both components cancels out.
    direction[1] *= mult;
    let length = direction[0].hypot(direction[1]);
    if !length.is_finite() || length <= f32::EPSILON || !pitch.is_finite() {
        return None;
    }
    Some((
        esp_angle_from_radians(direction[1].atan2(direction[0]), preset.yaw_unit),
        pitch,
    ))
}

#[derive(Debug, Clone)]
pub struct EspPermutationConfig {
    pub index: usize,
    pub short_desc: String,
    pub swap_direction_pair: bool,
    pub invert_direction_a: bool,
    pub invert_direction_b: bool,
    pub invert_camera_yaw: bool,
    pub yaw_offset_degrees: f32,
    pub invert_camera_pitch: bool,
    pub invert_vertical: bool,
    pub invert_yaw: bool,
    pub pitch_input: EspPitchInput,
    pub pitch_unit: EspAngleUnit,
    pub color: [u8; 4],
}

pub fn esp_debug_permutations() -> Vec<EspPermutationConfig> {
    let mirror_xs = [false, true];
    let swaps = [false, true];
    let inv_as = [false, true];
    let inv_bs = [false, true];
    let rev_yaws = [false, true];
    let yaw_offsets = [0.0, 90.0, 180.0, -90.0];
    let rev_pitches = [false, true];
    let inv_elevations = [false, true];
    let pitch_modes = [
        (EspPitchInput::Angle, EspAngleUnit::Radians, "Rad"),
        (EspPitchInput::Angle, EspAngleUnit::Degrees, "Deg"),
        (EspPitchInput::SineComponent, EspAngleUnit::Radians, "Asin"),
        (EspPitchInput::TangentComponent, EspAngleUnit::Radians, "Atan"),
    ];

    let colors: [[u8; 4]; 8] = [
        [0, 255, 255, 255],   // Cyan
        [255, 0, 255, 255],   // Magenta
        [255, 255, 0, 255],   // Yellow
        [0, 255, 128, 255],   // Spring Green
        [255, 128, 0, 255],   // Orange
        [160, 160, 255, 255], // Light Indigo
        [255, 90, 90, 255],   // Coral Red
        [200, 255, 200, 255], // Mint Green
    ];

    let mut configs = Vec::with_capacity(2048);
    let mut idx = 1;
    for &mirror_x in &mirror_xs {
        for &swap in &swaps {
            for &inv_a in &inv_as {
                for &inv_b in &inv_bs {
                    for &rev_yaw in &rev_yaws {
                        for &yaw_off in &yaw_offsets {
                            for &rev_pitch in &rev_pitches {
                                for &inv_elev in &inv_elevations {
                                    for &(p_in, p_unit, p_tag) in &pitch_modes {
                                        let mx_str = if mirror_x { "MirrorX" } else { "NormX" };
                                        let swap_str = if swap { "Swap" } else { "Norm" };
                                        let inv_str = match (inv_a, inv_b) {
                                            (false, false) => "NormA NormB",
                                            (true, false) => "InvA NormB",
                                            (false, true) => "NormA InvB",
                                            (true, true) => "InvA InvB",
                                        };
                                        let rev_y_str = if rev_yaw { "RevY" } else { "NormY" };
                                        let yaw_str = format!("{yaw_off:+.0}°");
                                        let rev_p_str = if rev_pitch { "RevP" } else { "NormP" };
                                        let elev_str = if inv_elev { "InvElev" } else { "NormElev" };

                                        let short_desc = format!("{mx_str} | {swap_str} | {inv_str} | {rev_y_str} {yaw_str} | {rev_p_str} {elev_str} {p_tag}");

                                        configs.push(EspPermutationConfig {
                                            index: idx,
                                            short_desc,
                                            swap_direction_pair: swap,
                                            invert_direction_a: inv_a,
                                            invert_direction_b: inv_b,
                                            invert_camera_yaw: rev_yaw,
                                            yaw_offset_degrees: yaw_off,
                                            invert_camera_pitch: rev_pitch,
                                            invert_vertical: inv_elev,
                                            invert_yaw: mirror_x,
                                            pitch_input: p_in,
                                            pitch_unit: p_unit,
                                            color: colors[(idx - 1) % colors.len()],
                                        });
                                        idx += 1;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    configs
}

fn wrap_angle(value: f32) -> f32 {
    (value + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
}

pub(crate) fn esp_calibration_sample(
    preset: &EspPreset,
    target: [f32; 3],
    camera: [f32; 3],
    yaw: f32,
    pitch: f32,
) -> Option<EspCalibrationSample> {
    let dx = target[0] - camera[0];
    let dy = target[1] - camera[1];
    let dz = target[2] - camera[2];
    let h_mult = if preset.height_scale.is_finite() && preset.height_scale != 0.0 {
        preset.height_scale
    } else {
        1.0
    };
    let (mut forward_a, mut forward_b, mut vertical) = (dx, dy, (dz + preset.target_vertical_offset) * h_mult);
    if preset.orientation_source == EspOrientationSource::Angles {
        if preset.swap_direction_pair {
            std::mem::swap(&mut forward_a, &mut forward_b);
        }
        if preset.invert_direction_a {
            forward_a = -forward_a;
        }
        if preset.invert_direction_b {
            forward_b = -forward_b;
        }
    }
    if preset.invert_vertical {
        vertical = -vertical;
    }
    let horizontal_distance = forward_a.hypot(forward_b);
    (horizontal_distance > f32::EPSILON).then_some(EspCalibrationSample {
        bearing_yaw: forward_b.atan2(forward_a),
        bearing_pitch: vertical.atan2(horizontal_distance),
        camera_yaw: esp_angle_to_radians(yaw, preset.yaw_unit),
        camera_pitch: esp_pitch_to_radians(preset, pitch),
    })
}

pub(crate) fn solve_esp_calibration(
    samples: &[EspCalibrationSample],
    current_invert_camera_yaw: bool,
    current_invert_camera_pitch: bool,
    current_invert_yaw: bool,
    current_invert_pitch: bool,
) -> Option<EspCalibrationResult> {
    if samples.len() < 2 {
        return None;
    }
    let solve_wrapped = |sign: f32| {
        let (sin_sum, cos_sum) = samples.iter().fold((0.0, 0.0), |(sin, cos), sample| {
            let offset = wrap_angle(sample.bearing_yaw - sign * sample.camera_yaw);
            (sin + offset.sin(), cos + offset.cos())
        });
        let offset = sin_sum.atan2(cos_sum);
        let error = (samples
            .iter()
            .map(|sample| {
                wrap_angle(sample.bearing_yaw - sign * sample.camera_yaw - offset).powi(2)
            })
            .sum::<f32>()
            / samples.len() as f32)
            .sqrt();
        (offset, error)
    };
    let normal_yaw = solve_wrapped(1.0);
    let inverted_yaw = solve_wrapped(-1.0);
    let yaw_tie = (normal_yaw.1 - inverted_yaw.1).abs() < 0.001;
    let (invert_camera_yaw, (yaw_offset, yaw_error)) = if yaw_tie {
        if current_invert_camera_yaw {
            (true, inverted_yaw)
        } else {
            (false, normal_yaw)
        }
    } else if inverted_yaw.1 < normal_yaw.1 {
        (true, inverted_yaw)
    } else {
        (false, normal_yaw)
    };

    let solve_pitch = |sign: f32| {
        let sign = if current_invert_camera_pitch {
            -sign
        } else {
            sign
        };
        let offset = samples
            .iter()
            .map(|sample| sample.bearing_pitch - sign * sample.camera_pitch)
            .sum::<f32>()
            / samples.len() as f32;
        let error = (samples
            .iter()
            .map(|sample| (sample.bearing_pitch - sign * sample.camera_pitch - offset).powi(2))
            .sum::<f32>()
            / samples.len() as f32)
            .sqrt();
        (offset, error)
    };
    let (pitch_offset, pitch_error) = solve_pitch(1.0);

    Some(EspCalibrationResult {
        invert_camera_yaw,
        // Centered calibration samples determine angular zero, not which side of the screen is
        // positive. Preserve the explicit screen-axis choices instead of guessing them.
        invert_yaw: current_invert_yaw,
        yaw_offset_degrees: wrap_angle(yaw_offset).to_degrees(),
        invert_pitch: current_invert_pitch,
        pitch_offset_degrees: pitch_offset.to_degrees(),
        yaw_error_degrees: yaw_error.to_degrees(),
        pitch_error_degrees: pitch_error.to_degrees(),
    })
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct EspProjection {
    pub normalized_x: f32,
    pub normalized_y: f32,
    pub distance: f32,
    pub in_front: bool,
    pub on_screen: bool,
}

pub(crate) fn project_esp_view(
    preset: &EspPreset,
    target: [f32; 3],
    camera: [f32; 3],
    yaw: f32,
    pitch: f32,
    aspect: f32,
) -> Option<(f32, f32, f32, f32, f32, f32)> {
    if !target.into_iter().chain(camera).all(f32::is_finite)
        || !yaw.is_finite()
        || !pitch.is_finite()
        || !aspect.is_finite()
    {
        return None;
    }
    let dx = target[0] - camera[0];
    let dy = target[1] - camera[1];
    let dz = target[2] - camera[2];
    let h_mult = if preset.height_scale.is_finite() && preset.height_scale != 0.0 {
        preset.height_scale
    } else {
        1.0
    };
    let (mut forward_a, mut forward_b, mut vertical) = (dx, dy, (dz + preset.target_vertical_offset) * h_mult);
    if preset.orientation_source == EspOrientationSource::Angles {
        if preset.swap_direction_pair {
            std::mem::swap(&mut forward_a, &mut forward_b);
        }
        if preset.invert_direction_a {
            forward_a = -forward_a;
        }
        if preset.invert_direction_b {
            forward_b = -forward_b;
        }
    }
    if preset.invert_vertical {
        vertical = -vertical;
    }
    let horizontal_distance = forward_a.hypot(forward_b);
    let distance = horizontal_distance.hypot(vertical);
    if distance <= f32::EPSILON {
        return None;
    }
    let mut yaw = esp_angle_to_radians(yaw, preset.yaw_unit);
    let mut pitch = esp_pitch_to_radians(preset, pitch);
    if preset.invert_camera_yaw {
        yaw = -yaw;
    }
    if preset.invert_camera_pitch {
        pitch = -pitch;
    }
    yaw += preset.yaw_offset_degrees.to_radians();
    pitch += preset.pitch_offset_degrees.to_radians();
    let (sin_yaw, cos_yaw) = yaw.sin_cos();
    let camera_forward = forward_a * cos_yaw + forward_b * sin_yaw;
    let mut camera_right = -forward_a * sin_yaw + forward_b * cos_yaw;
    let (sin_pitch, cos_pitch) = pitch.sin_cos();
    let camera_depth = camera_forward * cos_pitch + vertical * sin_pitch;
    let mut camera_up = vertical * cos_pitch - camera_forward * sin_pitch;
    if preset.invert_yaw {
        camera_right = -camera_right;
    }
    if preset.invert_pitch {
        camera_up = -camera_up;
    }
    let (half_fov_x, half_fov_y) = match preset.fov_mode {
        EspFovMode::HorizontalDeg => {
            let hx = (preset.horizontal_fov.clamp(1.0, 179.0).to_radians() * 0.5).max(0.001);
            let hy = (hx.tan() / aspect.max(0.01)).atan();
            (hx, hy)
        }
        EspFovMode::VerticalDeg => {
            let hy = (preset.horizontal_fov.clamp(1.0, 179.0).to_radians() * 0.5).max(0.001);
            let hx = (hy.tan() * aspect.max(0.01)).atan();
            (hx, hy)
        }
        EspFovMode::VerticalRad => {
            let hy = (preset.horizontal_fov.clamp(0.01, 3.12) * 0.5).max(0.001);
            let hx = (hy.tan() * aspect.max(0.01)).atan();
            (hx, hy)
        }
    };
    Some((camera_right, camera_up, camera_depth, half_fov_x, half_fov_y, distance))
}

/// Projects a world position and keeps visibility metadata for non-rendering consumers.
pub(crate) fn project_esp(
    preset: &EspPreset,
    target: [f32; 3],
    camera: [f32; 3],
    yaw: f32,
    pitch: f32,
    aspect: f32,
) -> Option<EspProjection> {
    let (camera_right, camera_up, camera_depth, half_fov_x, half_fov_y, distance) =
        project_esp_view(preset, target, camera, yaw, pitch, aspect)?;
    let horizontal_projection_multiplier = if preset.horizontal_projection_multiplier.is_finite() {
        preset.horizontal_projection_multiplier.max(0.0)
    } else {
        1.0
    };
    let x = camera_right / (camera_depth * half_fov_x.tan()) * horizontal_projection_multiplier;
    let vertical_projection_multiplier = if preset.vertical_projection_multiplier.is_finite() {
        preset.vertical_projection_multiplier.max(0.0)
    } else {
        1.0
    };
    let y = camera_up / (camera_depth * half_fov_y.tan()) * vertical_projection_multiplier;
    if !x.is_finite() || !y.is_finite() || !distance.is_finite() {
        return None;
    }
    let in_front = camera_depth > f32::EPSILON;
    Some(EspProjection {
        normalized_x: x,
        normalized_y: y,
        distance,
        in_front,
        on_screen: in_front && x.abs() < 1.0 && y.abs() < 1.0,
    })
}

/// Projects a world position into normalized screen coordinates (-1..=1).
#[cfg(test)]
pub(crate) fn project_esp_normalized(
    preset: &EspPreset,
    target: [f32; 3],
    camera: [f32; 3],
    yaw: f32,
    pitch: f32,
    aspect: f32,
) -> Option<(f32, f32, f32)> {
    let projection = project_esp(preset, target, camera, yaw, pitch, aspect)?;
    projection.on_screen.then_some((
        projection.normalized_x,
        projection.normalized_y,
        projection.distance,
    ))
}

/// Drops targets from `targets` that match or are closest to any target in `other_targets`.
/// Matching priority:
/// 1. Exact entity address match (if address != 0).
/// 2. Closest 3D Euclidean distance.
/// Each target in `other_targets` drops at most one unique target from `targets`.
pub fn filter_exclude_near_targets(
    targets: &mut Vec<([f32; 3], usize, usize)>,
    target_vertical_offset: f32,
    other_targets: &[([f32; 3], usize, usize)],
    other_vertical_offset: f32,
) {
    if targets.is_empty() || other_targets.is_empty() {
        return;
    }

    let mut dropped_indices = std::collections::HashSet::new();

    for (other_pos, other_addr, _) in other_targets {
        // 1. Try exact entity address match first (if addr != 0)
        if *other_addr != 0 {
            if let Some((idx, _)) = targets
                .iter()
                .enumerate()
                .find(|(i, (_, addr, _))| !dropped_indices.contains(i) && addr == other_addr)
            {
                dropped_indices.insert(idx);
                continue;
            }
        }

        // 2. Find closest target in targets by distance within duplicate threshold.
        // Two boxes represent the same physical entity if their effective 3D distance
        // (accounting for target_vertical_offset) is within duplicate threshold (< 2.0m, dist_3d_sq <= 4.0),
        // or horizontal distance < 1.0m with height within 3.0m.
        let mut min_dist_sq = f32::MAX;
        let mut min_idx = None;

        let other_z_eff = other_pos[2] + other_vertical_offset;

        for (i, (pos, _, _)) in targets.iter().enumerate() {
            if dropped_indices.contains(&i) {
                continue;
            }
            let dx = pos[0] - other_pos[0];
            let dy = pos[1] - other_pos[1];
            let z_eff = pos[2] + target_vertical_offset;
            let dz = z_eff - other_z_eff;

            let dist_3d_sq = dx * dx + dy * dy + dz * dz;
            let horizontal_dist_sq = dx * dx + dy * dy;

            let is_duplicate = dist_3d_sq <= 4.0 || (horizontal_dist_sq <= 1.0 && dz.abs() <= 3.0);

            if is_duplicate {
                let metric = dist_3d_sq.min(horizontal_dist_sq);
                if metric < min_dist_sq {
                    min_dist_sq = metric;
                    min_idx = Some(i);
                }
            }
        }

        if let Some(idx) = min_idx {
            dropped_indices.insert(idx);
        }
    }

    if !dropped_indices.is_empty() {
        let mut idx = 0;
        targets.retain(|_| {
            let keep = !dropped_indices.contains(&idx);
            idx += 1;
            keep
        });
    }
}

#[derive(Clone, Debug)]
pub struct MotionlessTrack {
    pub last_pos: [f32; 3],
    pub last_moved_at: std::time::Instant,
    pub last_address: usize,
    pub permanently_dropped: bool,
}

/// Filters out entities that have remained motionless (all coordinates change <= 0.015)
/// for longer than `timeout`. If `permanent_drop` is true, once timed out, entity stays dropped permanently.
pub fn filter_motionless_targets(
    preset_id: u32,
    targets: &mut Vec<([f32; 3], usize, usize)>,
    trackers: &mut std::collections::HashMap<(u32, usize), MotionlessTrack>,
    timeout: std::time::Duration,
    permanent_drop: bool,
    now: std::time::Instant,
) {
    targets.retain(|&(pos, addr, idx)| {
        let key_id = if addr != 0 { addr } else { idx };
        let key = (preset_id, key_id);
        let track = trackers.entry(key).or_insert_with(|| MotionlessTrack {
            last_pos: pos,
            last_moved_at: now,
            last_address: addr,
            permanently_dropped: false,
        });

        if track.permanently_dropped && permanent_drop {
            return false;
        }

        if track.last_address != addr {
            track.last_address = addr;
            track.last_pos = pos;
            track.last_moved_at = now;
            track.permanently_dropped = false;
            return true;
        }

        let dx = (pos[0] - track.last_pos[0]).abs();
        let dy = (pos[1] - track.last_pos[1]).abs();
        let dz = (pos[2] - track.last_pos[2]).abs();

        // 0.015m (1.5cm) tolerance filters out physics noise, bone breathing & float jitter
        if dx > 0.015 || dy > 0.015 || dz > 0.015 {
            track.last_pos = pos;
            track.last_moved_at = now;
            true
        } else {
            let motionless_time = now.checked_duration_since(track.last_moved_at)
                .unwrap_or(std::time::Duration::ZERO);
            if motionless_time >= timeout {
                if permanent_drop {
                    track.permanently_dropped = true;
                }
                false
            } else {
                true
            }
        }
    });
}

/// Filters out entities whose 3D distance to camera is outside `[min_distance, max_distance]`.
/// If `max_distance <= 0.0`, no upper bound is enforced.
pub fn filter_distance_targets(
    targets: &mut Vec<([f32; 3], usize, usize)>,
    camera: [f32; 3],
    min_distance: f32,
    max_distance: f32,
) {
    let min_sq = min_distance.max(0.0).powi(2);
    let max_sq = if max_distance > 0.0 {
        max_distance.max(min_distance).powi(2)
    } else {
        f32::INFINITY
    };
    targets.retain(|&(pos, _, _)| {
        let dx = pos[0] - camera[0];
        let dy = pos[1] - camera[1];
        let dz = pos[2] - camera[2];
        let dist_sq = dx * dx + dy * dy + dz * dz;
        dist_sq >= min_sq && dist_sq <= max_sq
    });
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct EspRuntimeDropSelfState {
    pub armed: bool,
    pub dropped_address: Option<usize>,
    pub dropped_index: Option<usize>,
    pub dropped_pointer_expr: Option<String>,
}

impl EspRuntimeDropSelfState {
    pub fn arm(&mut self) {
        self.armed = true;
        self.dropped_address = None;
        self.dropped_index = None;
        self.dropped_pointer_expr = None;
    }

    pub fn clear(&mut self) {
        self.armed = false;
        self.dropped_address = None;
        self.dropped_index = None;
        self.dropped_pointer_expr = None;
    }
}

/// Evaluates and drops the nearest entity (local player / self) from targets when armed.
/// Once dropped, the dropped entity (by address, pointer expression, or index) remains excluded
/// throughout sampling until re-armed or cleared.
pub fn filter_runtime_drop_self(
    targets: &mut Vec<([f32; 3], usize, usize)>,
    camera: [f32; 3],
    pointer_expr_lookup: impl Fn(usize) -> Option<String>,
    state: &mut EspRuntimeDropSelfState,
) {
    if state.armed && targets.len() > 1 {
        let mut min_dist_sq = f32::MAX;
        let mut min_idx = None;
        for (i, (pos, _, _)) in targets.iter().enumerate() {
            let dx = pos[0] - camera[0];
            let dy = pos[1] - camera[1];
            let dz = pos[2] - camera[2];
            let d2 = dx * dx + dy * dy + dz * dz;
            if d2 < min_dist_sq {
                min_dist_sq = d2;
                min_idx = Some(i);
            }
        }
        if let Some(i) = min_idx {
            let (_, addr, entity_idx) = targets[i];
            let ptr_expr = pointer_expr_lookup(entity_idx);
            state.armed = false;
            state.dropped_address = Some(addr);
            state.dropped_index = Some(entity_idx);
            state.dropped_pointer_expr = ptr_expr;
        }
    }

    if let Some(dropped_addr) = state.dropped_address {
        let d_idx = state.dropped_index;
        let d_ptr = state.dropped_pointer_expr.as_deref();
        targets.retain(|(_, addr, idx)| {
            if *addr == dropped_addr {
                return false;
            }
            if let (Some(target_idx), Some(target_ptr)) = (d_idx, d_ptr) {
                if *idx == target_idx
                    && pointer_expr_lookup(*idx).as_deref() == Some(target_ptr)
                {
                    return false;
                }
            } else if let Some(target_idx) = d_idx {
                if *idx == target_idx {
                    return false;
                }
            }
            true
        });
    }
}

/// Projects the 8 corners of a 3D AABB bounding box defined by `min_pt` and `max_pt`
/// to 2D screen coordinates, returning `(min_x, min_y, max_x, max_y)`.
pub fn project_aabb_box(
    preset: &EspPreset,
    min_pt: [f32; 3],
    max_pt: [f32; 3],
    camera: [f32; 3],
    yaw: f32,
    pitch: f32,
    aspect: f32,
    screen_left: i32,
    screen_top: i32,
    screen_width: i32,
    screen_height: i32,
) -> Option<(i32, i32, i32, i32)> {
    let corners = [
        [min_pt[0], min_pt[1], min_pt[2]],
        [min_pt[0], min_pt[1], max_pt[2]],
        [min_pt[0], max_pt[1], min_pt[2]],
        [min_pt[0], max_pt[1], max_pt[2]],
        [max_pt[0], min_pt[1], min_pt[2]],
        [max_pt[0], min_pt[1], max_pt[2]],
        [max_pt[0], max_pt[1], min_pt[2]],
        [max_pt[0], max_pt[1], max_pt[2]],
    ];

    let mut min_sx = i32::MAX;
    let mut max_sx = i32::MIN;
    let mut min_sy = i32::MAX;
    let mut max_sy = i32::MIN;
    let mut valid_count = 0;

    for corner in corners {
        if let Some(proj) = project_esp(preset, corner, camera, yaw, pitch, aspect) {
            if proj.in_front {
                let sx = screen_left
                    + ((proj.normalized_x + 1.0) * 0.5 * screen_width as f32
                        + preset.screen_offset_x
                        + preset.marker_offset_x)
                        .round() as i32;
                let sy = screen_top
                    + ((1.0 - proj.normalized_y) * 0.5 * screen_height as f32
                        + preset.screen_offset_y
                        + preset.marker_offset_y)
                        .round() as i32;
                min_sx = min_sx.min(sx);
                max_sx = max_sx.max(sx);
                min_sy = min_sy.min(sy);
                max_sy = max_sy.max(sy);
                valid_count += 1;
            }
        }
    }

    if valid_count > 0 && max_sx >= min_sx && max_sy >= min_sy {
        Some((min_sx, min_sy, max_sx.max(min_sx + 2), max_sy.max(min_sy + 2)))
    } else {
        None
    }
}

/// Calculates the screen position `(x, y)` for the ESP distance label.
/// When a Box is active (from AABB coordinates or standard box settings),
/// the distance is positioned cleanly below the bottom edge of the box.
pub fn esp_distance_screen_position(
    preset: &EspPreset,
    aabb_box_coords: Option<(i32, i32, i32, i32)>,
    x: i32,
    y: i32,
    marker_scale: f32,
    thickness: i32,
) -> (i32, i32) {
    if let Some((bx1, by1, bx2, by2)) = aabb_box_coords {
        let box_bottom = by1.max(by2);
        let center_x = (bx1 + bx2) / 2;
        let offset_y = box_bottom + (thickness + 1) / 2 + 12;
        (center_x, offset_y)
    } else if preset.marker_source == EspMarkerSource::Geometry {
        match preset.marker {
            EspMarkerKind::Box => {
                let half_height =
                    (preset.box_height * marker_scale * 0.5).round().max(1.0) as i32;
                let offset_y = y + half_height + (thickness + 1) / 2 + 12;
                (x, offset_y)
            }
            EspMarkerKind::Dot => {
                let radius = (preset.dot_radius * marker_scale).round().max(1.0) as i32;
                let offset_y = y + radius + (thickness + 1) / 2 + 12;
                (x, offset_y)
            }
            EspMarkerKind::None | EspMarkerKind::Box3D => (x, y + 18),
        }
    } else {
        (x, y + 18)
    }
}

fn mul_row_major_mat4(pt: [f32; 3], m: &[f32; 16]) -> [f32; 4] {
    [
        pt[0] * m[0] + pt[1] * m[4] + pt[2] * m[8] + m[12],
        pt[0] * m[1] + pt[1] * m[5] + pt[2] * m[9] + m[13],
        pt[0] * m[2] + pt[1] * m[6] + pt[2] * m[10] + m[14],
        pt[0] * m[3] + pt[1] * m[7] + pt[2] * m[11] + m[15],
    ]
}

fn projection_multipliers(preset: &EspPreset) -> (f32, f32) {
    let hm = if preset.horizontal_projection_multiplier.is_finite() {
        preset.horizontal_projection_multiplier.max(0.0)
    } else {
        1.0
    };
    let vm = if preset.vertical_projection_multiplier.is_finite() {
        preset.vertical_projection_multiplier.max(0.0)
    } else {
        1.0
    };
    (hm, vm)
}

fn matrix_adjusted_target(preset: &EspPreset, target: [f32; 3]) -> [f32; 3] {
    let v_sign = if preset.invert_vertical { -1.0 } else { 1.0 };
    [
        target[0],
        target[1] + preset.target_vertical_offset * v_sign,
        target[2],
    ]
}

/// Projects a world position via a row-major 4x4 GPU ViewProj matrix (Y-up NeoX convention).
pub(crate) fn project_esp_matrix(
    preset: &EspPreset,
    target: [f32; 3],
    camera: [f32; 3],
    view_proj: &[f32; 16],
) -> Option<EspProjection> {
    let adj = matrix_adjusted_target(preset, target);
    let clip = mul_row_major_mat4(adj, view_proj);
    let distance = ((adj[0] - camera[0]).powi(2)
        + (adj[1] - camera[1]).powi(2)
        + (adj[2] - camera[2]).powi(2))
    .sqrt();
    if clip[3] <= 0.05 || !distance.is_finite() {
        return None;
    }
    let (hm, vm) = projection_multipliers(preset);
    let x = (clip[0] / clip[3]) * hm;
    let y = (clip[1] / clip[3]) * vm;
    if !x.is_finite() || !y.is_finite() {
        return None;
    }
    let in_front = clip[3] > 0.05;
    Some(EspProjection {
        normalized_x: x,
        normalized_y: y,
        distance,
        in_front,
        on_screen: in_front && x.abs() < 1.0 && y.abs() < 1.0,
    })
}

fn wireframe_from_clip_pts(
    preset: &EspPreset,
    clip_pts: [(f32, f32, f32); 8],
    screen_left: i32,
    screen_top: i32,
    screen_width: i32,
    screen_height: i32,
) -> (Vec<((i32, i32), (i32, i32))>, Option<(i32, i32, i32, i32)>) {
    const EDGES: [(usize, usize); 12] = [
        (0, 1), (1, 3), (3, 2), (2, 0),
        (4, 5), (5, 7), (7, 6), (6, 4),
        (0, 4), (1, 5), (2, 6), (3, 7),
    ];
    let (hm, vm) = projection_multipliers(preset);
    let to_screen = |cx: f32, cy: f32, cw: f32| -> (i32, i32) {
        let nx = (cx / cw) * hm;
        let ny = (cy / cw) * vm;
        let px = screen_left as f32 + (nx + 1.0) * 0.5 * screen_width as f32 + preset.screen_offset_x + preset.marker_offset_x;
        let py = screen_top as f32 + (1.0 - ny) * 0.5 * screen_height as f32 + preset.screen_offset_y + preset.marker_offset_y;
        (px.round().clamp(-16384.0, 16384.0) as i32, py.round().clamp(-16384.0, 16384.0) as i32)
    };
    let near = 0.05f32;
    let mut segments = Vec::with_capacity(12);
    let mut min_x = i32::MAX;
    let mut min_y = i32::MAX;
    let mut max_x = i32::MIN;
    let mut max_y = i32::MIN;
    for (a_i, b_i) in EDGES {
        let mut a = clip_pts[a_i];
        let mut b = clip_pts[b_i];
        if a.2 < near && b.2 < near {
            continue;
        }
        if a.2 < near {
            let t = (near - a.2) / (b.2 - a.2);
            a = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t, near);
        } else if b.2 < near {
            let t = (near - b.2) / (a.2 - b.2);
            b = (b.0 + (a.0 - b.0) * t, b.1 + (a.1 - b.1) * t, near);
        }
        let p0 = to_screen(a.0, a.1, a.2);
        let p1 = to_screen(b.0, b.1, b.2);
        min_x = min_x.min(p0.0).min(p1.0);
        min_y = min_y.min(p0.1).min(p1.1);
        max_x = max_x.max(p0.0).max(p1.0);
        max_y = max_y.max(p0.1).max(p1.1);
        segments.push((p0, p1));
    }
    let bounds = (!segments.is_empty()).then_some((min_x, min_y, max_x.max(min_x + 2), max_y.max(min_y + 2)));
    (segments, bounds)
}

pub fn project_3d_box_wireframe_matrix(
    preset: &EspPreset,
    center: [f32; 3],
    view_proj: &[f32; 16],
    screen_left: i32,
    screen_top: i32,
    screen_width: i32,
    screen_height: i32,
) -> (Vec<((i32, i32), (i32, i32))>, Option<(i32, i32, i32, i32)>) {
    let adj = matrix_adjusted_target(preset, center);
    let hx = (preset.world_box_width.abs().max(0.05)) * 0.5;
    let hh = (preset.world_box_height.abs().max(0.05)) * 0.5;
    let hd = (preset.world_box_depth.abs().max(0.05)) * 0.5;
    let mut clip_pts = [(0.0f32, 0.0f32, 0.0f32); 8];
    for (idx, cp) in clip_pts.iter_mut().enumerate() {
        let sx = if (idx & 1) != 0 { hx } else { -hx };
        let sz = if (idx & 2) != 0 { hd } else { -hd };
        let sy = if (idx & 4) != 0 { hh } else { -hh };
        let c = mul_row_major_mat4([adj[0] + sx, adj[1] + sy, adj[2] + sz], view_proj);
        *cp = (c[0], c[1], c[3]);
    }
    wireframe_from_clip_pts(preset, clip_pts, screen_left, screen_top, screen_width, screen_height)
}

pub fn project_3d_box_wireframe(
    preset: &EspPreset,
    center: [f32; 3],
    camera: [f32; 3],
    yaw: f32,
    pitch: f32,
    aspect: f32,
    screen_left: i32,
    screen_top: i32,
    screen_width: i32,
    screen_height: i32,
) -> (Vec<((i32, i32), (i32, i32))>, Option<(i32, i32, i32, i32)>) {
    let hx = (preset.world_box_width.abs().max(0.05)) * 0.5;
    let hd = (preset.world_box_depth.abs().max(0.05)) * 0.5;
    let hh = (preset.world_box_height.abs().max(0.05)) * 0.5;
    let mut clip_pts = [(0.0f32, 0.0f32, 0.0f32); 8];
    for (idx, cp) in clip_pts.iter_mut().enumerate() {
        let sx = if (idx & 1) != 0 { hx } else { -hx };
        let sy = if (idx & 2) != 0 { hd } else { -hd };
        let sz = if (idx & 4) != 0 { hh } else { -hh };
        let corner = [center[0] + sx, center[1] + sy, center[2] + sz];
        let Some((r, u, d, hfx, hfy, _)) = project_esp_view(preset, corner, camera, yaw, pitch, aspect) else {
            return (Vec::new(), None);
        };
        *cp = (r / hfx.tan(), u / hfy.tan(), d);
    }
    wireframe_from_clip_pts(preset, clip_pts, screen_left, screen_top, screen_width, screen_height)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn older_presets_default_to_geometry_markers() {
        let mut value = serde_json::to_value(EspPreset::default()).unwrap();
        let object = value.as_object_mut().unwrap();
        object.remove("marker_source");
        object.remove("marker_asset_path");
        object.remove("marker_svg_source");
        object.remove("marker_text");
        object.remove("text_offset_x");
        object.remove("text_offset_y");
        object.remove("text_font_size");
        object.remove("distance_font_size");
        object.remove("text_opacity");
        object.remove("scale_with_distance");
        object.remove("distance_reference");
        object.remove("marker_size_offset_percent");
        object.remove("marker_billboard_3d");
        object.remove("marker_offset_x");
        object.remove("marker_offset_y");
        object.remove("svg_width");
        object.remove("svg_height");
        object.remove("image_width");
        object.remove("image_height");
        object.remove("target_audio_enabled");
        object.remove("target_audio_path");
        object.remove("target_audio_loop");
        object.remove("target_audio_volume");
        object.remove("target_audio_full_volume_distance");
        object.remove("target_audio_max_distance");
        object.remove("pitch_input");
        object.remove("vertical_projection_multiplier");

        let preset: EspPreset = serde_json::from_value(value).unwrap();
        assert_eq!(preset.marker_source, EspMarkerSource::Geometry);
        assert!(preset.marker_asset_path.is_empty());
        assert!(preset.marker_svg_source.is_empty());
        assert_eq!(preset.marker_text, "Target");
        assert_eq!(preset.text_offset_x, 0.0);
        assert_eq!(preset.text_offset_y, 0.0);
        assert_eq!(preset.text_font_size, 18.0);
        assert_eq!(preset.distance_font_size, 14.0);
        assert_eq!(preset.text_opacity, 1.0);
        assert!(!preset.scale_with_distance);
        assert_eq!(preset.distance_reference, 100.0);
        assert_eq!(preset.marker_size_offset_percent, 0.0);
        assert!(!preset.marker_billboard_3d);
        assert_eq!(preset.marker_offset_x, 0.0);
        assert_eq!(preset.marker_offset_y, 0.0);
        assert_eq!(preset.svg_width, 44.0);
        assert_eq!(preset.svg_height, 88.0);
        assert_eq!(preset.image_width, 44.0);
        assert_eq!(preset.image_height, 88.0);
        assert!(!preset.target_audio_enabled);
        assert!(preset.target_audio_path.is_empty());
        assert!(preset.target_audio_loop);
        assert_eq!(preset.target_audio_volume, 1.0);
        assert_eq!(preset.pitch_input, EspPitchInput::Angle);
        assert_eq!(preset.vertical_projection_multiplier, 1.0);
    }

    #[test]
    fn marker_distance_scale_uses_reference_distance_and_size_offset() {
        let mut preset = EspPreset::default();
        preset.scale_with_distance = true;
        preset.distance_reference = 100.0;
        assert!((esp_marker_scale(&preset, 50.0) - 2.0).abs() < f32::EPSILON);
        assert!((esp_marker_scale(&preset, 200.0) - 0.5).abs() < f32::EPSILON);

        preset.marker_size_offset_percent = 25.0;
        assert!((esp_marker_scale(&preset, 100.0) - 1.25).abs() < f32::EPSILON);

        preset.marker_size_offset_percent = 0.0;
        preset.distance_scale_strength_percent = 50.0;
        assert!((esp_marker_scale(&preset, 400.0) - 0.5).abs() < f32::EPSILON);
    }

    #[test]
    fn billboard_enables_perspective_scaling() {
        let mut preset = EspPreset::default();
        preset.marker_billboard_3d = true;
        preset.distance_reference = 100.0;
        assert!((esp_marker_scale(&preset, 50.0) - 2.0).abs() < f32::EPSILON);
    }

    #[test]
    fn spatial_audio_is_full_nearby_and_silent_past_max_distance() {
        let mut preset = EspPreset::default();
        preset.target_audio_volume = 0.8;
        preset.target_audio_full_volume_distance = 10.0;
        preset.target_audio_max_distance = 110.0;
        assert!((esp_spatial_audio_gain(&preset, 5.0) - 0.8).abs() < f32::EPSILON);
        assert!((esp_spatial_audio_gain(&preset, 60.0) - 0.2).abs() < 0.001);
        assert_eq!(esp_spatial_audio_gain(&preset, 120.0), 0.0);
    }

    #[test]
    fn esp_preset_defaults_entity_stride_level_to_1() {
        let preset: EspPreset = serde_json::from_str("{}").expect("default json");
        assert_eq!(preset.entity_stride_level, 1);
        assert_eq!(EspPreset::default().entity_stride_level, 1);
        assert!(!preset.entity_label_enabled);
        assert_eq!(preset.entity_label_offset, 0x0C);
        assert_eq!(preset.entity_label_value_type, MemoryValueType::I32);
        assert!(preset.entity_label_format.is_empty());
    }

    #[test]
    fn format_entity_label_handles_ints_floats_and_idx() {
        assert_eq!(
            format_entity_label("{val}%", Some((42.0, MemoryValueType::F32)), 0),
            "42%"
        );
        assert_eq!(
            format_entity_label("{val:.1}%", Some((42.34, MemoryValueType::F32)), 0),
            "42.3%"
        );
        assert_eq!(
            format_entity_label("#{idx}: {val}", Some((312.0, MemoryValueType::I32)), 2),
            "#3: 312"
        );
        assert_eq!(
            format_entity_label("", Some((12.5, MemoryValueType::F32)), 0),
            "12.5"
        );
    }

    #[test]
    fn spatial_audio_pan_tracks_target_side_outside_the_visible_fov() {
        let preset = EspPreset::default();
        assert!(esp_spatial_audio_pan(&preset, [0.0, 1.0, 0.0], [0.0; 3], 0.0) > 0.9);
        assert!(esp_spatial_audio_pan(&preset, [0.0, -1.0, 0.0], [0.0; 3], 0.0) < -0.9);
    }

    #[test]
    fn legacy_svg_source_moves_out_of_image_path() {
        let mut preset = EspPreset::default();
        preset.marker_source = EspMarkerSource::Svg;
        preset.marker_asset_path = "<svg/>".to_owned();

        assert!(preset.migrate_marker_sources());
        assert_eq!(preset.marker_svg_source, "<svg/>");
        assert!(preset.marker_asset_path.is_empty());
        assert!(!preset.migrate_marker_sources());
    }

    #[test]
    fn forward_target_projects_to_screen_center() {
        let preset = EspPreset::default();
        let projected = project_esp_normalized(
            &preset,
            [10.0, 0.0, 0.0],
            [0.0, 0.0, 0.0],
            0.0,
            0.0,
            16.0 / 9.0,
        )
        .unwrap();
        assert!(projected.0.abs() < 0.001 && projected.1.abs() < 0.001);
    }

    #[test]
    fn horizontal_camera_strafe_does_not_move_target_vertically() {
        let preset = EspPreset::default();
        let stationary = project_esp_normalized(
            &preset,
            [10.0, 0.0, 2.0],
            [0.0, 0.0, 0.0],
            0.0,
            0.0,
            16.0 / 9.0,
        )
        .unwrap();
        let strafed = project_esp_normalized(
            &preset,
            [10.0, 0.0, 2.0],
            [0.0, -2.0, 0.0],
            0.0,
            0.0,
            16.0 / 9.0,
        )
        .unwrap();
        assert!((stationary.1 - strafed.1).abs() < 0.001);
        assert!((stationary.0 - strafed.0).abs() > 0.01);
    }

    #[test]
    fn yaw_offset_calibrates_a_different_game_zero_direction() {
        let mut preset = EspPreset::default();
        preset.yaw_offset_degrees = 90.0;
        let projected = project_esp_normalized(
            &preset,
            [0.0, 10.0, 0.0],
            [0.0, 0.0, 0.0],
            0.0,
            0.0,
            16.0 / 9.0,
        )
        .unwrap();
        assert!(projected.0.abs() < 0.001 && projected.1.abs() < 0.001);
    }

    #[test]
    fn inverted_yaw_flips_screen_side_without_moving_the_center() {
        let mut preset = EspPreset::default();
        let normal_side = project_esp_normalized(
            &preset,
            [10.0, 5.0, 0.0],
            [0.0, 0.0, 0.0],
            0.0,
            0.0,
            16.0 / 9.0,
        )
        .unwrap();
        preset.invert_yaw = true;
        let inverted_side = project_esp_normalized(
            &preset,
            [10.0, 5.0, 0.0],
            [0.0, 0.0, 0.0],
            0.0,
            0.0,
            16.0 / 9.0,
        )
        .unwrap();
        assert!((normal_side.0 + inverted_side.0).abs() < 0.001);

        let projected = project_esp_normalized(
            &preset,
            [10.0, 10.0, 0.0],
            [0.0, 0.0, 0.0],
            45.0,
            0.0,
            16.0 / 9.0,
        )
        .unwrap();
        assert!(projected.0.abs() < 0.001 && projected.1.abs() < 0.001);
    }

    #[test]
    fn inverted_camera_yaw_only_changes_rotation_direction() {
        let mut preset = EspPreset::default();
        preset.invert_camera_yaw = true;
        let projected = project_esp_normalized(
            &preset,
            [10.0, 10.0, 0.0],
            [0.0, 0.0, 0.0],
            -45.0,
            0.0,
            16.0 / 9.0,
        )
        .unwrap();
        assert!(projected.0.abs() < 0.001);
    }

    #[test]
    fn four_direction_calibration_recovers_offset_and_preserves_screen_axis() {
        let samples = [0.0_f32, 90.0, 180.0, -90.0].map(|bearing| {
            let bearing = bearing.to_radians();
            EspCalibrationSample {
                bearing_yaw: bearing,
                bearing_pitch: 0.0,
                camera_yaw: bearing - 30.0_f32.to_radians(),
                camera_pitch: 0.0,
            }
        });
        let result = solve_esp_calibration(&samples, false, false, true, false).unwrap();
        assert!(!result.invert_camera_yaw);
        assert!(result.invert_yaw);
        assert!((result.yaw_offset_degrees - 30.0).abs() < 0.01);
        assert!(result.yaw_error_degrees < 0.01);
    }

    #[test]
    fn direction_pair_reconstructs_yaw_and_preserves_pitch() {
        let mut preset = EspPreset::default();
        preset.yaw_unit = EspAngleUnit::Radians;
        preset.pitch_unit = EspAngleUnit::Radians;
        let (yaw, pitch) = esp_orientation_from_direction_pair(&preset, [1.0, 1.0], -0.29).unwrap();
        assert!((yaw - std::f32::consts::FRAC_PI_4).abs() < 0.001);
        assert!((pitch + 0.29).abs() < 0.001);

        preset.swap_direction_pair = true;
        preset.invert_direction_a = true;
        let (yaw, _) = esp_orientation_from_direction_pair(&preset, [1.0, 0.0], -0.29).unwrap();
        assert!((yaw + std::f32::consts::FRAC_PI_2).abs() < 0.001);

        preset.swap_direction_pair = false;
        preset.invert_direction_a = false;
        preset.direction_multiplier = 2.0;
        let (yaw, _) = esp_orientation_from_direction_pair(&preset, [1.0, 1.0], 0.0).unwrap();
        assert!((yaw - 2.0_f32.atan()).abs() < 0.001);
    }

    #[test]
    fn pitch_multiplier_scales_a_presets_raw_pitch() {
        let mut preset = EspPreset::default();
        preset.pitch_unit = EspAngleUnit::Degrees;
        preset.pitch_multiplier = 0.5;
        assert!(
            (esp_pitch_to_radians(&preset, 180.0) - std::f32::consts::FRAC_PI_2).abs()
                < 0.001
        );

        preset.pitch_multiplier = f32::NAN;
        assert!(
            (esp_pitch_to_radians(&preset, 180.0) - std::f32::consts::PI).abs() < 0.001
        );

        preset.pitch_multiplier = 1.0;
        preset.pitch_input = EspPitchInput::SineComponent;
        assert!(
            (esp_pitch_to_radians(&preset, 1.0) - std::f32::consts::FRAC_PI_2).abs()
                < 0.001
        );
        preset.pitch_input = EspPitchInput::TangentComponent;
        assert!(
            (esp_pitch_to_radians(&preset, 1.0) - std::f32::consts::FRAC_PI_4).abs()
                < 0.001
        );
    }

    #[test]
    fn horizontal_projection_scale_scales_screen_x() {
        let mut preset = EspPreset::default();
        let normal = project_esp(&preset, [10.0, 2.0, 2.0], [0.0; 3], 0.0, 0.0, 16.0 / 9.0).unwrap();
        preset.horizontal_projection_multiplier = 0.5;
        let scaled = project_esp(&preset, [10.0, 2.0, 2.0], [0.0; 3], 0.0, 0.0, 16.0 / 9.0).unwrap();
        assert!((normal.normalized_x * 0.5 - scaled.normalized_x).abs() < 0.001);
        assert!((normal.normalized_y - scaled.normalized_y).abs() < 0.001);
    }

    #[test]
    fn vertical_projection_scale_does_not_change_screen_x() {
        let mut preset = EspPreset::default();
        let normal = project_esp(
            &preset,
            [10.0, 2.0, 2.0],
            [0.0; 3],
            0.0,
            0.0,
            16.0 / 9.0,
        )
        .unwrap();
        preset.vertical_projection_multiplier = 0.5;
        let scaled = project_esp(
            &preset,
            [10.0, 2.0, 2.0],
            [0.0; 3],
            0.0,
            0.0,
            16.0 / 9.0,
        )
        .unwrap();
        assert!((normal.normalized_x - scaled.normalized_x).abs() < 0.001);
        assert!((normal.normalized_y * 0.5 - scaled.normalized_y).abs() < 0.001);
    }

    #[test]
    fn esp_auto_scan_mode_all_hits_and_duration_defaults() {
        let mut preset = EspPreset::default();
        assert_eq!(preset.entity_auto_scan_mode, EspAutoScanMode::Stride);
        assert_eq!(preset.entity_auto_scan_duration_secs, 1.0);
        assert_eq!(preset.scan_mode(), EspAutoScanMode::Stride);

        preset.entity_auto_scan_mode = EspAutoScanMode::AllHits;
        assert_eq!(preset.scan_mode(), EspAutoScanMode::AllHits);

        let json = serde_json::to_string(&preset).unwrap();
        let loaded: EspPreset = serde_json::from_str(&json).unwrap();
        assert_eq!(loaded.entity_auto_scan_mode, EspAutoScanMode::AllHits);
        assert_eq!(loaded.entity_auto_continuous_interval_secs, 1.0);
        assert!(loaded.entity_blacklisted_addresses.is_empty());
        assert!(!loaded.entity_auto_continuous);

        preset.entity_auto_continuous = true;
        preset.entity_auto_continuous_interval_secs = 2.0;
        preset.entity_blacklisted_addresses = vec![0x1234, 0x5678];
        let json2 = serde_json::to_string(&preset).unwrap();
        let loaded2: EspPreset = serde_json::from_str(&json2).unwrap();
        assert!(loaded2.entity_auto_continuous);
        assert_eq!(loaded2.entity_auto_continuous_interval_secs, 2.0);
        assert_eq!(loaded2.entity_blacklisted_addresses, vec![0x1234, 0x5678]);
    }

    #[test]
    fn esp_auto_scan_mode_manual_addresses_serde() {
        let mut preset = EspPreset::default();
        preset.entity_auto_scan_mode = EspAutoScanMode::ManualAddresses;
        preset.entity_manual_addresses = "0x111, 0x222; 0x333\n\"game.exe\"+0x10 [0x20]".to_string();
        assert_eq!(preset.scan_mode(), EspAutoScanMode::ManualAddresses);

        let json = serde_json::to_string(&preset).unwrap();
        let loaded: EspPreset = serde_json::from_str(&json).unwrap();
        assert_eq!(loaded.entity_auto_scan_mode, EspAutoScanMode::ManualAddresses);
        assert_eq!(loaded.scan_mode(), EspAutoScanMode::ManualAddresses);
        assert_eq!(loaded.entity_manual_addresses, "0x111, 0x222; 0x333\n\"game.exe\"+0x10 [0x20]");

        let parsed = parse_multiple_address_expressions(&loaded.entity_manual_addresses);
        assert_eq!(parsed, vec!["0x111", "0x222", "0x333", "\"game.exe\"+0x10 [0x20]"]);
    }

    #[test]
    fn permutations_cover_inversion_of_both_direction_axes() {
        let perms = esp_debug_permutations();
        assert_eq!(perms.len(), 2048);
        let has_inv_a = perms.iter().any(|p| p.invert_direction_a && !p.invert_direction_b);
        let has_inv_b = perms.iter().any(|p| !p.invert_direction_a && p.invert_direction_b);
        let has_both = perms.iter().any(|p| p.invert_direction_a && p.invert_direction_b);
        let has_none = perms.iter().any(|p| !p.invert_direction_a && !p.invert_direction_b);
        let has_mx = perms.iter().any(|p| p.invert_yaw);
        let has_norm_x = perms.iter().any(|p| !p.invert_yaw);
        assert!(has_inv_a && has_inv_b && has_both && has_none && has_mx && has_norm_x);
        assert!(perms.iter().any(|p| p.short_desc.contains("InvA")));
        assert!(perms.iter().any(|p| p.short_desc.contains("InvB")));
        assert!(perms.iter().any(|p| p.short_desc.contains("MirrorX")));
    }

    #[test]
    fn test_filter_exclude_near_targets() {
        let mut targets = vec![
            ([10.0, 0.0, 0.0], 0x1000, 0), // Surv 1
            ([20.0, 0.0, 0.0], 0x2000, 1), // Surv 2
            ([30.0, 0.0, 0.0], 0x3000, 2), // Surv 3
            ([100.0, 0.0, 0.0], 0x4000, 3), // Hunter
        ];
        let hunter_targets = vec![
            ([100.2, 0.1, 0.0], 0x9999, 0), // Hunter in preset B (different address, ~0.22m away)
        ];

        // Should drop the hunter because it is closest (dist ~0.22m)
        filter_exclude_near_targets(&mut targets, 0.0, &hunter_targets, 0.0);
        assert_eq!(targets.len(), 3);
        assert_eq!(targets[0].1, 0x1000);
        assert_eq!(targets[1].1, 0x2000);
        assert_eq!(targets[2].1, 0x3000);

        // Exact address match test
        let mut targets2 = vec![
            ([10.0, 0.0, 0.0], 0x1000, 0),
            ([20.0, 0.0, 0.0], 0x2000, 1),
        ];
        let other = vec![([50.0, 50.0, 50.0], 0x1000, 0)]; // Address matches 0x1000
        filter_exclude_near_targets(&mut targets2, 0.0, &other, 0.0);
        assert_eq!(targets2.len(), 1);
        assert_eq!(targets2[0].1, 0x2000);

        // Disparate raw vertical coordinate test (e.g. +12.0 on surv preset, -25.0 on hunter preset)
        // In memory raw Z has 37.0m difference, but effective Z aligns perfectly!
        let mut targets_vertical = vec![
            ([10.0, 0.0, 0.0], 0x1000, 0),
            ([100.0, 0.0, 0.0], 0x4000, 1), // Hunter raw Z = 0.0, offset = +12.0 -> eff Z = 12.0
        ];
        let hunter_vertical = vec![
            ([100.2, 0.1, 37.0], 0x9999, 0), // Hunter raw Z = 37.0, offset = -25.0 -> eff Z = 12.0
        ];
        filter_exclude_near_targets(&mut targets_vertical, 12.0, &hunter_vertical, -25.0);
        assert_eq!(targets_vertical.len(), 1);
        assert_eq!(targets_vertical[0].1, 0x1000); // Only survivor 0x1000 remains!

        // When hunter is absent or already dropped, distant survivors must NEVER be dropped!
        let mut survivors_only = vec![
            ([10.0, 0.0, 0.0], 0x1000, 0), // Surv 1
            ([20.0, 0.0, 0.0], 0x2000, 1), // Surv 2
            ([30.0, 0.0, 0.0], 0x3000, 2), // Surv 3
        ];
        filter_exclude_near_targets(&mut survivors_only, 0.0, &hunter_targets, 0.0);
        assert_eq!(survivors_only.len(), 3); // All 3 survivors kept!
        assert_eq!(survivors_only[0].1, 0x1000);
        assert_eq!(survivors_only[1].1, 0x2000);
        assert_eq!(survivors_only[2].1, 0x3000);
    }

    #[test]
    fn test_exclude_near_preset_serde_defaults() {
        let preset = EspPreset::default();
        assert!(!preset.entity_exclude_near_preset_enabled);
        assert_eq!(preset.entity_exclude_near_preset_id, None);
        assert_eq!(preset.entity_exclude_near_max_distance, 0.0);

        let json = serde_json::to_string(&preset).unwrap();
        let loaded: EspPreset = serde_json::from_str(&json).unwrap();
        assert!(!loaded.entity_exclude_near_preset_enabled);
        assert_eq!(loaded.entity_exclude_near_preset_id, None);
        assert_eq!(loaded.entity_exclude_near_max_distance, 0.0);
        assert!(!loaded.entity_filter_motionless_enabled);
        assert_eq!(loaded.entity_motionless_timeout_secs, 3.0);
        assert!(!loaded.entity_aabb_draw_box);
    }

    #[test]
    fn test_filter_motionless_targets() {
        use std::time::{Duration, Instant};
        let mut trackers = HashMap::new();
        let t0 = Instant::now();
        let timeout = Duration::from_millis(500);

        let mut targets = vec![
            ([10.0, 20.0, 30.0], 0x1000, 0),
            ([50.0, 60.0, 70.0], 0x2000, 1),
        ];

        // Frame 1: at t0, both targets should be kept.
        filter_motionless_targets(1, &mut targets, &mut trackers, timeout, false, t0);
        assert_eq!(targets.len(), 2);

        // Frame 2: at t0 + 200ms, target 0 moved, target 1 stayed still.
        // Both still within timeout (200ms < 500ms).
        let t1 = t0 + Duration::from_millis(200);
        targets[0].0 = [10.05, 20.0, 30.0]; // moved
        filter_motionless_targets(1, &mut targets, &mut trackers, timeout, false, t1);
        assert_eq!(targets.len(), 2);

        // Frame 3: at t0 + 600ms.
        // Target 0 moved again.
        // Target 1 has NOT moved since t0 (600ms >= 500ms timeout) -> Should be dropped!
        let t2 = t0 + Duration::from_millis(600);
        targets[0].0 = [10.10, 20.0, 30.0]; // moved
        filter_motionless_targets(1, &mut targets, &mut trackers, timeout, false, t2);
        assert_eq!(targets.len(), 1);
        assert_eq!(targets[0].1, 0x1000);

        // Frame 4: at t0 + 700ms, target 1 starts moving again!
        let t3 = t0 + Duration::from_millis(700);
        targets.push(([55.0, 60.0, 70.0], 0x2000, 1)); // target 1 moves
        filter_motionless_targets(1, &mut targets, &mut trackers, timeout, false, t3);
        assert_eq!(targets.len(), 2);
    }

    #[test]
    fn test_filter_motionless_targets_default_timeout() {
        use std::time::{Duration, Instant};
        let mut trackers = HashMap::new();
        let t0 = Instant::now();
        let timeout = Duration::from_secs_f32(default_entity_motionless_timeout_secs());
        assert_eq!(timeout, Duration::from_secs(3));

        let mut targets = vec![([10.0, 20.0, 30.0], 0x1000, 0)];

        // Initial appearance at t0: target is tracked
        filter_motionless_targets(1, &mut targets, &mut trackers, timeout, false, t0);
        assert_eq!(targets.len(), 1);

        // Standing still for 1s: kept (1s < 3s)
        let t1 = t0 + Duration::from_secs(1);
        filter_motionless_targets(1, &mut targets, &mut trackers, timeout, false, t1);
        assert_eq!(targets.len(), 1);

        // Motionless for 3.1s: dropped (3.1s >= 3.0s timeout)
        let t2 = t0 + Duration::from_millis(3100);
        filter_motionless_targets(1, &mut targets, &mut trackers, timeout, false, t2);
        assert_eq!(targets.len(), 0);
    }

    #[test]
    fn test_filter_distance_targets() {
        let camera = [0.0, 0.0, 0.0];
        let mut targets = vec![
            ([5.0, 0.0, 0.0], 0x1000, 0),
            ([15.0, 0.0, 0.0], 0x2000, 1),
            ([50.0, 0.0, 0.0], 0x3000, 2),
            ([150.0, 0.0, 0.0], 0x4000, 3),
        ];
        filter_distance_targets(&mut targets, camera, 10.0, 100.0);
        assert_eq!(targets.len(), 2);
        assert_eq!(targets[0].1, 0x2000);
        assert_eq!(targets[1].1, 0x3000);

        // Unlimited max (0.0)
        let mut targets2 = vec![
            ([5.0, 0.0, 0.0], 0x1000, 0),
            ([150.0, 0.0, 0.0], 0x4000, 3),
        ];
        filter_distance_targets(&mut targets2, camera, 10.0, 0.0);
        assert_eq!(targets2.len(), 1);
        assert_eq!(targets2[0].1, 0x4000);
    }

    #[test]
    fn test_filter_motionless_targets_permanent_drop() {
        use std::time::{Duration, Instant};
        let mut trackers = HashMap::new();
        let t0 = Instant::now();
        let timeout = Duration::from_secs(3);
        let mut targets = vec![([10.0, 20.0, 30.0], 0x1000, 0)];

        filter_motionless_targets(1, &mut targets, &mut trackers, timeout, true, t0);
        assert_eq!(targets.len(), 1);

        let t1 = t0 + Duration::from_millis(3500);
        filter_motionless_targets(1, &mut targets, &mut trackers, timeout, true, t1);
        assert_eq!(targets.len(), 0);

        // Subsequent frame with small movement: still permanently dropped!
        let t2 = t0 + Duration::from_millis(5000);
        let mut targets_after = vec![([10.05, 20.0, 30.0], 0x1000, 0)];
        filter_motionless_targets(1, &mut targets_after, &mut trackers, timeout, true, t2);
        assert_eq!(targets_after.len(), 0);
    }

    #[test]
    fn test_project_aabb_box() {
        let preset = EspPreset::default();
        let camera = [0.0, 0.0, 0.0];
        let yaw = 0.0;
        let pitch = 0.0;
        let aspect = 1920.0 / 1080.0;

        let min_pt = [50.0, -2.0, -1.0];
        let max_pt = [50.0, 2.0, 3.0];

        let result = project_aabb_box(
            &preset, min_pt, max_pt, camera, yaw, pitch, aspect, 0, 0, 1920, 1080,
        );

        assert!(result.is_some());
        let (min_x, min_y, max_x, max_y) = result.unwrap();
        assert!(min_x < max_x);
        assert!(min_y < max_y);

        let min_pt_far = [100.0, -2.0, -1.0];
        let max_pt_far = [100.0, 2.0, 3.0];
        let (far_min_x, far_min_y, far_max_x, far_max_y) = project_aabb_box(
            &preset, min_pt_far, max_pt_far, camera, yaw, pitch, aspect, 0, 0, 1920, 1080,
        )
        .unwrap();

        assert!(max_x - min_x > far_max_x - far_min_x);
        assert!(max_y - min_y > far_max_y - far_min_y);
    }

    #[test]
    fn test_esp_distance_screen_position_box_and_aabb() {
        let mut preset = EspPreset::default();
        preset.marker_source = EspMarkerSource::Geometry;
        preset.marker = EspMarkerKind::Box;
        preset.box_width = 40.0;
        preset.box_height = 60.0;
        preset.thickness = 2.0;

        // 1. Standard Box: center x=100, y=200, half_height = 30, thickness=2
        // offset_y = 200 + 30 + 1 + 12 = 243
        let (dx, dy) = esp_distance_screen_position(&preset, None, 100, 200, 1.0, 2);
        assert_eq!(dx, 100);
        assert_eq!(dy, 243);

        // 2. AABB Box: box bounds (80, 150, 140, 310)
        // center_x = (80 + 140) / 2 = 110, box_bottom = 310
        // offset_y = 310 + 1 + 12 = 323
        let (aabb_dx, aabb_dy) = esp_distance_screen_position(
            &preset,
            Some((80, 150, 140, 310)),
            100,
            200,
            1.0,
            2,
        );
        assert_eq!(aabb_dx, 110);
        assert_eq!(aabb_dy, 323);

        // 3. Dot: radius = 10, y=200, thickness=2 -> offset_y = 200 + 10 + 1 + 12 = 223
        preset.marker = EspMarkerKind::Dot;
        preset.dot_radius = 10.0;
        let (dot_dx, dot_dy) = esp_distance_screen_position(&preset, None, 100, 200, 1.0, 2);
        assert_eq!(dot_dx, 100);
        assert_eq!(dot_dy, 223);

        // 4. None: default fallback (100, 218)
        preset.marker = EspMarkerKind::None;
        let (none_dx, none_dy) = esp_distance_screen_position(&preset, None, 100, 200, 1.0, 2);
        assert_eq!(none_dx, 100);
        assert_eq!(none_dy, 218);
    }

    #[test]
    fn test_parse_multiple_address_expressions() {
        let input = "0x25B19B2E388, 0x25B19C5F100; 0x25B20A10400\n0x25B30000";
        let addrs = super::parse_multiple_address_expressions(input);
        assert_eq!(addrs, vec!["0x25B19B2E388", "0x25B19C5F100", "0x25B20A10400", "0x25B30000"]);

        // Pointer expressions with commas inside brackets should not split inside []
        let ptr_input = "\"game.exe\"+0x100 [0x20, 0x40], \"game.exe\"+0x200 [0x30, 0x50]";
        let ptr_addrs = super::parse_multiple_address_expressions(ptr_input);
        assert_eq!(ptr_addrs.len(), 2);
        assert_eq!(ptr_addrs[0], "\"game.exe\"+0x100 [0x20, 0x40]");
        assert_eq!(ptr_addrs[1], "\"game.exe\"+0x200 [0x30, 0x50]");

        // Empty string
        assert!(super::parse_multiple_address_expressions("").is_empty());

        // Single address
        let single = super::parse_multiple_address_expressions("0x12345678");
        assert_eq!(single, vec!["0x12345678"]);
    }

    #[test]
    fn test_filter_runtime_drop_self_drops_nearest_and_persists_throughout() {
        let camera = [0.0, 0.0, 0.0];
        let mut targets = vec![
            ([50.0, 50.0, 0.0], 0x1000, 0),
            ([0.0, 0.0, 1.0], 0x2000, 1),
            ([20.0, 0.0, 0.0], 0x3000, 2),
        ];

        let mut state = super::EspRuntimeDropSelfState::default();
        state.arm();

        let lookup = |idx: usize| Some(format!("ptr_{idx}"));

        // Frame 1: armed, should drop Entity 1 (nearest to camera at [0,0,1])
        super::filter_runtime_drop_self(&mut targets, camera, lookup, &mut state);
        assert_eq!(targets.len(), 2);
        assert_eq!(targets[0].1, 0x1000);
        assert_eq!(targets[1].1, 0x3000);
        assert!(!state.armed);
        assert_eq!(state.dropped_address, Some(0x2000));
        assert_eq!(state.dropped_index, Some(1));
        assert_eq!(state.dropped_pointer_expr, Some("ptr_1".to_string()));

        // Frame 2: Entity 0 moves very close to camera.
        // Entity 1 must STILL be dropped throughout.
        let mut targets2 = vec![
            ([0.1, 0.1, 0.0], 0x1000, 0),
            ([0.0, 0.0, 1.0], 0x2000, 1),
            ([20.0, 0.0, 0.0], 0x3000, 2),
        ];
        super::filter_runtime_drop_self(&mut targets2, camera, lookup, &mut state);
        assert_eq!(targets2.len(), 2);
        assert_eq!(targets2[0].1, 0x1000);
        assert_eq!(targets2[1].1, 0x3000);

        // Frame 3: Re-arm (macro triggered EnableEspPreset)
        state.arm();
        assert!(state.armed);
        let mut targets3 = vec![
            ([0.1, 0.1, 0.0], 0x1000, 0),
            ([0.0, 0.0, 1.0], 0x2000, 1),
            ([20.0, 0.0, 0.0], 0x3000, 2),
        ];
        // Now Entity 0 is closest, so Entity 0 gets dropped
        super::filter_runtime_drop_self(&mut targets3, camera, lookup, &mut state);
        assert_eq!(targets3.len(), 2);
        assert_eq!(targets3[0].1, 0x2000);
        assert_eq!(targets3[1].1, 0x3000);
        assert_eq!(state.dropped_address, Some(0x1000));
    }

    #[test]
    fn project_esp_supports_vertical_deg_and_vertical_rad_fov_modes() {
        let mut h_preset = EspPreset::new(1);
        h_preset.fov_mode = super::EspFovMode::HorizontalDeg;
        h_preset.horizontal_fov = 90.0;

        let mut v_deg_preset = h_preset.clone();
        v_deg_preset.fov_mode = super::EspFovMode::VerticalDeg;
        // For 16:9, horizontal 90 deg corresponds to vertical atan(tan(45 deg) / (16/9)) * 2
        let v_rad = 2.0 * (1.0_f32 / (16.0 / 9.0)).atan();
        v_deg_preset.horizontal_fov = v_rad.to_degrees();

        let mut v_rad_preset = h_preset.clone();
        v_rad_preset.fov_mode = super::EspFovMode::VerticalRad;
        v_rad_preset.horizontal_fov = v_rad;

        let target = [10.0, 2.0, 1.5];
        let p_h = super::project_esp(&h_preset, target, [0.0; 3], 0.0, 0.0, 16.0 / 9.0).unwrap();
        let p_vd = super::project_esp(&v_deg_preset, target, [0.0; 3], 0.0, 0.0, 16.0 / 9.0).unwrap();
        let p_vr = super::project_esp(&v_rad_preset, target, [0.0; 3], 0.0, 0.0, 16.0 / 9.0).unwrap();

        assert!((p_h.normalized_x - p_vd.normalized_x).abs() < 1e-4 && (p_h.normalized_y - p_vd.normalized_y).abs() < 1e-4);
        assert!((p_h.normalized_x - p_vr.normalized_x).abs() < 1e-4 && (p_h.normalized_y - p_vr.normalized_y).abs() < 1e-4);

        let mut in_game = h_preset.clone();
        in_game.render_mode = super::EspRenderMode::InGameHook;
        let json = serde_json::to_string(&in_game).unwrap();
        let parsed: EspPreset = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.render_mode, super::EspRenderMode::InGameHook);

        let mut box3d = h_preset.clone();
        box3d.marker = EspMarkerKind::Box3D;
        box3d.world_box_width = 1.0;
        box3d.world_box_height = 1.2;
        box3d.world_box_depth = 1.0;
        let (segs_far, b_far) = super::project_3d_box_wireframe(&box3d, [20.0, 0.0, 0.0], [0.0; 3], 0.0, 0.0, 16.0 / 9.0, 0, 0, 1920, 1080);
        let (segs_near, b_near) = super::project_3d_box_wireframe(&box3d, [1.0, 0.0, 0.0], [0.0; 3], 0.0, 0.0, 16.0 / 9.0, 0, 0, 1920, 1080);
        assert_eq!(segs_far.len(), 12);
        assert_eq!(segs_near.len(), 12);
        let bf = b_far.unwrap();
        let bn = b_near.unwrap();
        assert!((bn.2 - bn.0) > (bf.2 - bf.0));
    }

    #[test]
    fn view_proj_matrix_projects_point_and_box_with_near_clip() {
        let mut preset = EspPreset::new(7);
        preset.orientation_source = EspOrientationSource::ViewProjMatrix;
        preset.view_proj_matrix = "neox_engine.dll+097CF168 [A58, 2B4]".into();
        preset.target_vertical_offset = 0.5;
        preset.world_box_width = 2.0;
        preset.world_box_height = 1.0;
        preset.world_box_depth = 2.0;

        // Simple LH row-major matrix where Z is forward depth: clip = [x, y, z - 0.1, z]
        let vp: [f32; 16] = [
            1.0, 0.0, 0.0, 0.0,
            0.0, 1.0, 0.0, 0.0,
            0.0, 0.0, 1.0, 1.0,
            0.0, 0.0, -0.1, 0.0,
        ];

        // Target at (2, 0.5, 4) + vertical offset 0.5 => (2, 1.0, 4) => ndc = (0.5, 0.25)
        let proj = super::project_esp_matrix(&preset, [2.0, 0.5, 4.0], [0.0; 3], &vp).unwrap();
        assert!((proj.normalized_x - 0.5).abs() < 1e-5);
        assert!((proj.normalized_y - 0.25).abs() < 1e-5);
        assert!(proj.on_screen);

        // Behind camera returns None
        assert!(super::project_esp_matrix(&preset, [0.0, 0.0, -1.0], [0.0; 3], &vp).is_none());

        // Half-clipped box straddling z=0 still yields valid segments without exploding
        let (segs, bounds) = super::project_3d_box_wireframe_matrix(&preset, [0.0, 0.0, 0.2], &vp, 0, 0, 1920, 1080);
        assert!(!segs.is_empty());
        assert!(bounds.is_some());
    }
}


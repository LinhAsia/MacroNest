use anyhow::{Context, Result};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use flate2::{Compression, read::DeflateDecoder, write::DeflateEncoder};
use serde::{Serialize, de::DeserializeOwned};
use std::io::{Read, Write};

use crate::model::{
    AudioSensePreset, CommandPreset, CustomTable, EspPreset, GeometryPreset, HudPreset, MacroGroup,
    MacroPreset, MacroStep, MemoryCodeEntry, MousePathPreset, MouseSensitivityPreset, OcrPreset,
    PinPreset, ProfileRecord, TimerPreset, VisionPreset, WindowFocusPreset, WindowLayout,
    WindowPreset, ZoomPreset,
};

const PREFIX_STEP: &str = "MN_STEP:";
const PREFIX_PRESET: &str = "MN_PRESET:";
const PREFIX_GROUP: &str = "MN_GROUP:";

const PREFIX_STEP_V2: &str = "MN2_STEP:";
const PREFIX_PRESET_V2: &str = "MN2_PRESET:";
const PREFIX_GROUP_V2: &str = "MN2_GROUP:";

const PREFIX_STEP_V3: &str = "MN3_STEP:";
const PREFIX_PRESET_V3: &str = "MN3_PRESET:";
const PREFIX_GROUP_V3: &str = "MN3_GROUP:";

const PREFIX_STEP_V4: &str = "MN4_STEP:";
const PREFIX_STEP_V5: &str = "MN5_STEP:";
const PREFIX_PRESET_V5: &str = "MN5_PRESET:";
const PREFIX_GROUP_V5: &str = "MN5_GROUP:";
pub const PREFIX_GROUPS_V5: &str = "MN5_GROUPS:";

pub const PREFIX_ESP: &str = "MN_ESP:";
pub const PREFIX_CMD: &str = "MN_CMD:";
pub const PREFIX_CROSSHAIR: &str = "MN_CROSSHAIR:";
pub const PREFIX_WIN_PRESET: &str = "MN_WINPRESET:";
pub const PREFIX_WIN_LAYOUT: &str = "MN_WINLAYOUT:";
pub const PREFIX_PIN: &str = "MN_PIN:";
pub const PREFIX_MOUSE: &str = "MN_MOUSE:";
pub const PREFIX_VISION: &str = "MN_VISION:";
pub const PREFIX_AUDIOSENSE: &str = "MN_AUDIO:";
pub const PREFIX_OCR: &str = "MN_OCR:";
pub const PREFIX_GEOMETRY: &str = "MN_GEOM:";
pub const PREFIX_HUD: &str = "MN_HUD:";
pub const PREFIX_TIMER: &str = "MN_TIMER:";

const Z85_ALPHABET: &[u8; 85] =
    b"0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ.-:+=^!/*?&<>()[]{}@%$#";

const Z85_DECODE_MAP: [u8; 256] = {
    let mut map = [0xFF; 256];
    let mut i = 0;
    while i < 85 {
        map[Z85_ALPHABET[i] as usize] = i as u8;
        i += 1;
    }
    map
};

fn compress_bytes(data: &[u8]) -> Result<Vec<u8>> {
    let mut encoder = DeflateEncoder::new(Vec::new(), Compression::best());
    encoder.write_all(data)?;
    Ok(encoder.finish()?)
}

fn decompress_bytes(data: &[u8], kind: &str) -> Result<Vec<u8>> {
    let mut decoder = DeflateDecoder::new(data);
    let mut decoded = Vec::new();
    decoder
        .read_to_end(&mut decoded)
        .with_context(|| format!("Failed to decompress the {kind} code"))?;
    Ok(decoded)
}

fn z85_encode(bytes: &[u8]) -> String {
    let padding = (4 - (bytes.len() % 4)) % 4;
    let total_len = bytes.len() + 4 + padding;
    let mut payload = Vec::with_capacity(total_len);
    payload.extend_from_slice(&(bytes.len() as u32).to_be_bytes());
    payload.extend_from_slice(bytes);
    payload.resize(total_len, 0);

    let chunk_count = total_len / 4;
    let mut output_bytes = Vec::with_capacity(chunk_count * 5);
    for chunk in payload.chunks_exact(4) {
        let mut value = u32::from_be_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
        let mut encoded = [0u8; 5];
        for index in (0..5).rev() {
            encoded[index] = Z85_ALPHABET[(value % 85) as usize];
            value /= 85;
        }
        output_bytes.extend_from_slice(&encoded);
    }
    // pony-tail: Z85_ALPHABET contains only ASCII bytes, so output_bytes is always valid UTF-8
    unsafe { String::from_utf8_unchecked(output_bytes) }
}

#[inline]
fn z85_value(byte: u8) -> Option<u32> {
    let val = Z85_DECODE_MAP[byte as usize];
    if val != 0xFF {
        Some(val as u32)
    } else {
        None
    }
}

fn z85_decode(encoded: &str) -> Result<Vec<u8>> {
    let bytes = encoded.as_bytes();
    if bytes.len() % 5 != 0 {
        return Err(anyhow::anyhow!("The encoded payload length is invalid"));
    }

    let mut decoded = Vec::with_capacity((bytes.len() / 5) * 4);
    for chunk in bytes.chunks_exact(5) {
        let mut value = 0u32;
        for &byte in chunk {
            let digit = z85_value(byte).ok_or_else(|| {
                anyhow::anyhow!("The encoded payload contains invalid characters")
            })?;
            value = value
                .checked_mul(85)
                .and_then(|current| current.checked_add(digit))
                .ok_or_else(|| anyhow::anyhow!("The encoded payload is out of range"))?;
        }
        decoded.extend_from_slice(&value.to_be_bytes());
    }

    if decoded.len() < 4 {
        return Err(anyhow::anyhow!("The decoded payload is incomplete"));
    }

    let expected_len =
        u32::from_be_bytes([decoded[0], decoded[1], decoded[2], decoded[3]]) as usize;
    let payload = &decoded[4..];
    if payload.len() < expected_len {
        return Err(anyhow::anyhow!("The decoded payload is truncated"));
    }
    Ok(payload[..expected_len].to_vec())
}

fn encode_v2<T: Serialize>(value: &T, prefix: &str, kind: &str) -> Result<String> {
    let binary = rmp_serde::to_vec_named(value)
        .with_context(|| format!("Failed to serialize the {kind}"))?;
    let compressed = compress_bytes(&binary)?;
    Ok(format!("{prefix}{}", z85_encode(&compressed)))
}

fn decode_v1<T: DeserializeOwned>(encoded: &str, kind: &str) -> Result<T> {
    let compressed = URL_SAFE_NO_PAD
        .decode(encoded)
        .with_context(|| format!("Failed to decode the {kind} code"))?;
    let json = decompress_bytes(&compressed, kind)?;
    serde_json::from_slice(&json).with_context(|| format!("The {kind} code contents are invalid"))
}

fn decode_v2<T: DeserializeOwned>(encoded: &str, kind: &str) -> Result<T> {
    let compressed =
        z85_decode(encoded).with_context(|| format!("Failed to decode the {kind} code"))?;
    let binary = decompress_bytes(&compressed, kind)?;
    rmp_serde::from_slice(&binary).with_context(|| format!("The {kind} code contents are invalid"))
}

fn decode_any<T: DeserializeOwned>(
    code: &str,
    v2_prefix: &str,
    v1_prefix: &str,
    kind: &str,
) -> Result<T> {
    let payload = code.trim();
    if let Some(encoded) = payload.strip_prefix(v2_prefix) {
        return decode_v2(encoded, kind);
    }
    let encoded = payload
        .strip_prefix(v1_prefix)
        .ok_or_else(|| anyhow::anyhow!("The {kind} code format is invalid"))?;
    decode_v1(encoded, kind)
}

#[derive(Debug, Clone, Serialize, serde::Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct SharedVisionPreset {
    pub preset: VisionPreset,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template_png: Option<Vec<u8>>,
}

#[derive(Debug, Clone, Serialize, serde::Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct MacroShareResources {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub crosshair_profiles: Vec<ProfileRecord>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub window_presets: Vec<WindowPreset>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub window_layouts: Vec<WindowLayout>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub window_focus_presets: Vec<WindowFocusPreset>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pin_presets: Vec<PinPreset>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mouse_path_presets: Vec<MousePathPreset>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mouse_sensitivity_presets: Vec<MouseSensitivityPreset>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub zoom_presets: Vec<ZoomPreset>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hud_presets: Vec<HudPreset>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub command_presets: Vec<CommandPreset>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub geometry_presets: Vec<GeometryPreset>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub vision_presets: Vec<SharedVisionPreset>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ocr_presets: Vec<OcrPreset>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub audio_sense_presets: Vec<AudioSensePreset>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub timer_presets: Vec<TimerPreset>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub esp_presets: Vec<EspPreset>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub memory_code_list: Vec<MemoryCodeEntry>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub custom_tables: Vec<CustomTable>,
}

impl MacroShareResources {
    pub fn is_empty(&self) -> bool {
        self.crosshair_profiles.is_empty()
            && self.window_presets.is_empty()
            && self.window_layouts.is_empty()
            && self.window_focus_presets.is_empty()
            && self.pin_presets.is_empty()
            && self.mouse_path_presets.is_empty()
            && self.mouse_sensitivity_presets.is_empty()
            && self.zoom_presets.is_empty()
            && self.hud_presets.is_empty()
            && self.command_presets.is_empty()
            && self.geometry_presets.is_empty()
            && self.vision_presets.is_empty()
            && self.ocr_presets.is_empty()
            && self.audio_sense_presets.is_empty()
            && self.timer_presets.is_empty()
            && self.esp_presets.is_empty()
            && self.memory_code_list.is_empty()
            && self.custom_tables.is_empty()
    }
}

#[derive(Debug, Clone, Serialize, serde::Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct SharedMacroStep {
    pub step: MacroStep,
    #[serde(default, skip_serializing_if = "MacroShareResources::is_empty")]
    pub resources: MacroShareResources,
}

#[derive(Debug, Clone, Serialize, serde::Deserialize, PartialEq, Default)]
#[serde(default)]
struct CompactSharedMacroStep {
    #[serde(rename = "s")]
    step: serde_json::Map<String, serde_json::Value>,
    #[serde(
        rename = "r",
        default,
        skip_serializing_if = "MacroShareResources::is_empty"
    )]
    resources: MacroShareResources,
}

#[derive(Debug, Clone, Serialize, serde::Deserialize, PartialEq, Default)]
#[serde(default)]
struct SparseSharedMacroStep {
    #[serde(rename = "s")]
    step: Vec<(u32, serde_json::Value)>,
    #[serde(
        rename = "r",
        default,
        skip_serializing_if = "MacroShareResources::is_empty"
    )]
    resources: MacroShareResources,
}

type SparseFields = Vec<(u32, serde_json::Value)>;

#[derive(Debug, Clone, Serialize, serde::Deserialize, PartialEq, Default)]
#[serde(default)]
struct SparseMacroPreset {
    #[serde(rename = "m", default, skip_serializing_if = "Vec::is_empty")]
    metadata: SparseFields,
    #[serde(rename = "s", default, skip_serializing_if = "Vec::is_empty")]
    steps: Vec<SparseFields>,
    #[serde(rename = "h", default, skip_serializing_if = "Option::is_none")]
    hold_stop_step: Option<SparseFields>,
    #[serde(rename = "p", default, skip_serializing_if = "Option::is_none")]
    press_stop_step: Option<SparseFields>,
}

#[derive(Debug, Clone, Serialize, serde::Deserialize, PartialEq, Default)]
#[serde(default)]
struct SparseSharedMacroPreset {
    #[serde(rename = "p")]
    preset: SparseMacroPreset,
    #[serde(
        rename = "r",
        default,
        skip_serializing_if = "MacroShareResources::is_empty"
    )]
    resources: MacroShareResources,
}

#[derive(Debug, Clone, Serialize, serde::Deserialize, PartialEq, Default)]
#[serde(default)]
struct SparseSharedMacroGroup {
    #[serde(rename = "g", default, skip_serializing_if = "Vec::is_empty")]
    group: SparseFields,
    #[serde(rename = "p", default, skip_serializing_if = "Vec::is_empty")]
    presets: Vec<SparseMacroPreset>,
    #[serde(
        rename = "r",
        default,
        skip_serializing_if = "MacroShareResources::is_empty"
    )]
    resources: MacroShareResources,
}

#[derive(Debug, Clone, Serialize, serde::Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct SharedMacroPreset {
    pub preset: MacroPreset,
    #[serde(default, skip_serializing_if = "MacroShareResources::is_empty")]
    pub resources: MacroShareResources,
}

#[derive(Debug, Clone, Serialize, serde::Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct SharedMacroGroup {
    pub group: MacroGroup,
    #[serde(default, skip_serializing_if = "MacroShareResources::is_empty")]
    pub resources: MacroShareResources,
}

#[derive(Debug, Clone, Serialize, serde::Deserialize, PartialEq, Default)]
#[serde(default)]
struct SparseSharedMacroGroups {
    #[serde(rename = "gs", default, skip_serializing_if = "Vec::is_empty")]
    groups: Vec<SparseSharedMacroGroup>,
    #[serde(
        rename = "r",
        default,
        skip_serializing_if = "MacroShareResources::is_empty"
    )]
    resources: MacroShareResources,
}

#[derive(Debug, Clone, Serialize, serde::Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct SharedMacroGroups {
    pub groups: Vec<MacroGroup>,
    #[serde(default, skip_serializing_if = "MacroShareResources::is_empty")]
    pub resources: MacroShareResources,
}

#[cfg(test)]
pub fn encode_step(step: &MacroStep) -> Result<String> {
    encode_v2(step, PREFIX_STEP_V2, "step")
}

pub fn decode_step(code: &str) -> Result<MacroStep> {
    decode_any(code, PREFIX_STEP_V2, PREFIX_STEP, "step")
}

#[cfg(test)]
pub fn encode_preset(preset: &MacroPreset) -> Result<String> {
    encode_v2(preset, PREFIX_PRESET_V2, "preset")
}

pub fn decode_preset(code: &str) -> Result<MacroPreset> {
    decode_any(code, PREFIX_PRESET_V2, PREFIX_PRESET, "preset")
}

#[cfg(test)]
pub fn encode_group(group: &MacroGroup) -> Result<String> {
    encode_v2(group, PREFIX_GROUP_V2, "group")
}

pub fn decode_group(code: &str) -> Result<MacroGroup> {
    decode_any(code, PREFIX_GROUP_V2, PREFIX_GROUP, "group")
}

pub fn encode_shared_step(shared: &SharedMacroStep) -> Result<String> {
    let compact = SparseSharedMacroStep {
        step: compact_step(&shared.step)?,
        resources: shared.resources.clone(),
    };
    encode_v2(&compact, PREFIX_STEP_V5, "step")
}

pub fn decode_shared_step(code: &str) -> Result<SharedMacroStep> {
    let payload = code.trim();
    if let Some(encoded) = payload.strip_prefix(PREFIX_STEP_V5) {
        let compact: SparseSharedMacroStep = decode_v2(encoded, "step")?;
        return Ok(SharedMacroStep {
            step: expand_step(compact.step)?,
            resources: compact.resources,
        });
    }
    if let Some(encoded) = payload.strip_prefix(PREFIX_STEP_V4) {
        let compact: CompactSharedMacroStep = decode_v2(encoded, "step")?;
        let serde_json::Value::Object(mut step) =
            serde_json::to_value(MacroStep::default()).context("Failed to load step defaults")?
        else {
            return Err(anyhow::anyhow!("The step defaults are invalid"));
        };
        step.extend(compact.step);
        return Ok(SharedMacroStep {
            step: serde_json::from_value(serde_json::Value::Object(step))
                .context("The step code contents are invalid")?,
            resources: compact.resources,
        });
    }
    if payload.starts_with(PREFIX_STEP_V3) {
        return decode_any(code, PREFIX_STEP_V3, PREFIX_STEP_V3, "step");
    }
    decode_step(code).map(|step| SharedMacroStep {
        step,
        resources: MacroShareResources::default(),
    })
}

fn stable_field_id(name: &str) -> u32 {
    name.bytes().fold(0x811c9dc5, |hash, byte| {
        (hash ^ u32::from(byte)).wrapping_mul(0x01000193)
    })
}

fn object_fields<T: Serialize>(
    value: T,
    kind: &str,
) -> Result<serde_json::Map<String, serde_json::Value>> {
    let serde_json::Value::Object(fields) =
        serde_json::to_value(value).with_context(|| format!("Failed to serialize {kind}"))?
    else {
        return Err(anyhow::anyhow!("The {kind} contents are invalid"));
    };
    Ok(fields)
}

fn compact_fields(
    fields: serde_json::Map<String, serde_json::Value>,
    defaults: &serde_json::Map<String, serde_json::Value>,
) -> SparseFields {
    fields
        .into_iter()
        .filter(|(name, value)| defaults.get(name) != Some(value))
        .map(|(name, value)| (stable_field_id(&name), value))
        .collect()
}

fn expand_fields(
    sparse: SparseFields,
    mut defaults: serde_json::Map<String, serde_json::Value>,
) -> serde_json::Map<String, serde_json::Value> {
    for (field_id, value) in sparse {
        if let Some((_, slot)) = defaults
            .iter_mut()
            .find(|(k, _)| stable_field_id(k) == field_id)
        {
            *slot = value;
        }
    }
    defaults
}

fn compact_step(step: &MacroStep) -> Result<SparseFields> {
    let fields = object_fields(step, "step")?;
    let defaults = object_fields(MacroStep::default(), "step defaults")?;
    Ok(fields
        .into_iter()
        .filter(|(name, value)| {
            defaults.get(name) != Some(value) && step_field_is_relevant(step.action, name)
        })
        .map(|(name, value)| (stable_field_id(&name), value))
        .collect())
}

fn expand_step(sparse: SparseFields) -> Result<MacroStep> {
    serde_json::from_value(serde_json::Value::Object(expand_fields(
        sparse,
        object_fields(MacroStep::default(), "step defaults")?,
    )))
    .context("The step code contents are invalid")
}

fn compact_preset(preset: &MacroPreset) -> Result<SparseMacroPreset> {
    let mut metadata = object_fields(preset, "preset")?;
    let mut defaults = object_fields(MacroPreset::default(), "preset defaults")?;
    metadata.remove("steps");
    defaults.remove("steps");
    let hold_stop_step = metadata
        .remove("hold_stop_step")
        .map(serde_json::from_value::<MacroStep>)
        .transpose()
        .context("The preset hold-stop step is invalid")?
        .map(|step| compact_step(&step))
        .transpose()?;
    let press_stop_step = metadata
        .remove("press_stop_step")
        .map(serde_json::from_value::<MacroStep>)
        .transpose()
        .context("The preset press-stop step is invalid")?
        .map(|step| compact_step(&step))
        .transpose()?;
    defaults.remove("hold_stop_step");
    defaults.remove("press_stop_step");
    Ok(SparseMacroPreset {
        metadata: compact_fields(metadata, &defaults),
        steps: preset
            .steps
            .iter()
            .map(compact_step)
            .collect::<Result<_>>()?,
        hold_stop_step,
        press_stop_step,
    })
}

fn expand_preset(compact: SparseMacroPreset) -> Result<MacroPreset> {
    let mut preset = object_fields(MacroPreset::default(), "preset defaults")?;
    preset.remove("steps");
    preset.remove("hold_stop_step");
    preset.remove("press_stop_step");
    let mut preset = expand_fields(compact.metadata, preset);
    preset.insert(
        "steps".to_owned(),
        serde_json::to_value(
            compact
                .steps
                .into_iter()
                .map(expand_step)
                .collect::<Result<Vec<_>>>()?,
        )?,
    );
    if let Some(step) = compact.hold_stop_step {
        preset.insert(
            "hold_stop_step".to_owned(),
            serde_json::to_value(expand_step(step)?)?,
        );
    }
    if let Some(step) = compact.press_stop_step {
        preset.insert(
            "press_stop_step".to_owned(),
            serde_json::to_value(expand_step(step)?)?,
        );
    }
    serde_json::from_value(serde_json::Value::Object(preset))
        .context("The preset code contents are invalid")
}

fn step_field_is_relevant(action: crate::model::MacroAction, field: &str) -> bool {
    use crate::model::MacroAction;

    if field == "data_table_id" || field == "data_table_target_state" {
        return action == MacroAction::SetDataTable;
    }
    if field == "if_variable_name" {
        return matches!(
            action,
            MacroAction::IfStart | MacroAction::SetVariable | MacroAction::ReadMemory | MacroAction::ScanInstruction
        );
    }
    if field == "trigger_macro_group_id" {
        return matches!(
            action,
            MacroAction::TriggerMacroPreset
                | MacroAction::TriggerMacroPresetIfEnabled
                | MacroAction::StopMacroPreset
                | MacroAction::EnableMacroPreset
                | MacroAction::DisableMacroPreset
        );
    }
    if field.starts_with("if_") || field == "extra_conditions" {
        return action == MacroAction::IfStart;
    }
    if field.starts_with("vision_") {
        return matches!(
            action,
            MacroAction::StartVisionSearch
                | MacroAction::ScanVisionOnce
                | MacroAction::StopVision
                | MacroAction::TriggerVisionTiming
                | MacroAction::StartVisionTiming
                | MacroAction::StopVisionTiming
        );
    }
    if field.starts_with("audio_sense_") {
        return matches!(
            action,
            MacroAction::StartAudioSensePreset | MacroAction::StopAudioSense
        );
    }
    if field.starts_with("geometry_") {
        return matches!(
            action,
            MacroAction::DrawGeometry
                | MacroAction::ShowGeometryPreset
                | MacroAction::HideGeometryPreset
        );
    }
    if field.starts_with("esp_") {
        return matches!(
            action,
            MacroAction::EnableEspPreset
                | MacroAction::DisableEspPreset
                | MacroAction::StartEspScan
                | MacroAction::StopEspScan
                | MacroAction::ReadEspTarget
        );
    }
    if field.starts_with("ocr_") {
        return action == MacroAction::OcrSearch;
    }
    if field.starts_with("memory_") {
        return matches!(
            action,
            MacroAction::ReadMemory
                | MacroAction::WriteMemory
                | MacroAction::ScanInstruction
                | MacroAction::AutoAssembler
        );
    }
    if field.starts_with("scan_instruction_") {
        return action == MacroAction::ScanInstruction;
    }
    if field.starts_with("timer_") {
        return matches!(
            action,
            MacroAction::StartTimerPreset
                | MacroAction::PauseTimerPreset
                | MacroAction::StopTimerPreset
                | MacroAction::ReadTimerPreset
        );
    }
    if field.starts_with("ai_response_") {
        return action == MacroAction::AiResponse;
    }
    if field.starts_with("background_") {
        return matches!(
            action,
            MacroAction::BackgroundClick
                | MacroAction::BackgroundMouseMove
                | MacroAction::BackgroundKey
        );
    }
    if field.starts_with("network_") {
        return action == MacroAction::EnableWeakNetwork;
    }
    true
}

pub fn encode_shared_preset(shared: &SharedMacroPreset) -> Result<String> {
    encode_v2(
        &SparseSharedMacroPreset {
            preset: compact_preset(&shared.preset)?,
            resources: shared.resources.clone(),
        },
        PREFIX_PRESET_V5,
        "preset",
    )
}

pub fn decode_shared_preset(code: &str) -> Result<SharedMacroPreset> {
    let payload = code.trim();
    if let Some(encoded) = payload.strip_prefix(PREFIX_PRESET_V5) {
        let compact: SparseSharedMacroPreset = decode_v2(encoded, "preset")?;
        return Ok(SharedMacroPreset {
            preset: expand_preset(compact.preset)?,
            resources: compact.resources,
        });
    }
    if payload.starts_with(PREFIX_PRESET_V3) {
        return decode_any(code, PREFIX_PRESET_V3, PREFIX_PRESET_V3, "preset");
    }
    decode_preset(code).map(|preset| SharedMacroPreset {
        preset,
        resources: MacroShareResources::default(),
    })
}

fn compact_group_data(
    group: &MacroGroup,
    resources: MacroShareResources,
) -> Result<SparseSharedMacroGroup> {
    let mut group_fields = object_fields(group, "group")?;
    let mut defaults = object_fields(MacroGroup::default(), "group defaults")?;
    group_fields.remove("presets");
    defaults.remove("presets");
    Ok(SparseSharedMacroGroup {
        group: compact_fields(group_fields, &defaults),
        presets: group
            .presets
            .iter()
            .map(compact_preset)
            .collect::<Result<_>>()?,
        resources,
    })
}

fn expand_group_data(compact: SparseSharedMacroGroup) -> Result<(MacroGroup, MacroShareResources)> {
    let mut group = object_fields(MacroGroup::default(), "group defaults")?;
    group.remove("presets");
    let mut group = expand_fields(compact.group, group);
    group.insert(
        "presets".to_owned(),
        serde_json::to_value(
            compact
                .presets
                .into_iter()
                .map(expand_preset)
                .collect::<Result<Vec<_>>>()?,
        )?,
    );
    Ok((
        serde_json::from_value(serde_json::Value::Object(group))
            .context("The group code contents are invalid")?,
        compact.resources,
    ))
}

pub fn encode_shared_group(shared: &SharedMacroGroup) -> Result<String> {
    let compact = compact_group_data(&shared.group, shared.resources.clone())?;
    encode_v2(&compact, PREFIX_GROUP_V5, "group")
}

pub fn decode_shared_group(code: &str) -> Result<SharedMacroGroup> {
    let payload = code.trim();
    if let Some(encoded) = payload.strip_prefix(PREFIX_GROUP_V5) {
        let compact: SparseSharedMacroGroup = decode_v2(encoded, "group")?;
        let (group, resources) = expand_group_data(compact)?;
        return Ok(SharedMacroGroup { group, resources });
    }
    if payload.starts_with(PREFIX_GROUP_V3) {
        return decode_any(code, PREFIX_GROUP_V3, PREFIX_GROUP_V3, "group");
    }
    decode_group(code).map(|group| SharedMacroGroup {
        group,
        resources: MacroShareResources::default(),
    })
}

pub fn encode_shared_groups(shared: &SharedMacroGroups) -> Result<String> {
    let groups = shared
        .groups
        .iter()
        .map(|group| compact_group_data(group, MacroShareResources::default()))
        .collect::<Result<Vec<_>>>()?;
    encode_v2(
        &SparseSharedMacroGroups {
            groups,
            resources: shared.resources.clone(),
        },
        PREFIX_GROUPS_V5,
        "groups",
    )
}

pub fn decode_shared_groups(code: &str) -> Result<SharedMacroGroups> {
    let payload = code.trim();
    if let Some(encoded) = payload.strip_prefix(PREFIX_GROUPS_V5) {
        let compact: SparseSharedMacroGroups = decode_v2(encoded, "groups")?;
        let groups = compact
            .groups
            .into_iter()
            .map(|entry| Ok(expand_group_data(entry)?.0))
            .collect::<Result<Vec<_>>>()?;
        return Ok(SharedMacroGroups {
            groups,
            resources: compact.resources,
        });
    }
    decode_shared_group(code).map(|single| SharedMacroGroups {
        groups: vec![single.group],
        resources: single.resources,
    })
}

#[derive(Debug, Clone, Serialize, serde::Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct SharedEspPreset {
    pub preset: EspPreset,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hud_preset: Option<HudPreset>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub memory_code: Option<MemoryCodeEntry>,
}

pub fn encode_esp_preset(
    preset: &EspPreset,
    hud_presets: &[HudPreset],
    memory_code_list: &[MemoryCodeEntry],
) -> Result<String> {
    let hud_preset = preset
        .entity_auto_hud_preset_id
        .and_then(|id| hud_presets.iter().find(|h| h.id == id).cloned());
    let memory_code = if !preset.entity_auto_code_module.trim().is_empty() {
        memory_code_list
            .iter()
            .find(|c| {
                c.module.eq_ignore_ascii_case(&preset.entity_auto_code_module)
                    && c.offset == preset.entity_auto_code_offset
            })
            .cloned()
    } else {
        None
    };
    encode_v2(
        &SharedEspPreset {
            preset: preset.clone(),
            hud_preset,
            memory_code,
        },
        PREFIX_ESP,
        "ESP preset",
    )
}

pub fn decode_esp_preset(code: &str) -> Result<SharedEspPreset> {
    let payload = code.trim();
    let encoded = payload
        .strip_prefix(PREFIX_ESP)
        .ok_or_else(|| anyhow::anyhow!("Invalid ESP preset code"))?;
    decode_v2(encoded, "ESP preset")
}

pub fn encode_crosshair_profile(profile: &ProfileRecord) -> Result<String> {
    encode_v2(profile, PREFIX_CROSSHAIR, "crosshair profile")
}

pub fn decode_crosshair_profile(code: &str) -> Result<ProfileRecord> {
    let payload = code.trim();
    let encoded = payload
        .strip_prefix(PREFIX_CROSSHAIR)
        .ok_or_else(|| anyhow::anyhow!("Invalid crosshair profile code"))?;
    decode_v2(encoded, "crosshair profile")
}

pub fn encode_window_preset(preset: &WindowPreset) -> Result<String> {
    encode_v2(preset, PREFIX_WIN_PRESET, "window preset")
}

pub fn decode_window_preset(code: &str) -> Result<WindowPreset> {
    let payload = code.trim();
    let encoded = payload
        .strip_prefix(PREFIX_WIN_PRESET)
        .ok_or_else(|| anyhow::anyhow!("Invalid window preset code"))?;
    decode_v2(encoded, "window preset")
}

pub fn encode_window_layout(layout: &WindowLayout) -> Result<String> {
    encode_v2(layout, PREFIX_WIN_LAYOUT, "window layout")
}

pub fn decode_window_layout(code: &str) -> Result<WindowLayout> {
    let payload = code.trim();
    let encoded = payload
        .strip_prefix(PREFIX_WIN_LAYOUT)
        .ok_or_else(|| anyhow::anyhow!("Invalid window layout code"))?;
    decode_v2(encoded, "window layout")
}

pub fn encode_command_preset(preset: &CommandPreset) -> Result<String> {
    encode_v2(preset, PREFIX_CMD, "command preset")
}

pub fn decode_command_preset(code: &str) -> Result<CommandPreset> {
    let payload = code.trim();
    let encoded = payload
        .strip_prefix(PREFIX_CMD)
        .ok_or_else(|| anyhow::anyhow!("Invalid command preset code"))?;
    decode_v2(encoded, "command preset")
}

pub fn encode_pin_preset(preset: &PinPreset) -> Result<String> {
    encode_v2(preset, PREFIX_PIN, "pin preset")
}

pub fn decode_pin_preset(code: &str) -> Result<PinPreset> {
    let payload = code.trim();
    let encoded = payload
        .strip_prefix(PREFIX_PIN)
        .ok_or_else(|| anyhow::anyhow!("Invalid pin preset code"))?;
    decode_v2(encoded, "pin preset")
}

pub fn encode_mouse_preset(preset: &MouseSensitivityPreset) -> Result<String> {
    encode_v2(preset, PREFIX_MOUSE, "mouse preset")
}

pub fn decode_mouse_preset(code: &str) -> Result<MouseSensitivityPreset> {
    let payload = code.trim();
    let encoded = payload
        .strip_prefix(PREFIX_MOUSE)
        .ok_or_else(|| anyhow::anyhow!("Invalid mouse preset code"))?;
    decode_v2(encoded, "mouse preset")
}

pub fn encode_vision_preset(shared: &SharedVisionPreset) -> Result<String> {
    encode_v2(shared, PREFIX_VISION, "vision preset")
}

pub fn decode_vision_preset(code: &str) -> Result<SharedVisionPreset> {
    let payload = code.trim();
    let encoded = payload
        .strip_prefix(PREFIX_VISION)
        .ok_or_else(|| anyhow::anyhow!("Invalid vision preset code"))?;
    decode_v2(encoded, "vision preset")
}

pub fn encode_audio_sense_preset(preset: &AudioSensePreset) -> Result<String> {
    encode_v2(preset, PREFIX_AUDIOSENSE, "audio sense preset")
}

pub fn decode_audio_sense_preset(code: &str) -> Result<AudioSensePreset> {
    let payload = code.trim();
    let encoded = payload
        .strip_prefix(PREFIX_AUDIOSENSE)
        .ok_or_else(|| anyhow::anyhow!("Invalid audio sense preset code"))?;
    decode_v2(encoded, "audio sense preset")
}

pub fn encode_ocr_preset(preset: &OcrPreset) -> Result<String> {
    encode_v2(preset, PREFIX_OCR, "OCR preset")
}

pub fn decode_ocr_preset(code: &str) -> Result<OcrPreset> {
    let payload = code.trim();
    let encoded = payload
        .strip_prefix(PREFIX_OCR)
        .ok_or_else(|| anyhow::anyhow!("Invalid OCR preset code"))?;
    decode_v2(encoded, "OCR preset")
}

pub fn encode_geometry_preset(preset: &GeometryPreset) -> Result<String> {
    encode_v2(preset, PREFIX_GEOMETRY, "geometry preset")
}

pub fn decode_geometry_preset(code: &str) -> Result<GeometryPreset> {
    let payload = code.trim();
    let encoded = payload
        .strip_prefix(PREFIX_GEOMETRY)
        .ok_or_else(|| anyhow::anyhow!("Invalid geometry preset code"))?;
    decode_v2(encoded, "geometry preset")
}

pub fn encode_hud_preset(preset: &HudPreset) -> Result<String> {
    encode_v2(preset, PREFIX_HUD, "HUD preset")
}

pub fn decode_hud_preset(code: &str) -> Result<HudPreset> {
    let payload = code.trim();
    let encoded = payload
        .strip_prefix(PREFIX_HUD)
        .ok_or_else(|| anyhow::anyhow!("Invalid HUD preset code"))?;
    decode_v2(encoded, "HUD preset")
}

pub fn encode_timer_preset(preset: &TimerPreset) -> Result<String> {
    encode_v2(preset, PREFIX_TIMER, "timer preset")
}

pub fn decode_timer_preset(code: &str) -> Result<TimerPreset> {
    let payload = code.trim();
    let encoded = payload
        .strip_prefix(PREFIX_TIMER)
        .ok_or_else(|| anyhow::anyhow!("Invalid timer preset code"))?;
    decode_v2(encoded, "timer preset")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn step_round_trip_v2() {
        let step = MacroStep::default();
        let encoded = encode_step(&step).expect("encode step");
        let decoded = decode_step(&encoded).expect("decode step");
        assert_eq!(decoded, step);
    }

    #[test]
    fn preset_round_trip_v2() {
        let preset = MacroPreset::default();
        let encoded = encode_preset(&preset).expect("encode preset");
        let decoded = decode_preset(&encoded).expect("decode preset");
        assert_eq!(decoded, preset);
    }

    #[test]
    fn group_round_trip_v2() {
        let group = MacroGroup::default();
        let encoded = encode_group(&group).expect("encode group");
        let decoded = decode_group(&encoded).expect("decode group");
        assert_eq!(decoded, group);
    }

    #[test]
    fn shared_preset_round_trip_v3() {
        let shared = SharedMacroPreset {
            preset: MacroPreset::default(),
            resources: MacroShareResources {
                crosshair_profiles: vec![ProfileRecord::default()],
                vision_presets: vec![SharedVisionPreset {
                    preset: VisionPreset::default(),
                    template_png: Some(vec![1, 2, 3, 4]),
                }],
                ..MacroShareResources::default()
            },
        };
        let encoded = encode_shared_preset(&shared).expect("encode shared preset");
        let decoded = decode_shared_preset(&encoded).expect("decode shared preset");
        assert_eq!(decoded, shared);
    }

    #[test]
    fn shared_step_uses_compact_v4_and_still_reads_v3() {
        let shared = SharedMacroStep {
            step: MacroStep {
                key: "Space".to_owned(),
                ..MacroStep::default()
            },
            resources: MacroShareResources::default(),
        };

        let encoded = encode_shared_step(&shared).expect("encode compact step");
        assert!(encoded.starts_with(PREFIX_STEP_V5));
        assert!(encoded.len() < 160, "simple step code was too long");
        assert_eq!(
            decode_shared_step(&encoded).expect("decode compact step"),
            shared
        );

        let legacy = encode_v2(&shared, PREFIX_STEP_V3, "step").expect("encode v3 step");
        assert_eq!(decode_shared_step(&legacy).expect("decode v3 step"), shared);
    }

    #[test]
    fn compact_step_ignores_stale_settings_from_other_action_families() {
        let shared = SharedMacroStep {
            step: MacroStep {
                key: "F".to_owned(),
                if_condition_type: crate::model::IfConditionType::PixelColor,
                if_mouse_axis: String::new(),
                if_mouse_button: String::new(),
                vision_color_scan_rate_hz: 24,
                vision_move_cursor_on_match: true,
                vision_move_delay_ms: 10,
                vision_move_passes: 3,
                ..MacroStep::default()
            },
            resources: MacroShareResources::default(),
        };

        let encoded = encode_shared_step(&shared).expect("encode stale key step");
        assert!(encoded.len() < 160, "stale settings leaked into step code");
        let decoded = decode_shared_step(&encoded).expect("decode stale key step");
        assert_eq!(decoded.step.key, "F");
        assert_eq!(decoded.step.action, crate::model::MacroAction::KeyPress);
        assert_eq!(decoded.step.if_condition_type, Default::default());
        assert!(!decoded.step.vision_move_cursor_on_match);
    }

    #[test]
    fn read_memory_preserves_variable_and_resources_preserve_code_list() {
        let step = MacroStep {
            action: crate::model::MacroAction::ReadMemory,
            key: "game.exe+0x100 [0x20]".to_owned(),
            if_variable_name: "a".to_owned(),
            memory_target_window: Some("My Game".to_owned()),
            memory_value_type: crate::model::MemoryValueType::I32,
            ..MacroStep::default()
        };
        let code_entry = MemoryCodeEntry {
            module: "game.exe".to_owned(),
            offset: 0x1234,
            instruction: "mov [rax], rcx".to_owned(),
            ..MemoryCodeEntry::default()
        };
        let shared = SharedMacroStep {
            step: step.clone(),
            resources: MacroShareResources {
                memory_code_list: vec![code_entry.clone()],
                ..MacroShareResources::default()
            },
        };
        let encoded = encode_shared_step(&shared).expect("encode read memory step");
        let decoded = decode_shared_step(&encoded).expect("decode read memory step");
        assert_eq!(decoded.step.if_variable_name, "a");
        assert_eq!(decoded.step.key, "game.exe+0x100 [0x20]");
        assert_eq!(decoded.step.memory_target_window.as_deref(), Some("My Game"));
        assert_eq!(decoded.resources.memory_code_list.len(), 1);
        assert_eq!(decoded.resources.memory_code_list[0].module, "game.exe");
        assert_eq!(decoded.resources.memory_code_list[0].offset, 0x1234);
    }

    #[test]
    fn esp_preset_preserves_all_settings_in_shared_code() {
        let mut esp_preset = EspPreset::new(42);
        esp_preset.name = "Custom ESP 3D".to_owned();
        esp_preset.show_tracer = true;
        esp_preset.tracer_from_top = true;
        esp_preset.show_distance = true;
        esp_preset.distance_font_size = 24.0;
        esp_preset.marker = crate::model::EspMarkerKind::Box;
        esp_preset.box_width = 50.0;
        esp_preset.box_height = 100.0;
        esp_preset.target_audio_enabled = true;
        esp_preset.target_audio_path = "C:/sounds/beep.wav".to_owned();
        esp_preset.entity_label_enabled = true;
        esp_preset.entity_label_offset = 0x18;
        esp_preset.entity_label_value_type = crate::model::MemoryValueType::F32;
        esp_preset.entity_label_format = "{val:.1}%".to_owned();
        esp_preset.custom_entity_colors.insert(
            1,
            crate::model::RgbaColor {
                r: 255,
                g: 0,
                b: 128,
                a: 255,
            },
        );

        let step = MacroStep {
            action: crate::model::MacroAction::EnableEspPreset,
            esp_preset_id: Some(42),
            ..MacroStep::default()
        };

        let shared = SharedMacroPreset {
            preset: crate::model::MacroPreset {
                id: 10,
                steps: vec![step],
                ..crate::model::MacroPreset::default()
            },
            resources: MacroShareResources {
                esp_presets: vec![esp_preset.clone()],
                ..MacroShareResources::default()
            },
        };

        let encoded = encode_shared_preset(&shared).expect("encode shared preset with esp");
        let decoded = decode_shared_preset(&encoded).expect("decode shared preset with esp");

        assert_eq!(decoded.resources.esp_presets.len(), 1);
        let restored = &decoded.resources.esp_presets[0];
        assert_eq!(restored.id, 42);
        assert_eq!(restored.name, "Custom ESP 3D");
        assert!(restored.show_tracer);
        assert!(restored.tracer_from_top);
        assert!(restored.show_distance);
        assert_eq!(restored.distance_font_size, 24.0);
        assert_eq!(restored.marker, crate::model::EspMarkerKind::Box);
        assert_eq!(restored.box_width, 50.0);
        assert_eq!(restored.box_height, 100.0);
        assert!(restored.target_audio_enabled);
        assert_eq!(restored.target_audio_path, "C:/sounds/beep.wav");
        assert!(restored.entity_label_enabled);
        assert_eq!(restored.entity_label_offset, 0x18);
        assert_eq!(restored.entity_label_value_type, crate::model::MemoryValueType::F32);
        assert_eq!(restored.entity_label_format, "{val:.1}%");
        assert_eq!(
            restored.custom_entity_colors.get(&1),
            Some(&crate::model::RgbaColor {
                r: 255,
                g: 0,
                b: 128,
                a: 255
            })
        );
    }

    #[test]
    fn z85_round_trip_with_padding() {
        for len in 0..32 {
            let data: Vec<u8> = (0..len).map(|b| (b * 7 + 13) as u8).collect();
            let encoded = z85_encode(&data);
            let decoded = z85_decode(&encoded).expect("z85 decode");
            assert_eq!(decoded, data);
        }
    }

    #[test]
    fn macro_share_resources_is_empty_checks_all_collections() {
        let mut res = MacroShareResources::default();
        assert!(res.is_empty());

        res.crosshair_profiles.push(ProfileRecord::default());
        assert!(!res.is_empty());
        res.crosshair_profiles.clear();
        assert!(res.is_empty());

        res.memory_code_list.push(MemoryCodeEntry::default());
        assert!(!res.is_empty());
        res.memory_code_list.clear();
        assert!(res.is_empty());

        res.custom_tables.push(CustomTable::default());
        assert!(!res.is_empty());
    }

    #[test]
    fn standalone_presets_round_trip() {
        let esp = EspPreset::new(42);
        let hud = HudPreset {
            id: 99,
            name: "Auto Hud".to_string(),
            ..Default::default()
        };
        let code_entry = MemoryCodeEntry {
            name: "Enemy Hook".to_string(),
            module: "client.dll".to_string(),
            offset: 0x4A10,
            instruction: "mov [rax+0x10], rbx".to_string(),
            ..Default::default()
        };
        let mut esp_with_hud = esp.clone();
        esp_with_hud.entity_auto_hud_preset_id = Some(99);
        esp_with_hud.entity_auto_code_module = "client.dll".to_string();
        esp_with_hud.entity_auto_code_offset = 0x4A10;
        let encoded_esp = encode_esp_preset(&esp_with_hud, &[hud.clone()], &[code_entry.clone()]).expect("encode esp");
        assert!(encoded_esp.starts_with(PREFIX_ESP));
        let decoded_esp = decode_esp_preset(&encoded_esp).expect("decode esp");
        assert_eq!(decoded_esp.preset, esp_with_hud);
        assert_eq!(decoded_esp.hud_preset, Some(hud));
        assert_eq!(decoded_esp.memory_code, Some(code_entry));

        // Test without instruction selected
        let esp_plain = EspPreset::new(43);
        let encoded_plain = encode_esp_preset(&esp_plain, &[], &[]).expect("encode esp plain");
        let decoded_plain = decode_esp_preset(&encoded_plain).expect("decode esp plain");
        assert_eq!(decoded_plain.preset, esp_plain);
        assert_eq!(decoded_plain.hud_preset, None);
        assert_eq!(decoded_plain.memory_code, None);

        // Test backwards compatibility with legacy json (without memory_code key)
        let legacy_json = format!(
            r#"{{"preset":{}}}"#,
            serde_json::to_string(&esp).unwrap()
        );
        let legacy_encoded = encode_v2(&serde_json::from_str::<serde_json::Value>(&legacy_json).unwrap(), PREFIX_ESP, "ESP preset").unwrap();
        let legacy_decoded = decode_esp_preset(&legacy_encoded).expect("decode legacy esp");
        assert_eq!(legacy_decoded.preset, esp);
        assert_eq!(legacy_decoded.hud_preset, None);
        assert_eq!(legacy_decoded.memory_code, None);

        let crosshair = ProfileRecord {
            name: "Test Crosshair".to_string(),
            ..Default::default()
        };
        let enc = encode_crosshair_profile(&crosshair).expect("encode crosshair");
        assert!(enc.starts_with(PREFIX_CROSSHAIR));
        assert_eq!(decode_crosshair_profile(&enc).expect("decode crosshair"), crosshair);

        let win = WindowPreset { id: 7, name: "Win7".to_string(), ..Default::default() };
        let enc = encode_window_preset(&win).expect("encode win");
        assert!(enc.starts_with(PREFIX_WIN_PRESET));
        assert_eq!(decode_window_preset(&enc).expect("decode win"), win);

        let layout = WindowLayout { id: 8, name: "Layout".to_string(), ..Default::default() };
        let enc = encode_window_layout(&layout).expect("encode layout");
        assert!(enc.starts_with(PREFIX_WIN_LAYOUT));
        assert_eq!(decode_window_layout(&enc).expect("decode layout"), layout);

        let cmd = CommandPreset { id: 9, name: "Cmd".to_string(), ..Default::default() };
        let enc = encode_command_preset(&cmd).expect("encode cmd");
        assert!(enc.starts_with(PREFIX_CMD));
        assert_eq!(decode_command_preset(&enc).expect("decode cmd"), cmd);

        let pin = PinPreset { id: 10, name: "Pin".to_string(), ..Default::default() };
        let enc = encode_pin_preset(&pin).expect("encode pin");
        assert!(enc.starts_with(PREFIX_PIN));
        assert_eq!(decode_pin_preset(&enc).expect("decode pin"), pin);

        let mouse = MouseSensitivityPreset { id: 11, name: "Mouse".to_string(), ..Default::default() };
        let enc = encode_mouse_preset(&mouse).expect("encode mouse");
        assert!(enc.starts_with(PREFIX_MOUSE));
        assert_eq!(decode_mouse_preset(&enc).expect("decode mouse"), mouse);

        let vision = SharedVisionPreset {
            preset: VisionPreset { id: 12, name: "Vision".to_string(), ..Default::default() },
            template_png: Some(vec![10, 20, 30]),
        };
        let enc = encode_vision_preset(&vision).expect("encode vision");
        assert!(enc.starts_with(PREFIX_VISION));
        assert_eq!(decode_vision_preset(&enc).expect("decode vision"), vision);

        let audio = AudioSensePreset { id: 13, name: "Audio".to_string(), ..Default::default() };
        let enc = encode_audio_sense_preset(&audio).expect("encode audio");
        assert!(enc.starts_with(PREFIX_AUDIOSENSE));
        assert_eq!(decode_audio_sense_preset(&enc).expect("decode audio"), audio);

        let ocr = OcrPreset { id: 14, name: "OCR".to_string(), ..Default::default() };
        let enc = encode_ocr_preset(&ocr).expect("encode ocr");
        assert!(enc.starts_with(PREFIX_OCR));
        assert_eq!(decode_ocr_preset(&enc).expect("decode ocr"), ocr);

        let geom = GeometryPreset { id: 15, name: "Geom".to_string(), ..Default::default() };
        let enc = encode_geometry_preset(&geom).expect("encode geom");
        assert!(enc.starts_with(PREFIX_GEOMETRY));
        assert_eq!(decode_geometry_preset(&enc).expect("decode geom"), geom);

        let hud = HudPreset { id: 16, name: "Hud".to_string(), ..Default::default() };
        let enc = encode_hud_preset(&hud).expect("encode hud");
        assert!(enc.starts_with(PREFIX_HUD));
        assert_eq!(decode_hud_preset(&enc).expect("decode hud"), hud);

        let timer = TimerPreset { id: 17, name: "Timer".to_string(), ..Default::default() };
        let enc = encode_timer_preset(&timer).expect("encode timer");
        assert!(enc.starts_with(PREFIX_TIMER));
        assert_eq!(decode_timer_preset(&enc).expect("decode timer"), timer);
    }

    #[test]
    fn shared_preset_with_custom_tables_round_trip() {
        let table = CustomTable {
            id: 10,
            name: "Nha tho do".to_string(),
            enabled: true,
            collapsed: false,
            value_type: crate::model::MemoryValueType::F32,
            columns: vec!["x".to_string(), "y".to_string(), "z".to_string()],
            column_offsets: vec!["0x0".to_string(), "0x4".to_string(), "0x8".to_string()],
            rows: vec![crate::model::CustomTableRow {
                id: 1,
                enabled: true,
                name: "PointA".to_string(),
                base_address: "0x1234".to_string(),
                values: vec!["100.0".to_string(), "200.0".to_string(), "300.0".to_string()],
            }],
            row_prefix: "p".to_string(),
        };

        let step = MacroStep {
            action: crate::model::MacroAction::SetVariable,
            if_variable_name: "g".to_string(),
            key: "table_nearest_dist(\"Nha tho do\", g, h)".to_string(),
            ..MacroStep::default()
        };

        let shared = SharedMacroPreset {
            preset: crate::model::MacroPreset {
                id: 5,
                steps: vec![step],
                ..crate::model::MacroPreset::default()
            },
            resources: MacroShareResources {
                custom_tables: vec![table.clone()],
                ..MacroShareResources::default()
            },
        };

        let encoded = encode_shared_preset(&shared).expect("encode shared preset with table");
        let decoded = decode_shared_preset(&encoded).expect("decode shared preset with table");

        assert_eq!(decoded.resources.custom_tables.len(), 1);
        let restored = &decoded.resources.custom_tables[0];
        assert_eq!(restored.name, "Nha tho do");
        assert_eq!(restored.rows.len(), 1);
        assert_eq!(restored.rows[0].values, vec!["100.0", "200.0", "300.0"]);
    }

    #[test]
    fn shared_macro_groups_bundle_round_trip() {
        let g1 = MacroGroup {
            id: 1,
            name: "Group One".to_string(),
            presets: vec![MacroPreset::new(11)],
            ..MacroGroup::default()
        };
        let g2 = MacroGroup {
            id: 2,
            name: "Group Two".to_string(),
            presets: vec![MacroPreset::new(22)],
            ..MacroGroup::default()
        };
        let shared = SharedMacroGroups {
            groups: vec![g1.clone(), g2.clone()],
            resources: MacroShareResources::default(),
        };

        let encoded = encode_shared_groups(&shared).expect("encode multi-group bundle");
        assert!(encoded.starts_with(PREFIX_GROUPS_V5));
        let decoded = decode_shared_groups(&encoded).expect("decode multi-group bundle");
        assert_eq!(decoded.groups, vec![g1, g2]);
    }

    #[test]
    fn weak_network_steps_round_trip_and_effective_config() {
        use crate::model::{MacroAction, WeakNetworkMode};

        let on_step = MacroStep {
            action: MacroAction::EnableWeakNetwork,
            network_process: "RobloxPlayerBeta.exe".to_owned(),
            network_weak_mode: WeakNetworkMode::Custom,
            network_in_delay_ms: 80,
            network_in_loss_percent: 15.5,
            network_in_bandwidth_kbps: 256,
            network_out_delay_ms: 40,
            network_out_loss_percent: 100.0,
            network_out_bandwidth_kbps: 128,
            network_collapsed: true,
            ..MacroStep::default()
        };
        let off_step = MacroStep {
            action: MacroAction::DisableWeakNetwork,
            ..MacroStep::default()
        };

        let shared = SharedMacroPreset {
            preset: MacroPreset {
                id: 9,
                steps: vec![on_step.clone(), off_step.clone()],
                ..MacroPreset::default()
            },
            resources: MacroShareResources::default(),
        };

        let encoded = encode_shared_preset(&shared).expect("encode weak net preset");
        let decoded = decode_shared_preset(&encoded).expect("decode weak net preset");
        assert_eq!(decoded.preset.steps.len(), 2);
        let restored_on = &decoded.preset.steps[0];
        assert_eq!(restored_on.action, MacroAction::EnableWeakNetwork);
        assert_eq!(restored_on.network_process, "RobloxPlayerBeta.exe");
        assert_eq!(restored_on.network_weak_mode, WeakNetworkMode::Custom);
        assert_eq!(restored_on.network_in_delay_ms, 80);
        assert!((restored_on.network_in_loss_percent - 15.5).abs() < 1e-4);
        assert_eq!(restored_on.network_in_bandwidth_kbps, 256);
        assert_eq!(restored_on.network_out_delay_ms, 40);
        assert!((restored_on.network_out_loss_percent - 100.0).abs() < 1e-4);
        assert_eq!(restored_on.network_out_bandwidth_kbps, 128);
        assert_eq!(decoded.preset.steps[1].action, MacroAction::DisableWeakNetwork);

        let cfg = restored_on.effective_weak_network_config();
        assert_eq!(cfg.process_name, "RobloxPlayerBeta.exe");
        assert_eq!(cfg.inbound.delay_ms, 80);
        assert_eq!(cfg.outbound.bandwidth_kbps, 128);

        let block_all = MacroStep {
            action: MacroAction::EnableWeakNetwork,
            network_weak_mode: WeakNetworkMode::BlockAll,
            network_in_loss_percent: 0.0,
            ..MacroStep::default()
        };
        let block_cfg = block_all.effective_weak_network_config();
        assert_eq!(block_cfg.inbound.loss_percent, 100.0);
        assert_eq!(block_cfg.outbound.loss_percent, 100.0);
    }
}

#pragma once
#include <stdint.h>

static const uint32_t INGAME_MAGIC = 0x47494E4Du; // 'MNIG'
static const uint32_t INGAME_VERSION = 5u;
static const uint32_t MAX_INGAME_PRESETS = 8u;
static const uint32_t MAX_INGAME_SHAPES = 512u;
static const uint32_t MAX_INGAME_TEXT = 64u;
static const uint32_t MAX_CHAIN_OFFSETS = 8u;

enum InGameHookStatus : uint32_t {
    IG_STATUS_WAITING = 0,
    IG_STATUS_HOOKED_DX11 = 1,
    IG_STATUS_HOOKED_DX9 = 2,
    IG_STATUS_ERROR = 3,
};

#pragma pack(push, 8)
struct InGameValueSource {
    uint8_t kind;         // 0=Empty, 1=Static, 2=Chain
    uint8_t value_type;   // 0=I8, 1=I16, 2=I32, 3=F32, 4=I64, 5=F64
    uint8_t deref_first;  // 0/1
    uint8_t offset_count; // 0..8
    float static_val;
    uint64_t base_addr;
    int64_t offsets[MAX_CHAIN_OFFSETS];
};

struct InGamePresetSpec {
    uint32_t id;
    uint8_t enabled;
    uint8_t entity_list_enabled;
    int8_t stride_varying_idx; // -1 = flat (root + i*stride), >=0 = offsets[idx] += i*stride
    uint8_t orientation_source; // 0=Angles, 1=DirectionPairPitch, 2=ViewProjMatrix

    uint8_t yaw_unit;           // 0=Degrees, 1=Radians
    uint8_t pitch_unit;         // 0=Degrees, 1=Radians
    uint8_t pitch_input;        // 0=Angle, 1=SineComponent, 2=TangentComponent
    uint8_t fov_mode;           // 0=HorizontalDeg, 1=VerticalDeg, 2=VerticalRad
    uint8_t swap_dir_pair;
    uint8_t inv_dir_a;
    uint8_t inv_dir_b;
    uint8_t inv_cam_yaw;

    uint8_t inv_cam_pitch;
    uint8_t inv_vert;
    uint8_t inv_yaw;
    uint8_t inv_pitch;
    uint8_t dist_filter_enabled;
    uint8_t marker_kind;        // 0=Dot, 1=Box, 2=Circle, 3=Text
    uint8_t filled;
    uint8_t show_tracer;

    uint8_t tracer_from_top;
    uint8_t clamp_offscreen_tracer;
    uint8_t show_distance;
    uint8_t scale_with_distance;
    uint8_t color[4];           // RGBA

    uint32_t entity_count;
    float yaw_multiplier;

    int64_t entity_stride;
    int64_t entity_x_off;
    int64_t entity_y_off;
    int64_t entity_z_off;

    float dist_min;
    float dist_max;
    float distance_reference;
    float distance_scale_strength_percent;
    float marker_size_offset_percent;
    float marker_offset_x;
    float marker_offset_y;
    float dot_radius;
    float box_width;
    float box_height;
    float world_box_width;
    float world_box_height;
    float world_box_depth;
    float distance_font_size;
    float thickness;
    float text_font_size;
    float text_offset_x;
    float text_offset_y;

    InGameValueSource entity_root;
    InGameValueSource cam_x;
    InGameValueSource cam_y;
    InGameValueSource cam_z;
    InGameValueSource cam_yaw;
    InGameValueSource cam_pitch;
    InGameValueSource cam_dir_a;
    InGameValueSource cam_dir_b;
    InGameValueSource view_proj_matrix;
    InGameValueSource target_x;
    InGameValueSource target_y;
    InGameValueSource target_z;

    InGameValueSource fov_expr;
    InGameValueSource yaw_off_expr;
    InGameValueSource pitch_off_expr;
    InGameValueSource pitch_mul_expr;
    InGameValueSource dir_mul_expr;
    InGameValueSource target_voff_expr;
    InGameValueSource height_scale_expr;
    InGameValueSource hproj_mul_expr;
    InGameValueSource vproj_mul_expr;
    InGameValueSource scr_x_expr;
    InGameValueSource scr_y_expr;

    uint32_t custom_color_count;
    uint8_t entity_label_enabled;
    uint8_t entity_label_value_type;
    uint8_t _pad0[2];
    int64_t entity_label_offset;
    char entity_label_format[48];
    uint8_t custom_colors[16][4];
    char marker_text[48];
};

struct InGameDrawCmd {
    uint8_t kind;      // 0=Line, 1=Rect, 2=Circle, 3=Text
    uint8_t filled;
    uint8_t thickness;
    uint8_t _pad;
    uint8_t color[4];  // RGBA
    float x1;
    float y1;
    float x2;
    float y2;
    float r;
    float font_size;
    char text[MAX_INGAME_TEXT];
};

struct InGameEspShared {
    uint32_t magic;
    uint32_t version;
    uint32_t active;
    uint32_t unload;
    uint32_t seq;
    uint32_t hook_status;
    uint32_t hook_pid;
    uint32_t last_error;
    uint64_t present_frames;
    uint64_t heartbeat_ms;
    uint32_t preset_count;
    uint32_t shape_count;
    int32_t origin_x;
    int32_t origin_y;
    InGamePresetSpec presets[MAX_INGAME_PRESETS];
    InGameDrawCmd shapes[MAX_INGAME_SHAPES];
};
#pragma pack(pop)

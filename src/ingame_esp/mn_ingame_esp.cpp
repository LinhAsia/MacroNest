#ifndef WIN32_LEAN_AND_MEAN
#define WIN32_LEAN_AND_MEAN
#endif
#ifndef NOMINMAX
#define NOMINMAX
#endif
#include <windows.h>
#include <d3d11.h>
#include <dxgi1_2.h>
#include <d3d9.h>
#include <math.h>
#include <stdio.h>
#include <string.h>
#include <vector>
#include <atomic>

#include "ingame_esp_abi.h"
#include "shader_and_font.h"

#pragma comment(lib, "d3d11.lib")
#pragma comment(lib, "dxgi.lib")
#pragma comment(lib, "d3d9.lib")
#pragma comment(lib, "user32.lib")
#pragma comment(lib, "gdi32.lib")

namespace {

static const float kPi = 3.14159265358979323846f;
static const int kTexW = 512;
static const int kTexH = 256;
static const int kAtlasCols = 16;
static const int kCellW = 32;
static const int kCellH = 36;
static const int kCellPad = 3;
static const float kBaseFontPx = 24.0f;
static const float kWhiteU = (15.0f * (float)kCellW + (float)kCellW * 0.5f) / (float)kTexW;
static const float kWhiteV = (5.0f * (float)kCellH + (float)kCellH * 0.5f) / (float)kTexH;

struct GlyphMetric {
    float u0, v0, u1, v1;
    float drawW, drawH;
    float bearingX;
    float advance;
};
static GlyphMetric g_glyphs[96] = {};
static float g_lineHeight = 28.0f;

struct Vertex2D {
    float x, y;
    float u, v;
    uint32_t col;
};

static HMODULE g_hModule = nullptr;
static HANDLE g_workerThread = nullptr;
static HANDLE g_hMap = nullptr;
static volatile InGameEspShared* g_shared = nullptr;
static InGameEspShared g_localSnapshot = {};
static std::atomic<bool> g_stopRequested{false};
static std::atomic<int> g_activeCalls{0};

// Patched VTable slots for clean unhook
struct PatchedSlot {
    void** slot;
    void* orig;
};
static std::vector<PatchedSlot> g_patchedSlots;

// Original function typedefs
typedef HRESULT(__stdcall* PFN_Present)(IDXGISwapChain*, UINT, UINT);
typedef HRESULT(__stdcall* PFN_Present1)(IDXGISwapChain1*, UINT, UINT, const DXGI_PRESENT_PARAMETERS*);
typedef HRESULT(__stdcall* PFN_ResizeBuffers)(IDXGISwapChain*, UINT, UINT, UINT, DXGI_FORMAT, UINT);

typedef HRESULT(__stdcall* PFN_D3D9Reset)(IDirect3DDevice9*, D3DPRESENT_PARAMETERS*);
typedef HRESULT(__stdcall* PFN_D3D9Present)(IDirect3DDevice9*, const RECT*, const RECT*, HWND, const RGNDATA*);
typedef HRESULT(__stdcall* PFN_D3D9EndScene)(IDirect3DDevice9*);

static PFN_Present g_origPresent = nullptr;
static PFN_Present1 g_origPresent1 = nullptr;
static PFN_ResizeBuffers g_origResizeBuffers = nullptr;
static PFN_D3D9Reset g_origD3D9Reset = nullptr;
static PFN_D3D9Present g_origD3D9Present = nullptr;
static PFN_D3D9EndScene g_origD3D9EndScene = nullptr;

// Reusable scratch vertex buffer (used inside Present under single-call guard)
static std::vector<Vertex2D> g_verts;

static bool PatchVTableSlot(void** vtable, int index, void* hookFn, void** outOrig) {
    if (!vtable || !hookFn) return false;
    void* cur = vtable[index];
    if (!cur || cur == hookFn) return false;
    for (const auto& p : g_patchedSlots) {
        if (p.slot == &vtable[index]) return true;
    }
    DWORD oldProt = 0;
    if (!VirtualProtect(&vtable[index], sizeof(void*), PAGE_READWRITE, &oldProt)) {
        return false;
    }
    *outOrig = cur;
    vtable[index] = hookFn;
    DWORD dummy = 0;
    VirtualProtect(&vtable[index], sizeof(void*), oldProt, &dummy);
    g_patchedSlots.push_back({&vtable[index], cur});
    return true;
}

static void RestoreAllVTableSlots() {
    for (auto it = g_patchedSlots.rbegin(); it != g_patchedSlots.rend(); ++it) {
        DWORD oldProt = 0;
        if (VirtualProtect(it->slot, sizeof(void*), PAGE_READWRITE, &oldProt)) {
            *(it->slot) = it->orig;
            DWORD dummy = 0;
            VirtualProtect(it->slot, sizeof(void*), oldProt, &dummy);
        }
    }
    g_patchedSlots.clear();
}

// ============================================================
// SEH-guarded local memory reader (zero crashes on bad pointers)
// ============================================================
static inline bool IsValidUserPtr(uint64_t addr) {
    return addr >= 0x10000ULL && addr <= 0x00007FFFFFFFFFFFULL;
}

static bool SafeReadBytes(uint64_t addr, void* out, size_t len) {
    if (!IsValidUserPtr(addr) || !IsValidUserPtr(addr + len - 1)) return false;
    __try {
        memcpy(out, (const void*)(uintptr_t)addr, len);
        return true;
    } __except (EXCEPTION_EXECUTE_HANDLER) {
        return false;
    }
}

static bool SafeReadPtr(uint64_t addr, uint64_t* out) {
    return SafeReadBytes(addr, out, sizeof(uint64_t));
}

static bool SafeReadValueAsFloat(uint64_t addr, uint8_t valueType, float* out) {
    switch (valueType) {
    case 0: {
        int8_t v = 0;
        if (!SafeReadBytes(addr, &v, 1)) return false;
        *out = (float)v;
        return true;
    }
    case 1: {
        int16_t v = 0;
        if (!SafeReadBytes(addr, &v, 2)) return false;
        *out = (float)v;
        return true;
    }
    case 2: {
        int32_t v = 0;
        if (!SafeReadBytes(addr, &v, 4)) return false;
        *out = (float)v;
        return true;
    }
    case 3: {
        float v = 0.0f;
        if (!SafeReadBytes(addr, &v, 4)) return false;
        *out = v;
        return isfinite(v) != 0;
    }
    case 4: {
        int64_t v = 0;
        if (!SafeReadBytes(addr, &v, 8)) return false;
        *out = (float)v;
        return true;
    }
    case 5: {
        double v = 0.0;
        if (!SafeReadBytes(addr, &v, 8)) return false;
        *out = (float)v;
        return isfinite(*out) != 0;
    }
    default:
        return false;
    }
}

static bool EvalChainAddress(const InGameValueSource& src, int64_t extraStrideDelta, int8_t varyingIdx, uint64_t* outAddr) {
    if (src.kind != 2) return false;
    uint64_t addr = src.base_addr;
    if (!IsValidUserPtr(addr)) return false;
    if (src.deref_first) {
        if (!SafeReadPtr(addr, &addr) || !IsValidUserPtr(addr)) return false;
    }
    const uint8_t cnt = src.offset_count <= MAX_CHAIN_OFFSETS ? src.offset_count : (uint8_t)MAX_CHAIN_OFFSETS;
    if (cnt == 0) {
        if (varyingIdx < 0) addr = (uint64_t)((int64_t)addr + extraStrideDelta);
        *outAddr = addr;
        return IsValidUserPtr(addr);
    }
    for (uint8_t i = 0; i + 1 < cnt; ++i) {
        int64_t off = src.offsets[i];
        if ((int8_t)i == varyingIdx) off += extraStrideDelta;
        uint64_t nextPtrAddr = (uint64_t)((int64_t)addr + off);
        if (!SafeReadPtr(nextPtrAddr, &addr) || !IsValidUserPtr(addr)) return false;
    }
    int64_t lastOff = src.offsets[cnt - 1];
    if ((int8_t)(cnt - 1) == varyingIdx) lastOff += extraStrideDelta;
    addr = (uint64_t)((int64_t)addr + lastOff);
    *outAddr = addr;
    return IsValidUserPtr(addr);
}

static bool EvalValue(const InGameValueSource& src, float* out) {
    if (src.kind == 1) {
        *out = src.static_val;
        return isfinite(*out) != 0;
    }
    if (src.kind == 2) {
        uint64_t addr = 0;
        if (!EvalChainAddress(src, 0, -1, &addr)) return false;
        return SafeReadValueAsFloat(addr, src.value_type, out);
    }
    return false;
}

static inline void EvalOptionalOverride(const InGameValueSource& src, float* dst) {
    if (src.kind == 0) return;
    float v = 0.0f;
    if (EvalValue(src, &v) && isfinite(v)) *dst = v;
}

// ============================================================
// ESP 3D->2D Projection (1:1 parity with esp_model.rs)
// ============================================================
struct ResolvedOptics {
    float fov;
    float yawOffsetDeg;
    float pitchOffsetDeg;
    float pitchMult;
    float dirMult;
    float targetVertOffset;
    float heightScale;
    float hProjMult;
    float vProjMult;
    float screenOffX;
    float screenOffY;
};

static bool ProjectPointView(
    const InGamePresetSpec& p,
    const ResolvedOptics& opt,
    const float target[3],
    const float camera[3],
    float yaw,
    float pitch,
    float aspect,
    float& outRight,
    float& outUp,
    float& outDepth,
    float& outTanX,
    float& outTanY,
    float& outDist
) {
    float dx = target[0] - camera[0];
    float dy = target[1] - camera[1];
    float dz = target[2] - camera[2];
    float hMult = (isfinite(opt.heightScale) && opt.heightScale != 0.0f) ? opt.heightScale : 1.0f;
    float fa = dx;
    float fb = dy;
    float vert = (dz + opt.targetVertOffset) * hMult;
    if (p.orientation_source == 0) {
        if (p.swap_dir_pair) { float tmp = fa; fa = fb; fb = tmp; }
        if (p.inv_dir_a) fa = -fa;
        if (p.inv_dir_b) fb = -fb;
    }
    if (p.inv_vert) vert = -vert;
    float dist = hypotf(hypotf(fa, fb), vert);
    if (dist <= 1e-6f) return false;

    float yawRad = (p.yaw_unit == 0) ? (yaw * (kPi / 180.0f)) : yaw;
    yawRad *= (isfinite(p.yaw_multiplier) && p.yaw_multiplier != 0.0f) ? p.yaw_multiplier : 1.0f;
    float pitchRad = pitch;
    float pScale = isfinite(opt.pitchMult) ? opt.pitchMult : 1.0f;
    if (p.pitch_input == 1) {
        float c = pitchRad * pScale;
        if (c < -1.0f) c = -1.0f;
        if (c > 1.0f) c = 1.0f;
        pitchRad = asinf(c);
    } else if (p.pitch_input == 2) {
        pitchRad = atanf(pitchRad * pScale);
    } else {
        float base = (p.pitch_unit == 0) ? (pitchRad * (kPi / 180.0f)) : pitchRad;
        pitchRad = base * pScale;
    }

    if (p.inv_cam_yaw) yawRad = -yawRad;
    if (p.inv_cam_pitch) pitchRad = -pitchRad;
    yawRad += opt.yawOffsetDeg * (kPi / 180.0f);
    pitchRad += opt.pitchOffsetDeg * (kPi / 180.0f);

    float sy = sinf(yawRad), cy = cosf(yawRad);
    float cf = fa * cy + fb * sy;
    float cr = -fa * sy + fb * cy;
    float sp = sinf(pitchRad), cp = cosf(pitchRad);
    float cd = cf * cp + vert * sp;
    float cu = vert * cp - cf * sp;
    if (p.inv_yaw) cr = -cr;
    if (p.inv_pitch) cu = -cu;

    float halfFovX = 0.0f, halfFovY = 0.0f;
    float asp = aspect > 0.01f ? aspect : 0.01f;
    if (p.fov_mode == 1) { // VerticalDeg
        float f = opt.fov < 1.0f ? 1.0f : (opt.fov > 179.0f ? 179.0f : opt.fov);
        halfFovY = f * (kPi / 180.0f) * 0.5f;
        if (halfFovY < 0.001f) halfFovY = 0.001f;
        halfFovX = atanf(tanf(halfFovY) * asp);
    } else if (p.fov_mode == 2) { // VerticalRad
        float f = opt.fov < 0.01f ? 0.01f : (opt.fov > 3.12f ? 3.12f : opt.fov);
        halfFovY = f * 0.5f;
        if (halfFovY < 0.001f) halfFovY = 0.001f;
        halfFovX = atanf(tanf(halfFovY) * asp);
    } else { // HorizontalDeg
        float f = opt.fov < 1.0f ? 1.0f : (opt.fov > 179.0f ? 179.0f : opt.fov);
        halfFovX = f * (kPi / 180.0f) * 0.5f;
        if (halfFovX < 0.001f) halfFovX = 0.001f;
        halfFovY = atanf(tanf(halfFovX) / asp);
    }

    outRight = cr;
    outUp = cu;
    outDepth = cd;
    outTanX = tanf(halfFovX);
    outTanY = tanf(halfFovY);
    outDist = dist;
    return isfinite(cr) && isfinite(cu) && isfinite(cd) && isfinite(dist);
}

static bool ProjectPoint(
    const InGamePresetSpec& p,
    const ResolvedOptics& opt,
    const float target[3],
    const float camera[3],
    float yaw,
    float pitch,
    float aspect,
    float& outNx,
    float& outNy,
    float& outDist,
    bool& outInFront,
    bool& outOnScreen
) {
    float cr = 0.0f, cu = 0.0f, cd = 0.0f, tanX = 1.0f, tanY = 1.0f, dist = 0.0f;
    if (!ProjectPointView(p, opt, target, camera, yaw, pitch, aspect, cr, cu, cd, tanX, tanY, dist)) {
        return false;
    }
    float hm = (isfinite(opt.hProjMult) && opt.hProjMult >= 0.0f) ? opt.hProjMult : 1.0f;
    float vm = (isfinite(opt.vProjMult) && opt.vProjMult >= 0.0f) ? opt.vProjMult : 1.0f;
    float tx = cr / (cd * tanX) * hm;
    float ty = cu / (cd * tanY) * vm;
    if (!isfinite(tx) || !isfinite(ty)) return false;

    outNx = tx;
    outNy = ty;
    outDist = dist;
    outInFront = cd > 1e-6f;
    outOnScreen = outInFront && fabsf(tx) < 1.0f && fabsf(ty) < 1.0f;
    return true;
}

static inline void MulRowMajorMat4(const float pt[3], const float m[16], float outClip[4]) {
    outClip[0] = pt[0] * m[0] + pt[1] * m[4] + pt[2] * m[8] + m[12];
    outClip[1] = pt[0] * m[1] + pt[1] * m[5] + pt[2] * m[9] + m[13];
    outClip[2] = pt[0] * m[2] + pt[1] * m[6] + pt[2] * m[10] + m[14];
    outClip[3] = pt[0] * m[3] + pt[1] * m[7] + pt[2] * m[11] + m[15];
}

static bool ProjectMatrixPoint(
    const InGamePresetSpec& p,
    const ResolvedOptics& opt,
    const float target[3],
    const float camera[3],
    bool hasCam,
    const float vpMat[16],
    float& outNx,
    float& outNy,
    float& outDist,
    bool& outInFront,
    bool& outOnScreen
) {
    float vSign = p.inv_vert ? -1.0f : 1.0f;
    float adj[3] = {target[0], target[1] + opt.targetVertOffset * vSign, target[2]};
    float clip[4] = {};
    MulRowMajorMat4(adj, vpMat, clip);
    float dist = hasCam ? hypotf(hypotf(adj[0] - camera[0], adj[1] - camera[1]), adj[2] - camera[2]) : 0.0f;
    float wSafe = fabsf(clip[3]) < 1e-4f ? (clip[3] < 0.0f ? -1e-4f : 1e-4f) : clip[3];
    float hm = (isfinite(opt.hProjMult) && opt.hProjMult >= 0.0f) ? opt.hProjMult : 1.0f;
    float vm = (isfinite(opt.vProjMult) && opt.vProjMult >= 0.0f) ? opt.vProjMult : 1.0f;
    float tx = (clip[0] / wSafe) * hm;
    float ty = (clip[1] / wSafe) * vm;
    if (!isfinite(tx) || !isfinite(ty) || !isfinite(dist)) return false;
    outNx = tx;
    outNy = ty;
    outDist = dist;
    outInFront = clip[3] > 0.05f;
    outOnScreen = outInFront && fabsf(tx) < 1.0f && fabsf(ty) < 1.0f;
    return true;
}

// ============================================================
// Batch 2D Geometry Builders
// ============================================================
static inline uint32_t PackColor(const uint8_t rgba[4], bool bgra) {
    if (bgra) {
        return ((uint32_t)rgba[2]) | ((uint32_t)rgba[1] << 8) | ((uint32_t)rgba[0] << 16) | ((uint32_t)rgba[3] << 24);
    }
    return ((uint32_t)rgba[0]) | ((uint32_t)rgba[1] << 8) | ((uint32_t)rgba[2] << 16) | ((uint32_t)rgba[3] << 24);
}

static void PushQuad(float x0, float y0, float x1, float y1, float x2, float y2, float x3, float y3, float u0, float v0, float u1, float v1, uint32_t col, float invW, float invH, bool ndc) {
    auto tx = [&](float px) { return ndc ? (px * 2.0f * invW - 1.0f) : (px - 0.5f); };
    auto ty = [&](float py) { return ndc ? (1.0f - py * 2.0f * invH) : (py - 0.5f); };
    Vertex2D v[6] = {
        {tx(x0), ty(y0), u0, v0, col},
        {tx(x1), ty(y1), u1, v0, col},
        {tx(x2), ty(y2), u1, v1, col},
        {tx(x0), ty(y0), u0, v0, col},
        {tx(x2), ty(y2), u1, v1, col},
        {tx(x3), ty(y3), u0, v1, col},
    };
    g_verts.insert(g_verts.end(), v, v + 6);
}

static void PushLine(float x1, float y1, float x2, float y2, float thickness, uint32_t col, float invW, float invH, bool ndc) {
    float dx = x2 - x1;
    float dy = y2 - y1;
    float len = hypotf(dx, dy);
    if (len < 0.001f) return;
    float hw = (thickness < 1.0f ? 1.0f : thickness) * 0.5f;
    float nx = -dy / len * hw;
    float ny = dx / len * hw;
    PushQuad(
        x1 + nx, y1 + ny,
        x2 + nx, y2 + ny,
        x2 - nx, y2 - ny,
        x1 - nx, y1 - ny,
        kWhiteU, kWhiteV, kWhiteU, kWhiteV, col, invW, invH, ndc
    );
}

static void PushRectOutline(float x, float y, float w, float h, float t, uint32_t col, float invW, float invH, bool ndc) {
    if (t < 1.0f) t = 1.0f;
    float x2 = x + w, y2 = y + h;
    // Top, Bottom, Left inner, Right inner
    PushQuad(x, y, x2, y, x2, y + t, x, y + t, kWhiteU, kWhiteV, kWhiteU, kWhiteV, col, invW, invH, ndc);
    PushQuad(x, y2 - t, x2, y2 - t, x2, y2, x, y2, kWhiteU, kWhiteV, kWhiteU, kWhiteV, col, invW, invH, ndc);
    if (y2 - y > 2.0f * t) {
        PushQuad(x, y + t, x + t, y + t, x + t, y2 - t, x, y2 - t, kWhiteU, kWhiteV, kWhiteU, kWhiteV, col, invW, invH, ndc);
        PushQuad(x2 - t, y + t, x2, y + t, x2, y2 - t, x2 - t, y2 - t, kWhiteU, kWhiteV, kWhiteU, kWhiteV, col, invW, invH, ndc);
    }
}

static void PushRectFilled(float x, float y, float w, float h, uint32_t col, float invW, float invH, bool ndc) {
    PushQuad(x, y, x + w, y, x + w, y + h, x, y + h, kWhiteU, kWhiteV, kWhiteU, kWhiteV, col, invW, invH, ndc);
}

static void PushCircle(float cx, float cy, float radius, float t, bool filled, uint32_t col, float invW, float invH, bool ndc) {
    const int segs = 24;
    if (radius < 1.0f) radius = 1.0f;
    if (filled) {
        auto tx = [&](float px) { return ndc ? (px * 2.0f * invW - 1.0f) : (px - 0.5f); };
        auto ty = [&](float py) { return ndc ? (1.0f - py * 2.0f * invH) : (py - 0.5f); };
        for (int i = 0; i < segs; ++i) {
            float a0 = (float)i * (2.0f * kPi / segs);
            float a1 = (float)(i + 1) * (2.0f * kPi / segs);
            Vertex2D tri[3] = {
                {tx(cx), ty(cy), kWhiteU, kWhiteV, col},
                {tx(cx + cosf(a0) * radius), ty(cy + sinf(a0) * radius), kWhiteU, kWhiteV, col},
                {tx(cx + cosf(a1) * radius), ty(cy + sinf(a1) * radius), kWhiteU, kWhiteV, col},
            };
            g_verts.insert(g_verts.end(), tri, tri + 3);
        }
    } else {
        for (int i = 0; i < segs; ++i) {
            float a0 = (float)i * (2.0f * kPi / segs);
            float a1 = (float)(i + 1) * (2.0f * kPi / segs);
            PushLine(cx + cosf(a0) * radius, cy + sinf(a0) * radius, cx + cosf(a1) * radius, cy + sinf(a1) * radius, t, col, invW, invH, ndc);
        }
    }
}

static void PushText(float cx, float cy, float fontSize, const char* text, uint32_t col, uint32_t shadowCol, float invW, float invH, bool ndc) {
    if (!text || !text[0]) return;
    size_t len = strlen(text);
    float scale = (fontSize > 4.0f ? fontSize : 15.0f) / kBaseFontPx;
    float totalW = 0.0f;
    for (size_t i = 0; i < len; ++i) {
        unsigned char ch = (unsigned char)text[i];
        if (ch < 32 || ch > 126) ch = ' ';
        totalW += g_glyphs[ch - 32].advance * scale;
    }
    float gh = g_lineHeight * scale;
    float startX = floorf(cx - totalW * 0.5f + 0.5f);
    float startY = floorf(cy - gh * 0.5f + 0.5f);

    auto emitPass = [&](float ox, float oy, uint32_t c) {
        float penX = startX + ox;
        float py = startY + oy;
        for (size_t i = 0; i < len; ++i) {
            unsigned char ch = (unsigned char)text[i];
            if (ch < 32 || ch > 126) continue;
            const GlyphMetric& gm = g_glyphs[ch - 32];
            if (ch > 32 && gm.drawW > 0.0f && gm.drawH > 0.0f) {
                float px = penX + gm.bearingX * scale;
                float pw = gm.drawW * scale;
                float ph = gm.drawH * scale;
                PushQuad(px, py, px + pw, py, px + pw, py + ph, px, py + ph, gm.u0, gm.v0, gm.u1, gm.v1, c, invW, invH, ndc);
            }
            penX += gm.advance * scale;
        }
    };
    emitPass(-1.0f, 0.0f, shadowCol);
    emitPass(1.0f, 0.0f, shadowCol);
    emitPass(0.0f, -1.0f, shadowCol);
    emitPass(0.0f, 1.0f, shadowCol);
    emitPass(1.0f, 1.5f, shadowCol);
    emitPass(0.0f, 0.0f, col);
}

static void BuildFontAtlasRGBA(std::vector<uint8_t>& outRgba) {
    outRgba.assign((size_t)kTexW * kTexH * 4, 0);

    bool gdiOk = false;
    HDC hdc = CreateCompatibleDC(nullptr);
    if (hdc) {
        BITMAPINFO bmi = {};
        bmi.bmiHeader.biSize = sizeof(BITMAPINFOHEADER);
        bmi.bmiHeader.biWidth = kTexW;
        bmi.bmiHeader.biHeight = -kTexH;
        bmi.bmiHeader.biPlanes = 1;
        bmi.bmiHeader.biBitCount = 32;
        bmi.bmiHeader.biCompression = BI_RGB;
        void* dibBits = nullptr;
        HBITMAP dib = CreateDIBSection(hdc, &bmi, DIB_RGB_COLORS, &dibBits, nullptr, 0);
        if (dib && dibBits) {
            HGDIOBJ oldBmp = SelectObject(hdc, dib);
            memset(dibBits, 0, (size_t)kTexW * kTexH * 4);
            HFONT font = CreateFontW(
                -(int)kBaseFontPx, 0, 0, 0, FW_SEMIBOLD, FALSE, FALSE, FALSE,
                ANSI_CHARSET, OUT_TT_PRECIS, CLIP_DEFAULT_PRECIS, ANTIALIASED_QUALITY,
                DEFAULT_PITCH | FF_SWISS, L"Segoe UI"
            );
            if (!font) {
                font = CreateFontW(
                    -(int)kBaseFontPx, 0, 0, 0, FW_BOLD, FALSE, FALSE, FALSE,
                    ANSI_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, ANTIALIASED_QUALITY,
                    DEFAULT_PITCH | FF_SWISS, L"Arial"
                );
            }
            if (font) {
                HGDIOBJ oldFont = SelectObject(hdc, font);
                SetBkMode(hdc, TRANSPARENT);
                SetTextColor(hdc, RGB(255, 255, 255));
                TEXTMETRICW tm = {};
                if (GetTextMetricsW(hdc, &tm) && tm.tmHeight > 4) {
                    int maxH = kCellH - 2 * kCellPad;
                    g_lineHeight = (float)(tm.tmHeight <= maxH ? tm.tmHeight : maxH);
                } else {
                    g_lineHeight = (float)(kCellH - 2 * kCellPad);
                }

                for (int g = 0; g < 95; ++g) {
                    int col = g % kAtlasCols;
                    int row = g / kAtlasCols;
                    int cellX = col * kCellW;
                    int cellY = row * kCellH;
                    wchar_t wch = (wchar_t)(32 + g);
                    SIZE ext = {12, (LONG)g_lineHeight};
                    GetTextExtentPoint32W(hdc, &wch, 1, &ext);
                    ABC abc = {0, (UINT)ext.cx, 0};
                    GetCharABCWidthsW(hdc, (UINT)wch, (UINT)wch, &abc);
                    int glyphBoxW = (int)abc.abcB + 2;
                    if (glyphBoxW < 2) glyphBoxW = ext.cx + 2;
                    if (glyphBoxW > kCellW - 2 * kCellPad) glyphBoxW = kCellW - 2 * kCellPad;
                    int glyphBoxH = (int)g_lineHeight;
                    if (glyphBoxH > kCellH - 2 * kCellPad) glyphBoxH = kCellH - 2 * kCellPad;

                    int drawX = cellX + kCellPad - abc.abcA;
                    int drawY = cellY + kCellPad;
                    RECT clipRc = {cellX + 1, cellY + 1, cellX + kCellW - 1, cellY + kCellH - 1};
                    ExtTextOutW(hdc, drawX, drawY, ETO_CLIPPED, &clipRc, &wch, 1, nullptr);

                    int adv = abc.abcA + (int)abc.abcB + abc.abcC;
                    if (adv <= 0) adv = ext.cx > 0 ? ext.cx : 8;
                    int uStart = cellX + kCellPad;
                    int vStart = cellY + kCellPad;
                    g_glyphs[g].u0 = (float)uStart / (float)kTexW;
                    g_glyphs[g].v0 = (float)vStart / (float)kTexH;
                    g_glyphs[g].u1 = (float)(uStart + glyphBoxW) / (float)kTexW;
                    g_glyphs[g].v1 = (float)(vStart + glyphBoxH) / (float)kTexH;
                    g_glyphs[g].drawW = (float)glyphBoxW;
                    g_glyphs[g].drawH = (float)glyphBoxH;
                    g_glyphs[g].bearingX = (float)abc.abcA;
                    g_glyphs[g].advance = (float)adv;
                }
                GdiFlush();

                const uint8_t* src = (const uint8_t*)dibBits;
                for (int y = 0; y < kTexH; ++y) {
                    for (int x = 0; x < kTexW; ++x) {
                        size_t off = ((size_t)y * kTexW + x) * 4;
                        uint8_t b = src[off + 0];
                        uint8_t g = src[off + 1];
                        uint8_t r = src[off + 2];
                        uint8_t lum = r > g ? (r > b ? r : b) : (g > b ? g : b);
                        if (lum > 0) {
                            float cov = powf((float)lum / 255.0f, 0.78f);
                            uint8_t a = (uint8_t)(cov * 255.0f + 0.5f);
                            outRgba[off + 0] = 255;
                            outRgba[off + 1] = 255;
                            outRgba[off + 2] = 255;
                            outRgba[off + 3] = a;
                        }
                    }
                }
                SelectObject(hdc, oldFont);
                DeleteObject(font);
                gdiOk = true;
            }
            SelectObject(hdc, oldBmp);
            DeleteObject(dib);
        }
        DeleteDC(hdc);
    }

    if (!gdiOk) {
        g_lineHeight = 28.0f;
        for (int g = 0; g < 95; ++g) {
            int col = g % kAtlasCols;
            int row = g / kAtlasCols;
            int cellX = col * kCellW + kCellPad;
            int cellY = row * kCellH + kCellPad;
            for (int y = 0; y < 14; ++y) {
                uint8_t bits = kFont8x14[g][y];
                for (int x = 0; x < 8; ++x) {
                    if ((bits >> (7 - x)) & 1) {
                        for (int sy = 0; sy < 2; ++sy) {
                            for (int sx = 0; sx < 2; ++sx) {
                                size_t off = ((size_t)(cellY + y * 2 + sy) * kTexW + (cellX + x * 2 + sx)) * 4;
                                outRgba[off + 0] = 255;
                                outRgba[off + 1] = 255;
                                outRgba[off + 2] = 255;
                                outRgba[off + 3] = 255;
                            }
                        }
                    }
                }
            }
            g_glyphs[g].u0 = (float)cellX / (float)kTexW;
            g_glyphs[g].v0 = (float)cellY / (float)kTexH;
            g_glyphs[g].u1 = (float)(cellX + 16) / (float)kTexW;
            g_glyphs[g].v1 = (float)(cellY + 28) / (float)kTexH;
            g_glyphs[g].drawW = 16.0f;
            g_glyphs[g].drawH = 28.0f;
            g_glyphs[g].bearingX = 0.0f;
            g_glyphs[g].advance = 16.0f;
        }
    }

    // Slot 95 (col 15, row 5) = solid white cell for lines, boxes, and circles
    int wx0 = 15 * kCellW;
    int wy0 = 5 * kCellH;
    for (int y = 0; y < kCellH; ++y) {
        for (int x = 0; x < kCellW; ++x) {
            size_t off = ((size_t)(wy0 + y) * kTexW + (wx0 + x)) * 4;
            outRgba[off + 0] = 255;
            outRgba[off + 1] = 255;
            outRgba[off + 2] = 255;
            outRgba[off + 3] = 255;
        }
    }
}

static void FormatEntityNumber(float v, uint8_t valueType, const char* spec, char* out, size_t outCap) {
    if (strcmp(spec, "{val:.0}") == 0) {
        _snprintf_s(out, outCap, _TRUNCATE, "%.0f", v);
    } else if (strcmp(spec, "{val:.1}") == 0) {
        _snprintf_s(out, outCap, _TRUNCATE, "%.1f", v);
    } else if (strcmp(spec, "{val:.2}") == 0) {
        _snprintf_s(out, outCap, _TRUNCATE, "%.2f", v);
    } else {
        bool isInt = (valueType == 0 || valueType == 1 || valueType == 2 || valueType == 4);
        if (isInt || fabsf(v - roundf(v)) < 1e-4f) {
            _snprintf_s(out, outCap, _TRUNCATE, "%.0f", roundf(v));
        } else {
            _snprintf_s(out, outCap, _TRUNCATE, "%.2f", v);
            size_t len = strlen(out);
            while (len > 0 && out[len - 1] == '0') out[--len] = '\0';
            if (len > 0 && out[len - 1] == '.') out[--len] = '\0';
        }
    }
}

static void FormatEntityLabel(
    const InGamePresetSpec& p,
    uint64_t entAddr,
    uint32_t entityIdx,
    char* out,
    size_t outCap
) {
    out[0] = '\0';
    char fmt[48];
    memcpy(fmt, p.entity_label_format, sizeof(fmt));
    fmt[sizeof(fmt) - 1] = '\0';
    const char* src = fmt;
    while (*src == ' ' || *src == '\t') ++src;
    if (!src[0]) src = "{val}";

    char valBuf[32] = "";
    bool hasVal = false;
    bool valLoaded = false;

    size_t pos = 0;
    for (size_t i = 0; src[i] != '\0' && pos + 1 < outCap; ) {
        if (strncmp(&src[i], "{idx}", 5) == 0) {
            int n = _snprintf_s(out + pos, outCap - pos, _TRUNCATE, "%u", entityIdx + 1);
            if (n > 0) pos += (size_t)n;
            i += 5;
        } else if (strncmp(&src[i], "{str}", 5) == 0) {
            char strBuf[32] = "";
            if (IsValidUserPtr(entAddr)) {
                uint64_t sAddr = (uint64_t)((int64_t)entAddr + p.entity_label_offset);
                if (SafeReadBytes(sAddr, strBuf, sizeof(strBuf) - 1)) {
                    strBuf[sizeof(strBuf) - 1] = '\0';
                    size_t sl = 0;
                    while (sl < sizeof(strBuf) - 1 && (unsigned char)strBuf[sl] >= 32 && (unsigned char)strBuf[sl] <= 126) {
                        ++sl;
                    }
                    strBuf[sl] = '\0';
                } else {
                    strBuf[0] = '\0';
                }
            }
            if (!strBuf[0]) {
                out[0] = '\0';
                return;
            }
            int n = _snprintf_s(out + pos, outCap - pos, _TRUNCATE, "%s", strBuf);
            if (n > 0) pos += (size_t)n;
            i += 5;
        } else if (strncmp(&src[i], "{val", 4) == 0 && (src[i + 4] == '}' || strncmp(&src[i + 4], ":.0}", 4) == 0 || strncmp(&src[i + 4], ":.1}", 4) == 0 || strncmp(&src[i + 4], ":.2}", 4) == 0)) {
            char tag[12] = "{val}";
            size_t skip = 5;
            if (src[i + 4] != '}') {
                memcpy(tag, &src[i], 8);
                tag[8] = '\0';
                skip = 8;
            }
            if (!valLoaded) {
                valLoaded = true;
                float fv = 0.0f;
                if (IsValidUserPtr(entAddr)) {
                    uint64_t vAddr = (uint64_t)((int64_t)entAddr + p.entity_label_offset);
                    if (SafeReadValueAsFloat(vAddr, p.entity_label_value_type, &fv)) {
                        hasVal = true;
                        FormatEntityNumber(fv, p.entity_label_value_type, tag, valBuf, sizeof(valBuf));
                    }
                }
            } else if (hasVal) {
                float fv = 0.0f;
                uint64_t vAddr = (uint64_t)((int64_t)entAddr + p.entity_label_offset);
                if (SafeReadValueAsFloat(vAddr, p.entity_label_value_type, &fv)) {
                    FormatEntityNumber(fv, p.entity_label_value_type, tag, valBuf, sizeof(valBuf));
                }
            }
            if (hasVal) {
                int n = _snprintf_s(out + pos, outCap - pos, _TRUNCATE, "%s", valBuf);
                if (n > 0) pos += (size_t)n;
            }
            i += skip;
        } else {
            out[pos++] = src[i++];
        }
    }
    if (pos < outCap) out[pos] = '\0';
}

// ============================================================
// Populate g_verts from Local Snapshot (Native Presets + Shapes)
// ============================================================
static float ComputeMarkerScale(const InGamePresetSpec& p, float dist) {
    if (!p.scale_with_distance) {
        float s = 1.0f + p.marker_size_offset_percent * 0.01f;
        return s < 0.25f ? 0.25f : (s > 3.0f ? 3.0f : s);
    }
    float refDist = p.distance_reference > 1.0f ? p.distance_reference : 1.0f;
    float d = dist > 1.0f ? dist : 1.0f;
    float strength = (p.distance_scale_strength_percent < 0.0f ? 0.0f : (p.distance_scale_strength_percent > 100.0f ? 100.0f : p.distance_scale_strength_percent)) * 0.01f;
    float raw = 1.0f + ((refDist / d) - 1.0f) * strength;
    if (raw < 0.25f) raw = 0.25f;
    if (raw > 3.0f) raw = 3.0f;
    float mult = 1.0f + p.marker_size_offset_percent * 0.01f;
    if (mult < 0.25f) mult = 0.25f;
    if (mult > 3.0f) mult = 3.0f;
    float s = raw * mult;
    return s < 0.25f ? 0.25f : (s > 3.0f ? 3.0f : s);
}

static void BuildFrameVertices(const InGameEspShared& snap, int vpW, int vpH, int clientOrigX, int clientOrigY, bool bgra, bool ndc) {
    g_verts.clear();
    if (vpW <= 0 || vpH <= 0 || !snap.active) return;

    const float invW = 1.0f / (float)vpW;
    const float invH = 1.0f / (float)vpH;
    const float aspect = (float)vpW / (float)vpH;
    const uint8_t blackRgba[4] = {0, 0, 0, 220};
    const uint32_t shadowCol = PackColor(blackRgba, bgra);

    // 1. Native zero-delay presets (reads game memory right now!)
    const uint32_t pCount = snap.preset_count <= MAX_INGAME_PRESETS ? snap.preset_count : MAX_INGAME_PRESETS;
    for (uint32_t pi = 0; pi < pCount; ++pi) {
        const InGamePresetSpec& p = snap.presets[pi];
        if (!p.enabled) continue;

        ResolvedOptics opt;
        opt.fov = 90.0f;
        opt.yawOffsetDeg = 0.0f;
        opt.pitchOffsetDeg = 0.0f;
        opt.pitchMult = 1.0f;
        opt.dirMult = 1.0f;
        opt.targetVertOffset = 0.0f;
        opt.heightScale = 1.0f;
        opt.hProjMult = 1.0f;
        opt.vProjMult = 1.0f;
        opt.screenOffX = 0.0f;
        opt.screenOffY = 0.0f;

        EvalOptionalOverride(p.fov_expr, &opt.fov);
        EvalOptionalOverride(p.yaw_off_expr, &opt.yawOffsetDeg);
        EvalOptionalOverride(p.pitch_off_expr, &opt.pitchOffsetDeg);
        EvalOptionalOverride(p.pitch_mul_expr, &opt.pitchMult);
        EvalOptionalOverride(p.dir_mul_expr, &opt.dirMult);
        EvalOptionalOverride(p.target_voff_expr, &opt.targetVertOffset);
        EvalOptionalOverride(p.height_scale_expr, &opt.heightScale);
        EvalOptionalOverride(p.hproj_mul_expr, &opt.hProjMult);
        EvalOptionalOverride(p.vproj_mul_expr, &opt.vProjMult);
        EvalOptionalOverride(p.scr_x_expr, &opt.screenOffX);
        EvalOptionalOverride(p.scr_y_expr, &opt.screenOffY);

        float cam[3] = {0.0f, 0.0f, 0.0f};
        bool hasCam = false;
        float yaw = 0.0f, pitch = 0.0f;
        float vpMat[16] = {};
        if (p.orientation_source == 2) {
            uint64_t matAddr = 0;
            if (!EvalChainAddress(p.view_proj_matrix, 0, -1, &matAddr)) continue;
            if (!SafeReadBytes(matAddr, vpMat, sizeof(vpMat))) continue;
            bool matOk = true;
            for (int k = 0; k < 16; ++k) {
                if (!isfinite(vpMat[k])) { matOk = false; break; }
            }
            if (!matOk) continue;
            hasCam = EvalValue(p.cam_x, &cam[0]) && EvalValue(p.cam_y, &cam[1]) && EvalValue(p.cam_z, &cam[2]);
        } else {
            if (!EvalValue(p.cam_x, &cam[0]) || !EvalValue(p.cam_y, &cam[1]) || !EvalValue(p.cam_z, &cam[2])) {
                continue;
            }
            hasCam = true;
            if (p.orientation_source == 0) {
                if (!EvalValue(p.cam_yaw, &yaw) || !EvalValue(p.cam_pitch, &pitch)) continue;
            } else {
                float da = 0.0f, db = 0.0f;
                if (!EvalValue(p.cam_dir_a, &da) || !EvalValue(p.cam_dir_b, &db) || !EvalValue(p.cam_pitch, &pitch)) continue;
                if (p.swap_dir_pair) { float tmp = da; da = db; db = tmp; }
                if (p.inv_dir_a) da = -da;
                if (p.inv_dir_b) db = -db;
                float dm = (isfinite(opt.dirMult) && fabsf(opt.dirMult) > 1e-6f) ? opt.dirMult : 1.0f;
                db *= dm;
                if (fabsf(da) <= 1e-6f && fabsf(db) <= 1e-6f) continue;
                yaw = atan2f(db, da);
                if (p.yaw_unit == 0) yaw *= (180.0f / kPi);
            }
        }

        uint32_t eCount = p.entity_list_enabled ? (p.entity_count <= 512 ? p.entity_count : 512) : 1;
        for (uint32_t ei = 0; ei < eCount; ++ei) {
            float tgt[3] = {};
            uint64_t entAddr = 0;
            if (!p.entity_list_enabled) {
                if (!EvalValue(p.target_x, &tgt[0]) || !EvalValue(p.target_y, &tgt[1]) || !EvalValue(p.target_z, &tgt[2])) continue;
            } else {
                if (!EvalChainAddress(p.entity_root, (int64_t)ei * p.entity_stride, p.stride_varying_idx, &entAddr)) continue;
                if (p.entity_root.value_type == 3 && p.entity_y_off == p.entity_x_off + 4 && p.entity_z_off == p.entity_x_off + 8) {
                    if (!SafeReadBytes((uint64_t)((int64_t)entAddr + p.entity_x_off), tgt, sizeof(tgt)) ||
                        !isfinite(tgt[0]) || !isfinite(tgt[1]) || !isfinite(tgt[2])) {
                        continue;
                    }
                } else {
                    uint64_t xAddr = (uint64_t)((int64_t)entAddr + p.entity_x_off);
                    uint64_t yAddr = (uint64_t)((int64_t)entAddr + p.entity_y_off);
                    uint64_t zAddr = (uint64_t)((int64_t)entAddr + p.entity_z_off);
                    if (!SafeReadValueAsFloat(xAddr, p.entity_root.value_type, &tgt[0]) ||
                        !SafeReadValueAsFloat(yAddr, p.entity_root.value_type, &tgt[1]) ||
                        !SafeReadValueAsFloat(zAddr, p.entity_root.value_type, &tgt[2])) {
                        continue;
                    }
                }
                if (tgt[0] == 0.0f && tgt[1] == 0.0f && tgt[2] == 0.0f) continue;
            }
            if (tgt[0] < -90000.0f) continue;

            if (p.dist_filter_enabled && hasCam) {
                float ddx = tgt[0] - cam[0], ddy = tgt[1] - cam[1], ddz = tgt[2] - cam[2];
                float d3 = hypotf(hypotf(ddx, ddy), ddz);
                if (d3 < p.dist_min || (p.dist_max > 0.0f && d3 > p.dist_max)) continue;
            }

            float nx = 0.0f, ny = 0.0f, dist = 0.0f;
            bool inFront = false, onScreen = false;
            bool projOk = (p.orientation_source == 2)
                ? ProjectMatrixPoint(p, opt, tgt, cam, hasCam, vpMat, nx, ny, dist, inFront, onScreen)
                : ProjectPoint(p, opt, tgt, cam, yaw, pitch, aspect, nx, ny, dist, inFront, onScreen);
            if (!projOk) continue;

            const uint8_t* rgba = (ei < p.custom_color_count && ei < 16) ? p.custom_colors[ei] : p.color;
            if (rgba[3] == 0) rgba = p.color;
            uint32_t col = PackColor(rgba, bgra);
            float thick = p.thickness < 1.0f ? 1.0f : p.thickness;

            auto emitBox3D = [&](bool drawFill, float& ioBottomY, float& ioMinSx, float& ioMinSy, float& ioMaxSx, float& ioMaxSy) -> bool {
                float hx = (fabsf(p.world_box_width) > 0.05f ? fabsf(p.world_box_width) : 1.0f) * 0.5f;
                float hd = (fabsf(p.world_box_depth) > 0.05f ? fabsf(p.world_box_depth) : 1.0f) * 0.5f;
                float hh = (fabsf(p.world_box_height) > 0.05f ? fabsf(p.world_box_height) : 1.2f) * 0.5f;
                float cPts[8][3] = {};
                if (p.orientation_source == 2) {
                    float vSign = p.inv_vert ? -1.0f : 1.0f;
                    float cy = tgt[1] + opt.targetVertOffset * vSign;
                    for (int ci = 0; ci < 8; ++ci) {
                        float corner[3] = {
                            tgt[0] + ((ci & 1) ? hx : -hx),
                            cy + ((ci & 4) ? hh : -hh),
                            tgt[2] + ((ci & 2) ? hd : -hd)
                        };
                        float clip[4] = {};
                        MulRowMajorMat4(corner, vpMat, clip);
                        cPts[ci][0] = clip[0];
                        cPts[ci][1] = clip[1];
                        cPts[ci][2] = clip[3];
                    }
                } else {
                    float tanX = 1.0f, tanY = 1.0f, dummyD = 0.0f;
                    for (int ci = 0; ci < 8; ++ci) {
                        float corner[3] = {
                            tgt[0] + ((ci & 1) ? hx : -hx),
                            tgt[1] + ((ci & 2) ? hd : -hd),
                            tgt[2] + ((ci & 4) ? hh : -hh)
                        };
                        float cr = 0.0f, cu = 0.0f, cd = 0.0f;
                        if (!ProjectPointView(p, opt, corner, cam, yaw, pitch, aspect, cr, cu, cd, tanX, tanY, dummyD)) {
                            return false;
                        }
                        cPts[ci][0] = cr / tanX;
                        cPts[ci][1] = cu / tanY;
                        cPts[ci][2] = cd;
                    }
                }
                float hm = (isfinite(opt.hProjMult) && opt.hProjMult >= 0.0f) ? opt.hProjMult : 1.0f;
                float vm = (isfinite(opt.vProjMult) && opt.vProjMult >= 0.0f) ? opt.vProjMult : 1.0f;
                const float nearD = 0.05f;
                auto projClipPt = [&](float cx, float cy, float cw, float& ox, float& oy) {
                    ox = ((cx / cw) * hm + 1.0f) * 0.5f * (float)vpW + opt.screenOffX + p.marker_offset_x;
                    oy = (1.0f - (cy / cw) * vm) * 0.5f * (float)vpH + opt.screenOffY + p.marker_offset_y;
                };
                if (drawFill && p.filled) {
                    static const int kFaces[6][4] = {{0,1,3,2},{4,5,7,6},{0,1,5,4},{2,3,7,6},{0,2,6,4},{1,3,7,5}};
                    uint8_t fillRgba[4] = {rgba[0], rgba[1], rgba[2], (uint8_t)((rgba[3] / 5) < 24 ? 24 : (rgba[3] / 5))};
                    uint32_t fillCol = PackColor(fillRgba, bgra);
                    for (int f = 0; f < 6; ++f) {
                        const int* q = kFaces[f];
                        if (cPts[q[0]][2] > nearD && cPts[q[1]][2] > nearD && cPts[q[2]][2] > nearD && cPts[q[3]][2] > nearD) {
                            float fx[4], fy[4];
                            for (int k = 0; k < 4; ++k) projClipPt(cPts[q[k]][0], cPts[q[k]][1], cPts[q[k]][2], fx[k], fy[k]);
                            PushQuad(fx[0], fy[0], fx[1], fy[1], fx[2], fy[2], fx[3], fy[3], kWhiteU, kWhiteV, kWhiteU, kWhiteV, fillCol, invW, invH, ndc);
                        }
                    }
                }
                static const int kEdges[12][2] = {{0,1},{1,3},{3,2},{2,0},{4,5},{5,7},{7,6},{6,4},{0,4},{1,5},{2,6},{3,7}};
                bool anyEdge = false;
                for (int e = 0; e < 12; ++e) {
                    float ax = cPts[kEdges[e][0]][0], ay = cPts[kEdges[e][0]][1], aw = cPts[kEdges[e][0]][2];
                    float bx = cPts[kEdges[e][1]][0], by = cPts[kEdges[e][1]][1], bw = cPts[kEdges[e][1]][2];
                    if (aw < nearD && bw < nearD) continue;
                    if (aw < nearD) { float t = (nearD - aw) / (bw - aw); ax += (bx - ax) * t; ay += (by - ay) * t; aw = nearD; }
                    else if (bw < nearD) { float t = (nearD - bw) / (aw - bw); bx += (ax - bx) * t; by += (ay - by) * t; bw = nearD; }
                    float sx0 = 0.0f, sy0 = 0.0f, sx1 = 0.0f, sy1 = 0.0f;
                    projClipPt(ax, ay, aw, sx0, sy0);
                    projClipPt(bx, by, bw, sx1, sy1);
                    PushLine(sx0, sy0, sx1, sy1, thick, col, invW, invH, ndc);
                    if (sx0 < ioMinSx) ioMinSx = sx0;
                    if (sx1 < ioMinSx) ioMinSx = sx1;
                    if (sx0 > ioMaxSx) ioMaxSx = sx0;
                    if (sx1 > ioMaxSx) ioMaxSx = sx1;
                    if (sy0 < ioMinSy) ioMinSy = sy0;
                    if (sy1 < ioMinSy) ioMinSy = sy1;
                    if (sy0 > ioMaxSy) ioMaxSy = sy0;
                    if (sy1 > ioMaxSy) ioMaxSy = sy1;
                    if (sy0 > ioBottomY) ioBottomY = sy0;
                    if (sy1 > ioBottomY) ioBottomY = sy1;
                    anyEdge = true;
                }
                return anyEdge;
            };

            if (!onScreen) {
                if (p.marker_kind == 4) {
                    float dummyBottom = 0.0f, dMinX = 1e9f, dMinY = 1e9f, dMaxX = -1e9f, dMaxY = -1e9f;
                    if (emitBox3D(false, dummyBottom, dMinX, dMinY, dMaxX, dMaxY) && !inFront) continue;
                }
                if (p.show_tracer && p.clamp_offscreen_tracer) {
                    float dirX = inFront ? nx : -nx;
                    float dirY = inFront ? -ny : ny;
                    float maxM = fabsf(dirX);
                    if (fabsf(dirY) > maxM) maxM = fabsf(dirY);
                    if (maxM < 0.001f) maxM = 0.001f;
                    float cnx = dirX / maxM;
                    float cny = dirY / maxM;
                    float tx = (cnx + 1.0f) * 0.5f * (float)vpW;
                    float ty = (cny + 1.0f) * 0.5f * (float)vpH;
                    float ox = (float)vpW * 0.5f;
                    float oy = p.tracer_from_top ? 0.0f : (float)vpH;
                    PushLine(ox, oy, tx, ty, thick, col, invW, invH, ndc);
                }
                continue;
            }

            float px = (nx + 1.0f) * 0.5f * (float)vpW + opt.screenOffX + p.marker_offset_x;
            float py = (1.0f - ny) * 0.5f * (float)vpH + opt.screenOffY + p.marker_offset_y;
            float mScale = ComputeMarkerScale(p, dist);

            float markerBottom = py;
            float labelX = px;
            float labelY = py - 12.0f;
            if (p.marker_kind == 0) { // Dot
                float r = (p.dot_radius > 1.0f ? p.dot_radius : 4.0f) * mScale;
                PushCircle(px, py, r, thick, true, col, invW, invH, ndc);
                markerBottom = py + r;
                labelY = py - r - 10.0f;
            } else if (p.marker_kind == 1) { // Box
                float bw = (p.box_width > 2.0f ? p.box_width : 20.0f) * mScale;
                float bh = (p.box_height > 2.0f ? p.box_height : 20.0f) * mScale;
                if (p.filled) {
                    PushRectFilled(px - bw * 0.5f, py - bh * 0.5f, bw, bh, col, invW, invH, ndc);
                } else {
                    PushRectOutline(px - bw * 0.5f, py - bh * 0.5f, bw, bh, thick, col, invW, invH, ndc);
                }
                markerBottom = py + bh * 0.5f;
                labelY = py - bh * 0.5f - 10.0f;
            } else if (p.marker_kind == 2) { // Circle
                float r = (p.dot_radius > 2.0f ? p.dot_radius : 12.0f) * mScale;
                PushCircle(px, py, r, thick, p.filled != 0, col, invW, invH, ndc);
                markerBottom = py + r;
                labelY = py - r - 10.0f;
            } else if (p.marker_kind == 3) { // Text
                char txt[64];
                strncpy_s(txt, p.marker_text, 47);
                PushText(px + p.text_offset_x, py + p.text_offset_y, p.text_font_size * mScale, txt, col, shadowCol, invW, invH, ndc);
                markerBottom = py + 10.0f;
            } else if (p.marker_kind == 4) { // Box3D
                float bMinX = 1e9f, bMinY = 1e9f, bMaxX = -1e9f, bMaxY = -1e9f;
                if (emitBox3D(true, markerBottom, bMinX, bMinY, bMaxX, bMaxY) && bMaxX >= bMinX) {
                    labelX = (bMinX + bMaxX) * 0.5f;
                    labelY = bMinY - 12.0f;
                }
            }

            if (p.entity_label_enabled && p.marker_kind != 3) {
                char labelBuf[64];
                FormatEntityLabel(p, entAddr, ei, labelBuf, sizeof(labelBuf));
                if (labelBuf[0]) {
                    float fsz = p.text_font_size > 4.0f ? p.text_font_size : 15.0f;
                    PushText(labelX + p.text_offset_x, labelY + p.text_offset_y, fsz, labelBuf, col, shadowCol, invW, invH, ndc);
                }
            }

            if (p.show_tracer) {
                float ox = (float)vpW * 0.5f;
                float oy = p.tracer_from_top ? 0.0f : (float)vpH;
                PushLine(ox, oy, px, py, thick, col, invW, invH, ndc);
            }

            if (p.show_distance && hasCam) {
                char distBuf[32];
                _snprintf_s(distBuf, sizeof(distBuf), _TRUNCATE, "%dm", (int)roundf(dist));
                float dfsz = p.distance_font_size >= 6.0f ? p.distance_font_size : 14.0f;
                PushText(px, markerBottom + 10.0f, dfsz, distBuf, col, shadowCol, invW, invH, ndc);
            }
        }
    }

    // 2. Fallback precomputed shapes (SVG/Image labels, HitOrder, AutoScan, etc.)
    const uint32_t sCount = snap.shape_count <= MAX_INGAME_SHAPES ? snap.shape_count : MAX_INGAME_SHAPES;
    for (uint32_t si = 0; si < sCount; ++si) {
        const InGameDrawCmd& c = snap.shapes[si];
        uint32_t col = PackColor(c.color, bgra);
        float x1 = c.x1 - (float)clientOrigX;
        float y1 = c.y1 - (float)clientOrigY;
        float x2 = c.x2 - (float)clientOrigX;
        float y2 = c.y2 - (float)clientOrigY;
        float t = c.thickness > 0 ? (float)c.thickness : 1.0f;
        if (c.kind == 0) {
            PushLine(x1, y1, x2, y2, t, col, invW, invH, ndc);
        } else if (c.kind == 1) {
            if (c.filled) PushRectFilled(x1, y1, x2 - x1, y2 - y1, col, invW, invH, ndc);
            else PushRectOutline(x1, y1, x2 - x1, y2 - y1, t, col, invW, invH, ndc);
        } else if (c.kind == 2) {
            PushCircle(x1, y1, c.r, t, c.filled != 0, col, invW, invH, ndc);
        } else if (c.kind == 3) {
            PushText(x1, y1, c.font_size, c.text, col, shadowCol, invW, invH, ndc);
        }
    }
}

// ============================================================
// D3D11 Renderer
// ============================================================
struct Dx11State {
    struct RtvEntry {
        ID3D11Texture2D* tex = nullptr;
        ID3D11RenderTargetView* rtv = nullptr;
    };
    ID3D11Device* dev = nullptr;
    ID3D11DeviceContext* ctx = nullptr;
    ID3D11VertexShader* vs = nullptr;
    ID3D11PixelShader* ps = nullptr;
    ID3D11InputLayout* il = nullptr;
    ID3D11Buffer* vb = nullptr;
    uint32_t vbCapVerts = 0;
    ID3D11ShaderResourceView* fontSrv = nullptr;
    ID3D11SamplerState* sampler = nullptr;
    ID3D11BlendState* blend = nullptr;
    ID3D11DepthStencilState* depth = nullptr;
    ID3D11RasterizerState* rs = nullptr;
    RtvEntry rtvCache[4] = {};
    int rtvCacheCount = 0;

    void ClearRtvCache() {
        for (int i = 0; i < rtvCacheCount; ++i) {
            if (rtvCache[i].rtv) { rtvCache[i].rtv->Release(); rtvCache[i].rtv = nullptr; }
            rtvCache[i].tex = nullptr;
        }
        rtvCacheCount = 0;
    }

    ID3D11RenderTargetView* GetOrCreateRtv(IDXGISwapChain* sc) {
        ID3D11Texture2D* backBuf = nullptr;
        if (FAILED(sc->GetBuffer(0, __uuidof(ID3D11Texture2D), (void**)&backBuf)) || !backBuf) return nullptr;
        ID3D11RenderTargetView* found = nullptr;
        for (int i = 0; i < rtvCacheCount; ++i) {
            if (rtvCache[i].tex == backBuf) {
                found = rtvCache[i].rtv;
                break;
            }
        }
        if (found) {
            backBuf->Release();
            return found;
        }
        ID3D11RenderTargetView* rtv = nullptr;
        HRESULT hrRtv = dev->CreateRenderTargetView(backBuf, nullptr, &rtv);
        backBuf->Release();
        if (FAILED(hrRtv) || !rtv) return nullptr;
        if (rtvCacheCount < 4) {
            rtvCache[rtvCacheCount++] = {backBuf, rtv};
        }
        return rtv;
    }

    void Release() {
        ClearRtvCache();
        if (rs) { rs->Release(); rs = nullptr; }
        if (depth) { depth->Release(); depth = nullptr; }
        if (blend) { blend->Release(); blend = nullptr; }
        if (sampler) { sampler->Release(); sampler = nullptr; }
        if (fontSrv) { fontSrv->Release(); fontSrv = nullptr; }
        if (vb) { vb->Release(); vb = nullptr; vbCapVerts = 0; }
        if (il) { il->Release(); il = nullptr; }
        if (ps) { ps->Release(); ps = nullptr; }
        if (vs) { vs->Release(); vs = nullptr; }
        if (ctx) { ctx->Release(); ctx = nullptr; }
        if (dev) { dev->Release(); dev = nullptr; }
    }

    bool EnsureInit(ID3D11Device* targetDev) {
        if (dev == targetDev && vs && ps && il && fontSrv) return true;
        Release();
        if (!targetDev) return false;
        dev = targetDev;
        dev->AddRef();
        dev->GetImmediateContext(&ctx);
        if (!ctx) { Release(); return false; }

        if (FAILED(dev->CreateVertexShader(kVsBytecode, sizeof(kVsBytecode), nullptr, &vs))) { Release(); return false; }
        if (FAILED(dev->CreatePixelShader(kPsBytecode, sizeof(kPsBytecode), nullptr, &ps))) { Release(); return false; }

        D3D11_INPUT_ELEMENT_DESC ied[3] = {
            {"POSITION", 0, DXGI_FORMAT_R32G32_FLOAT, 0, 0, D3D11_INPUT_PER_VERTEX_DATA, 0},
            {"TEXCOORD", 0, DXGI_FORMAT_R32G32_FLOAT, 0, 8, D3D11_INPUT_PER_VERTEX_DATA, 0},
            {"COLOR", 0, DXGI_FORMAT_R8G8B8A8_UNORM, 0, 16, D3D11_INPUT_PER_VERTEX_DATA, 0},
        };
        if (FAILED(dev->CreateInputLayout(ied, 3, kVsBytecode, sizeof(kVsBytecode), &il))) { Release(); return false; }

        std::vector<uint8_t> rgba;
        BuildFontAtlasRGBA(rgba);
        D3D11_TEXTURE2D_DESC td = {};
        td.Width = kTexW;
        td.Height = kTexH;
        td.MipLevels = 1;
        td.ArraySize = 1;
        td.Format = DXGI_FORMAT_R8G8B8A8_UNORM;
        td.SampleDesc.Count = 1;
        td.Usage = D3D11_USAGE_IMMUTABLE;
        td.BindFlags = D3D11_BIND_SHADER_RESOURCE;
        D3D11_SUBRESOURCE_DATA init = {};
        init.pSysMem = rgba.data();
        init.SysMemPitch = kTexW * 4;
        ID3D11Texture2D* tex = nullptr;
        if (FAILED(dev->CreateTexture2D(&td, &init, &tex))) { Release(); return false; }
        HRESULT hrSrv = dev->CreateShaderResourceView(tex, nullptr, &fontSrv);
        tex->Release();
        if (FAILED(hrSrv)) { Release(); return false; }

        D3D11_SAMPLER_DESC sd = {};
        sd.Filter = D3D11_FILTER_MIN_MAG_MIP_LINEAR;
        sd.AddressU = D3D11_TEXTURE_ADDRESS_CLAMP;
        sd.AddressV = D3D11_TEXTURE_ADDRESS_CLAMP;
        sd.AddressW = D3D11_TEXTURE_ADDRESS_CLAMP;
        if (FAILED(dev->CreateSamplerState(&sd, &sampler))) { Release(); return false; }

        D3D11_BLEND_DESC bd = {};
        bd.RenderTarget[0].BlendEnable = TRUE;
        bd.RenderTarget[0].SrcBlend = D3D11_BLEND_SRC_ALPHA;
        bd.RenderTarget[0].DestBlend = D3D11_BLEND_INV_SRC_ALPHA;
        bd.RenderTarget[0].BlendOp = D3D11_BLEND_OP_ADD;
        bd.RenderTarget[0].SrcBlendAlpha = D3D11_BLEND_ONE;
        bd.RenderTarget[0].DestBlendAlpha = D3D11_BLEND_INV_SRC_ALPHA;
        bd.RenderTarget[0].BlendOpAlpha = D3D11_BLEND_OP_ADD;
        bd.RenderTarget[0].RenderTargetWriteMask = D3D11_COLOR_WRITE_ENABLE_ALL;
        if (FAILED(dev->CreateBlendState(&bd, &blend))) { Release(); return false; }

        D3D11_DEPTH_STENCIL_DESC dsd = {};
        dsd.DepthEnable = FALSE;
        dsd.StencilEnable = FALSE;
        if (FAILED(dev->CreateDepthStencilState(&dsd, &depth))) { Release(); return false; }

        D3D11_RASTERIZER_DESC rsd = {};
        rsd.FillMode = D3D11_FILL_SOLID;
        rsd.CullMode = D3D11_CULL_NONE;
        rsd.ScissorEnable = FALSE;
        rsd.DepthClipEnable = TRUE;
        if (FAILED(dev->CreateRasterizerState(&rsd, &rs))) { Release(); return false; }

        if (g_verts.capacity() < 4096) g_verts.reserve(4096);
        return true;
    }

    bool EnsureVB(uint32_t needed) {
        if (vb && vbCapVerts >= needed) return true;
        if (vb) { vb->Release(); vb = nullptr; vbCapVerts = 0; }
        uint32_t cap = needed < 4096 ? 4096 : (needed * 2);
        D3D11_BUFFER_DESC bd = {};
        bd.ByteWidth = cap * sizeof(Vertex2D);
        bd.Usage = D3D11_USAGE_DYNAMIC;
        bd.BindFlags = D3D11_BIND_VERTEX_BUFFER;
        bd.CPUAccessFlags = D3D11_CPU_ACCESS_WRITE;
        if (FAILED(dev->CreateBuffer(&bd, nullptr, &vb))) return false;
        vbCapVerts = cap;
        return true;
    }

    void Render(IDXGISwapChain* sc, const InGameEspShared& snap) {
        DXGI_SWAP_CHAIN_DESC scDesc = {};
        if (FAILED(sc->GetDesc(&scDesc))) return;
        if (scDesc.BufferDesc.Width < 200 || scDesc.BufferDesc.Height < 200) return;

        if (!dev) {
            ID3D11Device* scDev = nullptr;
            if (FAILED(sc->GetDevice(__uuidof(ID3D11Device), (void**)&scDev)) || !scDev) return;
            bool ready = EnsureInit(scDev);
            scDev->Release();
            if (!ready) return;
        }

        POINT pt = {0, 0};
        if (snap.shape_count > 0 && scDesc.OutputWindow) ClientToScreen(scDesc.OutputWindow, &pt);

        BuildFrameVertices(snap, (int)scDesc.BufferDesc.Width, (int)scDesc.BufferDesc.Height, pt.x, pt.y, false, true);
        if (g_verts.empty()) return;

        bool cachedHit = false;
        ID3D11RenderTargetView* rtv = GetOrCreateRtv(sc);
        if (!rtv) return;
        for (int i = 0; i < rtvCacheCount; ++i) {
            if (rtvCache[i].rtv == rtv) { cachedHit = true; break; }
        }

        // Save minimal game D3D11 state without 16x ClassInstance allocations
        ID3D11RenderTargetView* oldRTV = nullptr;
        ID3D11DepthStencilView* oldDSV = nullptr;
        ctx->OMGetRenderTargets(1, &oldRTV, &oldDSV);

        UINT numVPs = 4;
        D3D11_VIEWPORT oldVPs[4] = {};
        ctx->RSGetViewports(&numVPs, oldVPs);

        ID3D11InputLayout* oldIL = nullptr;
        ctx->IAGetInputLayout(&oldIL);
        D3D11_PRIMITIVE_TOPOLOGY oldTopo = D3D11_PRIMITIVE_TOPOLOGY_UNDEFINED;
        ctx->IAGetPrimitiveTopology(&oldTopo);
        ID3D11Buffer* oldVB = nullptr;
        UINT oldStride = 0, oldOffset = 0;
        ctx->IAGetVertexBuffers(0, 1, &oldVB, &oldStride, &oldOffset);

        ID3D11VertexShader* oldVS = nullptr;
        ctx->VSGetShader(&oldVS, nullptr, nullptr);

        ID3D11PixelShader* oldPS = nullptr;
        ctx->PSGetShader(&oldPS, nullptr, nullptr);

        ID3D11ShaderResourceView* oldSRV = nullptr;
        ctx->PSGetShaderResources(0, 1, &oldSRV);
        ID3D11SamplerState* oldSampler = nullptr;
        ctx->PSGetSamplers(0, 1, &oldSampler);

        ID3D11BlendState* oldBlend = nullptr;
        FLOAT oldBlendFactor[4] = {};
        UINT oldSampleMask = 0;
        ctx->OMGetBlendState(&oldBlend, oldBlendFactor, &oldSampleMask);

        ID3D11DepthStencilState* oldDS = nullptr;
        UINT oldStencilRef = 0;
        ctx->OMGetDepthStencilState(&oldDS, &oldStencilRef);

        ID3D11RasterizerState* oldRS = nullptr;
        ctx->RSGetState(&oldRS);

        // Draw batch
        if (EnsureVB((uint32_t)g_verts.size())) {
            D3D11_MAPPED_SUBRESOURCE mapped = {};
            if (SUCCEEDED(ctx->Map(vb, 0, D3D11_MAP_WRITE_DISCARD, 0, &mapped))) {
                memcpy(mapped.pData, g_verts.data(), g_verts.size() * sizeof(Vertex2D));
                ctx->Unmap(vb, 0);

                D3D11_VIEWPORT vp = {0.0f, 0.0f, (float)scDesc.BufferDesc.Width, (float)scDesc.BufferDesc.Height, 0.0f, 1.0f};
                ctx->OMSetRenderTargets(1, &rtv, nullptr);
                ctx->RSSetViewports(1, &vp);
                ctx->RSSetState(rs);
                FLOAT zero[4] = {0, 0, 0, 0};
                ctx->OMSetBlendState(blend, zero, 0xFFFFFFFF);
                ctx->OMSetDepthStencilState(depth, 0);
                ctx->IASetInputLayout(il);
                ctx->IASetPrimitiveTopology(D3D11_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
                UINT stride = sizeof(Vertex2D), offset = 0;
                ctx->IASetVertexBuffers(0, 1, &vb, &stride, &offset);
                ctx->VSSetShader(vs, nullptr, 0);
                ctx->PSSetShader(ps, nullptr, 0);
                ctx->PSSetShaderResources(0, 1, &fontSrv);
                ctx->PSSetSamplers(0, 1, &sampler);
                ctx->Draw((UINT)g_verts.size(), 0);
            }
        }

        // Restore state & release Get* COM refs
        ctx->OMSetRenderTargets(1, &oldRTV, oldDSV);
        if (oldRTV) oldRTV->Release();
        if (oldDSV) oldDSV->Release();

        if (numVPs > 0) ctx->RSSetViewports(numVPs, oldVPs);
        ctx->RSSetState(oldRS);
        if (oldRS) oldRS->Release();

        ctx->OMSetBlendState(oldBlend, oldBlendFactor, oldSampleMask);
        if (oldBlend) oldBlend->Release();

        ctx->OMSetDepthStencilState(oldDS, oldStencilRef);
        if (oldDS) oldDS->Release();

        ctx->IASetInputLayout(oldIL);
        if (oldIL) oldIL->Release();
        ctx->IASetPrimitiveTopology(oldTopo);
        ctx->IASetVertexBuffers(0, 1, &oldVB, &oldStride, &oldOffset);
        if (oldVB) oldVB->Release();

        ctx->VSSetShader(oldVS, nullptr, 0);
        if (oldVS) oldVS->Release();

        ctx->PSSetShader(oldPS, nullptr, 0);
        if (oldPS) oldPS->Release();

        ctx->PSSetShaderResources(0, 1, &oldSRV);
        if (oldSRV) oldSRV->Release();
        ctx->PSSetSamplers(0, 1, &oldSampler);
        if (oldSampler) oldSampler->Release();

        if (!cachedHit) rtv->Release();
    }
};

// ============================================================
// D3D9 Renderer
// ============================================================
struct Dx9State {
    IDirect3DDevice9* dev = nullptr;
    IDirect3DTexture9* fontTex = nullptr;
    IDirect3DStateBlock9* stateBlock = nullptr;
    bool drawnThisFrame = false;

    void Release() {
        if (stateBlock) { stateBlock->Release(); stateBlock = nullptr; }
        if (fontTex) { fontTex->Release(); fontTex = nullptr; }
        if (dev) { dev->Release(); dev = nullptr; }
        drawnThisFrame = false;
    }

    bool EnsureInit(IDirect3DDevice9* d) {
        if (dev == d && fontTex && stateBlock) return true;
        Release();
        if (!d) return false;
        dev = d;
        dev->AddRef();

        if (FAILED(dev->CreateStateBlock(D3DSBT_ALL, &stateBlock))) { Release(); return false; }

        if (FAILED(dev->CreateTexture(kTexW, kTexH, 1, 0, D3DFMT_A8R8G8B8, D3DPOOL_MANAGED, &fontTex, nullptr))) {
            Release();
            return false;
        }
        std::vector<uint8_t> rgba;
        BuildFontAtlasRGBA(rgba);
        D3DLOCKED_RECT lr = {};
        if (SUCCEEDED(fontTex->LockRect(0, &lr, nullptr, 0))) {
            for (int y = 0; y < kTexH; ++y) {
                memcpy((uint8_t*)lr.pBits + y * lr.Pitch, rgba.data() + y * kTexW * 4, kTexW * 4);
            }
            fontTex->UnlockRect(0);
        }
        return true;
    }

    void Render(IDirect3DDevice9* d, const InGameEspShared& snap) {
        if (drawnThisFrame) return;
        IDirect3DSurface9* rt = nullptr;
        IDirect3DSurface9* bb = nullptr;
        if (FAILED(d->GetRenderTarget(0, &rt)) || !rt) return;
        if (FAILED(d->GetBackBuffer(0, 0, D3DBACKBUFFER_TYPE_MONO, &bb)) || !bb) {
            rt->Release();
            return;
        }
        bool isBackBuffer = (rt == bb);
        rt->Release();
        if (!isBackBuffer) {
            bb->Release();
            return;
        }
        D3DSURFACE_DESC sd = {};
        bb->GetDesc(&sd);
        bb->Release();
        if (sd.Width < 200 || sd.Height < 200) return;

        D3DDEVICE_CREATION_PARAMETERS cp = {};
        POINT pt = {0, 0};
        if (SUCCEEDED(d->GetCreationParameters(&cp)) && cp.hFocusWindow) {
            ClientToScreen(cp.hFocusWindow, &pt);
        }

        if (!EnsureInit(d)) return;
        drawnThisFrame = true;

        BuildFrameVertices(snap, (int)sd.Width, (int)sd.Height, pt.x, pt.y, true, false);
        if (g_verts.empty()) return;

        // Convert Vertex2D -> D3DFVF_XYZRHW | D3DFVF_DIFFUSE | D3DFVF_TEX1
        struct D3D9Vert { float x, y, z, rhw; uint32_t col; float u, v; };
        static std::vector<D3D9Vert> v9;
        v9.resize(g_verts.size());
        for (size_t i = 0; i < g_verts.size(); ++i) {
            v9[i] = {g_verts[i].x, g_verts[i].y, 0.0f, 1.0f, g_verts[i].col, g_verts[i].u, g_verts[i].v};
        }

        stateBlock->Capture();
        d->SetVertexShader(nullptr);
        d->SetPixelShader(nullptr);
        d->SetFVF(D3DFVF_XYZRHW | D3DFVF_DIFFUSE | D3DFVF_TEX1);
        d->SetRenderState(D3DRS_ZENABLE, FALSE);
        d->SetRenderState(D3DRS_CULLMODE, D3DCULL_NONE);
        d->SetRenderState(D3DRS_LIGHTING, FALSE);
        d->SetRenderState(D3DRS_ALPHABLENDENABLE, TRUE);
        d->SetRenderState(D3DRS_SRCBLEND, D3DBLEND_SRCALPHA);
        d->SetRenderState(D3DRS_DESTBLEND, D3DBLEND_INVSRCALPHA);
        d->SetRenderState(D3DRS_SCISSORTESTENABLE, FALSE);
        d->SetTexture(0, fontTex);
        d->SetTextureStageState(0, D3DTSS_COLOROP, D3DTOP_MODULATE);
        d->SetTextureStageState(0, D3DTSS_COLORARG1, D3DTA_TEXTURE);
        d->SetTextureStageState(0, D3DTSS_COLORARG2, D3DTA_DIFFUSE);
        d->SetTextureStageState(0, D3DTSS_ALPHAOP, D3DTOP_MODULATE);
        d->SetTextureStageState(0, D3DTSS_ALPHAARG1, D3DTA_TEXTURE);
        d->SetTextureStageState(0, D3DTSS_ALPHAARG2, D3DTA_DIFFUSE);
        d->SetSamplerState(0, D3DSAMP_MINFILTER, D3DTEXF_LINEAR);
        d->SetSamplerState(0, D3DSAMP_MAGFILTER, D3DTEXF_LINEAR);
        d->DrawPrimitiveUP(D3DPT_TRIANGLELIST, (UINT)(v9.size() / 3), v9.data(), sizeof(D3D9Vert));
        stateBlock->Apply();
    }
};

static Dx11State g_dx11;
static Dx9State g_dx9;

static bool ReadSharedSnapshot(InGameEspShared& out) {
    static InGameEspShared s_staging = {};
    static bool s_hasLastGood = false;
    static uint32_t s_lastGoodSeq = 0;
    volatile InGameEspShared* s = g_shared;
    if (!s || s->magic != INGAME_MAGIC || s->version != INGAME_VERSION) return false;
    if (s->unload) {
        s_hasLastGood = false;
        s_lastGoodSeq = 0;
        return false;
    }

    uint32_t curSeq = s->seq;
    if (s_hasLastGood && (curSeq & 1u) == 0 && curSeq == s_lastGoodSeq) {
        uint64_t now = GetTickCount64();
        uint64_t hb = s->heartbeat_ms;
        out.active = (hb != 0 && now > hb && (now - hb) > 5000) ? 0 : s_staging.active;
        return true;
    }

    for (int attempt = 0; attempt < 4; ++attempt) {
        uint32_t seq1 = s->seq;
        MemoryBarrier();
        if (seq1 & 1u) continue;
        memcpy(&s_staging, (const void*)s, offsetof(InGameEspShared, presets));
        uint32_t pc = s_staging.preset_count <= MAX_INGAME_PRESETS ? s_staging.preset_count : MAX_INGAME_PRESETS;
        uint32_t sc = s_staging.shape_count <= MAX_INGAME_SHAPES ? s_staging.shape_count : MAX_INGAME_SHAPES;
        if (pc > 0) memcpy(s_staging.presets, (const void*)s->presets, pc * sizeof(InGamePresetSpec));
        if (sc > 0) memcpy(s_staging.shapes, (const void*)s->shapes, sc * sizeof(InGameDrawCmd));
        MemoryBarrier();
        uint32_t seq2 = s->seq;
        if (seq1 == seq2) {
            uint64_t now = GetTickCount64();
            if (s_staging.heartbeat_ms != 0 && now > s_staging.heartbeat_ms && (now - s_staging.heartbeat_ms) > 5000) {
                s_staging.active = 0;
            }
            memcpy(&out, &s_staging, offsetof(InGameEspShared, presets));
            if (pc > 0) memcpy(out.presets, s_staging.presets, pc * sizeof(InGamePresetSpec));
            if (sc > 0) memcpy(out.shapes, s_staging.shapes, sc * sizeof(InGameDrawCmd));
            s_lastGoodSeq = seq1;
            s_hasLastGood = true;
            return true;
        }
    }
    return s_hasLastGood;
}

// ============================================================
// Hooked DirectX Entry Points
// ============================================================
static thread_local int t_inHook = 0;

static void OnDx11Frame(IDXGISwapChain* sc) {
    if (!g_shared || g_stopRequested.load(std::memory_order_acquire)) return;
    g_shared->hook_status = IG_STATUS_HOOKED_DX11;
    g_shared->hook_pid = GetCurrentProcessId();
    g_shared->present_frames++;

    if (ReadSharedSnapshot(g_localSnapshot) && g_localSnapshot.active) {
        g_dx11.Render(sc, g_localSnapshot);
    }
}

static HRESULT __stdcall hkPresent(IDXGISwapChain* sc, UINT SyncInterval, UINT Flags) {
    g_activeCalls.fetch_add(1, std::memory_order_acq_rel);
    if (t_inHook == 0) {
        t_inHook = 1;
        OnDx11Frame(sc);
        t_inHook = 0;
    }
    HRESULT hr = g_origPresent(sc, SyncInterval, Flags);
    g_activeCalls.fetch_sub(1, std::memory_order_acq_rel);
    return hr;
}

static HRESULT __stdcall hkPresent1(IDXGISwapChain1* sc, UINT SyncInterval, UINT Flags, const DXGI_PRESENT_PARAMETERS* pParams) {
    g_activeCalls.fetch_add(1, std::memory_order_acq_rel);
    if (t_inHook == 0) {
        t_inHook = 1;
        OnDx11Frame(sc);
        t_inHook = 0;
    }
    HRESULT hr = g_origPresent1(sc, SyncInterval, Flags, pParams);
    g_activeCalls.fetch_sub(1, std::memory_order_acq_rel);
    return hr;
}

static HRESULT __stdcall hkResizeBuffers(IDXGISwapChain* sc, UINT BufferCount, UINT Width, UINT Height, DXGI_FORMAT NewFormat, UINT SwapChainFlags) {
    g_activeCalls.fetch_add(1, std::memory_order_acq_rel);
    g_dx11.Release();
    HRESULT hr = g_origResizeBuffers(sc, BufferCount, Width, Height, NewFormat, SwapChainFlags);
    g_activeCalls.fetch_sub(1, std::memory_order_acq_rel);
    return hr;
}

static HRESULT __stdcall hkD3D9EndScene(IDirect3DDevice9* dev) {
    g_activeCalls.fetch_add(1, std::memory_order_acq_rel);
    if (t_inHook == 0 && g_shared && !g_stopRequested.load(std::memory_order_acquire)) {
        if (g_shared->hook_status != IG_STATUS_HOOKED_DX11) {
            t_inHook = 1;
            g_shared->hook_status = IG_STATUS_HOOKED_DX9;
            g_shared->hook_pid = GetCurrentProcessId();
            g_shared->present_frames++;
            if (ReadSharedSnapshot(g_localSnapshot) && g_localSnapshot.active) {
                g_dx9.Render(dev, g_localSnapshot);
            }
            t_inHook = 0;
        }
    }
    HRESULT hr = g_origD3D9EndScene(dev);
    g_activeCalls.fetch_sub(1, std::memory_order_acq_rel);
    return hr;
}

static HRESULT __stdcall hkD3D9Present(IDirect3DDevice9* dev, const RECT* src, const RECT* dst, HWND hWnd, const RGNDATA* dirty) {
    g_dx9.drawnThisFrame = false;
    return g_origD3D9Present(dev, src, dst, hWnd, dirty);
}

static HRESULT __stdcall hkD3D9Reset(IDirect3DDevice9* dev, D3DPRESENT_PARAMETERS* params) {
    g_dx9.Release();
    return g_origD3D9Reset(dev, params);
}

// ============================================================
// Dummy Device Discovery + VTable Hooking
// ============================================================
static LRESULT CALLBACK DummyWndProc(HWND h, UINT m, WPARAM w, LPARAM l) {
    return DefWindowProcW(h, m, w, l);
}

static HWND CreateDummyWindow(HMODULE hMod) {
    WNDCLASSEXW wc = {};
    wc.cbSize = sizeof(wc);
    wc.lpfnWndProc = DummyWndProc;
    wc.hInstance = hMod;
    wc.lpszClassName = L"MNInGameEspDummyWnd";
    RegisterClassExW(&wc);
    return CreateWindowExW(0, wc.lpszClassName, L"", WS_OVERLAPPEDWINDOW, 0, 0, 100, 100, nullptr, nullptr, hMod, nullptr);
}

static bool HookDx11(HWND dummyHwnd) {
    HMODULE hD3D11 = GetModuleHandleA("d3d11.dll");
    HMODULE hDXGI = GetModuleHandleA("dxgi.dll");
    if (!hD3D11 || !hDXGI) return false;

    auto pCreate = (PFN_D3D11_CREATE_DEVICE_AND_SWAP_CHAIN)GetProcAddress(hD3D11, "D3D11CreateDeviceAndSwapChain");
    if (!pCreate) return false;

    DXGI_SWAP_CHAIN_DESC sd = {};
    sd.BufferCount = 1;
    sd.BufferDesc.Format = DXGI_FORMAT_R8G8B8A8_UNORM;
    sd.BufferUsage = DXGI_USAGE_RENDER_TARGET_OUTPUT;
    sd.OutputWindow = dummyHwnd;
    sd.SampleDesc.Count = 1;
    sd.Windowed = TRUE;
    sd.SwapEffect = DXGI_SWAP_EFFECT_DISCARD;

    D3D_FEATURE_LEVEL fls[2] = {D3D_FEATURE_LEVEL_11_0, D3D_FEATURE_LEVEL_10_0};
    D3D_FEATURE_LEVEL outFl = D3D_FEATURE_LEVEL_11_0;
    IDXGISwapChain* sc = nullptr;
    ID3D11Device* dev = nullptr;
    ID3D11DeviceContext* ctx = nullptr;

    if (FAILED(pCreate(nullptr, D3D_DRIVER_TYPE_HARDWARE, nullptr, 0, fls, 2, D3D11_SDK_VERSION, &sd, &sc, &dev, &outFl, &ctx))) {
        return false;
    }

    void** vtable = *(void***)sc;
    void** vtable1 = nullptr;
    IDXGISwapChain1* sc1 = nullptr;
    if (SUCCEEDED(sc->QueryInterface(__uuidof(IDXGISwapChain1), (void**)&sc1)) && sc1) {
        vtable1 = *(void***)sc1;
        sc1->Release();
    }
    ctx->Release();
    dev->Release();
    sc->Release();

    bool ok = PatchVTableSlot(vtable, 8, (void*)&hkPresent, (void**)&g_origPresent);
    PatchVTableSlot(vtable, 13, (void*)&hkResizeBuffers, (void**)&g_origResizeBuffers);
    if (vtable1 && vtable1[22] && vtable1[22] != vtable[8]) {
        PatchVTableSlot(vtable1, 22, (void*)&hkPresent1, (void**)&g_origPresent1);
    }
    return ok;
}

static bool HookDx9(HWND dummyHwnd) {
    HMODULE hD3D9 = GetModuleHandleA("d3d9.dll");
    if (!hD3D9) return false;

    typedef IDirect3D9*(__stdcall* PFN_Direct3DCreate9)(UINT);
    auto pCreate9 = (PFN_Direct3DCreate9)GetProcAddress(hD3D9, "Direct3DCreate9");
    if (!pCreate9) return false;
    IDirect3D9* d3d = pCreate9(D3D_SDK_VERSION);
    if (!d3d) return false;

    D3DPRESENT_PARAMETERS pp = {};
    pp.Windowed = TRUE;
    pp.SwapEffect = D3DSWAPEFFECT_DISCARD;
    pp.hDeviceWindow = dummyHwnd;
    pp.BackBufferFormat = D3DFMT_UNKNOWN;

    IDirect3DDevice9* dev = nullptr;
    if (FAILED(d3d->CreateDevice(D3DADAPTER_DEFAULT, D3DDEVTYPE_HAL, dummyHwnd, D3DCREATE_HARDWARE_VERTEXPROCESSING, &pp, &dev))) {
        if (FAILED(d3d->CreateDevice(D3DADAPTER_DEFAULT, D3DDEVTYPE_HAL, dummyHwnd, D3DCREATE_SOFTWARE_VERTEXPROCESSING, &pp, &dev))) {
            d3d->Release();
            return false;
        }
    }

    void** vtable = *(void***)dev;
    dev->Release();
    d3d->Release();

    bool ok = PatchVTableSlot(vtable, 42, (void*)&hkD3D9EndScene, (void**)&g_origD3D9EndScene);
    PatchVTableSlot(vtable, 17, (void*)&hkD3D9Present, (void**)&g_origD3D9Present);
    PatchVTableSlot(vtable, 16, (void*)&hkD3D9Reset, (void**)&g_origD3D9Reset);
    return ok;
}

static DWORD WINAPI WorkerThread(LPVOID) {
    wchar_t mapName[96];
    _snwprintf_s(mapName, 96, _TRUNCATE, L"Local\\MacroNest_InGameEsp_v%u_%lu", INGAME_VERSION, GetCurrentProcessId());

    for (int i = 0; i < 50 && !g_stopRequested.load(); ++i) {
        g_hMap = OpenFileMappingW(FILE_MAP_ALL_ACCESS, FALSE, mapName);
        if (g_hMap) break;
        Sleep(100);
    }
    if (!g_hMap) {
        FreeLibraryAndExitThread(g_hModule, 0);
        return 0;
    }

    g_shared = (volatile InGameEspShared*)MapViewOfFile(g_hMap, FILE_MAP_ALL_ACCESS, 0, 0, sizeof(InGameEspShared));
    if (!g_shared) {
        CloseHandle(g_hMap);
        g_hMap = nullptr;
        FreeLibraryAndExitThread(g_hModule, 0);
        return 0;
    }
    g_shared->hook_pid = GetCurrentProcessId();

    HWND dummy = CreateDummyWindow(g_hModule);
    bool hooked = false;
    for (int retry = 0; retry < 30 && !hooked && !g_stopRequested.load(); ++retry) {
        if (HookDx11(dummy)) hooked = true;
        if (HookDx9(dummy)) hooked = true;
        if (!hooked) Sleep(200);
    }
    if (dummy) {
        DestroyWindow(dummy);
        UnregisterClassW(L"MNInGameEspDummyWnd", g_hModule);
    }

    if (!hooked) {
        g_shared->hook_status = IG_STATUS_ERROR;
        g_shared->last_error = GetLastError();
    }

    while (!g_stopRequested.load()) {
        if (g_shared->unload) break;
        Sleep(100);
    }

    g_stopRequested.store(true, std::memory_order_release);
    RestoreAllVTableSlots();
    for (int w = 0; w < 50 && g_activeCalls.load(std::memory_order_acquire) > 0; ++w) {
        Sleep(10);
    }
    Sleep(50);

    g_dx11.Release();
    g_dx9.Release();
    if (g_shared) {
        g_shared->hook_status = IG_STATUS_WAITING;
        UnmapViewOfFile((const void*)g_shared);
        g_shared = nullptr;
    }
    if (g_hMap) {
        CloseHandle(g_hMap);
        g_hMap = nullptr;
    }

    FreeLibraryAndExitThread(g_hModule, 0);
    return 0;
}

} // namespace

BOOL APIENTRY DllMain(HMODULE hModule, DWORD reason, LPVOID) {
    if (reason == DLL_PROCESS_ATTACH) {
        g_hModule = hModule;
        DisableThreadLibraryCalls(hModule);
        g_workerThread = CreateThread(nullptr, 0, WorkerThread, nullptr, 0, nullptr);
        if (g_workerThread) CloseHandle(g_workerThread);
    } else if (reason == DLL_PROCESS_DETACH) {
        g_stopRequested.store(true, std::memory_order_release);
    }
    return TRUE;
}

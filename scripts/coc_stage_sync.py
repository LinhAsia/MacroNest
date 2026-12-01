import base64
import json
import os
import re
import struct
import subprocess
import sys
import tempfile
import time
import urllib.request

ADB_CANDIDATES = [
    r"D:\Program Files\Netease\MuMuPlayer\nx_main\adb.exe",
    "adb",
]
SER = os.environ.get("COC_ADB_TARGET", "127.0.0.1:16416")
LUA_PTR_OFF = 0xAA4268
SLUG_ALIASES = {
    "firefox": 22,
}


def find_adb() -> str:
    for c in ADB_CANDIDATES:
        if c == "adb" or os.path.exists(c):
            return c
    return "adb"


class AdbClient:
    def __init__(self, adb: str, ser: str, pid: str):
        self.adb = adb
        self.ser = ser
        self.pid = pid
        self.p = subprocess.Popen(
            [adb, "-s", ser, "shell"],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.DEVNULL,
            bufsize=0,
        )
        self.seq = 0

    def cmd(self, s: str) -> str:
        self.seq += 1
        marker = f"__DONE_{self.seq}__"
        self.p.stdin.write(f"{s}\necho\necho {marker}\n".encode())
        self.p.stdin.flush()
        lines = []
        while True:
            line = self.p.stdout.readline().decode("utf-8", "replace")
            if not line or line.strip() == marker:
                break
            lines.append(line)
        return "".join(lines)

    def rm(self, addr: int, size: int) -> bytes:
        if size <= 0 or addr < 0x10000:
            return b""
        cmds = []
        off = 0
        while off < size:
            ch = min(512, size - off)
            cmds.append(f"/data/local/tmp/mn_watch read {self.pid} 0x{addr + off:x} {ch}")
            off += ch
        out = self.cmd("; ".join(cmds))
        buf = bytearray()
        for line in out.splitlines():
            t = line.strip()
            if t.startswith("BYTES "):
                buf.extend(bytes.fromhex(t[6:].strip()))
        return bytes(buf[:size])

    def wm(self, addr: int, data: bytes) -> None:
        b64 = base64.b64encode(data).decode()
        self.cmd(
            f"echo '{b64}' | base64 -d | dd of=/proc/{self.pid}/mem bs=1 seek={addr} count={len(data)} conv=notrunc 2>/dev/null"
        )

    def wm_batch(self, writes: list[tuple[int, bytes]]) -> None:
        cmds = []
        for addr, data in writes:
            b64 = base64.b64encode(data).decode()
            cmds.append(
                f"echo '{b64}' | base64 -d | dd of=/proc/{self.pid}/mem bs=1 seek={addr} count={len(data)} conv=notrunc 2>/dev/null"
            )
        if cmds:
            self.cmd("; ".join(cmds))

    def close(self) -> None:
        try:
            self.p.stdin.close()
        except Exception:
            pass
        try:
            self.p.terminate()
        except Exception:
            pass


def u64(b: bytes, o: int = 0) -> int:
    return struct.unpack_from("<Q", b, o)[0]


def u32(b: bytes, o: int = 0) -> int:
    return struct.unpack_from("<I", b, o)[0]


def i64(b: bytes, o: int = 0) -> int:
    return struct.unpack_from("<q", b, o)[0]


class LuaReader:
    def __init__(self, sh: AdbClient):
        self.sh = sh
        maps = sh.cmd(f"grep libigame.so /proc/{sh.pid}/maps | head -n 1")
        base = int(maps.split("-")[0], 16)
        p = u64(sh.rm(base + LUA_PTR_OFF, 8))
        p = u64(sh.rm(p, 8))
        p = u64(sh.rm(p + 8, 8))
        L = u64(sh.rm(p + 8, 8))
        l_G = u64(sh.rm(L + 0x18, 8))
        lg = sh.rm(l_G + 0x40, 36)
        l_reg = u64(lg, 0)
        self.seed = u32(lg, 32)
        reg_arr = u64(sh.rm(l_reg + 0x10, 8))
        self.G = u64(sh.rm(reg_arr + 0x10, 16), 0)
        self._str_cache: dict[int, str] = {}

    def rstr(self, a: int):
        if a < 0x10000:
            return None
        if a in self._str_cache:
            return self._str_cache[a]
        b = self.sh.rm(a, 64)
        if len(b) < 24 or (b[8] & 0x0F) != 4:
            return None
        sl = b[11] if b[8] == 0x04 else u64(b, 16)
        if sl > 256:
            return None
        raw = b[24 : 24 + sl] if sl <= 40 else self.sh.rm(a + 24, sl)
        s = raw.decode("utf-8", "replace")
        self._str_cache[a] = s
        return s

    def luaS_hash(self, s: bytes) -> int:
        h = (self.seed ^ len(s)) & 0xFFFFFFFF
        for b in reversed(s):
            h ^= ((h << 5) + (h >> 2) + b) & 0xFFFFFFFF
        return h & 0xFFFFFFFF

    def lookup(self, t: int, key):
        if isinstance(key, int):
            h = self.sh.rm(t, 32)
            if len(h) < 32:
                return None
            alimit, ap = u32(h, 12), u64(h, 16)
            if 1 <= key <= alimit and ap >= 0x10000:
                slot_addr = ap + (key - 1) * 16
                b = self.sh.rm(slot_addr, 16)
                return (slot_addr, b[8], u64(b, 0)) if len(b) >= 16 and (b[8] & 0x0F) != 0 else None
            ls, np = h[11], u64(h, 24)
            if ls > 20 or np < 0x10000:
                return None
            nb = self.sh.rm(np, (1 << ls) * 24)
            for i in range(1 << ls):
                o = i * 24
                if nb[o + 9] == 0x03 and i64(struct.pack("<Q", u64(nb, o + 16))) == key:
                    return (np + o, nb[o + 8], u64(nb, o)) if (nb[o + 8] & 0x0F) != 0 else None
            return None
        kb = key.encode("utf-8")
        h = self.sh.rm(t, 32)
        if len(h) < 32:
            return None
        ls, np = h[11], u64(h, 24)
        if ls > 20 or np < 0x10000:
            return None
        ns = 1 << ls
        idx = self.luaS_hash(kb) & (ns - 1)
        for _ in range(32):
            naddr = np + idx * 24
            nb = self.sh.rm(naddr, 24)
            if len(nb) < 24:
                return None
            v, vt, kt = u64(nb, 0), nb[8], nb[9]
            nxt = struct.unpack_from("<i", nb, 12)[0]
            kv = u64(nb, 16)
            if (kt & 0x0F) == 4 and self.rstr(kv) == key:
                return (naddr, vt, v) if (vt & 0x0F) != 0 else None
            if nxt == 0:
                return None
            idx += nxt
        return None

    def dump_arr(self, t: int, cap: int = 64):
        h = self.sh.rm(t, 32)
        if len(h) < 32:
            return []
        alimit, ap = u32(h, 12), u64(h, 16)
        if alimit == 0 or ap < 0x10000:
            return []
        ab = self.sh.rm(ap, min(alimit, cap) * 16)
        out = []
        for i in range(len(ab) // 16):
            v, vt = u64(ab, i * 16), ab[i * 16 + 8]
            if (vt & 0x0F) == 0:
                break
            out.append((i + 1, ap + i * 16, vt, v))
        return out


def fetch_stage_formations(chapter_id: int, display_name: str) -> list[list[tuple[int, int, str]]]:
    url = f"https://critterformations.com/chapter/{chapter_id}/"
    cache_path = os.path.join(tempfile.gettempdir(), f"coc_cf_ch{chapter_id}.html")
    html = None
    try:
        req = urllib.request.Request(url, headers={"User-Agent": "Mozilla/5.0"})
        html = urllib.request.urlopen(req, timeout=8).read().decode("utf-8", "replace")
        try:
            with open(cache_path, "w", encoding="utf-8") as f:
                f.write(html)
        except Exception:
            pass
    except Exception:
        if os.path.exists(cache_path):
            with open(cache_path, "r", encoding="utf-8") as f:
                html = f.read()
    if not html:
        raise RuntimeError(f"Failed to fetch {url}")

    m_target = re.match(r"(\d+)-(\d+)$", display_name.strip())
    target_ch, target_st = (int(m_target.group(1)), int(m_target.group(2))) if m_target else (chapter_id, 0)

    matched_article = None
    for art_m in re.finditer(r'<article class="stage"[^>]*>(.*?)</article>', html, re.S):
        art = art_m.group(1)
        t_m = re.search(r'<h2 class="stage-title"[^>]*>.*?<a[^>]*>(.*?)</a>', art, re.S)
        if not t_m:
            continue
        title_txt = re.sub(r"<[^>]+>", "", t_m.group(1)).strip()
        rng_m = re.match(r"(\d+)-(\d+)\s*(?:[–\-]\s*(\d+)-(\d+))?", title_txt)
        if not rng_m:
            continue
        c1, s1 = int(rng_m.group(1)), int(rng_m.group(2))
        c2 = int(rng_m.group(3)) if rng_m.group(3) else c1
        s2 = int(rng_m.group(4)) if rng_m.group(4) else s1
        if (c1, s1) <= (target_ch, target_st) <= (c2, s2):
            matched_article = art
            break
    if not matched_article:
        raise RuntimeError(f"Formation for stage {display_name} not found on {url}")

    lineups = []
    for board_m in re.finditer(r'<div class="board"[^>]*>(.*?)</div>\s*(?:<div class="report"|<div class="board")', matched_article, re.S):
        board_html = board_m.group(1)
        cells = re.findall(r'<div class="cell([^"]*)"[^>]*>(.*?)</div>', board_html, re.S)
        if len(cells) != 25:
            continue
        units = []
        for idx, (cls, inner) in enumerate(cells):
            if "occupied" not in cls:
                continue
            sp_m = re.search(r'/sprites/([^"]+)\.png', inner)
            if not sp_m:
                continue
            row = (idx // 5) + 1
            col = (idx % 5) + 1
            slug = sp_m.group(1).lower()
            if slug.endswith("-glitter"):
                slug = slug[:-8]
            units.append((row, col, slug))
        if units:
            lineups.append(units)

    if not lineups:
        # Fallback if regex trailing delimiter missed single board
        cells = re.findall(r'<div class="cell([^"]*)"[^>]*>(.*?)</div>', matched_article, re.S)
        for start in range(0, len(cells) - (len(cells) % 25), 25):
            units = []
            for idx, (cls, inner) in enumerate(cells[start : start + 25]):
                if "occupied" in cls:
                    sp_m = re.search(r'/sprites/([^"]+)\.png', inner)
                    if sp_m:
                        slug = sp_m.group(1).lower()
                        if slug.endswith("-glitter"):
                            slug = slug[:-8]
                        units.append(((idx // 5) + 1, (idx % 5) + 1, slug))
            if units:
                lineups.append(units)
    return lineups


def build_slug_map(lua: LuaReader, cm: int) -> tuple[dict[str, int], dict[int, int]]:
    en_db = lua.lookup(cm, "LanguageDbEN")[2]
    ur_tbl = lua.lookup(lua.lookup(cm, "UnitRes")[2], "Table")[2]
    slug_to_tid = dict(SLUG_ALIASES)

    # Batch scan UnitRes keys 1..120
    for tid in range(1, 120):
        ur = lua.lookup(ur_tbl, tid)
        if not ur or (ur[1] & 0x0F) != 5:
            continue
        for evo in (1, 2, 3, 4):
            er = lua.lookup(ur[2], evo)
            if not er or (er[1] & 0x0F) != 5:
                continue
            zh_r = lua.lookup(er[2], 4)
            zh = lua.rstr(zh_r[2]) if zh_r and (zh_r[1] & 0x0F) == 4 else None
            if not zh:
                continue
            en_r = lua.lookup(en_db, zh)
            en = lua.rstr(en_r[2]) if en_r and (en_r[1] & 0x0F) == 4 else None
            if en:
                slug = re.sub(r"[^a-z0-9]+", "-", en.lower()).strip("-")
                slug_to_tid[slug] = tid

    # Read player pet power/ownership from PetModel.pets
    ed = lua.lookup(lua.G, "ed")[2]
    pm = lua.lookup(lua.lookup(ed, "PetController")[2], "petModel")[2]
    pets_tbl = lua.lookup(pm, "pets")[2]
    owned_gs: dict[int, int] = {}
    for _, _, vt, pv in lua.dump_arr(pets_tbl, 128):
        if (vt & 0x0F) == 5:
            tid_r = lua.lookup(pv, "tid")
            lvl_r = lua.lookup(pv, "level")
            gs_r = lua.lookup(pv, "gs")
            if tid_r and lvl_r and i64(struct.pack("<Q", lvl_r[2])) > 0:
                tid = i64(struct.pack("<Q", tid_r[2]))
                gs = i64(struct.pack("<Q", gs_r[2])) if gs_r else 0
                owned_gs[tid] = gs
    return slug_to_tid, owned_gs


def main() -> int:
    adb = find_adb()
    pid_out = subprocess.check_output([adb, "-s", SER, "shell", "pidof com.farlightgames.pgame.gp"]).decode().strip().split()
    if not pid_out:
        print("Game process not found", file=sys.stderr)
        return 1
    sh = AdbClient(adb, SER, pid_out[0])
    try:
        lua = LuaReader(sh)
        ed = lua.lookup(lua.G, "ed")[2]
        cm = lua.lookup(lua.lookup(ed, "ConfigMgr")[2], "configMap")[2]

        sbc = lua.lookup(ed, "StageBattleController")[2]
        st_r = lua.lookup(sbc, "stageID")
        stage_id = i64(struct.pack("<Q", st_r[2])) if st_r else 0
        if stage_id <= 0:
            sm = lua.lookup(lua.lookup(ed, "StageController")[2], "stageModel")[2]
            stage_id = i64(struct.pack("<Q", lua.lookup(sm, "_stageID")[2]))

        bus_r = lua.lookup(sbc, "battleUnitSystem")
        is_start_r = lua.lookup(bus_r[2], "isStartBattle") if bus_r and (bus_r[1] & 0x0F) == 5 else None
        in_combat = (is_start_r and is_start_r[1] == 0x11)

        vm = lua.lookup(ed, "ViewManager")[2]
        vs = lua.lookup(vm, "_viewStack")[2]

        def get_views() -> list[str]:
            out = []
            for _, _, _, v in lua.dump_arr(vs, 16):
                cls = lua.lookup(v, "class")
                if cls:
                    cn = lua.lookup(cls[2], "__cname")
                    if cn:
                        s = lua.rstr(cn[2])
                        if s:
                            out.append(s)
            return out

        views = get_views()
        top_view = views[-1] if views else ""
        if top_view == "ed.BattleView" or in_combat:
            in_combat = True
            stage_id += 1

        stage_tbl = lua.lookup(lua.lookup(cm, "Stage")[2], "Table")[2]
        row_r = lua.lookup(stage_tbl, stage_id)
        if not row_r:
            raise RuntimeError(f"Stage {stage_id} not found in Stage.Table")
        ch_id = i64(struct.pack("<Q", lua.lookup(row_r[2], 2)[2]))
        disp_name = lua.rstr(lua.lookup(row_r[2], 4)[2]) or f"{ch_id}-{stage_id}"

        lineups = fetch_stage_formations(ch_id, disp_name)
        slug_to_tid, owned_gs = build_slug_map(lua, cm)

        # Pick best lineup matching owned pets
        best_resolved = None
        best_missing = 999
        for lu in lineups:
            resolved = []
            missing = 0
            for row, col, slug in lu:
                tid = slug_to_tid.get(slug)
                if tid is None or tid not in owned_gs:
                    missing += 1
                    tid = tid if tid is not None else 0
                slot_id = (5 - row) * 5 + col
                resolved.append((row, col, slot_id, tid, slug))
            if missing < best_missing:
                best_missing = missing
                best_resolved = resolved

        # Fill any missing/unowned pet with highest-GS unused owned pet
        used_tids = {tid for _, _, _, tid, _ in best_resolved if tid > 0 and tid in owned_gs}
        avail_sorted = [tid for tid, _ in sorted(owned_gs.items(), key=lambda x: -x[1]) if tid not in used_tids]
        final_units = []
        for row, col, slot_id, tid, slug in best_resolved:
            if tid <= 0 or tid not in owned_gs:
                tid = avail_sorted.pop(0) if avail_sorted else tid
            if tid > 0:
                used_tids.add(tid)
                final_units.append((row, col, slot_id, tid, slug))

        # Locate BattleController.lineup.lineupDict[1].0.1.slotUnitKeys
        bc = lua.lookup(ed, "BattleController")[2]
        ld = lua.lookup(lua.lookup(bc, "lineup")[2], "lineupDict")[2]
        t_mode1 = lua.lookup(ld, 1)[2]
        t_0 = lua.lookup(t_mode1, 0)[2]
        t_team1 = lua.lookup(t_0, 1)[2]
        slots_r = lua.lookup(t_team1, "slotUnitKeys")
        slots_tbl = slots_r[2]

        # Restore any previously truncated slotUnitKeys pointers if needed
        bak_path = os.path.join(tempfile.gettempdir(), f"coc_slot_bak_{sh.pid}.json")
        slot_arr_raw = lua.sh.rm(slots_tbl, 32)
        alimit = u32(slot_arr_raw, 12)
        ap = u64(slot_arr_raw, 16)
        if os.path.exists(bak_path):
            try:
                bak = json.load(open(bak_path, "r"))
                restores = []
                for idx_s, entry_ptr in bak.items():
                    idx1 = int(idx_s)
                    if 1 <= idx1 <= alimit:
                        cur = lua.sh.rm(ap + (idx1 - 1) * 16, 16)
                        if (cur[8] & 0x0F) == 0:
                            restores.append((ap + (idx1 - 1) * 16, struct.pack("<QB", entry_ptr, 0x45)))
                lua.sh.wm_batch(restores)
            except Exception:
                pass

        cur_slots = lua.dump_arr(slots_tbl, 25)
        bak_save = {str(idx1): val for idx1, _, vt, val in cur_slots if (vt & 0x0F) == 5}
        if bak_save:
            try:
                existing = json.load(open(bak_path, "r")) if os.path.exists(bak_path) else {}
                existing.update(bak_save)
                json.dump(existing, open(bak_path, "w"))
            except Exception:
                pass

        cap = len(cur_slots)
        apply_units = final_units[:cap]
        writes: list[tuple[int, bytes]] = []
        for i, (row, col, slot_id, tid, slug) in enumerate(apply_units):
            entry_tbl = cur_slots[i][3]
            sid_n = lua.lookup(entry_tbl, "slotID")
            tid_n = lua.lookup(entry_tbl, "petTID")
            if sid_n:
                writes.append((sid_n[0], struct.pack("<qB", slot_id, 0x03)))
            if tid_n:
                writes.append((tid_n[0], struct.pack("<qB", tid, 0x03)))
        # Truncate tail slots cleanly with nil if formation has fewer units than current slots
        for j in range(len(apply_units), cap):
            slot_addr = cur_slots[j][1]
            writes.append((slot_addr + 8, bytes([0x00])))
        lua.sh.wm_batch(writes)

        wm_out = sh.cmd("wm size")
        wm_m = re.search(r"(\d+)x(\d+)", wm_out)
        sw, sh_px = (int(wm_m.group(1)), int(wm_m.group(2))) if wm_m else (540, 960)
        sx, sy = sw / 540.0, sh_px / 960.0

        if not in_combat:
            if top_view == "ed.StageBattlePrepareView":
                sh.cmd(f"input tap {int(50 * sx)} {int(920 * sy)}")
                for _ in range(20):
                    time.sleep(0.15)
                    cur_v = get_views()
                    if not cur_v or cur_v[-1] != "ed.StageBattlePrepareView":
                        break
                sh.cmd(f"input tap {int(270 * sx)} {int(875 * sy)}")
            elif top_view == "ed.WorldMapView":
                sh.cmd(f"input tap {int(270 * sx)} {int(875 * sy)}")

        msg = f"[{time.strftime('%H:%M:%S')}] OK stage={disp_name} ({stage_id}) combat={int(in_combat)} applied={len(apply_units)}/{len(final_units)} view={top_view}"
        print(msg)
        log_path = os.path.join(tempfile.gettempdir(), "coc_stage_sync.log")
        try:
            with open(log_path, "a", encoding="utf-8") as lf:
                lf.write(msg + "\n")
        except Exception:
            pass
        for row, col, slot_id, tid, slug in apply_units:
            print(f"  r{row}c{col} slot={slot_id:2d} tid={tid:2d} ({slug})")
        return 0
    finally:
        sh.close()


if __name__ == "__main__":
    sys.exit(main())

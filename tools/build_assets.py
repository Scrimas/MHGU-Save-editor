#!/usr/bin/env python3
"""Build the save editor's game-asset pack from a RomFS dump. Pure stdlib.

    build_assets.py [ROMFS] [OUT] [UPDATE] [DE]
    ROMFS  plain base-game RomFS image (default scratch/base_romfs.bin), or a folder
           holding its files extracted (nativeNX/...)
    OUT    output folder (default app/assets/gen; gitignored, never commit it:
           it holds Capcom's icons and text)
    UPDATE folder holding the 1.4 update's RomFS files extracted loose (nativeNX/...;
           default scratch/rom): the Chinese text, which only the update has
    DE     the items and gear a MHGU Definitive Edition release adds (that repo's
           tools/editor_export.py RELEASE): added to the tables and texts below, so
           its IDs are named like GU's; marked as the mod's (de_items, a piece's
           "de"), which the editor offers on the mod's saves only; so are the items and
           gear GU has without a name, which it names (MHXX's collaborations);
           de_quests, the release's quest list its save files split by, de_quest_info,
           their stars and titles, and de_events, the titles of GU's unused event
           quests it serves

Writes:
  names.json       item, equipment, skill, monster, Palico support move and skill names; Guild
                   Card title words, scenes and poses; Lab upgrades, Jukebox songs, supply
                   drop sets, pet costumes, Gallery movies and Hunter's Notes tips; quest
                   titles, objectives, subquests and
                   stage names (data/quest-info.csv); item icon / colour / rarity and
                   pouch carry limit; palettes; equipment type icons; icon cell positions
                   on items.png
  names.<code>.json  the same names in French, German, Italian, Spanish and Traditional and
                   Simplified Chinese (fr de it es zh_TW zh_CN), from the game's own text
  items.png        the grayscale item icon sheet (HD_cmn_icon_GSM); the editor tints it
  monsters/<i>.png 72x72 icon per save monster index 1-137
  awards/<b>.png   48x48 Guild Card award icon per award bit

Where things are (all CONFIRMED visually or against a real save unless noted):
  textures   eng/GUI/99_texture/*.tex, TEX v0xA0, Tegra block-linear; RGBA8 / BC1 / BC3 / BC4
  tables     loc/arc/resident.arc table\\* (f32 version, u32 count, packed records)
  text       eng/arc/resident_eng.arc eng\\table\\*_eng (GMD, names at even indices);
             fre ger ita spa the same; monster names eng\\GUI\\06_msg\\monsterName_eng
             (variants named like their base: see HUB_VARIANTS, FATALIS_VARIANTS);
             Guild Card texts loose in <lang>/table/ (guild_card); chT chS (update only)
             elsewhere, see Update
Tables the game builds in code (EXE, v1.4 main) are copied below with their addresses.
"""
import csv, glob, json, os, re, struct, sys, zlib

# the Definitive Edition export (DE above); empty: GU's own tables only
DE = {'release': '', 'langs': [], 'items': [], 'tables': {}, 'texts': {}, 'quests': [], 'quest_info': [], 'monsters': [],
      'fills': {}, 'events': []}


def de_tables(res):
    """The mod's records appended to those of GU's tables `res` (path -> table file, one
    arc's) holds; returns GU's own record count of each table it grew."""
    gu = {}
    for path, blocks in ((p, b) for p, b in DE['tables'].items() if p in res):
        d = bytearray(res[path])
        n = struct.unpack_from('<I', d, 4)[0]
        gu[path] = n
        for base, size, h in blocks:
            # the module appends a block only to a table holding exactly `base` records
            assert base == n and (len(d) - 8) == n * size, (path, base, n, size, len(d))
            d += bytes.fromhex(h)
            n += len(h) // 2 // size
        struct.pack_into('<I', d, 4, n)
        res[path] = bytes(d)
    return gu


def de_text(strs, name, lang):
    """GMD strings `strs` of text `name` in game language `lang` with the mod's appended, and
    its text for GU's unnamed entries (Western languages only: GU's Chinese has them)"""
    for base, text in DE['texts'].get(name, []):
        assert len(strs) == base, (name, lang, len(strs), base)
        strs = strs + text[DE['langs'].index(lang)]
    if lang not in UPDATE_LANGS:
        strs = list(strs)
        for i, text in DE['fills'].get(name, {}).items():
            strs[int(i)] = text[DE['langs'].index(lang)]
    return strs


def de_named(name, per):
    """The IDs GU has without a name in text `name` (`per` strings each) that the mod names"""
    return {int(i) // per for i in DE['fills'].get(name, {})}

# ---------------------------------------------------------------- containers
class RomFS:
    def __init__(s, path):
        s.f = open(path, 'rb')
        h = struct.unpack('<10Q', s._rd(0, 80))
        s.dm = s._rd(h[3], h[4]); s.fm = s._rd(h[7], h[8]); s.data = h[9]
        s.files = {}
        s._walk(0, '')

    def _rd(s, o, n):
        s.f.seek(o); return s.f.read(n)

    def _walk(s, doff, path):
        _, _, child, fil, _, nl = struct.unpack_from('<6I', s.dm, doff)
        p = path + '/' + s.dm[doff + 24:doff + 24 + nl].decode() if doff else ''
        f = fil
        while f != 0xFFFFFFFF:
            _, fs, off, sz, _, nl2 = struct.unpack_from('<IIQQII', s.fm, f)
            s.files[p + '/' + s.fm[f + 32:f + 32 + nl2].decode()] = (s.data + off, sz)
            f = fs
        c = child
        while c != 0xFFFFFFFF:
            s._walk(c, p)
            c = struct.unpack_from('<I', s.dm, c + 4)[0]

    def read(s, name):
        o, n = s.files[name]; return s._rd(o, n)


class Folder:
    """A RomFS extracted to a folder, read like the image."""
    def __init__(s, root):
        s.root = root

    def read(s, name):
        with open(os.path.join(s.root, name.lstrip('/')), 'rb') as f:
            return f.read()


def arc(d):
    """{entry name (backslash path, no extension): bytes}"""
    assert d[:4] == b'ARC\0'
    n = struct.unpack_from('<H', d, 6)[0]; out = {}
    for i in range(n):
        e = d[0xC + i * 0x50:0xC + (i + 1) * 0x50]
        name = e[:64].split(b'\0')[0].decode()
        _, cs, ds, off = struct.unpack_from('<4I', e, 64)
        raw = d[off:off + cs]
        out[name] = zlib.decompress(raw) if (cs != ds & 0x1FFFFFFF or raw[:1] == b'\x78') else raw
    return out


def gmd(d):
    assert d[:4] == b'GMD\0'
    sc, ss = struct.unpack_from('<I', d, 0x18)[0], struct.unpack_from('<I', d, 0x20)[0]
    return [x.decode('utf-8', 'replace') for x in d[len(d) - ss:].split(b'\0')[:sc]]


class Update:
    """The text of a language only the 1.4 update has (chT, chS), from its RomFS files
    extracted loose under `root`. Read like the base game's: `read` takes a RomFS path,
    indexing an entry name of resident_<lang>.arc. The base game keeps loose what the update
    puts in its archives: <lang>/GUI/06_msg and most tables are entries of <lang>/arc/**.arc
    (resident, title, result, village/common, ...), a quest's text is in
    loc/arc/quest/q<id>.arc; the item, equipment and skill tables are loose in <lang>/table/."""
    def __init__(s, root, lang):
        s.root, s.e = root, {}
        for p in sorted(glob.glob(os.path.join(root, 'nativeNX', lang, 'arc', '**', '*.arc'), recursive=True)):
            for k, v in arc(open(p, 'rb').read()).items():
                s.e.setdefault(k, v)

    def __getitem__(s, k):
        return s.e[k] if k in s.e else s.read('/nativeNX/%s.gmd' % k.replace('\\', '/'))

    def read(s, name):
        p = os.path.join(s.root, name.lstrip('/'))
        if os.path.exists(p):
            return open(p, 'rb').read()
        q = re.fullmatch(r'/nativeNX/(\w+)/quest/questData/questData_(\d{7})_\w+\.gmd', name)
        if q:
            a = arc(open(os.path.join(s.root, 'nativeNX', 'loc', 'arc', 'quest', 'q%s.arc' % q[2]), 'rb').read())
            return a['%s\\quest\\questData\\questData_%s_%s' % (q[1], q[2], q[1])]
        return s.e[name[len('/nativeNX/'):-len('.gmd')].replace('/', '\\')]

# ---------------------------------------------------------------- textures
def _c565(c):
    return ((c >> 11) * 255 // 31, ((c >> 5) & 63) * 255 // 63, (c & 31) * 255 // 31)

def _cols(b, four):
    c0, c1 = struct.unpack_from('<HH', b, 0); p0, p1 = _c565(c0), _c565(c1)
    if c0 > c1 or four:
        return [p0 + (255,), p1 + (255,), tuple((2 * x + y) // 3 for x, y in zip(p0, p1)) + (255,),
                tuple((x + 2 * y) // 3 for x, y in zip(p0, p1)) + (255,)]
    return [p0 + (255,), p1 + (255,), tuple((x + y) // 2 for x, y in zip(p0, p1)) + (255,), (0, 0, 0, 0)]

def _ramp(a0, a1):
    if a0 > a1: return [a0, a1] + [(a0 * (7 - i) + a1 * i) // 7 for i in range(1, 7)]
    return [a0, a1] + [(a0 * (5 - i) + a1 * i) // 5 for i in range(1, 5)] + [0, 255]

def _bc1(b):
    c = _cols(b, False); ci = struct.unpack_from('<I', b, 4)[0]
    return [c[(ci >> 2 * i) & 3] for i in range(16)]

def _bc3(b):
    al = _ramp(b[0], b[1]); ai = int.from_bytes(b[2:8], 'little')
    c = _cols(b[8:16], True); ci = struct.unpack_from('<I', b, 12)[0]
    return [c[(ci >> 2 * i) & 3][:3] + (al[(ai >> 3 * i) & 7],) for i in range(16)]

def _bc4(b):
    al = _ramp(b[0], b[1]); ai = int.from_bytes(b[2:8], 'little')
    return [(255, 255, 255, al[(ai >> 3 * i) & 7]) for i in range(16)]

def _bh(units):
    bh = 1
    while bh < 16 and bh * 8 < units: bh *= 2
    return bh

def _bl(x, y, wbytes, bpe, bh):
    """Tegra X1 block-linear address of element (x, y)."""
    gw = (wbytes + 63) // 64
    gob = (y // (8 * bh)) * 512 * bh * gw + (x * bpe // 64) * 512 * bh + (y % (8 * bh) // 8) * 512
    x *= bpe
    return gob + ((x % 64) // 32) * 256 + ((y % 8) // 2) * 64 + ((x % 32) // 16) * 32 + (y % 2) * 16 + (x % 16)

def tex_decode(d):
    """TEX v0xA0 -> Img of mip 0. d1 = u32 @8: width (bits 6-18), height (19-31); format = byte 1 of u32 @12."""
    assert d[:4] == b'TEX\0'
    d1, d2 = struct.unpack_from('<II', d, 8)
    w, h, fmt = (d1 >> 6) & 0x1FFF, d1 >> 19, (d2 >> 8) & 0xFF
    data = d[0x18:]; out = bytearray(w * h * 4)
    if fmt == 0x07:
        BH = _bh(h)
        for y in range(h):
            for x in range(w):
                o = _bl(x, y, w * 4, 4, BH); out[(y * w + x) * 4:(y * w + x) * 4 + 4] = data[o:o + 4]
    else:
        bpe, fn = {0x13: (8, _bc1), 0x17: (16, _bc3), 0x19: (8, _bc4)}[fmt]
        bw, bhb = (w + 3) // 4, (h + 3) // 4; BH = _bh(bhb)
        for by in range(bhb):
            for bx in range(bw):
                o = _bl(bx, by, bw * bpe, bpe, BH)
                for i, p in enumerate(fn(data[o:o + bpe])):
                    x, y = bx * 4 + i % 4, by * 4 + i // 4
                    if x < w and y < h: out[(y * w + x) * 4:(y * w + x) * 4 + 4] = bytes(p)
    im = Img(w, h); im.px = out; return im


class Img:
    def __init__(s, w, h):
        s.w, s.h = w, h; s.px = bytearray(w * h * 4)

    def crop(s, x, y, w, h):
        o = Img(w, h)
        for j in range(h):
            if 0 <= y + j < s.h:
                x0, x1 = max(x, 0), min(x + w, s.w)
                if x1 > x0:
                    o.px[(j * w + x0 - x) * 4:(j * w + x1 - x) * 4] = s.px[((y + j) * s.w + x0) * 4:((y + j) * s.w + x1) * 4]
        return o

    def save(s, path):
        raw = b''.join(b'\0' + bytes(s.px[y * s.w * 4:(y + 1) * s.w * 4]) for y in range(s.h))
        ch = lambda t, d: struct.pack('>I', len(d)) + t + d + struct.pack('>I', zlib.crc32(t + d))
        with open(path, 'wb') as f:
            f.write(b'\x89PNG\r\n\x1a\n' + ch(b'IHDR', struct.pack('>IIBBBBB', s.w, s.h, 8, 6, 0, 0, 0))
                    + ch(b'IDAT', zlib.compress(raw, 9)) + ch(b'IEND', b''))

# ---------------------------------------------------------------- EXE tables
# monster index - 1 -> icon id; icon // 98 = sheet (micon00 / micon01), cell icon % 98, 7 columns
# of 72 px. u32[137] at 0x162e7f8 (getter 0x560ca4, cell rect 0x560ab8).
MONSTER_ICON = list(range(105)) + [109] * 7 + [119, 120, 121, 132, 122, 41, 41, 41, 136, 123, 124, 125, 126,
                127, 128, 129, 137, 133, 135, 134, 140, 138, 139, 131, 130]
# large (48 px) copy of the item sheet: icon < 95 on a grid of 10 from (0, 416); 95-106 listed
# (param table 0x162e610, list 0x162e1a0, 3DS units doubled for HD at 0x560ba8).
ITEM_ICON_EXTRA = [(240, 848), (288, 848), (336, 848), (384, 848), (0, 896), (48, 896),
                   (288, 608), (288, 608), (288, 608), (288, 608), (432, 848), (96, 896)]
# item colour palette, mIconCol 0-16, 0xAABBGGRR (built by 0x562060, read by 0x560d3c)
PALETTE = [0xfff5f5f5, 0xff5c50e1, 0xff83bf69, 0xffffbb9f, 0xff65cff7, 0xffd1a3c3, 0xfff0df9b, 0xff659af7,
           0xff9d88f8, 0xff6dd5ad, 0xffaaaaaa, 0xff2e97c1, 0xffc7eb57, 0xff3b8955, 0xff000099, 0xff993300,
           0xff660066]
# rarity colours, index mRare = rarity - 1 (0x18994b4, read by 0x560ef0)
RARITY = [0xffe6e6e6, 0xfff292b0, 0xff5ed5de, 0xff9e8ee8, 0xff73c76f, 0xfff88e70, 0xff5a56da, 0xffac9e4c,
          0xff5d8cee, 0xffbd45ff, 0xffff007d]
# equipment box type -> item icon id (u8[25] at 0x162e7dc, 0x560c5c)
EQUIP_ICON = [46, 70, 71, 73, 72, 74, 75, 55, 57, 59, 61, 65, 63, 63, 56, 67, 62, 66, 58, 60, 68, 69, 76, 78, 79]

rgb = lambda c: [c & 255, (c >> 8) & 255, (c >> 16) & 255]


def item_rect(icon):
    if icon < 95: return (icon % 10) * 48, 416 + (icon // 10) * 48
    return ITEM_ICON_EXTRA[icon - 95] if icon - 95 < len(ITEM_ICON_EXTRA) else (288, 608)


def main(romfs, out, update, de=None):
    if de:
        DE.update(json.load(open(de, encoding='utf-8')))
    R = Folder(romfs) if os.path.isdir(romfs) else RomFS(romfs)
    for sub in ('monsters', 'awards'):
        os.makedirs(os.path.join(out, sub), exist_ok=True)
    P = lambda *a: os.path.join(out, *a)
    res = arc(R.read('/nativeNX/loc/arc/resident.arc'))
    gu = de_tables(res)
    reng = arc(R.read('/nativeNX/eng/arc/resident_eng.arc'))
    T = '/nativeNX/eng/GUI/99_texture/'
    tex = lambda n: tex_decode(R.read(T + n + '.tex'))
    names = {}

    # monsters
    mic = [tex('HD_cmn_micon00_BM_MQ_NOMIP'), tex('HD_cmn_micon01_BM_MQ_NOMIP')]
    for i, ic in enumerate(MONSTER_ICON):
        sh, c = divmod(ic, 98)
        mic[sh].crop((c % 7) * 72, (c // 7) * 72, 72, 72).save(P('monsters', '%d.png' % (i + 1)))

    # items: itemData 44-B records (+4 type, +5 rarity - 1, +6 pouch carry limit, +0x10 icon,
    # +0x11 colour). Carry: Potion 10, Max Potion 2, Ancient Potion 1, Pierce S Lv1 60, Crag S 9
    tex('HD_cmn_icon_GSM_NOMIP').save(P('items.png'))
    inames = de_text(gmd(reng['eng\\table\\itemData_eng']), 'itemData', 'eng')[0::2]
    d = res['table\\itemData']; n = struct.unpack_from('<I', d, 4)[0]
    names['items'] = [inames[i] if i < len(inames) else '' for i in range(n)]
    names['item_icons'] = {}
    names['item_carry'] = []
    for i in range(n):
        r = d[8 + i * 44:8 + i * 44 + 44]
        names['item_icons'][str(i)] = [r[0x10], r[0x11] % 17, r[5] + 1]
        names['item_carry'].append(r[6])
    # GU's DUMMY slots the mod fills (its items.c: carry 99)
    for it in DE['items']:
        names['items'][it['id']] = it['names'][0]
        names['item_icons'][str(it['id'])] = [it['icon'], it['colour'] % 17, it['rarity']]
        names['item_carry'][it['id']] = 99
    names['de_items'] = sorted({it['id'] for it in DE['items']} | de_named('itemData', 2) | set(range(gu.get('table\\itemData', n), n)))
    names['de_release'] = DE['release']
    # the quest list entries that are the mod's: its save files split by them
    names['de_quests'] = DE['quests']
    # those quests on the editor's quest pages: questData star, English board title (none for
    # one the mod dropped: only its list entry stays)
    info = {q['id']: q for q in DE['quest_info']}
    names['de_quest_info'] = [{'index': i, 'id': q, 'star': info[q]['star'], 'title': info[q]['titles'][DE['langs'].index('eng')]}
                              for i, q in DE['quests'] if q in info]
    names['de_events'] = {str(q['id']): q['titles'][DE['langs'].index('eng')] for q in DE['events']}
    # the mod's Smithy rows (create records appended to arc/facility/blacksmith.arc's
    # tables, tools/smithy_lists.py): per list, how many, and for armor the ID slots each
    # record fills
    bs = arc(R.read('/nativeNX/arc/facility/blacksmith.arc'))
    de_tables(bs)
    assert set(DE['tables']) <= set(res) | set(bs), set(DE['tables']) - set(res) - set(bs)
    lists = {'decoCreate': ['deco'], 'otWeaponCreate': ['palico:weapon'], 'otArmorCreate': ['palico:helm', 'palico:mail']}
    lists.update({'weaponCreateW%02d' % w: ['weapon:%d' % w] for w in range(15)})
    lists.update({'armorCreateA%02d' % p: ['armor:%d' % (p + 1)] for p in range(5)})
    names['de_smithy'] = {}
    for t, ls in lists.items():
        recs = [bytes.fromhex(h)[k:k + size] for _, size, h in DE['tables'].get('table\\' + t, [])
                for k in range(0, len(h) // 2, size)]
        ids = [sum(1 for k in range(4) if struct.unpack_from('<H', r, 2 * k)[0]) for r in recs] if t.startswith('armor') else []
        for l in ls:
            if recs:
                names['de_smithy'][l] = {'records': len(recs), 'ids': ids}
    names['palette'] = [rgb(c) for c in PALETTE]
    names['rarity_colors'] = [[200, 200, 200]] + [rgb(c) for c in RARITY]     # index = rarity
    names['icon_rects'] = [list(item_rect(k)) for k in range(107)]
    names['icon_cell'] = 48
    names['equip_icons'] = {str(t): ic for t, ic in enumerate(EQUIP_ICON) if t}

    # weapons: box type 7 + NN uses weaponNNBaseData (NN 0-14, no 05), box ID = record index;
    # byte 9 maxLv, 10 maxLvForLimit, 11 mRare. Three names per tree (base / final / ultimate
    # form, 0x126dd8). Keyed by NN.
    names['weapons'] = {}
    for w in [0, 1, 2, 3, 4, 6, 7, 8, 9, 10, 11, 12, 13, 14]:
        cls = w
        b = res['table\\weapon%02dBaseData' % w]; cnt = struct.unpack_from('<I', b, 4)[0]; st = (len(b) - 8) // cnt
        nm = de_text(gmd(reng['eng\\table\\weapon%02dMsgData_eng' % w]), 'weapon%02dMsgData' % w, 'eng')[0::2]
        # decoration slots per level: weaponNNLevelData records (stride per class), +4 weapon
        # ID, +5 level, last byte slots. DERIVED: every decorated weapon of 79 saves fits,
        # Dual Blades and Gunlance ones exactly
        lv = res['table\\weapon%02dLevelData' % w]; lc = struct.unpack_from('<I', lv, 4)[0]; ls = (len(lv) - 8) // lc
        slots = {}
        for r in (lv[8 + ls * j:8 + ls * (j + 1)] for j in range(lc)):
            slots.setdefault(r[4], {})[r[5]] = r[ls - 1]
        names['weapons'][str(cls)] = [
            {'id': k, 'name': nm[3 * k], 'names': nm[3 * k:3 * k + 3], 'rarity': b[8 + k * st + 11] + 1,
             'max_lv': b[8 + k * st + 9], 'lim': b[8 + k * st + 10],
             'level_slots': [slots.get(k, {}).get(n, 0) for n in range(1, max(slots.get(k, {0: 0})) + 1)]}
            for k in range(cnt)]
        # the mod's trees: a line's weapons are the levels of its first record, level k + 1
        # named by record head + k; the records behind it stay for older saves, never made
        first = gu.get('table\\weapon%02dBaseData' % w, cnt)
        for p in names['weapons'][str(cls)][first:]:
            levels = p['max_lv'] + p['lim']
            if levels > 1:
                p['tree'] = True
                p['names'] = tree_names(nm, p['id'], levels)
            elif p['name'] == 'DUMMY':
                p['retired'] = True
                p['name'] = p['names'][1]
    # armor: armorSeriesData 127-B records, armor ID = series index; bytes 6-10 parts present,
    # 13/14 male/female, 103 mRare; names entry 10k + part - 1. 15/16 Blademaster / Gunner
    # of the series (Hunter's Helm 1/0, Hunter's Cap 0/1, Leather 1/1), but every head is
    # worn by both: the game shows Blade/Gunner on the heads of Blademaster-only series
    # (CONFIRMED in game 2026-10-16, Silver Solhelm Z). 108 + part - 1 decoration slots
    # (every decorated armor piece of 79 saves fills them exactly; CONFIRMED in game
    # 2026-10-16 on five pieces of 1-3 slots)
    a = res['table\\armorSeriesData']; cnt = struct.unpack_from('<I', a, 4)[0]
    an = de_text(gmd(reng['eng\\table\\armorSeriesData_eng']), 'armorSeriesData', 'eng')
    names['armor'] = {}
    for p in range(5):
        names['armor'][str(p + 1)] = [
            {'id': k, 'name': an[10 * k + p], 'rarity': a[8 + k * 127 + 103] + 1,
             'male': a[8 + k * 127 + 13], 'female': a[8 + k * 127 + 14],
             'blade': 1 if p == 0 else a[8 + k * 127 + 15], 'gunner': 1 if p == 0 else a[8 + k * 127 + 16],
             'slots': a[8 + k * 127 + 108 + p]}
            for k in range(cnt) if a[8 + k * 127 + 6 + p]]
    # the mod's pieces: past GU's own records, or named by it
    def mark(pieces, table, named):
        for p in pieces:
            if p['id'] >= gu.get('table\\' + table, 1 << 30) or p['id'] in named:
                p['de'] = True
    for cls, pieces in names['weapons'].items():
        mark(pieces, 'weapon%02dBaseData' % int(cls), de_named('weapon%02dMsgData' % int(cls), 6))
    for pieces in names['armor'].values():
        mark(pieces, 'armorSeriesData', de_named('armorSeriesData', 10))
    # decorations: decoData 5-B records [size, skill, points, skill, points], record k =
    # item 2638 + k (sizes match every "Jwl N" name). DERIVED
    dd = res['table\\decoData']
    names['decos'] = [[2638 + k, dd[8 + 5 * k]] for k in range(struct.unpack_from('<I', dd, 4)[0])
                      if names['items'][2638 + k] not in ('', 'DUMMY')]
    # Palico gear (box types 22 weapon, 23 head, 24 body): box ID = otWeaponData /
    # otArmorData record; names 2k (weapons), 4k head and 4k + 1 body (armor). DERIVED
    # (the starter box of a new save reads Bone Wedge, Acorn Helm / Mail, Bherna Staff).
    # Rarity - 1: weapons byte 22 of 31, armor byte 7 of 33. DERIVED (0-10 like mRare; 469
    # of 470 armor pieces share a rarity with a weapon of their series, weapon byte 4 =
    # armor byte 6)
    ow = res['table\\otWeaponData']; oa = res['table\\otArmorData']
    wn = de_text(gmd(reng['eng\\table\\otWeaponData_eng']), 'otWeaponData', 'eng')
    names['palico_weapons'] = [{'id': k, 'name': wn[2 * k], 'rarity': ow[8 + k * 31 + 22] + 1} for k in range(1, len(wn) // 2)]
    on = de_text(gmd(reng['eng\\table\\otArmorData_eng']), 'otArmorData', 'eng')
    names['palico_armor'] = {str(23 + p): [{'id': k, 'name': on[4 * k + p], 'rarity': oa[8 + k * 33 + 7] + 1} for k in range(1, len(on) // 4)]
                             for p in range(2)}
    mark(names['palico_weapons'], 'otWeaponData', de_named('otWeaponData', 2))
    for pieces in names['palico_armor'].values():
        mark(pieces, 'otArmorData', de_named('otArmorData', 4))
    am = res['table\\amuletData']; amn = gmd(reng['eng\\table\\amuletData_eng'])[0::2]
    names['talismans'] = [{'id': k, 'name': amn[k], 'rarity': am[8 + k * 9 + 8] + 1}
                          for k in range(struct.unpack_from('<I', am, 4)[0])]
    names['skills'] = gmd(reng['eng\\table\\skillTypeData_eng'])[0::2]
    # skills a tree activates (data/skill-trees.csv): skillData record k -> entry 2k
    names['skill_names'] = gmd(reng['eng\\table\\skillData_eng'])[0::2]
    # Palico support moves: name and description pairs, move ID k -> entry 2k
    # (0 "(No Move)"; the Palico record's learned slots use 57 for none). DERIVED
    names['support_moves'] = gmd(reng['eng\\otomo\\support\\spt_act_base_eng'])[0::2]
    # Palico skills (rOtSkill), name and description pairs: skill ID k -> entry 2k (0 "No
    # Skill"; the record's learned slots use 96 for none). 21 "Support Move +1" is the one
    # the equip limit counts (0xe8478). DERIVED
    names['palico_skills'] = de_text(gmd(reng['eng\\table\\ot_skl_eng']), 'ot_skl', 'eng')[0::2]
    # Palico coats, byte +6 of the record's look block (Felyne, Melynx, Striped, Monotone,
    # Two-tone, Calico, Tabby: the 7 models of otomo/mod/skin): OtMenuMsg 17-23. DERIVED
    names['palico_coats'] = gmd(reng['eng\\table\\OtMenuMsg_eng'])[17:24]
    names.update(guild_card(R, 'eng'))
    names.update(unlock_names(R, 'eng'))

    # Guild Card awards: bit i -> cell i, 10 x 48 px; 0-99 lby_deco, 100+ lby_deco2
    aw = [tex('HD_lby_deco_BM_MQ_NOMIP'), tex('HD_lby_deco2_BM_MQ_NOMIP')]
    for i in range(132):
        s, c = divmod(i, 100)
        aw[s].crop((c % 10) * 48, (c // 10) * 48, 48, 48).save(P('awards', '%d.png' % i))

    eng = text(R, reng, 'eng')
    for k in ('monsters', 'quest_text', 'stages'):
        names[k] = eng[k]
    json.dump(names, open(P('names.json'), 'w'), ensure_ascii=False, separators=(',', ':'))
    # the same names in the game's other languages, in the same order
    for code, lang in LANGS.items():
        if lang in UPDATE_LANGS:
            if not os.path.isdir(os.path.join(update, 'nativeNX', lang)):
                print('no %s text in %s: names.%s.json skipped (English names show)' % (lang, update, code))
                continue
            src = rl = Update(update, lang)
        else:
            src, rl = R, arc(R.read('/nativeNX/%s/arc/resident_%s.arc' % (lang, lang)))
        json.dump(text(src, rl, lang, names), open(P('names.%s.json' % code), 'w'), ensure_ascii=False, separators=(',', ':'))
    print('asset pack ->', out)


# Interface language code (app/gui/src/i18n.rs) -> the game's language folder.
LANGS = {'fr': 'fre', 'de': 'ger', 'it': 'ita', 'es': 'spa', 'zh_TW': 'chT', 'zh_CN': 'chS'}
# The languages only the 1.4 update has (read through Update).
UPDATE_LANGS = ('chT', 'chS')

# Variants monsterName names like their base monster. Four have their own name in the
# Hunters Hub objective list (<lang>/GUI/06_msg/NetworkVillage_<lang>.gmd), right after
# their base: save index -> (list entry, base save index). DERIVED
HUB_VARIANTS = {23: (159, 22), 36: (90, 35), 126: (151, 53), 128: (113, 60)}
# Crimson and Old Fatalis (save index 119, 120) are only named in sentences (Guild Card
# titles GC_Title_1 2411 / 2415, quest titles questData_0011457, 0090018-19); these are
# those names in the nominative singular. DERIVED
FATALIS_VARIANTS = {'eng': ('Crimson Fatalis', 'Old Fatalis'), 'fre': ('Fatalis rouge', 'Fatalis ancien'),
                    'ger': ('Karmesinroter Fatalis', 'Alter Fatalis'), 'ita': ('Fatalis cremisi', 'Fatalis antico'),
                    'spa': ('Fatalis Carmesí', 'Fatalis Ancestral'),
                    # the Chinese monsterName has them (entries 118, 119)
                    'chT': ('紅龍', '祖龍'), 'chS': ('红龙', '祖龙')}


def guild_card(R, lang):
    """Guild Card texts of one language, by ID: gc_words (GC_Title_1, 1309 words, then
    their descriptions), gc_links (GC_Title_2, 121 words for the title's middle field),
    gc_scenes (GC_background, 136, then descriptions), gc_poses (GuildCardMsg 235-256:
    Stand … Beam Fire, 22). The counts match the unlock maps of S +0x9d0, +0xbbc, +0xbec,
    +0xc64 (docs/11-save-map.md). DERIVED"""
    g = lambda n: de_text(gmd(R.read('/nativeNX/%s/table/%s_%s.gmd' % (lang, n, lang))), n, lang)
    return {'gc_words': g('GC_Title_1')[:1309], 'gc_links': g('GC_Title_2')[:121],
            'gc_scenes': g('GC_background')[:136], 'gc_poses': g('GuildCardMsg')[235:257]}


# Gallery movie (S +0x970 bit) -> Lb_GalleryMsg entry (Room Service table 0x1650b50), and
# Hunter's Notes tip (S +0x35ac bit) -> HN_HunterTipsMsg title (tip IDs at 0x1631e74)
GALLERY = [0, 5, 6, 4, 2, 1, 3, 14, 15, 16, 17, 22, 24, 26]
TIPS = [64, 70, 71, 72, 85, 99, 108, 160, 139, 140, 154, 102, 143, 152, 86, 87]


def unlock_names(R, lang):
    """Names of the unlock maps of data/unlock-lists.csv, by bit (tools/unlock_lists.py):
    lab (researchReinforce, name 2k), songs (ResultMsg 143-156, the Jukebox's message
    table 0x1650394), supply (otodokeSetList), pet_costumes (Lb_PetMsg 20 + costume),
    gallery and tips (tables above). DERIVED"""
    g = lambda n: gmd(R.read('/nativeNX/%s/table/%s_%s.gmd' % (lang, n, lang)))
    gal, tips = g('Lb_GalleryMsg'), g('HN_HunterTipsMsg')
    return {'lab': g('researchReinforce')[0::2][:69], 'songs': g('ResultMsg')[143:157],
            'supply': g('otodokeSetList')[:25], 'pet_costumes': g('Lb_PetMsg')[20:60],
            'gallery': [gal[i] for i in GALLERY], 'tips': [tips[i] for i in TIPS]}


def tree_names(nm, head, levels):
    """The names of tree weapon `head` by level, of the class's names `nm` (3 a weapon): its
    own, then each record behind it at its only, so last, level."""
    return [nm[3 * head]] + [nm[3 * (head + k) + 1] for k in range(1, levels)]


def quest_text(R, lang):
    """Quest board texts of one language (tools/quest_info.py): quest_text, quest ID ->
    [main objective, subquest] (questData entries 4 and 6; "" without a subquest, which is
    a subquest reward of 0), quest_names, quest ID -> board title (entry 0; the mod's
    quests' from its export), and stages, stage ID -> the board's Locale name (questMessage
    entry per quest_info.STAGE_TEXT)."""
    from quest_info import STAGE_TEXT
    nl = lambda s: s.replace('\r\n', '\n')
    loc = gmd(R.read('/nativeNX/%s/GUI/06_msg/questMessage_%s.gmd' % (lang, lang)))
    quests = {}
    names = {str(q['id']): q['titles'][DE['langs'].index(lang)] for q in DE['quest_info']}
    with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'data', 'quest-info.csv')) as f:
        for r in csv.DictReader(f):
            t = gmd(R.read('/nativeNX/%s/quest/questData/questData_%07d_%s.gmd' % (lang, int(r['quest_id']), lang)))
            quests[r['quest_id']] = [nl(t[4]), nl(t[6]) if int(r['sub_reward']) else '']
            names[r['quest_id']] = t[0]
    for q in DE['events']:
        names[str(q['id'])] = (q['titles'][DE['langs'].index(lang)] if lang not in UPDATE_LANGS else
                               gmd(R.read('/nativeNX/%s/quest/questData/questData_%07d_%s.gmd' % (lang, q['id'], lang)))[0])
    return {'quest_text': quests, 'quest_names': names, 'stages': {str(k): loc[e] for k, e in STAGE_TEXT.items()}}


def text(R, r, lang, eng=None):
    """The names of one language from its resident_<lang>.arc `r` (and the variant monster
    names from RomFS `R`), entry for entry like the English names.json `eng` (the piece
    lists keep only the real IDs, so they follow it):
      items, skills, skill_names, support_moves, palico_skills, palico_coats, monsters
                  lists by ID
                  (monsters: save index - 1)
      weapons     class -> [[base, final, ultimate] per English piece] (a tree's: per level)
      armor, palico_armor   part -> [name per English piece]
      palico_weapons, talismans   [name per English piece]
      gc_words, gc_links, gc_scenes, gc_poses   lists by ID (guild_card)
      lab, songs, supply, pet_costumes, gallery, tips   lists by bit (unlock_names)
      quest_text, quest_names, stages   by quest / stage ID (quest_text)"""
    g = lambda n: de_text(gmd(r['%s\\%s_%s' % (lang, n, lang)]), n.split('\\')[-1], lang)
    out = {'items': g('table\\itemData')[0::2], 'skills': g('table\\skillTypeData')[0::2],
           'skill_names': g('table\\skillData')[0::2],
           'support_moves': g('otomo\\support\\spt_act_base')[0::2], 'palico_skills': g('table\\ot_skl')[0::2],
           'palico_coats': g('table\\OtMenuMsg')[17:24],
           'monsters': g('GUI\\06_msg\\monsterName')}
    # monsterName whole (save monster index i = entry i - 1; past them the mod's monsters by
    # entry, core monsters::DE_MONSTERS): its NAME sections rename GU's 'dummy' entries
    for mon in DE['monsters']:
        if 'name' in mon:
            out['monsters'][mon['name']['entry']] = mon['name']['name'][DE['langs'].index(lang)]
    for it in DE['items']:
        out['items'][it['id']] = it['names'][DE['langs'].index(lang)]
    out.update(guild_card(R, lang))
    out.update(unlock_names(R, lang))
    out.update(quest_text(R, lang))
    m = out['monsters']
    hub = gmd(R.read('/nativeNX/%s/GUI/06_msg/NetworkVillage_%s.gmd' % (lang, lang)))
    for i, (e, b) in HUB_VARIANTS.items():
        assert hub[e - 1] == m[b - 1], (lang, i, hub[e - 1], m[b - 1])
        m[i - 1] = hub[e]
    m[118], m[119] = FATALIS_VARIANTS[lang]
    if eng is None:
        return out
    out['items'] = [out['items'][i] if i < len(out['items']) else '' for i in range(len(eng['items']))]
    out['weapons'] = {}
    for cls, pieces in eng['weapons'].items():
        nm = g('table\\weapon%02dMsgData' % int(cls))[0::2]
        out['weapons'][cls] = [tree_names(nm, p['id'], len(p['names'])) if p.get('tree') else
                               # a retired record's first name is DUMMY in every language
                               [nm[3 * p['id'] + 1]] * 3 if p.get('retired') else nm[3 * p['id']:3 * p['id'] + 3]
                               for p in pieces]
    an = g('table\\armorSeriesData')
    out['armor'] = {part: [an[10 * p['id'] + int(part) - 1] for p in pieces] for part, pieces in eng['armor'].items()}
    wn, on = g('table\\otWeaponData'), g('table\\otArmorData')
    out['palico_weapons'] = [wn[2 * p['id']] for p in eng['palico_weapons']]
    out['palico_armor'] = {part: [on[4 * p['id'] + int(part) - 23] for p in pieces] for part, pieces in eng['palico_armor'].items()}
    amn = g('table\\amuletData')[0::2]
    out['talismans'] = [amn[p['id']] for p in eng['talismans']]
    return out


if __name__ == '__main__':
    here = os.path.dirname(os.path.abspath(__file__))
    a = sys.argv[1:]
    if len(a) > 4 or a[:1] in (['-h'], ['--help']): sys.exit(__doc__)
    main(a[0] if a else os.path.join(here, '..', 'scratch', 'base_romfs.bin'),
         a[1] if len(a) > 1 else os.path.join(here, '..', 'app', 'assets', 'gen'),
         a[2] if len(a) > 2 else os.path.join(here, '..', 'scratch', 'rom'),
         a[3] if len(a) > 3 else None)

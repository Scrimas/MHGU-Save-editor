//! Character stats and the copies the game keeps of them (docs/11-save-map.md).
//!
//! The 632-byte slot header (base + 0) is a summary for the slot screen: the loader
//! drops it. The values the game loads live in the player record (name), the S+0x20
//! block (HR points, zenny, Wycademy and village points) and sGameControl (play time).
//! The editor writes the loaded copy and refreshes the summaries so all agree.
//!
//! HR is not stored: the game computes it on every load (0x52139c):
//!   Hub ★ 0 -> HR 0; HR limit not released (progress bit 20) -> min(Hub ★, 12);
//!   else the highest N with HR points >= need(N), at least 13 (999 from 4,246,430).

use crate::save::Save;

pub const HDR_NAME: usize = 0x0;
pub const HDR_PLAYTIME: usize = 0x20;
pub const HDR_FUNDS: usize = 0x24;
pub const HDR_HR: usize = 0x28;
/// The slot screen's body type symbol; the game writes it from the loaded one on save.
pub const HDR_GENDER: usize = 0x2A;
pub const PLAYER_NAME: usize = 0x23B7D;
pub const NAME_LEN: usize = 32;
/// "Names must be 10 characters or less."
pub const NAME_CHARS: usize = 10;
pub const CARD: usize = 0xC71BD;
pub const CARD_NAME_UNITS: usize = 11;
pub const CARD_HR: usize = CARD + 0x16;
pub const CARD_PLAYTIME: usize = CARD + 0x914;
pub const HR_POINTS: usize = 0x280B;
pub const FUNDS: usize = 0x280F;
pub const WYCADEMY: usize = 0x2817;
pub const POINTS_LR: usize = 0x281B;
pub const POINTS_G: usize = 0x282B;
pub const PLAYTIME: usize = 0x2248B;
pub const BODY: usize = 0x23B47;
pub const PROGRESS: usize = 0x2F77;
pub const PROGRESS_NEW: usize = 0x2F7F;
pub const HR_RELEASED_BIT: usize = 20;
pub const HUB_STAR: usize = 0x2C4DC;
/// Bytes from a slot's base holding what `get` reads for name, hr and playtime (for
/// `Save::read_partial`).
pub const SUMMARY_BYTES: usize = HUB_STAR + 2;
pub const MAX_FUNDS: u32 = 9_999_999;
pub const MAX_POINTS: u32 = 9_999_999;
pub const MAX_VILLAGE_POINTS: u32 = 20_000;
pub const MAX_PLAYTIME: u32 = 35_999_999;

/// The character-creation block (12 B, `BODY` in the player record, the copy the game
/// loads; summaries in the slot header and the own Guild Card) and its 9 RGBA colours
/// right after it (docs/11-save-map.md, "Hunter appearance"): +0 weapon class, +1 voice
/// (1-20, player/com/<m|f>/vo/01-20), +2 eye colour (10), +3 clothing, +4 body type,
/// +5 hunting style, +6 hairstyle (30 models), +7 face (18 models), +8 features; the game
/// shows a byte as "Type byte + 1". The creation steps Face and Eye Color list 18 and 10
/// entries and write bytes 7 and 2 (0x687b90, 0x687cb8; 0x685af8, 0x685c20); byte 2 was
/// called the face here until issue #4 (editing it changed the eye colour in game).
/// Colours: 0-4 the equipped pieces' pigment (chest, arms, waist, legs, head), 5 skin,
/// 6 and 7 rebuilt by the game on save (the hair and features colours are kept
/// elsewhere, not found), 8 clothing. CONFIRMED in game 2026-10-09: voice, clothing,
/// body type, hairstyle and features edits show and are kept, skin and clothing too.
pub const LOOKS: [usize; 3] = [BODY, 0x240, CARD + 0x18];
pub const LOOK_COLOURS: [usize; 3] = [BODY + 12, 0x24C, CARD + 0x24];
pub const LOOK_VOICE: usize = 1;
pub const LOOK_EYES: usize = 2;
pub const LOOK_CLOTHING: usize = 3;
pub const LOOK_GENDER: usize = 4;
pub const LOOK_HAIR: usize = 6;
pub const LOOK_FACE: usize = 7;
pub const LOOK_FEATURES: usize = 8;
pub const COLOUR_SKIN: usize = 5;
pub const COLOUR_CLOTHING: usize = 8;
pub const FACES: u8 = 18;
pub const EYE_COLOURS: u8 = 10;
pub const HAIRSTYLES: u8 = 30;
pub const VOICES: u8 = 20;
pub const CLOTHING: u8 = 7;
/// 14 types, then 14 = None (the game's list order).
pub const FEATURES: u8 = 15;

/// Quests completed per category, 7 × u16 on the own Guild Card (the card screen's
/// Village, Hub (Low), Hub (High), Special Permit and Arena counts). `0x1662a0` sums them,
/// capped at 99,999, for the quest total. CONFIRMED in game 2026-10-09: 111 … 777 showed
/// in this order, and a Village ★5 and a G★4 clear each added one to their kind.
pub const CARD_QUESTS: usize = CARD + 0x85E;
// i18n: shown through tr() in the GUI
pub const QUEST_KINDS: [&str; 7] =
    ["Village · Low rank", "Village · High rank", "Hub · Low rank", "Hub · High rank", "Hub · G rank", "Special Permit", "Arena"];
/// The card greeting (card editor), UTF-16, up to the owner ID at `+0x8B0`.
pub const CARD_GREETING: usize = CARD + 0x878;
pub const GREETING_UNITS: usize = 28;
/// Hunting style use counts, 6 × u16 (S+0x11a): a quest raises the loaded My Set's style
/// (CONFIRMED in game 2026-10-09: two Valor clears, +2 to the sixth).
pub const STYLE_USE: usize = 0x2905;
// i18n: shown through tr() in the GUI
pub const STYLES: [&str; 6] = ["Guild Style", "Striker Style", "Aerial Style", "Adept Style", "Alchemy Style", "Valor Style"];

/// The QUEST_KINDS count a clear of quest `q` adds to: Village ★1-6 low rank and ★7-10
/// high rank, Hub ★1-3, ★4-7 and G, Special Permit, Arena (event ones with their kind).
/// Training quests count in none of them. From the card screen's headings; kinds 0 and 4
/// checked by a clear in game.
pub fn card_kind(q: &crate::data::Quest) -> Option<usize> {
    let star = q.rank.parse::<u32>().ok();
    match q.category.trim_start_matches("Event ") {
        "Village" => Some(if star? <= 6 { 0 } else { 1 }),
        "Hub" if q.rank.starts_with('G') => Some(4),
        "Hub" => Some(if star? <= 3 { 2 } else { 3 }),
        "Special Permit" => Some(5),
        "Arena" => Some(6),
        _ => None,
    }
}

pub fn card_quests(s: &Save, base: usize, k: usize) -> u16 {
    assert!(k < 7, "quest kind {k}");
    s.u16(base + CARD_QUESTS + 2 * k)
}

pub fn set_card_quests(s: &mut Save, base: usize, k: usize, v: u16) {
    assert!(k < 7, "quest kind {k}");
    s.set_u16(base + CARD_QUESTS + 2 * k, v.min(MAX_USE));
}

fn utf16(s: &Save, at: usize, units: usize) -> String {
    let u: Vec<u16> = (0..units).map(|k| s.u16(at + 2 * k)).take_while(|&u| u != 0).collect();
    String::from_utf16_lossy(&u)
}

pub fn greeting(s: &Save, base: usize) -> String {
    utf16(s, base + CARD_GREETING, GREETING_UNITS)
}

/// The name on the own Guild Card.
pub fn card_name(s: &Save, base: usize) -> String {
    utf16(s, base + CARD, CARD_NAME_UNITS)
}

/// Write the greeting, cut to fit with its terminator.
pub fn set_greeting(s: &mut Save, base: usize, text: &str) {
    let mut w = vec![0u8; 2 * GREETING_UNITS];
    for (k, u) in text.encode_utf16().take(GREETING_UNITS - 1).enumerate() {
        w[2 * k..2 * k + 2].copy_from_slice(&u.to_le_bytes());
    }
    s.put(base + CARD_GREETING, &w);
}

pub fn style_use(s: &Save, base: usize, k: usize) -> u16 {
    assert!(k < 6, "style {k}");
    s.u16(base + STYLE_USE + 2 * k)
}

pub fn set_style_use(s: &mut Save, base: usize, k: usize, v: u16) {
    assert!(k < 6, "style {k}");
    s.set_u16(base + STYLE_USE + 2 * k, v.min(MAX_USE));
}

/// Byte `k` of the creation block.
pub fn look(s: &Save, base: usize, k: usize) -> u8 {
    s.u8(base + BODY + k)
}

/// Write byte `k` of the creation block to all three copies (the body type also to the
/// slot screen's symbol).
pub fn set_look(s: &mut Save, base: usize, k: usize, v: u8) {
    for a in LOOKS {
        s.set_u8(base + a + k, v);
    }
    if k == LOOK_GENDER {
        s.set_u8(base + HDR_GENDER, v);
    }
}

/// Colour slot `c` as RGB.
pub fn look_colour(s: &Save, base: usize, c: usize) -> [u8; 3] {
    let v = s.get(base + BODY + 12 + 4 * c, 3);
    [v[0], v[1], v[2]]
}

/// Write colour slot `c` (alpha 0xFF) to all three copies.
pub fn set_look_colour(s: &mut Save, base: usize, c: usize, [r, g, b]: [u8; 3]) {
    for a in LOOK_COLOURS {
        s.put(base + a + 4 * c, &[r, g, b, 0xFF]);
    }
}

/// HR points for HR 1-51 (table 0x162c058).
const NEED_LOW: [u32; 51] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 32050, 33470, 34960, 36520, 38150, 39850, 41620, 43460, 45370, 47350, 49400, 51520, 53710, 55970, 58300, 60700,
    63170, 65710, 68320, 71000, 73750, 76570, 79460, 82420, 85450, 88550, 91720, 94960, 98270, 101650, 105100, 108620, 112210, 115870, 119600, 123400, 127270,
    131210,
];
/// HR 52-999: (first HR, points at it, points per HR) of the game's linear bands (0x523390).
const BANDS: [(u32, u32, u32); 10] = [
    (52, 135220, 4010),
    (102, 335790, 4080),
    (202, 743860, 4150),
    (302, 1158930, 4220),
    (402, 1581000, 4290),
    (502, 2010070, 4360),
    (602, 2446140, 4430),
    (702, 2889210, 4500),
    (802, 3339280, 4570),
    (902, 3796350, 4640),
];

/// HR points needed for HR `n` (1-999).
pub fn hr_need(n: u16) -> u32 {
    let n = n.clamp(1, 999) as u32;
    if n <= 51 {
        return NEED_LOW[n as usize - 1];
    }
    let &(from, at, per) = BANDS.iter().rev().find(|b| b.0 <= n).unwrap();
    at + (n - from) * per
}

/// The game's HR rule.
pub fn hr_of(hub_star: u16, released: bool, points: u32) -> u16 {
    if hub_star == 0 {
        0
    } else if !released {
        hub_star.min(12)
    } else {
        (13..=999u16).rev().find(|&n| points >= hr_need(n)).unwrap_or(13)
    }
}

pub struct Stats {
    pub name: String,
    /// As the game computes it on load.
    pub hr: u16,
    pub hr_released: bool,
    pub hr_points: u32,
    pub funds: u32,
    pub wycademy: u32,
    pub playtime: u32,
    pub points_lr: [u32; 4],
    pub points_g: [u32; 4],
    pub gender: u8,
    pub weapon_class: u8,
}

pub fn get(s: &Save, base: usize) -> Stats {
    let pts = |o: usize| std::array::from_fn(|v| s.u32(base + o + 4 * v));
    let released = s.bit(base + PROGRESS, HR_RELEASED_BIT);
    let hr_points = s.u32(base + HR_POINTS);
    Stats {
        name: s.str(base + PLAYER_NAME, NAME_LEN),
        hr: hr_of(s.u16(base + HUB_STAR), released, hr_points),
        hr_released: released,
        hr_points,
        funds: s.u32(base + FUNDS),
        wycademy: s.u32(base + WYCADEMY),
        playtime: s.u32(base + PLAYTIME),
        points_lr: pts(POINTS_LR),
        points_g: pts(POINTS_G),
        gender: s.u8(base + BODY + 4),
        weapon_class: s.u8(base + BODY),
    }
}

/// Name in every copy: player record (loaded), slot header and the own Guild Card
/// (UTF-16). At most 10 characters and 31 bytes.
pub fn set_name(s: &mut Save, base: usize, name: &str) {
    let mut name: String = name.chars().filter(|c| (*c as u32) < 0x10000).take(NAME_CHARS).collect();
    while name.len() > NAME_LEN - 1 {
        name.pop();
    }
    s.set_str(base + HDR_NAME, NAME_LEN, &name);
    s.set_str(base + PLAYER_NAME, NAME_LEN, &name);
    let mut w = vec![0u8; 2 * CARD_NAME_UNITS];
    for (k, u) in name.encode_utf16().take(CARD_NAME_UNITS).enumerate() {
        w[2 * k..2 * k + 2].copy_from_slice(&u.to_le_bytes());
    }
    s.put(base + CARD, &w);
}

fn refresh_hr_copies(s: &mut Save, base: usize) {
    let hr = get(s, base).hr;
    s.set_u16(base + HDR_HR, hr);
    s.set_u16(base + CARD_HR, hr);
}

/// Set HR `n` the way the game reaches it. 13-999: release the HR limit (both progress
/// maps, as talk action 5 does) and set the points to the threshold. Below 13 the HR
/// follows the Hub star level, so that is what is returned unchanged: the caller
/// should edit the Hub star instead.
pub fn set_hr(s: &mut Save, base: usize, n: u16) -> bool {
    if n < 13 || s.u16(base + HUB_STAR) == 0 {
        return false;
    }
    s.set_bit(base + PROGRESS, HR_RELEASED_BIT, true);
    s.set_bit(base + PROGRESS_NEW, HR_RELEASED_BIT, true);
    s.set_u32(base + HR_POINTS, hr_need(n));
    refresh_hr_copies(s, base);
    true
}

pub fn set_hr_points(s: &mut Save, base: usize, v: u32) {
    s.set_u32(base + HR_POINTS, v.min(MAX_POINTS));
    refresh_hr_copies(s, base);
}

pub fn set_hub_star(s: &mut Save, base: usize, v: u16) {
    s.set_u16(base + HUB_STAR, v.min(13));
    refresh_hr_copies(s, base);
}

pub fn set_funds(s: &mut Save, base: usize, v: u32) {
    let v = v.min(MAX_FUNDS);
    s.set_u32(base + FUNDS, v);
    s.set_u32(base + HDR_FUNDS, v);
}

pub fn set_wycademy(s: &mut Save, base: usize, v: u32) {
    s.set_u32(base + WYCADEMY, v.min(MAX_POINTS));
}

/// Village points of village `v` (Bherna, Kokoto, Pokke, Yukumo), low or G rank.
pub fn set_village_points(s: &mut Save, base: usize, v: usize, g: bool, pts: u32) {
    assert!(v < 4, "village {v} out of range");
    let o = if g { POINTS_G } else { POINTS_LR };
    s.set_u32(base + o + 4 * v, pts.min(MAX_VILLAGE_POINTS));
}

/// Guild Card weapon usage (docs/04, CONFIRMED): quests completed with each weapon, one
/// array of 15 u16 per venue. The game shows their sums and picks the main weapon from
/// them; nothing else depends on them.
pub const WEAPON_USE: usize = CARD + 0x8BA;
// i18n: shown through tr() in the GUI
pub const VENUES: [&str; 3] = ["Village", "Hub", "Arena"];
/// Storage order (the classic internal one).
// i18n: shown through tr() in the GUI
pub const USE_WEAPONS: [&str; 15] = [
    "Great Sword",
    "Sword and Shield",
    "Hammer",
    "Lance",
    "Heavy Bowgun",
    "Light Bowgun",
    "Long Sword",
    "Switch Axe",
    "Gunlance",
    "Bow",
    "Dual Blades",
    "Hunting Horn",
    "Insect Glaive",
    "Charge Blade",
    "Prowler",
];
/// The order the Guild Card draws them in, as storage indices.
pub const USE_SHOWN: [usize; 15] = [0, 6, 1, 10, 2, 11, 3, 8, 7, 13, 12, 5, 4, 9, 14];
pub const MAX_USE: u16 = 9999;

fn use_at(base: usize, venue: usize, w: usize) -> usize {
    assert!(venue < 3 && w < 15, "weapon usage {venue}/{w}");
    base + WEAPON_USE + 2 * (15 * venue + w)
}

pub fn weapon_use(s: &Save, base: usize, venue: usize, w: usize) -> u16 {
    s.u16(use_at(base, venue, w))
}

pub fn set_weapon_use(s: &mut Save, base: usize, venue: usize, w: usize, v: u16) {
    s.set_u16(use_at(base, venue, w), v.min(MAX_USE));
}

pub fn set_playtime(s: &mut Save, base: usize, secs: u32) {
    let secs = secs.min(MAX_PLAYTIME);
    s.set_u32(base + PLAYTIME, secs);
    s.set_u32(base + HDR_PLAYTIME, secs);
    s.set_u32(base + CARD_PLAYTIME, secs);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::save::{SLOT1_BASE, blank};

    #[test]
    fn partial_read_gives_the_summary() {
        let mut s = blank();
        s.set_slot_used(0, true);
        set_name(&mut s, SLOT1_BASE, "Partial");
        s.set_u32(SLOT1_BASE + PLAYTIME, 123_456);
        s.set_u32(SLOT1_BASE + HR_POINTS, 9_999_999);
        s.set_u16(SLOT1_BASE + HUB_STAR, 7);
        s.set_bit(SLOT1_BASE + PROGRESS, HR_RELEASED_BIT, true);
        let p = std::env::temp_dir().join(format!("mhgu-partial-{}", std::process::id()));
        std::fs::write(&p, s.bytes()).unwrap();
        let part = Save::read_partial(&p, SUMMARY_BYTES);
        let _ = std::fs::remove_file(&p);
        let part = part.unwrap();
        let (a, b) = (get(&s, s.base(0)), get(&part, part.base(0)));
        assert_eq!((a.name.as_str(), a.hr, a.playtime), (b.name.as_str(), b.hr, b.playtime));
        assert_eq!(b.name, "Partial");
        assert!(b.hr >= 13, "HR read as {}", b.hr);
    }

    #[test]
    fn card_counts_follow_cleared_quests() {
        use crate::progress::{Char, QuestBit};
        let t = crate::data::tables();
        let kind = |cat: &str, rank: &str| t.quests.iter().find(|q| q.category == cat && q.rank == rank).unwrap();
        assert_eq!(card_kind(kind("Village", "6")), Some(0));
        assert_eq!(card_kind(kind("Village", "7")), Some(1));
        assert_eq!(card_kind(kind("Hub", "3")), Some(2));
        assert_eq!(card_kind(kind("Event Hub", "4")), Some(3));
        assert_eq!(card_kind(kind("Hub", "G1")), Some(4));
        assert_eq!(card_kind(kind("Training", "")), None);
        let (a, b) = (kind("Village", "1").index, kind("Village", "2").index);
        let mut s = blank();
        let mut c = Char { s: &mut s, base: SLOT1_BASE };
        c.set_quest(QuestBit::Cleared, a, true);
        c.set_quest(QuestBit::Cleared, a, true);
        assert_eq!(card_quests(c.s, SLOT1_BASE, 0), 1, "one clear, not two");
        set_card_quests(c.s, SLOT1_BASE, 0, 40);
        c.set_quest(QuestBit::Cleared, b, true);
        assert_eq!(card_quests(c.s, SLOT1_BASE, 0), 41);
        c.set_quest(QuestBit::Cleared, b, false);
        c.set_quest(QuestBit::Cleared, a, false);
        assert_eq!(card_quests(c.s, SLOT1_BASE, 0), 39);
        set_card_quests(c.s, SLOT1_BASE, 0, 0);
        c.set_quest(QuestBit::Cleared, a, true);
        c.set_quest(QuestBit::Cleared, b, true);
        set_card_quests(c.s, SLOT1_BASE, 0, 0);
        c.set_quest(QuestBit::Cleared, b, false);
        assert_eq!(card_quests(c.s, SLOT1_BASE, 0), 0, "an un-clear never raises the count");
        c.set_quest(QuestBit::Cleared, b, true);
        assert_eq!(card_quests(c.s, SLOT1_BASE, 0), 2, "a clear lifts it to the cleared quests");
        set_card_quests(c.s, SLOT1_BASE, 0, 5);
        c.set_quest(QuestBit::Cleared, b, false);
        c.set_quest(QuestBit::Cleared, a, false);
        assert_eq!(card_quests(c.s, SLOT1_BASE, 0), 3);
    }

    #[test]
    fn card_stats_round_trip() {
        let mut s = blank();
        set_greeting(&mut s, SLOT1_BASE, "Let's do this!");
        assert_eq!(greeting(&s, SLOT1_BASE), "Let's do this!");
        set_greeting(&mut s, SLOT1_BASE, &"x".repeat(40));
        assert_eq!(greeting(&s, SLOT1_BASE).len(), GREETING_UNITS - 1);
        assert_eq!(s.u16(SLOT1_BASE + CARD_GREETING + 2 * (GREETING_UNITS - 1)), 0, "terminator kept");
        set_card_quests(&mut s, SLOT1_BASE, 6, 60000);
        assert_eq!(card_quests(&s, SLOT1_BASE, 6), MAX_USE);
        set_style_use(&mut s, SLOT1_BASE, 5, 375);
        assert_eq!(style_use(&s, SLOT1_BASE, 5), 375);
    }

    #[test]
    fn looks_reach_every_copy() {
        let mut s = blank();
        set_look(&mut s, SLOT1_BASE, LOOK_HAIR, 26);
        set_look_colour(&mut s, SLOT1_BASE, COLOUR_SKIN, [0xe9, 0xd6, 0xcc]);
        for (a, c) in LOOKS.into_iter().zip(LOOK_COLOURS) {
            assert_eq!(s.u8(SLOT1_BASE + a + LOOK_HAIR), 26);
            assert_eq!(s.get(SLOT1_BASE + c + 4 * COLOUR_SKIN, 4), [0xe9, 0xd6, 0xcc, 0xff]);
        }
        assert_eq!((look(&s, SLOT1_BASE, LOOK_HAIR), look_colour(&s, SLOT1_BASE, COLOUR_SKIN)), (26, [0xe9, 0xd6, 0xcc]));
        // the block is the player record's 12 bytes and the colours follow it
        assert_eq!(get(&s, SLOT1_BASE).gender, 0);
    }

    #[test]
    fn weapon_usage_at_the_documented_offsets() {
        let mut s = blank();
        // docs/04 worked example: Charge Blade, Hub = 0x25474B for slot 1
        set_weapon_use(&mut s, SLOT1_BASE, 1, 13, 12_000);
        assert_eq!(s.u16(0x25474B), MAX_USE);
        assert_eq!(weapon_use(&s, SLOT1_BASE, 1, 13), MAX_USE);
        assert_eq!(use_at(SLOT1_BASE, 2, 0), 0x25474F);
        let mut shown = USE_SHOWN;
        shown.sort();
        assert_eq!(shown, std::array::from_fn(|i| i), "every weapon once");
    }

    #[test]
    fn hr_table() {
        assert_eq!(hr_need(14), 32050);
        assert_eq!(hr_need(100), 327_700);
        assert_eq!(hr_need(500), 2_001_420);
        assert_eq!(hr_need(999), 4_246_430);
        assert_eq!(hr_of(10, false, 0), 10);
        assert_eq!(hr_of(13, false, 9_999_999), 12);
        assert_eq!(hr_of(13, true, 0), 13);
        assert_eq!(hr_of(13, true, 327_700), 100);
        assert_eq!(hr_of(13, true, 327_699), 99);
        assert_eq!(hr_of(13, true, 9_999_999), 999);
        assert_eq!(hr_of(0, true, 9_999_999), 0);
    }
}

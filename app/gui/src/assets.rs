//! Game assets embedded at build time from app/assets/gen (made by tools/build_assets.py
//! from a RomFS dump; not in git). Without them the UI shows placeholders and "#ID".

use crate::i18n::{tr, trf};
use crate::ui::Image;
use mhgu_save::items::{self, Store};
use serde::Deserialize;
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::OnceLock;

include!(concat!(env!("OUT_DIR"), "/assets.rs"));

/// An embedded file, unpacked if build.rs compressed it.
fn file(name: &str) -> Option<std::borrow::Cow<'static, [u8]>> {
    let &(_, z, b) = FILES.iter().find(|(n, ..)| *n == name)?;
    Some(if z { miniz_oxide::inflate::decompress_to_vec_zlib(b).ok()?.into() } else { b.into() })
}

pub fn available() -> bool {
    FILES.iter().any(|(n, ..)| *n == "names.json")
}

/// One equipment piece of the game's tables.
#[derive(Deserialize, Clone, Debug, Default)]
pub struct Piece {
    pub id: u32,
    pub name: String,
    #[serde(default)]
    pub rarity: u32,
    /// Weapons: name below max level, at max level (final), past the limit (ultimate); of a
    /// `tree`, at each level.
    #[serde(default)]
    pub names: Vec<String>,
    #[serde(default)]
    pub max_lv: u32,
    #[serde(default)]
    pub lim: u32,
    /// Armor: wearable by hunter type 1 (male) / type 2 (female); absent for weapons.
    pub male: Option<u8>,
    pub female: Option<u8>,
    /// Armor: a Blademaster / Gunner piece (both for either; every head is both).
    /// CONFIRMED in game (2026-10-16).
    pub blade: Option<u8>,
    pub gunner: Option<u8>,
    /// Armor: decoration slots. CONFIRMED in game (2026-10-16, five pieces of 1-3 slots).
    pub slots: Option<u8>,
    /// Weapons: decoration slots at level 1, 2, … DERIVED.
    #[serde(default)]
    pub level_slots: Vec<u8>,
    /// A piece MHGU Definitive Edition adds (tools/build_assets.py DE).
    #[serde(default)]
    pub de: bool,
    /// Weapons of the mod: a line of weapons as the levels of one (its 6.1.0).
    #[serde(default)]
    pub tree: bool,
    /// Weapons of the mod: one that became a level of a `tree`. A save from before still
    /// holds it (the mod turns it into that level when it loads the character).
    #[serde(default)]
    pub retired: bool,
}

impl Piece {
    /// A real piece rather than the tables' ID-0 and DUMMY placeholders.
    pub fn is_real(&self) -> bool {
        self.id != 0 && !self.name.is_empty() && self.name != "DUMMY" && self.name != "(None)"
    }

    /// A real piece the open save can have: the mod's only on the mod's saves.
    pub fn known(&self) -> bool {
        self.is_real() && (!self.de || de_on())
    }

    /// A piece the game can still make.
    pub fn offered(&self) -> bool {
        self.known() && !self.retired
    }
}

/// Whether the open save is one of MHGU Definitive Edition's (modfiles::ModFiles::active):
/// what the mod adds is offered then only.
static DE_ON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn set_de(on: bool) {
    DE_ON.store(on, std::sync::atomic::Ordering::Relaxed);
}

pub fn de_on() -> bool {
    DE_ON.load(std::sync::atomic::Ordering::Relaxed)
}

/// MHGU Definitive Edition's quest list, for its save files (modfiles).
pub fn de_quests() -> Vec<mhgu_save::modsave::Quest> {
    names().de_quests.iter().map(|&[index, id]| mhgu_save::modsave::Quest { index, id }).collect()
}

#[derive(Deserialize, Default)]
pub struct DeQuest {
    pub index: usize,
    pub id: u32,
    /// questData +0x12: a Village quest's stars; Hub 1-7, 11-14 = G1-G4; Apex 112 / 114 / 116.
    pub star: u8,
    pub title: String,
}

/// MHGU Definitive Edition's quests as rows of the quest list, on their tabs: the board by
/// the quest ID as the mod's release tool sorts them (an Apex quest is 2000000 + its permit
/// quest), the rank from the star.
fn de_quest_rows() -> &'static [mhgu_save::data::Quest] {
    static ROWS: OnceLock<Vec<mhgu_save::data::Quest>> = OnceLock::new();
    ROWS.get_or_init(|| {
        english()
            .de_quest_info
            .iter()
            .map(|q| {
                let (category, rank) = match (q.id, q.star) {
                    (2_000_000.., 116) => (DE_APEX, "EX".to_string()),
                    (2_000_000.., s) => (DE_APEX, format!("G{}", s - 110)),
                    (..10_000, s) => (DE_VILLAGE, s.to_string()),
                    (_, s @ 11..) => (DE_HUB, format!("G{}", s - 10)),
                    (_, s) => (DE_HUB, s.to_string()),
                };
                mhgu_save::data::Quest {
                    index: q.index,
                    id: q.id,
                    category: category.into(),
                    prowler: false,
                    rank,
                    name: q.title.clone(),
                    group: 0,
                    alt: 0,
                    sets: vec![],
                    notes: String::new(),
                }
            })
            // the event quests GU left out, which the mod serves at GU's own list entries
            .chain(mhgu_save::data::tables().quests.iter().filter_map(|q| {
                let title = english().de_events.get(&q.id.to_string())?;
                Some(mhgu_save::data::Quest { name: title.clone(), notes: String::new(), ..q.clone() })
            }))
            .collect()
    })
}

#[derive(Deserialize, Default)]
pub struct DeSmithy {
    pub records: usize,
    #[serde(default)]
    pub ids: Vec<u8>,
}

/// The Smithy lists of the open save: GU's, with the mod's rows after them on its saves.
pub fn smithy_lists() -> &'static [mhgu_save::data::SmithyList] {
    static DE: OnceLock<Vec<mhgu_save::data::SmithyList>> = OnceLock::new();
    if !de_on() {
        return mhgu_save::smithy::lists();
    }
    DE.get_or_init(|| {
        let mut v = mhgu_save::smithy::lists().to_vec();
        for l in &mut v {
            if let Some(d) = english().de_smithy.get(&l.list) {
                l.records += d.records;
                l.ids.extend(&d.ids);
            }
        }
        v
    })
}

/// The quest tabs of the mod's quests.
pub const DE_VILLAGE: &str = "Village (Definitive Edition)";
pub const DE_HUB: &str = "Hub (Definitive Edition)";
pub const DE_APEX: &str = "Apex Deviants";

/// The quests of the open save: GU's, and the mod's on its saves.
pub fn quests() -> Vec<&'static mhgu_save::data::Quest> {
    let mut v = mhgu_save::progress::Char::real_quests(true);
    if de_on() {
        v.extend(de_quest_rows());
    }
    v
}

/// The quest at list index `index`: the mod's on its saves (some are unused GU ones),
/// else GU's row.
pub fn quest_at(index: usize) -> Option<&'static mhgu_save::data::Quest> {
    de_quest(index).or_else(|| mhgu_save::data::tables().quests.iter().find(|q| q.index == index))
}

/// The board title of quest `id`, `english` without one in the pack.
pub fn quest_name(id: u32, english: &str) -> &str {
    names().quest_names.get(&id.to_string()).map_or(english, String::as_str)
}

/// A quest category (`Quest::category`) as the pages show it.
pub fn quest_category(c: &str) -> String {
    match c {
        "Village" => tr("Village").into(),
        "Hub" => tr("Hub").into(),
        "Special Permit" => tr("Special Permit").into(),
        "Training" => tr("Training").into(),
        "Arena" => tr("Arena").into(),
        "Event Hub" => tr("Event Hub").into(),
        "Event Arena" => tr("Event Arena").into(),
        DE_VILLAGE => tr("Village (Definitive Edition)").into(),
        DE_HUB => tr("Hub (Definitive Edition)").into(),
        DE_APEX => tr("Apex Deviants").into(),
        c => c.into(),
    }
}

/// The mod's quest at list index `index`, on its saves.
pub fn de_quest(index: usize) -> Option<&'static mhgu_save::data::Quest> {
    de_on().then(|| de_quest_rows().iter().find(|q| q.index == index)).flatten()
}

/// Whether item `id` is offered: the mod's items on the mod's saves only.
pub fn item_offered(id: u16) -> bool {
    de_on() || names().de_items.binary_search(&id).is_err()
}

impl Piece {
    /// The weapon's name at in-game level `lv` (0x126dd8).
    pub fn name_at(&self, lv: u32) -> &str {
        let k = if self.tree {
            lv.saturating_sub(1) as usize
        } else if self.names.len() < 3 || lv < self.max_lv {
            0
        } else if lv < self.max_lv + self.lim {
            1
        } else {
            2
        };
        self.names.get(k).map(String::as_str).filter(|s| !s.is_empty()).unwrap_or(&self.name)
    }
}

#[derive(Deserialize, Default)]
pub struct Names {
    #[serde(default)]
    pub items: Vec<String>,
    /// The items MHGU Definitive Edition adds or names (GU's DUMMY ones, or past its last), in
    /// ID order (tools/build_assets.py DE; none without).
    #[serde(default)]
    pub de_items: Vec<u16>,
    /// [list index, quest ID] of the quest list entries that are the mod's, by which its
    /// save files are split (the same release).
    #[serde(default)]
    pub de_quests: Vec<[u32; 2]>,
    /// Those quests' questData star and English board title (tools/build_assets.py DE).
    #[serde(default)]
    pub de_quest_info: Vec<DeQuest>,
    /// Quest ID -> English board title of the event quests GU left out that the mod serves.
    #[serde(default)]
    pub de_events: HashMap<String, String>,
    /// The mod's Smithy rows after GU's, by list (core `smithy::at` names): how many, and
    /// for armor the ID slots each fills.
    #[serde(default)]
    pub de_smithy: HashMap<String, DeSmithy>,
    /// Weapon class 0-14 -> pieces by equipment ID.
    #[serde(default)]
    pub weapons: HashMap<String, Vec<Piece>>,
    /// Armor part 1-5 -> pieces by armor ID.
    #[serde(default)]
    pub armor: HashMap<String, Vec<Piece>>,
    #[serde(default)]
    pub palico_weapons: Vec<Piece>,
    #[serde(default)]
    pub palico_armor: HashMap<String, Vec<Piece>>,
    /// Talisman skill tree ID -> name.
    #[serde(default)]
    pub skills: Vec<String>,
    /// Skill (skillData record) -> name (packs built before 2026-10-08 lack it: shown as IDs).
    #[serde(default)]
    pub skill_names: Vec<String>,
    /// Palico support move ID -> name (packs built before 2026-10-05 lack it: shown as IDs).
    #[serde(default)]
    pub support_moves: Vec<String>,
    /// Palico skill ID -> name (packs built before 2026-10-08 lack it: shown as IDs).
    #[serde(default)]
    pub palico_skills: Vec<String>,
    /// Palico coat (look byte 6) -> name.
    #[serde(default)]
    pub palico_coats: Vec<String>,
    /// Monster save index - 1 -> name (packs built before 2026-10-06 lack it: data/ names).
    #[serde(default)]
    pub monsters: Vec<String>,
    /// Item ID -> [icon, colour, rarity].
    #[serde(default)]
    pub item_icons: HashMap<String, [u32; 3]>,
    /// Item ID -> pouch carry limit (packs built before 2026-10-05 lack it: 99 for all).
    #[serde(default)]
    pub item_carry: Vec<u8>,
    /// Item colour index -> RGB.
    #[serde(default)]
    pub palette: Vec<[u8; 3]>,
    /// Rarity -> RGB (equipment icon tint).
    #[serde(default)]
    pub rarity_colors: Vec<[u8; 3]>,
    /// Icon id -> top-left of its cell on `items.png`.
    #[serde(default)]
    pub icon_rects: Vec<[u32; 2]>,
    #[serde(default)]
    pub icon_cell: u32,
    /// Equipment type code (1-24) -> icon id.
    #[serde(default)]
    pub equip_icons: HashMap<String, u32>,
    /// Talisman equipment ID -> name.
    #[serde(default)]
    pub talismans: Vec<Piece>,
    /// Decorations: [item ID, slots it takes] (packs built before 2026-10-06 lack it).
    #[serde(default)]
    pub decos: Vec<[u16; 2]>,
    /// Guild Card title words, linking words, scenes and poses by ID (packs built before
    /// 2026-10-07 lack them: shown as IDs).
    #[serde(default)]
    pub gc_words: Vec<String>,
    #[serde(default)]
    pub gc_links: Vec<String>,
    #[serde(default)]
    pub gc_scenes: Vec<String>,
    #[serde(default)]
    pub gc_poses: Vec<String>,
    /// Quest ID -> [main objective, subquest ("" for none)]; stage ID -> the quest board's
    /// locale (packs built before 2026-10-09 lack them: not shown).
    #[serde(default)]
    pub quest_text: HashMap<String, [String; 2]>,
    /// Quest ID -> board title (packs built before 2026-12-23 lack them: shown in English).
    #[serde(default)]
    pub quest_names: HashMap<String, String>,
    #[serde(default)]
    pub stages: HashMap<String, String>,
    /// Unlock map entries by bit: Lab upgrades, Jukebox songs, supply drop sets, Poogie /
    /// Moofy costumes, Gallery movies, Hunter's Notes tips (packs built before 2026-10-10
    /// lack them: shown as numbers).
    #[serde(default)]
    pub lab: Vec<String>,
    #[serde(default)]
    pub songs: Vec<String>,
    #[serde(default)]
    pub supply: Vec<String>,
    #[serde(default)]
    pub pet_costumes: Vec<String>,
    #[serde(default)]
    pub gallery: Vec<String>,
    #[serde(default)]
    pub tips: Vec<String>,
}

/// Slots decoration item `id` takes; None when it is not a decoration (or the pack is
/// older).
pub fn deco_size(id: u16) -> Option<u8> {
    names().decos.iter().find(|d| d[0] == id).map(|d| d[1] as u8)
}

/// The names of names.json in another of the game's languages (names.<code>.json), entry
/// for entry: the piece lists follow names.json's.
#[derive(Deserialize, Default)]
#[serde(default)]
struct Text {
    items: Vec<String>,
    skills: Vec<String>,
    skill_names: Vec<String>,
    support_moves: Vec<String>,
    palico_skills: Vec<String>,
    palico_coats: Vec<String>,
    monsters: Vec<String>,
    /// Weapon class -> [base, final, ultimate] per piece (a tree's names by level).
    weapons: HashMap<String, Vec<Vec<String>>>,
    armor: HashMap<String, Vec<String>>,
    palico_weapons: Vec<String>,
    palico_armor: HashMap<String, Vec<String>>,
    talismans: Vec<String>,
    gc_words: Vec<String>,
    gc_links: Vec<String>,
    gc_scenes: Vec<String>,
    gc_poses: Vec<String>,
    quest_text: HashMap<String, [String; 2]>,
    quest_names: HashMap<String, String>,
    stages: HashMap<String, String>,
    lab: Vec<String>,
    songs: Vec<String>,
    supply: Vec<String>,
    pet_costumes: Vec<String>,
    gallery: Vec<String>,
    tips: Vec<String>,
}

impl Names {
    /// Take the names of `t`; a missing or empty one, and the tables' placeholders, stay.
    fn translate(&mut self, t: Text) {
        fn list(to: &mut [String], from: Vec<String>) {
            for (a, b) in to.iter_mut().zip(from) {
                if !a.is_empty() && !b.is_empty() {
                    *a = b;
                }
            }
        }
        fn pieces(to: &mut [Piece], from: Vec<String>) {
            for (p, n) in to.iter_mut().zip(from) {
                if p.is_real() && !n.is_empty() {
                    p.name = n;
                }
            }
        }
        list(&mut self.items, t.items);
        list(&mut self.skills, t.skills);
        list(&mut self.skill_names, t.skill_names);
        list(&mut self.support_moves, t.support_moves);
        list(&mut self.palico_skills, t.palico_skills);
        list(&mut self.palico_coats, t.palico_coats);
        list(&mut self.monsters, t.monsters);
        list(&mut self.gc_words, t.gc_words);
        list(&mut self.gc_links, t.gc_links);
        list(&mut self.gc_scenes, t.gc_scenes);
        list(&mut self.gc_poses, t.gc_poses);
        list(&mut self.lab, t.lab);
        list(&mut self.songs, t.songs);
        list(&mut self.supply, t.supply);
        list(&mut self.pet_costumes, t.pet_costumes);
        list(&mut self.gallery, t.gallery);
        list(&mut self.tips, t.tips);
        for (id, [obj, sub]) in t.quest_text {
            if let Some(e) = self.quest_text.get_mut(&id).filter(|_| !obj.is_empty()) {
                *e = [obj, sub];
            }
        }
        self.quest_names.extend(t.quest_names.into_iter().filter(|(_, n)| !n.is_empty()));
        for (id, n) in t.stages {
            if let Some(e) = self.stages.get_mut(&id).filter(|_| !n.is_empty()) {
                *e = n;
            }
        }
        for (cls, v) in t.weapons {
            for (p, n) in self.weapons.get_mut(&cls).into_iter().flatten().zip(v) {
                if p.is_real() && n.first().is_some_and(|s| !s.is_empty()) {
                    p.name = n[0].clone();
                    p.names = n;
                }
            }
        }
        for (part, v) in t.armor {
            pieces(self.armor.get_mut(&part).map_or(&mut [], |x| x), v);
        }
        for (part, v) in t.palico_armor {
            pieces(self.palico_armor.get_mut(&part).map_or(&mut [], |x| x), v);
        }
        pieces(&mut self.palico_weapons, t.palico_weapons);
        pieces(&mut self.talismans, t.talismans);
    }
}

/// The game's names in the interface language (i18n), English where the game has none.
pub fn names() -> &'static Names {
    names_in(crate::i18n::current())
}

/// The game's English names, whatever the interface language (files read by other tools
/// use them).
pub fn english() -> &'static Names {
    names_in(0)
}

fn names_in(lang: usize) -> &'static Names {
    static N: [OnceLock<Names>; crate::i18n::LANGS.len()] = [const { OnceLock::new() }; crate::i18n::LANGS.len()];
    N[lang].get_or_init(|| {
        let mut n: Names = file("names.json").and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        let code = crate::i18n::LANGS[lang].0;
        if let Some(t) = file(&format!("names.{code}.json")).and_then(|b| serde_json::from_slice::<Text>(&b).ok()) {
            n.translate(t);
        }
        n
    })
}

/// Monster `i`'s name (save index 1-137) from the game, if the pack has it.
pub fn monster_name(i: usize) -> Option<&'static str> {
    names().monsters.get(i.wrapping_sub(1)).map(String::as_str).filter(|s| !s.is_empty())
}

/// A monster MHGU Definitive Edition adds, by its monsterName entry: an Apex Deviant as
/// "Apex" and its GU monster, the shared tail slot as the tails'.
pub fn de_monster_name(m: &mhgu_save::monsters::DeMonster) -> String {
    use mhgu_save::monsters::DeKind;
    let n = names().monsters.get(m.name as usize).map_or_else(|| format!("#{}", m.em), String::clone);
    match m.kind {
        DeKind::Plain => n,
        DeKind::Apex => trf("Apex {}", &[&n]),
        DeKind::Tails => trf("{} tails", &[&n]),
    }
}

pub fn item_name(id: u16) -> String {
    match names().items.get(id as usize) {
        Some(n) if !n.is_empty() => n.clone(),
        _ => trf("Item #{}", &[&id]),
    }
}

/// Most of item `id` one slot of `store` holds: 99 in the box, the item's carry limit
/// in the pouch (itemData +6).
pub fn item_max(id: u16, store: Store) -> u8 {
    match store {
        Store::Box => items::MAX_COUNT,
        Store::Pouch => names().item_carry.get(id as usize).map_or(items::MAX_COUNT, |&c| c.clamp(1, items::MAX_COUNT)),
    }
}

fn decode(png: &[u8]) -> Option<image::RgbaImage> {
    image::load_from_memory_with_format(png, image::ImageFormat::Png).ok().map(|i| i.to_rgba8())
}

#[cfg(feature = "desktop")]
fn picture(img: &image::RgbaImage) -> Image {
    Image::from_rgba8(slint::SharedPixelBuffer::clone_from_slice(img.as_raw(), img.width(), img.height()))
}
#[cfg(feature = "phone")]
fn picture(img: &image::RgbaImage) -> Image {
    Image::new(img.width(), img.height(), img.as_raw().clone())
}

thread_local! {
    static MONSTERS: RefCell<HashMap<usize, Option<Image>>> = RefCell::new(HashMap::new());
    static AWARDS: RefCell<HashMap<usize, Option<Image>>> = RefCell::new(HashMap::new());
    static ITEMS: RefCell<HashMap<(u32, u32), Option<Image>>> = RefCell::new(HashMap::new());
    static SHEET: RefCell<Option<Option<image::RgbaImage>>> = const { RefCell::new(None) };
}

pub fn monster_icon(i: usize) -> Option<Image> {
    MONSTERS.with_borrow_mut(|m| m.entry(i).or_insert_with(|| file(&format!("monsters/{i}.png")).and_then(|b| decode(&b)).map(|i| picture(&i))).clone())
}

/// Icon `icon` of the grayscale sheet multiplied by `rgb` (the game tints its icons).
pub fn sheet_icon(icon: u32, rgb: [u8; 3]) -> Option<Image> {
    let key = (icon, u32::from_le_bytes([rgb[0], rgb[1], rgb[2], 0]));
    ITEMS.with_borrow_mut(|m| {
        m.entry(key)
            .or_insert_with(|| {
                let n = names();
                let [x, y] = *n.icon_rects.get(icon as usize)?;
                let cell = n.icon_cell;
                SHEET.with_borrow_mut(|s| {
                    let sheet = s.get_or_insert_with(|| file("items.png").and_then(|b| decode(&b))).as_ref()?;
                    if x + cell > sheet.width() || y + cell > sheet.height() {
                        return None;
                    }
                    let mut out = image::imageops::crop_imm(sheet, x, y, cell, cell).to_image();
                    for p in out.pixels_mut() {
                        for c in 0..3 {
                            p[c] = (p[c] as u32 * rgb[c] as u32 / 255) as u8;
                        }
                    }
                    Some(picture(&out))
                })
            })
            .clone()
    })
}

pub fn item_icon(id: u16) -> Option<Image> {
    let n = names();
    let [icon, colour, _] = *n.item_icons.get(&id.to_string())?;
    let rgb = n.palette.get(colour as usize).copied().unwrap_or([255, 255, 255]);
    sheet_icon(icon, rgb)
}

pub fn rarity_rgb(r: u32) -> [u8; 3] {
    names().rarity_colors.get(r as usize).copied().unwrap_or([200, 200, 200])
}

pub fn award_icon(bit: usize) -> Option<Image> {
    AWARDS.with_borrow_mut(|m| m.entry(bit).or_insert_with(|| file(&format!("awards/{bit}.png")).and_then(|b| decode(&b)).map(|i| picture(&i))).clone())
}

pub fn equip_icon(type_code: u8, rarity: u32) -> Option<Image> {
    let icon = *names().equip_icons.get(&type_code.to_string())?;
    sheet_icon(icon, rarity_rgb(rarity))
}

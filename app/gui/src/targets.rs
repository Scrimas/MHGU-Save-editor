//! What an edit changes, in game terms: the value it touches, its name and value as the
//! UI shows them, and the bytes that hold it, so one value can go back to the file's
//! value on its own (a field's Undo, also inside a bulk edit).

use crate::assets;
use crate::fmt::{arena_time, num, playtime};
use crate::i18n::{tr, trf, trn};
use mhgu_save::character as ch;
use mhgu_save::data::tables;
use mhgu_save::equipment::{self, Owner};
use mhgu_save::guildcard as gc;
use mhgu_save::items::{self, Store};
use mhgu_save::progress::{self as pg, Char, DEVIANTS, VILLAGES};
use mhgu_save::{Save, arena, cards, monsters, options, otomo, palico, save, sets, slots, smithy, unlocks};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mon {
    Hunts,
    Captures,
    Min,
    Max,
    Notes,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pal {
    Name,
    Level,
    Exp,
    Bias,
    Greeting,
    Owner,
    Target,
    /// Its support move list and the moves equipped.
    Moves,
    /// Its skill list and the skills equipped.
    Skills,
    /// Coat, eyes, ears, tail, voice, clothing and their colours.
    Looks,
    /// The Palico box entries of its weapon, head and body.
    Gear,
    /// The uses its flags say it has (`otomo::USE_FLAGS`). They follow the roles and teams,
    /// so `Target::all` leaves it out.
    InUse,
    /// The whole record and the Palico equipment box entries it wears (a Palico copied in).
    All,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SetPart {
    Name,
    /// The seven pieces with their decorations.
    Gear,
    Pigment,
    /// Hunting style, Hunter Arts and SP Arts.
    Arts,
}

/// Of a Palico's seven equipment references, its weapon, head and body.
pub const PALICO_PIECES: usize = 3;

pub const SET_PARTS: [SetPart; 4] = [SetPart::Name, SetPart::Gear, SetPart::Pigment, SetPart::Arts];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Name,
    Hr,
    HrPoints,
    Funds,
    Wycademy,
    Playtime,
    VillageStar,
    HubStar,
    /// Village, G rank.
    Points(usize, bool),
    /// Guild Card weapon usage: venue, weapon (storage order).
    WeaponUse(usize, usize),
    Item(Store, usize),
    /// An item loadout: its name and items.
    Loadout(usize),
    Equip(Owner, usize),
    /// The hunter box entries worn: weapon, head … legs, talisman.
    Worn,
    Palico(usize, Pal),
    /// Quest index: its cleared, seen and failed bits.
    Quest(usize),
    /// Request index: accepted and reported flags.
    Request(usize),
    Art(u32),
    Dish(usize),
    Ingredient(usize),
    Award(usize),
    Permits(usize),
    /// A deviant's Special Permit points, or those waiting at the Courier.
    PermitPoints(usize, bool),
    /// Special Permit levels cleared of a deviant.
    Levels(usize),
    Monster(usize, Mon),
    /// A monster MHGU Definitive Edition adds, by its index in `monsters::DE_MONSTERS`.
    DeMonster(usize, Mon),
    /// The items-obtained map, as one value.
    Obtained,
    /// MHGU Definitive Edition's Wystone slots, the hunter's and the Prowler's pairs, as one value.
    Wystones,
    /// A Smithy list, by its index in `assets::smithy_lists()`: listed and NEW bits (and the mod's store).
    Smithy(usize),
    /// The own Guild Card's title (three words), scene and pose.
    Title,
    Scene,
    Pose,
    /// A Guild Card unlock map (index in `guildcard::MAPS`) with its NEW copy.
    CardMap(usize),
    /// An Arena quest of the counter's table: the card's times, the counter's best time
    /// and the sets it was cleared with.
    Arena(usize),
    /// The hunter's face, eye colour, hairstyle, features, voice, clothing and colours.
    Appearance,
    /// The hunter's body type (gender).
    Gender,
    /// Guild Card quests completed of one category (`character::QUEST_KINDS`).
    CardQuests(usize),
    /// The Guild Card greeting.
    Greeting,
    /// Quests done with one hunting style.
    StyleUse(usize),
    /// A whole character slot (0-2, whatever the edit's character): copied, swapped,
    /// deleted or imported.
    Slot(usize),
    /// A part of a My Set.
    MySet(usize, SetPart),
    /// A Palico equipment set: name and gear.
    PalicoSet(usize),
    /// The armor pigment the hunter has on.
    Pigment,
    /// The hunting style and Hunter Arts the hunter has on.
    Arts,
    /// An unlock map (index in `unlocks::maps()`) with its NEW copy and the fields that
    /// follow it (Lab: offered and supply sets; Notes second list: the Notes NEW marks).
    Unlock(usize),
    /// A village pet (`unlocks::PETS`): name, costume worn, adoption.
    Pet(usize),
    /// The four Moofahs' affection.
    Moofahs,
    /// Moofah Fleeceballs received, with award 49.
    MoofahGifts,
    /// The quest counter with the Courier's copy.
    QuestCounter,
    CourierPoints,
    /// The Room Service's Housekeeper.
    Housekeeper,
    /// The place a load starts in.
    StartVillage,
    /// The stored Guild Cards (false) or the inbox (true), with their info records.
    Cards(bool),
    /// The blocked-user list (shared by the characters).
    Blacklist,
    /// A game option (index in `options::OPTIONS`).
    Opt(usize),
    /// A chat phrase: auto-shoutout or not, group, index in the group.
    Phrase(bool, usize, usize),
    /// Which auto-shoutouts are on, in all three groups.
    AutoOn,
    /// The chat group in use.
    ChatGroup,
    /// The title menu's settings, shared by the characters.
    Brightness,
    Rumble,
    Language,
    /// The Palico in a role (`otomo::ROLES`): played as Prowler, hunting buddy 1 or 2.
    PalRole(usize),
    /// Palico Dojo sessions completed.
    DojoDone,
    /// Palicoes hired in total.
    PalicoesHired,
    /// A field of the Palico scouting request (`otomo::REQUEST_FIELDS`).
    Scouting(usize),
    /// The StreetPass Palico inbox with its info records.
    PalInbox,
}

/// Pages in nav order; `Target::page` returns one of these ids. The titles are English:
/// the UI shows `page_title`.
pub const PAGES: [(&str, &str); 14] = [
    ("overview", "Overview"),
    ("character", "Character"),
    ("items", "Items"),
    ("equipment", "Equipment"),
    ("palicoes", "Palicoes"),
    ("quests", "Quests"),
    ("requests", "Requests"),
    ("collections", "Collections"),
    ("unlocks", "Unlocks"),
    ("monsters", "Monsters"),
    ("cards", "Guild Cards"),
    ("options", "Options"),
    ("database", "Database"),
    ("advanced", "Save map"),
];

pub fn page_index(id: &str) -> usize {
    PAGES.iter().position(|p| p.0 == id).unwrap_or(0)
}

/// Title of page `i` of PAGES in the language in use.
pub fn page_title(i: usize) -> &'static str {
    match PAGES.get(i).map_or("", |p| p.0) {
        "overview" => tr("Overview"),
        "character" => tr("Character"),
        "items" => tr("Items"),
        "equipment" => tr("Equipment"),
        "palicoes" => tr("Palicoes"),
        "quests" => tr("Quests"),
        "requests" => tr("Requests"),
        "collections" => tr("Collections"),
        "unlocks" => tr("Unlocks"),
        "monsters" => tr("Monsters"),
        "cards" => tr("Guild Cards"),
        "options" => tr("Options"),
        "database" => tr("Database"),
        "advanced" => tr("Save map"),
        _ => "",
    }
}

fn mon_field(f: Mon) -> &'static str {
    match f {
        Mon::Hunts => "hunts",
        Mon::Captures => "captures",
        Mon::Min => "min",
        Mon::Max => "max",
        Mon::Notes => "notes",
    }
}

fn pal_field(f: Pal) -> &'static str {
    match f {
        Pal::Name => "name",
        Pal::Level => "level",
        Pal::Exp => "exp",
        Pal::Bias => "bias",
        Pal::Greeting => "greeting",
        Pal::Owner => "owner",
        Pal::Target => "target",
        Pal::Moves => "moves",
        Pal::Skills => "skills",
        Pal::Looks => "looks",
        Pal::Gear => "gear",
        Pal::InUse => "in-use",
        Pal::All => "all",
    }
}

pub fn pal_of(field: &str) -> Pal {
    match field {
        "name" => Pal::Name,
        "level" => Pal::Level,
        "exp" => Pal::Exp,
        "bias" => Pal::Bias,
        "greeting" => Pal::Greeting,
        "target" => Pal::Target,
        "moves" => Pal::Moves,
        "skills" => Pal::Skills,
        "looks" => Pal::Looks,
        "all" => Pal::All,
        _ => Pal::Owner,
    }
}

fn set_part(p: SetPart) -> &'static str {
    match p {
        SetPart::Name => "name",
        SetPart::Gear => "gear",
        SetPart::Pigment => "pigment",
        SetPart::Arts => "arts",
    }
}

fn store_key(s: Store) -> &'static str {
    if s == Store::Pouch { "pouch" } else { "box" }
}

fn owner_key(o: Owner) -> &'static str {
    if o == Owner::Palico { "palico" } else { "hunter" }
}

/// Entry `i` of a Guild Card name list, "#i" when the asset pack lacks it.
pub fn card_name(names: &[String], i: usize) -> String {
    names.get(i).filter(|n| !n.is_empty()).cloned().unwrap_or_else(|| format!("#{i}"))
}

/// "Titan Slayer", "Titan of Slayer": the words in the card's order, an empty linking
/// word (0) left out.
pub fn card_title(t: [u16; 3]) -> String {
    let n = assets::names();
    let mut v = vec![card_name(&n.gc_words, t[0] as usize)];
    if t[1] != 0 {
        v.push(card_name(&n.gc_links, t[1] as usize));
    }
    v.push(card_name(&n.gc_words, t[2] as usize));
    v.join(" ")
}

/// The body type as the Character page names it.
pub fn body_type(g: u8) -> String {
    match g {
        0 => tr("Type 1 (male)").into(),
        1 => tr("Type 2 (female)").into(),
        g => format!("{g}"),
    }
}

/// Name of Palico support move or skill `id`, "#id" when the asset pack lacks it.
pub fn palico_name(names: &[String], id: u8) -> String {
    names.get(id as usize).filter(|n| !n.is_empty()).cloned().unwrap_or_else(|| format!("#{id}"))
}

/// The equipped moves or skills of a Palico, "None" when it has none.
pub fn palico_names(names: &[String], on: &[u8]) -> String {
    let v: Vec<String> = on.iter().filter(|&&x| x != 0).map(|&x| palico_name(names, x)).collect();
    if v.is_empty() { tr("None").into() } else { v.join(", ") }
}

/// Name of Arena quest `q` of the counter's table.
pub fn arena_quest(q: usize) -> String {
    let id = arena::quests()[q].quest_id;
    tables().quests.iter().find(|x| x.id == id).map(|x| crate::assets::quest_name(id, &x.name).into()).unwrap_or_else(|| trf("Quest {}", &[&id]))
}

/// A grade as the Arena Counter ranks it: A, B, C, or a dash past the slowest time.
pub fn arena_grade(g: u8) -> &'static str {
    match g {
        0 => "S",
        1 => "A",
        2 => "B",
        _ => "—",
    }
}

/// "Smithy · Great Sword", "Smithy · Head", "Palico smithy · Mail".
pub fn smithy_label(i: usize) -> String {
    let l = &crate::assets::smithy_lists()[i].list;
    let (kind, n) = l.split_once(':').unwrap_or((l, ""));
    let k: usize = n.parse().unwrap_or(0);
    match kind {
        "weapon" => trf("Smithy · {}", &[&crate::views::weapon_classes().get(k).copied().unwrap_or("?")]),
        "armor" => trf("Smithy · {}", &[&crate::views::armor_parts().get(k.wrapping_sub(1)).copied().unwrap_or("?")]),
        "deco" => tr("Smithy · Decorations").into(),
        _ => match n {
            "weapon" => tr("Palico smithy · Weapons").into(),
            "helm" => tr("Palico smithy · Helms").into(),
            _ => tr("Palico smithy · Mail").into(),
        },
    }
}

fn mon_label(f: Mon) -> &'static str {
    match f {
        Mon::Hunts => tr("Hunted"),
        Mon::Captures => tr("Captured"),
        Mon::Min => tr("Smallest"),
        Mon::Max => tr("Largest"),
        Mon::Notes => tr("Hunter's Notes"),
    }
}

/// The names of the box entries `refs` point at.
fn pieces_value(s: &Save, base: usize, owner: Owner, refs: impl Iterator<Item = u16>) -> String {
    let v: Vec<String> = refs.filter(|&g| g != sets::NO_BOX).map(|g| crate::views::box_piece_value(s, base, owner, g)).collect();
    if v.is_empty() { tr("None").into() } else { v.join(", ") }
}

/// Bytes of a field and the bits of each that belong to it.
type Footprint = Vec<(usize, u8)>;

fn range(a: usize, n: usize) -> Footprint {
    (a..a + n).map(|x| (x, 0xFF)).collect()
}

fn bit(base: usize, off: usize, i: usize) -> (usize, u8) {
    (base + off + i / 8, 1 << (i % 8))
}

/// The bits `first .. first + n` of the LSB-first field at `at`.
fn bits(at: usize, first: usize, n: usize) -> Footprint {
    let mut out: Footprint = vec![];
    for b in first..first + n {
        let (a, m) = (at + b / 8, 1u8 << (b % 8));
        match out.last_mut() {
            Some(last) if last.0 == a => last.1 |= m,
            _ => out.push((a, m)),
        }
    }
    out
}

impl Target {
    pub fn page(&self) -> &'static str {
        use Target::*;
        match self {
            Name | Hr | HrPoints | Funds | Wycademy | Playtime | VillageStar | HubStar | Points(..) | WeaponUse(..) | Title | Scene | Pose | CardMap(_)
            | Appearance | Gender | Greeting | StyleUse(_) | Pigment | Arts | QuestCounter | CourierPoints | Housekeeper | StartVillage => "character",
            Item(..) | Loadout(_) | Obtained | Wystones => "items",
            Equip(..) | Worn | Smithy(_) | MySet(..) | PalicoSet(_) => "equipment",
            Palico(..) | PalRole(_) | DojoDone | PalicoesHired | Scouting(_) | PalInbox => "palicoes",
            // the card's quest counts follow the cleared quests
            Quest(_) | Arena(_) | CardQuests(_) => "quests",
            Request(_) => "requests",
            Art(_) | Dish(_) | Ingredient(_) | Award(_) | Permits(_) | PermitPoints(..) | Levels(_) => "collections",
            Unlock(_) | Pet(_) | Moofahs | MoofahGifts => "unlocks",
            Monster(..) | DeMonster(..) => "monsters",
            Cards(_) | Blacklist => "cards",
            Opt(_) | Phrase(..) | AutoOn | ChatGroup | Brightness | Rumble | Language => "options",
            Slot(_) => "overview",
        }
    }

    /// Stable id the UI uses for the field (Undo, highlight).
    pub fn key(&self) -> String {
        use Target::*;
        match *self {
            Name => "name".into(),
            Hr => "hr".into(),
            HrPoints => "hr-points".into(),
            Funds => "funds".into(),
            Wycademy => "wycademy".into(),
            Playtime => "playtime".into(),
            VillageStar => "village-star".into(),
            HubStar => "hub-star".into(),
            Points(v, g) => format!("points:{}{v}", if g { "g" } else { "lr" }),
            WeaponUse(v, w) => format!("use:{v}:{w}"),
            Item(s, i) => format!("item:{}:{i}", store_key(s)),
            Loadout(k) => format!("loadout:{k}"),
            Equip(o, i) => format!("equip:{}:{i}", owner_key(o)),
            Worn => "worn".into(),
            Palico(i, f) => format!("palico:{i}:{}", pal_field(f)),
            Quest(i) => format!("quest:{i}"),
            Request(i) => format!("request:{i}"),
            Art(i) => format!("check:0:{i}"),
            Dish(i) => format!("check:1:{i}"),
            Ingredient(i) => format!("check:2:{i}"),
            Award(i) => format!("check:3:{i}"),
            Permits(d) => format!("permits:{d}"),
            PermitPoints(d, w) => format!("{}:{d}", if w { "permit-wait" } else { "permit-points" }),
            Levels(d) => format!("levels:{d}"),
            Monster(i, f) => format!("mon:{i}:{}", mon_field(f)),
            DeMonster(k, f) => format!("demon:{k}:{}", mon_field(f)),
            Obtained => "obtained".into(),
            Wystones => "wystones".into(),
            Smithy(i) => format!("smithy:{i}"),
            Title => "card-title".into(),
            Scene => "card-scene".into(),
            Pose => "card-pose".into(),
            CardMap(m) => format!("card-map:{m}"),
            Arena(q) => format!("arena:{q}"),
            Appearance => "appearance".into(),
            Gender => "gender".into(),
            CardQuests(k) => format!("quests:{k}"),
            Greeting => "card-greeting".into(),
            StyleUse(k) => format!("style:{k}"),
            Slot(k) => format!("slot:{k}"),
            MySet(k, p) => format!("myset:{k}:{}", set_part(p)),
            PalicoSet(k) => format!("palset:{k}"),
            Pigment => "pigment".into(),
            Arts => "arts".into(),
            Unlock(m) => format!("unlock:{}", unlocks::maps()[m].id),
            Pet(k) => format!("pet:{k}"),
            Moofahs => "moofahs".into(),
            MoofahGifts => "moofah-gifts".into(),
            QuestCounter => "quest-counter".into(),
            CourierPoints => "courier-points".into(),
            Housekeeper => "housekeeper".into(),
            StartVillage => "start-village".into(),
            Cards(inbox) => if inbox { "cards:inbox" } else { "cards:stored" }.into(),
            Blacklist => "blacklist".into(),
            Opt(k) => format!("opt:{}", options::OPTIONS[k].id),
            Phrase(auto, g, i) => format!("chat:{}:{g}:{i}", if auto { "auto" } else { "phrase" }),
            AutoOn => "auto-on".into(),
            ChatGroup => "chat-group".into(),
            Brightness => "brightness".into(),
            Rumble => "rumble".into(),
            Language => "language".into(),
            PalRole(r) => format!("pal-role:{r}"),
            DojoDone => "dojo-done".into(),
            PalicoesHired => "palicoes-hired".into(),
            Scouting(k) => format!("scouting:{}", otomo::REQUEST_FIELDS[k].0),
            PalInbox => "pal-inbox".into(),
        }
    }

    /// The key the page highlights for it (a monster's row rather than its cell).
    pub fn row_key(&self) -> String {
        match *self {
            Target::Monster(i, _) => format!("mon:{i}"),
            Target::DeMonster(k, _) => format!("demon:{k}"),
            Target::Levels(d) => format!("levels:{d}"),
            _ => self.key(),
        }
    }

    /// Its name in game terms: "Wycademy points", "Bherna · G rank points", "Arzuros · Hunted".
    pub fn label(&self, s: &Save, slot: usize) -> String {
        use Target::*;
        let t = tables();
        match *self {
            Name => tr("Name").into(),
            Hr => tr("Hunter Rank").into(),
            HrPoints => tr("HR points").into(),
            Funds => tr("Zenny").into(),
            Wycademy => tr("Wycademy points").into(),
            Playtime => tr("Play time").into(),
            VillageStar => tr("Village ★").into(),
            HubStar => tr("Hub ★").into(),
            Points(v, g) => {
                if g {
                    trf("{} · G rank points", &[&tr(VILLAGES[v])])
                } else {
                    trf("{} · Low rank points", &[&tr(VILLAGES[v])])
                }
            }
            WeaponUse(v, w) => trf("{} · {} quests", &[&tr(ch::USE_WEAPONS[w]), &tr(ch::VENUES[v])]),
            Item(st, i) => {
                if st == Store::Pouch {
                    trf("Pouch slot {}", &[&(i + 1)])
                } else {
                    trf("Item box slot {}", &[&(i + 1)])
                }
            }
            Loadout(k) => trf("Item loadout {}", &[&(k + 1)]),
            Equip(o, i) => {
                if o == Owner::Palico {
                    trf("Palico box slot {}", &[&(i + 1)])
                } else {
                    trf("Box slot {}", &[&(i + 1)])
                }
            }
            Worn => tr("Worn gear").into(),
            Palico(i, f) => {
                let n = palico::get(s, s.base(slot), i).name;
                let what = match f {
                    Pal::Name => tr("Name"),
                    Pal::Level => tr("Level"),
                    Pal::Exp => tr("Experience"),
                    Pal::Bias => tr("Forte"),
                    Pal::Greeting => tr("Greeting"),
                    Pal::Owner => tr("Original owner"),
                    Pal::Target => tr("Target"),
                    Pal::Moves => tr("Support moves"),
                    Pal::Skills => tr("Skills"),
                    Pal::Looks => tr("Looks"),
                    Pal::Gear => tr("Equipment"),
                    Pal::InUse => tr("In use as"),
                    Pal::All => tr("Whole Palico"),
                };
                if n.is_empty() {
                    trf("Palico place {} · {}", &[&(i + 1), &what])
                } else if palico::for_hire(i) {
                    trf("{} (for hire) · {}", &[&n, &what])
                } else {
                    format!("{n} · {what}")
                }
            }
            Quest(i) => crate::assets::quest_at(i).map(|q| crate::assets::quest_name(q.id, &q.name).into()).unwrap_or_else(|| trf("Quest {}", &[&i])),
            Request(i) => t
                .requests
                .iter()
                .find(|r| r.index == i)
                .map(|r| {
                    if r.quest_name.is_empty() {
                        trf("Delivery request {}", &[&i])
                    } else {
                        r.quest_id.map_or(r.quest_name.as_str(), |id| crate::assets::quest_name(id, &r.quest_name)).into()
                    }
                })
                .unwrap_or_else(|| trf("Request {}", &[&i])),
            Art(id) => t.arts.iter().find(|a| a.0 == id).map(|a| a.1.clone()).unwrap_or_default(),
            Dish(b) => t.canteen.iter().find(|c| c.0 == "dish" && c.1 == b).map(|c| c.2.clone()).unwrap_or_default(),
            Ingredient(b) => t.canteen.iter().find(|c| c.0 == "ingredient" && c.1 == b).map(|c| c.2.clone()).unwrap_or_default(),
            Award(b) => t.awards.iter().find(|a| a.0 == b).map(|a| a.2.clone()).unwrap_or_default(),
            Permits(d) => trf("{} · Special Permits", &[&tr(DEVIANTS[d])]),
            PermitPoints(d, w) => {
                if w {
                    trf("{} · points at the Courier", &[&tr(DEVIANTS[d])])
                } else {
                    trf("{} · Special Permit points", &[&tr(DEVIANTS[d])])
                }
            }
            Levels(d) => trf("{} · levels cleared", &[&tr(DEVIANTS[d])]),
            Monster(i, f) => {
                let what = mon_label(f);
                format!("{} · {what}", crate::assets::monster_name(i).unwrap_or(&t.monsters[i - 1].name))
            }
            DeMonster(k, f) => format!("{} · {}", crate::assets::de_monster_name(&monsters::DE_MONSTERS[k]), mon_label(f)),
            Obtained => tr("Items obtained").into(),
            Wystones => tr("Wystones").into(),
            Smithy(i) => smithy_label(i),
            Title => tr("Guild Card title").into(),
            Scene => tr("Guild Card scene").into(),
            Pose => tr("Guild Card pose").into(),
            CardMap(m) => match gc::MAPS[m] {
                gc::Map::Words => tr("Title words unlocked").into(),
                gc::Map::Links => tr("Title linking words unlocked").into(),
                gc::Map::Scenes => tr("Guild Card scenes unlocked").into(),
                gc::Map::Poses => tr("Guild Card poses unlocked").into(),
            },
            Arena(q) => trf("{} · Arena record", &[&arena_quest(q)]),
            Appearance => tr("Appearance").into(),
            Gender => tr("Body").into(),
            CardQuests(k) => trf("{} quests", &[&tr(ch::QUEST_KINDS[k])]),
            Greeting => tr("Guild Card greeting").into(),
            StyleUse(k) => trf("{} quests", &[&tr(ch::STYLES[k])]),
            Slot(k) => trf("Character slot {}", &[&(k + 1)]),
            MySet(k, p) => {
                let what = match p {
                    SetPart::Name => tr("Name"),
                    SetPart::Gear => tr("Gear"),
                    SetPart::Pigment => tr("Pigment"),
                    SetPart::Arts => tr("Style and Hunter Arts"),
                };
                let m = sets::my_set(s, s.base(slot), k);
                if m.used() {
                    format!("{} · {what}", trf("My Set {} “{}”", &[&(k + 1), &m.name]))
                } else {
                    format!("{} · {what}", trf("My Set {}", &[&(k + 1)]))
                }
            }
            PalicoSet(k) => trf("Palico set {}", &[&(k + 1)]),
            Pigment => tr("Armor pigment").into(),
            Arts => tr("Hunting style and Hunter Arts").into(),
            Unlock(m) => crate::views::unlock_map_name(m),
            Pet(k) => trf("{} pet", &[&tr(["Bherna", "Kokoto", "Pokke", "Yukumo"][k])]),
            Moofahs => tr("Moofah affection").into(),
            MoofahGifts => tr("Moofah gifts").into(),
            QuestCounter => tr("Quest counter").into(),
            CourierPoints => tr("Courier points").into(),
            Housekeeper => tr("Housekeeper").into(),
            StartVillage => tr("Start in").into(),
            Cards(false) => tr("Guild Cards").into(),
            Cards(true) => tr("Guild Card Inbox").into(),
            Blacklist => tr("Blocked-user List").into(),
            Opt(k) => crate::views::option_name(k),
            Phrase(auto, g, i) => {
                let what = if auto { crate::views::auto_trigger(i) } else { trf("Shoutout {}", &[&(i + 1)]) };
                format!("{} · {what}", crate::views::chat_group_name(g))
            }
            AutoOn => tr("Auto-Shoutouts on").into(),
            ChatGroup => tr("Chat group in use").into(),
            Brightness => tr("TV Brightness").into(),
            Rumble => tr("Rumble").into(),
            PalRole(r) => crate::views::role_name(r),
            DojoDone => tr("Palico Dojo sessions completed").into(),
            PalicoesHired => tr("Palicoes hired").into(),
            Scouting(k) => trf("Palico Scout · {}", &[&crate::views::request_field_name(k)]),
            PalInbox => tr("StreetPass Palicoes").into(),
            Language => tr("Language").into(),
        }
    }

    /// Its value as the UI shows it ("9,999,999", "Mega Potion ×10", "Cleared", "98 %").
    pub fn read(&self, s: &Save, slot: usize) -> String {
        use Target::*;
        let base = s.base(slot);
        let on = |off: usize, i: usize| s.bit(base + off, i);
        let yes = |v: bool, a: &str, b: &str| if v { a.to_string() } else { b.to_string() };
        match *self {
            Name => ch::get(s, base).name,
            Hr => num(ch::get(s, base).hr),
            HrPoints => num(s.u32(base + ch::HR_POINTS)),
            Funds => num(s.u32(base + ch::FUNDS)),
            Wycademy => num(s.u32(base + ch::WYCADEMY)),
            Playtime => playtime(s.u32(base + ch::PLAYTIME)),
            VillageStar => num(s.u16(base + pg::VIL_STAR)),
            HubStar => num(s.u16(base + pg::HUB_STAR)),
            Points(v, g) => num(s.u32(base + if g { ch::POINTS_G } else { ch::POINTS_LR } + 4 * v)),
            WeaponUse(v, w) => num(ch::weapon_use(s, base, v, w)),
            Item(st, i) => {
                let x = items::get(s, base, st, i);
                if x.is_empty() { tr("Empty").into() } else { format!("{} ×{}", assets::item_name(x.id), x.count) }
            }
            Loadout(k) => {
                let l = items::loadout(s, base, k);
                let n = l.items.iter().filter(|x| x.0 != 0).count();
                if l.name.is_empty() && n == 0 {
                    tr("Empty").into()
                } else {
                    format!("{} · {}", l.name, trn("{} item", "{} items", n as i64, &[&num(n as i64)]))
                }
            }
            Equip(o, i) => crate::views::equip_value(o, &equipment::get(s, base, o, i)),
            Worn => pieces_value(s, base, Owner::Hunter, (0..sets::PIECES).map(|k| s.u16(base + equipment::WORN + 2 * k))),
            Palico(i, f) => {
                let p = palico::get(s, base, i);
                match f {
                    Pal::Name => p.name,
                    Pal::Level => num(p.level),
                    Pal::Exp => num(p.exp),
                    Pal::Bias => tr(palico::BIASES.get(p.bias as usize).copied().unwrap_or("?")).into(),
                    Pal::Greeting => p.greeting,
                    Pal::Owner => p.owner,
                    Pal::Target => tr(palico::TARGETS.get(p.target as usize).copied().unwrap_or("?")).into(),
                    Pal::Moves => palico_names(&assets::names().support_moves, &p.moves),
                    Pal::Skills => palico_names(&assets::names().palico_skills, &p.skills_on),
                    Pal::Looks => {
                        let coat = assets::names().palico_coats.get(p.looks[6] as usize).cloned().unwrap_or_else(|| trf("Type {}", &[&(p.looks[6] + 1)]));
                        let [r, g, b, _] = p.colours[0];
                        format!("{coat} · #{r:02x}{g:02x}{b:02x}")
                    }
                    Pal::Gear => {
                        let at = base + palico::offset(i) + palico::GEAR;
                        pieces_value(s, base, Owner::Palico, (0..PALICO_PIECES).map(|k| s.u16(at + 2 * k)))
                    }
                    Pal::InUse => {
                        let name = |r| if r == 0 { tr("Prowler").into() } else { crate::views::role_name(r) };
                        let v: Vec<String> = otomo::flagged(s, base, i).into_iter().map(name).collect();
                        if v.is_empty() { tr("Not in use").into() } else { v.join(", ") }
                    }
                    Pal::All if palico::is_empty(s, base, i) => tr("No Palico").into(),
                    Pal::All => trf("{} · Lv {} · {}", &[&p.name, &p.level, &tr(palico::BIASES.get(p.bias as usize).copied().unwrap_or("?"))]),
                }
            }
            Quest(i) => {
                if on(pg::CLEARED, i) {
                    tr("Cleared").into()
                } else if on(pg::FAILED, i) {
                    tr("Failed").into()
                } else {
                    yes(on(pg::SEEN, i), tr("Seen"), tr("Not seen"))
                }
            }
            Request(i) => {
                let r = tables().requests.iter().find(|r| r.index == i);
                let flag = |f: Option<usize>| f.is_some_and(|f| on(pg::FLAGS, f));
                match r {
                    Some(r) if flag(r.done_flag) => tr("Reported").into(),
                    Some(r) if flag(r.accept_flag) => tr("Accepted").into(),
                    _ => tr("Open").into(),
                }
            }
            Art(id) => yes(on(pg::ARTS, id as usize), tr("Unlocked"), tr("Locked")),
            Dish(b) => yes(on(pg::DISHES, b), tr("Unlocked"), tr("Locked")),
            Ingredient(b) => yes(on(pg::INGREDIENTS, b), tr("Unlocked"), tr("Locked")),
            Award(b) => yes(on(pg::AWARDS_CARD, b), tr("Earned"), tr("Not earned")),
            Permits(d) => num(s.u8(base + pg::PERMITS + d)),
            PermitPoints(d, w) => num(Char::new(s, slot).permit_points(d, w)),
            Levels(d) => {
                let (q0, n) = Char::deviant_levels(d);
                format!("{} / {n}", (0..n).filter(|&k| on(pg::CLEARED, q0 + k)).count())
            }
            Monster(i, f) => {
                let r = monsters::get(s, base, i);
                let pct = |v: u16| if v == 0 { "—".to_string() } else { format!("{v} %") };
                match f {
                    Mon::Hunts => num(r.hunts),
                    Mon::Captures => num(r.captures),
                    Mon::Min => pct(r.min),
                    Mon::Max => pct(r.max),
                    Mon::Notes => yes(monsters::notes(s, base, i).unwrap_or(false), tr("Unlocked"), tr("Locked")),
                }
            }
            DeMonster(k, f) => {
                let m = &monsters::DE_MONSTERS[k];
                let r = monsters::de_get(s, base, m).unwrap_or_default();
                let pct = |v: u16| if v == 0 { "—".to_string() } else { format!("{v} %") };
                match f {
                    Mon::Hunts => num(r.hunts),
                    Mon::Captures => num(r.captures),
                    Mon::Min => pct(r.min),
                    Mon::Max => pct(r.max),
                    Mon::Notes => yes(monsters::de_notes(s, base, m).unwrap_or(false), tr("Unlocked"), tr("Locked")),
                }
            }
            Obtained => {
                let n = (1..=items::OBTAINED_MAX_ID).filter(|&id| items::obtained(s, base, id)).count() as i64;
                trn("{} item", "{} items", n, &[&num(n)])
            }
            Wystones => {
                let pair = |p: usize| (2 * p..2 * p + 2).map(|k| crate::views::wystone_name(items::wystone(s, base, k))).collect::<Vec<_>>().join(", ");
                trf("{0}; Prowler: {1}", &[&pair(0), &pair(1)])
            }
            Smithy(i) => {
                let (n, all) = smithy::count(s, base, &crate::assets::smithy_lists()[i], ch::get(s, base).gender);
                trf("{} of {} listed", &[&num(n as i64), &num(all as i64)])
            }
            Title => card_title(gc::title(s, base)),
            Scene => card_name(&assets::names().gc_scenes, gc::scene(s, base) as usize),
            Pose => card_name(&assets::names().gc_poses, gc::pose(s, base) as usize),
            CardMap(m) => {
                let (_, _, n) = gc::MAPS[m].at();
                let k = (0..n).filter(|&i| gc::unlocked(s, base, gc::MAPS[m], i)).count();
                trf("{} of {} unlocked", &[&num(k as i64), &num(n as i64)])
            }
            Arena(q) => match arena::best(s, base, q) {
                Some(e) => format!("{} · {}", arena_time(e.time), arena_grade(e.grade)),
                None => tr("No record").into(),
            },
            Appearance => {
                let l = |k| ch::look(s, base, k) as i32;
                trf("Face {} · Hairstyle {} · Voice {}", &[&(l(ch::LOOK_FACE) + 1), &(l(ch::LOOK_HAIR) + 1), &l(ch::LOOK_VOICE)])
            }
            Gender => body_type(ch::look(s, base, ch::LOOK_GENDER)),
            CardQuests(k) => num(ch::card_quests(s, base, k)),
            Greeting => ch::greeting(s, base),
            StyleUse(k) => num(ch::style_use(s, base, k)),
            Slot(k) if !s.slot_used(k) => tr("Empty").into(),
            Slot(k) => {
                let c = ch::get(s, s.base(k));
                trf("{} · HR {} · {}", &[&c.name, &num(c.hr), &playtime(c.playtime)])
            }
            MySet(k, p) => {
                let m = sets::my_set(s, base, k);
                match p {
                    SetPart::Name => m.name,
                    SetPart::Gear => pieces_value(s, base, Owner::Hunter, m.gear.into_iter()),
                    SetPart::Pigment => crate::views::pigment_value(&m.pigment),
                    SetPart::Arts => crate::views::arts_value(&m.arts),
                }
            }
            PalicoSet(k) => {
                let p = sets::palico_set(s, base, k);
                if !p.used() {
                    return tr("Empty").into();
                }
                let v: Vec<String> = p.gear.iter().filter(|&&g| g != sets::NO_BOX).map(|&g| crate::views::box_piece_value(s, base, Owner::Palico, g)).collect();
                format!("{} · {}", p.name, if v.is_empty() { tr("None").to_string() } else { v.join(", ") })
            }
            Pigment => crate::views::pigment_value(&sets::pigment(s, base)),
            Arts => crate::views::arts_value(&sets::arts(s, base)),
            Unlock(m) => {
                let (k, n) = unlocks::count(s, base, m);
                trf("{} of {}", &[&num(k as i64), &num(n as i64)])
            }
            Pet(k) => {
                let c = crate::views::pet_costume_name(unlocks::pet_costume(s, base, k));
                let n = unlocks::pet_name(s, base, k);
                if unlocks::adopted(s, base, k) { trf("{} · {} · adopted", &[&n, &c]) } else { format!("{n} · {c}") }
            }
            Moofahs => (0..unlocks::PETS).map(|k| unlocks::moofah(s, base, k).to_string()).collect::<Vec<_>>().join(" · "),
            MoofahGifts => num(unlocks::moofah_gifts(s, base)),
            QuestCounter => num(Char::new(s, slot).quest_counter()),
            CourierPoints => num(Char::new(s, slot).courier_points()),
            Housekeeper => crate::views::housekeeper_name(unlocks::housekeeper(s, base)),
            StartVillage => crate::views::start_place_name(unlocks::start_village(s, base)),
            Cards(inbox) => {
                let c = cards::names(s, base, if inbox { cards::List::Inbox } else { cards::List::Stored });
                let n = trn("{n} card", "{n} cards", c.len() as i64, &[]);
                if c.is_empty() { n } else { format!("{n}: {}", c.join(", ")) }
            }
            Blacklist => {
                let b = cards::blacklist(s);
                if b.is_empty() { tr("Empty").into() } else { b.iter().map(|b| b.name.as_str()).collect::<Vec<_>>().join(", ") }
            }
            Opt(k) => crate::views::choice_name(options::OPTIONS[k].choices, options::option(s, base, k)),
            Phrase(auto, g, i) => {
                let p = options::phrase(s, base, auto, g, i);
                if p.is_empty() { tr("Empty").into() } else { format!("“{p}”") }
            }
            // "Group 1: 1–6 · Group 2: …": the lines on in each group
            AutoOn => (0..options::GROUPS)
                .map(|g| {
                    let on: Vec<String> = (0..options::AUTO_PER_GROUP).filter(|&i| options::auto_on(s, base, g, i)).map(|i| (i + 1).to_string()).collect();
                    format!("{}: {}", crate::views::chat_group_name(g), if on.is_empty() { tr("None").to_string() } else { on.join(", ") })
                })
                .collect::<Vec<_>>()
                .join(" · "),
            ChatGroup => crate::views::chat_group_name(options::chat_group(s, base) as usize),
            Brightness => num(s.u8(options::BRIGHTNESS)),
            Rumble => crate::views::choice_name(options::Choices::OnOff, !options::rumble(s) as u8),
            Language => crate::views::language_name(s.u8(options::LANGUAGE)),
            PalRole(r) => otomo::role(s, base, r).map_or_else(|| tr("None").into(), |i| palico::get(s, base, i).name),
            DojoDone => num(otomo::dojo_done(s, base)),
            PalicoesHired => num(otomo::hired(s, base)),
            Scouting(k) => crate::views::request_value_name(k, otomo::request(s, base, k)),
            PalInbox => {
                let b = otomo::inbox(s, base);
                let n = trn("{n} Palico", "{n} Palicoes", b.len() as i64, &[]);
                if b.is_empty() { n } else { format!("{n}: {}", b.iter().map(|(_, p)| p.name.as_str()).collect::<Vec<_>>().join(", ")) }
            }
        }
    }

    /// Every value of character `slot` the editor names, then the ones the characters
    /// share (the blocked users, the title menu's settings): what a comparison of two
    /// saves goes through. Whole slots and Palico copies are left out: their parts are
    /// listed one by one.
    pub fn all(s: &Save) -> (Vec<Target>, Vec<Target>) {
        use Target::*;
        let t = tables();
        let mut v = vec![Name, Hr, HrPoints, Funds, Wycademy, Playtime, VillageStar, HubStar, Appearance, Gender, Greeting, Title, Scene, Pose, Pigment, Arts];
        v.extend((0..VILLAGES.len()).flat_map(|k| [Points(k, false), Points(k, true)]));
        v.extend((0..ch::VENUES.len()).flat_map(|venue| (0..ch::USE_WEAPONS.len()).map(move |w| WeaponUse(venue, w))));
        v.extend((0..ch::QUEST_KINDS.len()).map(CardQuests));
        v.extend((0..ch::STYLES.len()).map(StyleUse));
        v.extend((0..Store::Box.len(s)).map(|i| Item(Store::Box, i)));
        v.extend((0..Store::Pouch.len(s)).map(|i| Item(Store::Pouch, i)));
        v.extend((0..items::LOADOUT_N).map(Loadout));
        v.extend((0..Owner::Hunter.len(s)).map(|i| Equip(Owner::Hunter, i)));
        v.extend((0..Owner::Palico.len(s)).map(|i| Equip(Owner::Palico, i)));
        v.push(Worn);
        v.extend((0..sets::MY_SETS_N).flat_map(|k| SET_PARTS.map(|p| MySet(k, p))));
        v.extend((0..sets::PALICO_SETS_N).map(PalicoSet));
        let pal = [Pal::Name, Pal::Level, Pal::Exp, Pal::Bias, Pal::Greeting, Pal::Owner, Pal::Target, Pal::Moves, Pal::Skills, Pal::Looks, Pal::Gear];
        v.extend((0..palico::PLACES).flat_map(|i| pal.map(|f| Palico(i, f))));
        v.extend((0..otomo::ROLE_N).map(PalRole));
        v.extend([DojoDone, PalicoesHired, PalInbox]);
        v.extend((0..otomo::REQUEST_FIELDS.len()).map(Scouting));
        v.extend(t.quests.iter().map(|q| Quest(q.index)));
        let mut req: Vec<usize> = t.requests.iter().map(|r| r.index).chain(t.offers.iter().map(|o| o.index)).collect();
        req.sort_unstable();
        req.dedup();
        v.extend(req.into_iter().map(Request));
        v.extend(t.arts.iter().map(|a| Art(a.0)));
        v.extend((0..99).map(Dish));
        v.extend((0..45).map(Ingredient));
        v.extend((0..132).map(Award));
        v.extend((0..DEVIANTS.len()).flat_map(|d| [Permits(d), PermitPoints(d, false), PermitPoints(d, true), Levels(d)]));
        v.extend((1..=monsters::N).flat_map(|i| [Mon::Hunts, Mon::Captures, Mon::Min, Mon::Max, Mon::Notes].map(|f| Monster(i, f))));
        v.extend((0..monsters::DE_MONSTERS.len()).flat_map(|k| [Mon::Hunts, Mon::Captures, Mon::Min, Mon::Max, Mon::Notes].map(|f| DeMonster(k, f))));
        v.push(Obtained);
        v.push(Wystones);
        v.extend((0..crate::assets::smithy_lists().len()).map(Smithy));
        v.extend((0..gc::MAPS.len()).map(CardMap));
        v.extend((0..arena::quests().len()).map(Arena));
        v.extend((0..unlocks::maps().len()).map(Unlock));
        v.extend((0..unlocks::PETS).map(Pet));
        v.extend([Moofahs, MoofahGifts, QuestCounter, CourierPoints, Housekeeper, StartVillage, Cards(false), Cards(true), AutoOn, ChatGroup]);
        v.extend((0..options::OPTIONS.len()).map(Opt));
        for auto in [false, true] {
            let n = if auto { options::AUTO_PER_GROUP } else { options::PER_GROUP };
            v.extend((0..options::GROUPS).flat_map(|g| (0..n).map(move |i| Phrase(auto, g, i))));
        }
        (v, vec![Blacklist, Brightness, Rumble, Language])
    }

    /// The bytes that hold the value, its copies included.
    pub fn bytes(&self, s: &Save, slot: usize) -> Vec<usize> {
        self.footprint(s, slot).into_iter().map(|(a, _)| a).collect()
    }

    /// The bytes (and bits) that hold the value, its copies included.
    fn footprint(&self, s: &Save, slot: usize) -> Footprint {
        use Target::*;
        let base = s.base(slot);
        let hr_copies = || [range(base + ch::HDR_HR, 2), range(base + ch::CARD_HR, 2)].concat();
        match *self {
            Name => [range(base + ch::HDR_NAME, ch::NAME_LEN), range(base + ch::PLAYER_NAME, ch::NAME_LEN), range(base + ch::CARD, 2 * ch::CARD_NAME_UNITS)]
                .concat(),
            Hr => [
                range(base + ch::HR_POINTS, 4),
                vec![bit(base, ch::PROGRESS, ch::HR_RELEASED_BIT), bit(base, ch::PROGRESS_NEW, ch::HR_RELEASED_BIT)],
                hr_copies(),
            ]
            .concat(),
            HrPoints => [range(base + ch::HR_POINTS, 4), hr_copies()].concat(),
            Funds => [range(base + ch::FUNDS, 4), range(base + ch::HDR_FUNDS, 4)].concat(),
            Wycademy => range(base + ch::WYCADEMY, 4),
            Playtime => [range(base + ch::PLAYTIME, 4), range(base + ch::HDR_PLAYTIME, 4), range(base + ch::CARD_PLAYTIME, 4)].concat(),
            VillageStar => range(base + pg::VIL_STAR, 2),
            HubStar => [range(base + pg::HUB_STAR, 2), hr_copies()].concat(),
            Points(v, g) => range(base + if g { ch::POINTS_G } else { ch::POINTS_LR } + 4 * v, 4),
            WeaponUse(v, w) => range(base + ch::WEAPON_USE + 2 * (15 * v + w), 2),
            Item(Store::Box, i) if i >= items::BOX_N => range(items::de_slot(s, base, i), 4),
            Item(st, i) => bits(base + if st == Store::Pouch { items::POUCH } else { items::BOX }, 19 * i, 19),
            Loadout(k) => range(base + items::LOADOUTS + items::LOADOUT_SZ * k, items::LOADOUT_SZ),
            Equip(o, i) => range(equipment::entry_at(s, base, o, i), equipment::ENTRY),
            Worn => range(base + equipment::WORN, 2 * sets::PIECES),
            Palico(i, f) => {
                let o = base + palico::offset(i);
                match f {
                    Pal::Name => range(o, palico::NAME),
                    Pal::Level => range(o + palico::LEVEL, 1),
                    Pal::Exp => range(o + palico::EXP, 4),
                    Pal::Bias => range(o + palico::BIAS, 1),
                    Pal::Greeting => range(o + palico::GREETING.0, palico::GREETING.1),
                    Pal::Owner => range(o + palico::OWNER.0, palico::OWNER.1),
                    Pal::Target => range(o + palico::TARGET, 1),
                    // with the roll pattern and the length, which say what the list's slots are
                    Pal::Moves => [range(o + palico::MOVES, 8), range(o + palico::LEARNED, 16), range(o + palico::MOVE_PATTERN, 2)].concat(),
                    Pal::Skills => [range(o + palico::SKILLS_ON, 8), range(o + palico::SKILLS, 12), range(o + palico::SKILL_PATTERN, 2)].concat(),
                    Pal::Looks => [range(o + palico::LOOKS, 12), range(o + palico::COLOURS, 36)].concat(),
                    Pal::Gear => range(o + palico::GEAR, 2 * PALICO_PIECES),
                    Pal::InUse => {
                        let flags = otomo::USE_FLAGS.iter().fold(0, |a, b| a | b).to_le_bytes();
                        flags.into_iter().enumerate().filter(|x| x.1 != 0).map(|(k, m)| (o + palico::FLAGS + k, m)).collect()
                    }
                    // the entries it wears now: put back, they are free again
                    Pal::All => {
                        let worn = palico::gear(s, base, i).into_iter().map(|j| range(base + equipment::PALICO_BOX + equipment::ENTRY * j, equipment::ENTRY));
                        std::iter::once(range(o, palico::RECORD)).chain(worn).flatten().collect()
                    }
                }
            }
            Quest(i) => {
                let mut v = vec![bit(base, pg::CLEARED, i), bit(base, pg::SEEN, i), bit(base, pg::FAILED, i)];
                // the quest sets it completes
                if let Some(q) = crate::assets::quest_at(i) {
                    v.extend(q.sets.iter().map(|&set| bit(base, pg::QUESTSETS, set as usize)));
                }
                v
            }
            Request(i) => {
                let t = tables();
                let mut flags: Vec<usize> = vec![];
                if let Some(r) = t.requests.iter().find(|r| r.index == i) {
                    flags.extend(r.accept_flag);
                    flags.extend(r.done_flag);
                }
                if let Some(o) = t.offers.iter().find(|o| o.index == i) {
                    flags.push(o.accept_flag);
                    flags.extend(o.also.iter().map(|f| f.unsigned_abs() as usize));
                }
                flags.into_iter().map(|f| bit(base, pg::FLAGS, f)).collect()
            }
            Art(id) => vec![bit(base, pg::ARTS, id as usize)],
            Dish(b) => vec![bit(base, pg::DISHES, b)],
            Ingredient(b) => vec![bit(base, pg::INGREDIENTS, b)],
            Award(b) => vec![bit(base, pg::AWARDS_CARD, b), bit(base, pg::AWARDS_GAME, b)],
            Permits(d) => range(base + pg::PERMITS + d, 1),
            PermitPoints(d, w) => range(base + if w { pg::PERMIT_WAITING } else { pg::PERMIT_POINTS } + 2 * d, 2),
            Levels(d) => {
                let (q0, n) = Char::deviant_levels(d);
                (q0..q0 + n).flat_map(|q| [bit(base, pg::CLEARED, q), bit(base, pg::SEEN, q)]).collect()
            }
            Monster(i, f) => match f {
                Mon::Hunts => range(base + monsters::HUNTS + 2 * i, 2),
                Mon::Captures => range(base + monsters::CAPTURES + 2 * i, 2),
                Mon::Min => range(base + monsters::SIZES + 4 * i, 2),
                Mon::Max => range(base + monsters::SIZES + 4 * i + 2, 2),
                Mon::Notes => match monsters::meta(i).notes_bit {
                    Some(b) => vec![bit(base, monsters::NOTES, b), bit(base, monsters::NOTES_NEW, b)],
                    None => vec![],
                },
            },
            DeMonster(k, f) => {
                let m = &monsters::DE_MONSTERS[k];
                match (m.slot, f) {
                    (_, Mon::Notes) => m.notes.map_or(vec![], |b| vec![bit(base, monsters::NOTES, b), bit(base, monsters::NOTES_NEW, b)]),
                    (Some(i), _) => Monster(i, f).footprint(s, slot),
                    // a leased monster's record is somewhere in the mod's store
                    (None, _) => range(base + mhgu_save::destore::AT, mhgu_save::destore::LEN),
                }
            }
            Obtained => range(base + items::OBTAINED, 376),
            Wystones => range(base + items::WYSTONES, 6),
            Smithy(i) => match smithy::at(&crate::assets::smithy_lists()[i].list) {
                // an armor list past 576 records keeps the rest in the mod's store
                Some((listed, new, n)) if crate::assets::smithy_lists()[i].list.starts_with("armor:") && crate::assets::smithy_lists()[i].records > 2 * n => {
                    [range(base + listed, n), range(base + new, n), range(base + mhgu_save::destore::AT, mhgu_save::destore::LEN)].concat()
                }
                Some((listed, new, n)) => [range(base + listed, n), range(base + new, n)].concat(),
                None => vec![],
            },
            Title => range(base + gc::TITLE, 6),
            Scene => range(base + gc::SCENE, 1),
            Pose => range(base + gc::POSE, 1),
            CardMap(m) => {
                let (on, new, n) = gc::MAPS[m].at();
                [bits(base + on, 0, n), bits(base + new, 0, n)].concat()
            }
            Arena(q) => [
                range(base + arena::LOG + 20 * q, 20),
                range(base + arena::PARTNERS + 8 * q, 8),
                range(base + arena::BEST + 12 * q, 12),
                bits(base + arena::SETS, 5 * q, 5),
                bits(base + arena::SETS_NEW, 5 * q, 5),
            ]
            .concat(),
            Appearance => ch::LOOKS
                .into_iter()
                .zip(ch::LOOK_COLOURS)
                .flat_map(|(a, c)| {
                    let bytes =
                        [ch::LOOK_VOICE, ch::LOOK_EYES, ch::LOOK_CLOTHING, ch::LOOK_HAIR, ch::LOOK_FACE, ch::LOOK_FEATURES].map(|k| (base + a + k, 0xFF));
                    [bytes.to_vec(), range(base + c + 4 * ch::COLOUR_SKIN, 4), range(base + c + 4 * ch::COLOUR_CLOTHING, 4)].concat()
                })
                .collect(),
            Gender => ch::LOOKS.iter().map(|&a| (base + a + ch::LOOK_GENDER, 0xFF)).chain([(base + ch::HDR_GENDER, 0xFF)]).collect(),
            CardQuests(k) => range(base + ch::CARD_QUESTS + 2 * k, 2),
            Greeting => range(base + ch::CARD_GREETING, 2 * ch::GREETING_UNITS),
            StyleUse(k) => range(base + ch::STYLE_USE + 2 * k, 2),
            Slot(k) => [range(s.base(k), slots::LEN), range(save::SLOT_USED + k, 1), range(save::LAST_PLAYED, 1)].concat(),
            MySet(k, p) => {
                let o = base + sets::MY_SETS + sets::MY_SET * k;
                match p {
                    SetPart::Name => range(o, sets::NAME_LEN),
                    // the seven box indices and the decorations copied with them
                    SetPart::Gear => range(o + sets::GEAR, sets::PIGMENT - sets::GEAR),
                    // colours, colour modes and own-colour flags
                    SetPart::Pigment => range(o + sets::PIGMENT, sets::STYLE - sets::PIGMENT),
                    // style, arts, SP bits
                    SetPart::Arts => range(o + sets::STYLE, sets::SP + 1 - sets::STYLE),
                }
            }
            PalicoSet(k) => range(base + sets::PALICO_SETS + sets::PALICO_SET * k, sets::PALICO_SET),
            Pigment => {
                let colours = ch::LOOK_COLOURS.iter().flat_map(|&c| range(base + c, 20));
                [sets::PLAYER_OWN, sets::HDR_OWN]
                    .iter()
                    .flat_map(|&a| range(base + a, 2))
                    .chain([sets::PLAYER_MODES, sets::HDR_MODES].iter().flat_map(|&a| range(base + a, 4)))
                    .chain(colours)
                    .collect()
            }
            Arts => [
                range(base + sets::PLAYER_ARTS, 8),
                range(base + sets::HDR_ARTS, 8),
                ch::LOOKS[..2].iter().map(|&l| (base + l + sets::LOOK_STYLE, 0xFF)).collect(),
            ]
            .concat(),
            Unlock(m) => {
                let mp = &unlocks::maps()[m];
                let mut f = range(base + mp.on, mp.bytes);
                if let Some(n) = mp.new {
                    f.extend(range(base + n, mp.bytes));
                }
                match mp.id.as_str() {
                    "lab" => {
                        for a in [unlocks::LAB_OFFERED, unlocks::LAB_OFFERED_NEW] {
                            f.extend(range(base + a, mp.bytes));
                        }
                        // the supply sets that follow the Lab, never set 2 (the Division's)
                        for k in (1..=24).filter(|&k| unlocks::supply_lab(k).is_some()) {
                            f.extend([bit(base, unlocks::SUPPLY, k), bit(base, unlocks::SUPPLY_NEW, k)]);
                        }
                    }
                    "notes2" => f.extend(unlocks::entries(m).iter().map(|e| bit(base, monsters::NOTES_NEW, e.id as usize))),
                    _ => {}
                }
                f
            }
            // the adoption's default costume and event flags; 769 is every pet's (restore)
            Pet(k) => {
                let c = unlocks::PET_DEFAULT[k] as usize;
                let mut f =
                    [range(base + unlocks::PET_NAMES + unlocks::PET_NAME_LEN * k, unlocks::PET_NAME_LEN), range(base + unlocks::PET_COSTUMES + k, 1)].concat();
                f.extend([
                    bit(base, unlocks::PETS_ADOPTED, k),
                    bit(base, unlocks::COSTUMES, c),
                    bit(base, unlocks::COSTUMES_NEW, c),
                    bit(base, pg::FLAGS, unlocks::ADOPT_FLAG),
                ]);
                if k > 0 {
                    f.push(bit(base, pg::FLAGS, unlocks::POOGIE_FLAGS + k));
                }
                f
            }
            Moofahs => {
                let (on, new, _) = gc::Map::Words.at();
                [range(base + unlocks::MOOFAHS, unlocks::PETS), vec![bit(base, on, unlocks::MOOFAH_WORD), bit(base, new, unlocks::MOOFAH_WORD)]].concat()
            }
            MoofahGifts => {
                let a = unlocks::MOOFAH_AWARD;
                [range(base + unlocks::MOOFAH_GIFTS, 1), vec![bit(base, pg::AWARDS_CARD, a), bit(base, pg::AWARDS_GAME, a)]].concat()
            }
            QuestCounter => [range(base + pg::QUEST_COUNTER, 4), range(base + pg::COURIER_TALK, 4)].concat(),
            CourierPoints => range(base + pg::COURIER_POINTS, 4),
            Housekeeper => range(base + unlocks::HOUSEKEEPER, 1),
            StartVillage => range(base + unlocks::START_VILLAGE, 1),
            Cards(inbox) => {
                let l = if inbox { cards::List::Inbox } else { cards::List::Stored };
                let (at, n, info, info_len) = l.at();
                [range(base + at, l.size()), range(base + info, n * info_len)].concat()
            }
            Blacklist => range(cards::BLACKLIST, cards::BLOCKED * 96),
            Opt(k) => range(base + options::OPTIONS[k].at, 1),
            Phrase(auto, g, i) => {
                let (at, n) = options::phrase_slot(auto, g, i);
                range(base + at, n)
            }
            AutoOn => range(base + options::AUTO_ON, 4),
            ChatGroup => range(base + options::CHAT_GROUP, 2),
            Brightness => range(options::BRIGHTNESS, 1),
            Rumble => range(options::RUMBLE, 1),
            Language => range(options::LANGUAGE, 1),
            PalRole(r) => range(base + otomo::ROLES + r, 1),
            DojoDone => range(base + otomo::DOJO_DONE, 1),
            PalicoesHired => range(base + otomo::HIRED, 1),
            Scouting(k) => {
                let (_, pos, width) = otomo::REQUEST_FIELDS[k];
                bits(base + otomo::REQUEST, pos, width)
            }
            PalInbox => {
                [range(base + otomo::INBOX, otomo::INBOX_N * otomo::SP_LEN), range(base + otomo::INBOX_INFO, otomo::INBOX_N * otomo::INFO_LEN)].concat()
            }
        }
    }

    /// Put the file's value back, then redo what depends on it (HR copies, the Guild
    /// Card monster log, the Palicoes' role flags).
    pub fn restore(&self, live: &mut Save, orig: &Save, slot: usize) {
        // a leased monster's record goes back by value: the store's other records stay
        if let Target::DeMonster(k, f) = *self
            && f != Mon::Notes
            && monsters::DE_MONSTERS[k].slot.is_none()
        {
            let (m, base) = (&monsters::DE_MONSTERS[k], live.base(slot));
            if let Some(r) = monsters::de_get(orig, base, m) {
                monsters::de_set(live, base, m, r);
            }
            return;
        }
        for (a, m) in self.footprint(live, slot) {
            let v = (live.u8(a) & !m) | (orig.u8(a) & m);
            if v != live.u8(a) {
                live.set_u8(a, v);
            }
        }
        let base = live.base(slot);
        match *self {
            Target::Hr | Target::HrPoints | Target::HubStar => {
                let p = live.u32(base + ch::HR_POINTS);
                ch::set_hr_points(live, base, p);
            }
            Target::Monster(i, _) => monsters::sync_card(live, base, i),
            Target::PalRole(_) => otomo::sync_flags(live, base),
            // another pet still adopted keeps the flag every adoption raises
            Target::Pet(_) if (0..unlocks::PETS).any(|k| unlocks::adopted(live, base, k)) => {
                Char::new(&mut *live, slot).set_flag(unlocks::ADOPT_FLAG, true);
            }
            _ => {}
        }
    }
}

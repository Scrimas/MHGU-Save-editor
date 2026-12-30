# MHGU Save Editor

A save editor for **Monster Hunter Generations Ultimate** (Nintendo Switch, emulator
saves and console backups), for Windows, macOS, Linux and Android phones and tablets.

<a href="docs/screenshots/README.md#overview"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/01-overview-dark.png"><img alt="Overview: progress of the character and one-click goals, two of them staged for Review" src="docs/screenshots/01-overview-light.png"></picture></a>

Click a screenshot to see it at full size (1920×1080 at 1x scale).

Every value it shows is read where the game itself keeps it, and every change is
described in game terms ("Mega Potion ×10", "HR 999", "every quest cleared") before
anything touches the file. Every edit has been checked in game (**Confirmed**), but for
the few the Switch game can't show ([listed below](#what-it-edits)); an edit added later
that has not been checked yet is marked **Derived** until it is.

## Download

Get the latest file from the [releases](https://github.com/Scrimas/MHGU-Save-editor/releases):

| File | Runs on |
|---|---|
| `MHGU-Save-Editor-<version>-x86_64.exe` | Windows 10 / 11, nothing to install |
| `MHGU-Save-Editor-<version>-arm64.exe` | Windows 11 on ARM (Snapdragon laptops and tablets) |
| `MHGU-Save-Editor-<version>-arm64.dmg` | macOS 11 or newer on Apple silicon (M1 and later) |
| `MHGU-Save-Editor-<version>-x86_64.dmg` | macOS 11 or newer on an Intel Mac |
| `MHGU-Save-Editor-<version>-x86_64.AppImage` | Linux x86-64 (distros from 2019 on) |
| `MHGU-Save-Editor-<version>-arm64.AppImage` | Linux ARM64 (Raspberry Pi 4/5 with a 64-bit OS, ARM laptops) |
| `MHGU-Save-Editor-<version>-arm64.apk` | Android 10 or newer, phones, foldables and tablets |

The `.exe` is not code-signed, so Windows SmartScreen warns the first time: **More info → Run anyway**.
On macOS, drag the app from the `.dmg` to Applications: opened from anywhere else, it may not be
able to update itself. It is not notarized, so macOS blocks the first start: allow it in
**System Settings → Privacy & Security → Open Anyway**.
The AppImage adds itself to the application menu when started. On Android, the browser or
file manager you open the APK from asks once to be allowed to install apps.

The editor checks for a newer version when it starts and asks before downloading it
(Settings → Updates and versions turns this off). The same section lists every release to
go back to an older one, or forward again, with what changes in between.

On Android the new APK is checked the same way, then Android asks you to install it.
Android installs only newer versions over the app: to go back to an older one, uninstall
the app first (its settings and snapshots go with it; your saves stay), then install that
version's APK from its release page.

Version numbers: the first number goes up once every edit has been checked in game, so a
release *N*.0.0 has no Derived edit; the second adds features, whose new edits may be
Derived; the third fixes bugs.

## Opening your save

Saves are found automatically for **Ryujinx**, for **yuzu** and its forks (suyu,
Sudachi, Citron, Eden, torzu), Flatpak installs included, and for **MHGU PC Recomp** in
`$MHGU_HOME` or `~/.local/share/MHGURecomp`. For a portable install or
another emulator, add its folder in **Settings…** or use **Open save…** on its `system`
file (title ID `0100770008DD8000`, EU / western release). On Windows you can also drag
the file onto the window.

With **MHGU Definitive Edition** (core 3.0.0 and later), what the mod adds to a character is
in `mhgu_de_1.bin` … `mhgu_de_3.bin` beside `system`, and from 4.0.2 the equipment box's
pieces past 2000 in `mhgu_de_1_eq0.bin`, `_eq1.bin` and so on. The editor reads and writes
those files with the save, so the mod's items and gear show and can be edited, its item box
has its 4600 slots (4.0.1 and later), its equipment box its 4000 pieces (4.0.2 and later) and
its My Sets are 200 (6.1.0 and later; neither on a Switch), its Wystones (5.0.0's 15 stones;
from 6.0.0 the Prowler's pair too) are picked on the Pouch tab, its quests have their own tabs
on the Quests page, its Palico gear, Smithy rows and monsters' hunts and sizes are there too
(6.0.0), and so are the MHXX collaboration quests and gear it brings back (6.1.0). The names are
those of its release 6.2.0. Open the save from its folder (on Android, pick the folder) so they
are found.

**On Android**, with **MHGU Recomp**: set the Recomp's Save folder to a shared folder
once (the Open page's **How to set it up** shows the steps), then pick that folder in the
editor; it reads and writes the save there directly. Or **Export save** in the Recomp,
open that `system` file in the editor, write, and **Import save** back. A save copied out of
an Android emulator (Eden, Citron, Sudachi…) opens the same way. Close the game before
writing: it overwrites the save when it next saves.

**From a real Switch**: back the save up with JKSV or Checkpoint, open the `system` file of
the backup folder on the SD card (found automatically while the card is mounted), write,
then restore the backup on the console with the same tool. A JKSV ZIP backup has to be
extracted first.

## What it edits

| Page | |
|---|---|
| Overview | One-click goals: complete every quest, all Hunter Arts, Canteen dishes and ingredients, all Guild Card awards, Hunter's Notes, every crown, HR 999, max zenny and points, every item obtained, every Smithy entry listed, every Guild Card title word, scene and pose, every Soaratorium Lab upgrade, Poogie and Moofy costume, Jukebox song, combination recipe and Gallery movie |
| Character | Name, Hunter Rank and HR points, zenny, Wycademy points, Village and Hub star levels, play time, appearance: body type, face, hairstyle, voice, features, clothing, skin and clothing colours; Guild Card title, scene, pose and greeting, Guild Card weapon usage, quests completed per hunting style; the hunting style, Hunter Arts (SP too) and armor pigment you have on, the Courier's quest counter and points, the village a load starts in and the Room Service's Housekeeper (only those the game offers) |
| Items | Item box, pouch and loadouts (name and pouch layout); add, sort and merge, max counts; the item box filled with the items of the categories picked (monster materials by rank, gathered materials, hunting supplies, decorations by size and more), whole or item by item; the item box exported to and imported from a CSV file (slot, ID, name, count). A pouch stack above the item's carry limit is written with a warning |
| Equipment | Hunter and Palico equipment boxes: add, replace and remove pieces, levels, decorations (those that do not fit the free slots with a warning), transmog, talismans (checked against the game's charm tables); each box exported to and imported from a CSV file (entries worn or in a set stay); talismans copied as text in the charm list format of Athena's Armor Set Search, and pasted in to add; My Sets: name, gear, pigment, hunting style and Hunter Arts (checked against the weapon, the style's slots and the arts unlocked), a set made from what you have on; Palico equipment sets: name and gear |
| Palicoes | Name, level and experience, forte (the innate moves and skills follow it; not to or from Charisma), target, greeting, original owner; support moves and skills: the list and what is equipped, each slot offering only what the game accepts there when a quest starts (the forte's innate entries, Mini Barrel Bombay and Herb Horn, random entries worth the slot's points, anything in the taught slots), equipped within the level's slots; looks: coat, eyes, ears, tail, voice, clothing and their colours from the game's palettes; a Palico copied with the equipment it wears to another character, or exported to a file and imported into any save; the Palicoes for hire (same editor); the Palico played as Prowler and the two hunting buddies, Palicoes hired and (Derived) Dojo sessions completed; the Palico Scout's conditions; StreetPass Palicoes (remove from the inbox, Derived); the Dojo, Palico Board and Meownster Hunters read-only |
| Quests | Every quest cleared or not (seen and quest sets follow, as in game, and so do the Guild Card's quests-completed counts); says what unlocks a quest that is not on the board yet. Arena records: best time and equipment set per Arena quest, ranked by the quest's times. History: the Guild Card's last ten records (date, result, quest, party), read-only |
| Requests | Villager requests: accepted (quest posted on the board) and reported |
| Collections | Hunter Arts, Canteen dishes and ingredients, Guild Card awards, Deviants (Special Permits and levels cleared; says when G-rank levels still wait for a G-rank hunt; Special Permit points and those waiting at the Courier) |
| Unlocks | Entry by entry, each with what unlocks it in game: Soaratorium Lab upgrades (the supply drop sets follow), Jukebox songs, Poogie and Moofy costumes; the village pets (names, costumes worn, adoption), Moofah affection and Moofah gifts (with their award); the Housekeeper's Gallery, tips read, the Combination List recipes combined, one-time event scenes and (Derived) the milestones the award checks read. Shown read-only, as the game fills them itself whatever the save holds: the supply drop sets, Horns Coin trades, what the Trader sells, the Hunter's Notes second list, and the Market, Guild Store and Armory lists |
| Monsters | Hunted and captured counts, smallest and largest sizes (checked against the sizes the game's quests give), Hunter's Notes |
| Guild Cards | The Guild Cards stored (HR, type, Unity, title, weapon, greeting) and the Guild Card Inbox: remove a card (Derived for the inbox), move an inbox card to the Card List as the Post Office does; the blocked-user list (unblock, Derived); the Hunters for Hire offered and hired, read-only |
| Options | The Start Menu's Options and Multiplayer Settings, the shoutouts and auto-shoutouts of the three chat groups and the group in use; the title screen's TV brightness, rumble and language (shared by the characters) |
| Database | The game's own data next to the save, read-only: monsters, quests, items, skills and equipment ([below](#database)) |
| Save map | Every byte range of the save, named from the game's own loader (read-only) |

All three character slots are supported. **Characters…** copies, swaps and deletes whole
characters, and exports one to a file to import it into a slot of any save. It also moves
characters to and from **MHXX** saves (3DS, or the Japanese Switch release; Derived).

**Still Derived**, because the Switch game can't show them: removing a StreetPass Palico
or an inbox Guild Card (MHGU on Switch has no StreetPass), unblocking a hunter (the list
only opens online), the MHXX moves (they need a 3DS), and the Database's crown chances. Not
checked yet: the milestones (those for weapons, armor and the Footbath gave their award),
the Dojo sessions count, the order of Palico sets, Definitive Edition's My Sets past 40, the
sizes of its monsters and starting in one of its hubs, and the **Fix save…** repairs of anything but a name, HR, zenny, the item box, a
My Set's links and a Palico's moves, equipment and "in use" mark.

**Values the game cannot produce** (a stack above its limit, a decoration that does not
fit, a talisman outside the charm tables, a weapon above its top level, a locked Guild
Card title…) are never refused: they are written as they are, with a warning next to the
value and in Review and Write. They work offline; online, other hunters can see them.

<table>
  <tr>
    <td width="50%">
      <a href="docs/screenshots/README.md#character"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/11-character-dark.png"><img alt="Character: name, rank, points, play time, progress and the Courier's counters" src="docs/screenshots/11-character-light.png"></picture></a>
    </td>
    <td width="50%">
      <a href="docs/screenshots/README.md#palicoes"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/12-palicoes-dark.png"><img alt="Palicoes: a Palico's level, forte, target, looks, support moves and skills" src="docs/screenshots/12-palicoes-light.png"></picture></a>
    </td>
  </tr>
  <tr>
    <td align="center">Character</td>
    <td align="center">Palicoes</td>
  </tr>
  <tr>
    <td>
      <a href="docs/screenshots/README.md#items"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/02-items-dark.png"><img alt="Items: the item box with game icons" src="docs/screenshots/02-items-light.png"></picture></a>
    </td>
    <td>
      <a href="docs/screenshots/README.md#equipment"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/03-equipment-dark.png"><img alt="Equipment: the hunter box and a talisman with its skills, slots and decorations" src="docs/screenshots/03-equipment-light.png"></picture></a>
    </td>
  </tr>
  <tr>
    <td align="center">Items</td>
    <td align="center">Equipment</td>
  </tr>
  <tr>
    <td>
      <a href="docs/screenshots/README.md#monsters"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/04-monsters-dark.png"><img alt="Monsters: hunts, captures, sizes and crowns" src="docs/screenshots/04-monsters-light.png"></picture></a>
    </td>
    <td>
      <a href="docs/screenshots/README.md#quests"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/05-quests-dark.png"><img alt="Quests: the Hub quests, cleared, seen and failed" src="docs/screenshots/05-quests-light.png"></picture></a>
    </td>
  </tr>
  <tr>
    <td align="center">Monsters</td>
    <td align="center">Quests</td>
  </tr>
  <tr>
    <td>
      <a href="docs/screenshots/README.md#collections-deviants"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/13-collections-dark.png"><img alt="Collections: the deviants, their Special Permits, permit points and levels cleared" src="docs/screenshots/13-collections-light.png"></picture></a>
    </td>
    <td>
      <a href="docs/screenshots/README.md#unlocks"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/15-unlocks-dark.png"><img alt="Unlocks: the Soaratorium Lab upgrades, entry by entry, with what unlocks each in game" src="docs/screenshots/15-unlocks-light.png"></picture></a>
    </td>
  </tr>
  <tr>
    <td align="center">Collections: deviants</td>
    <td align="center">Unlocks</td>
  </tr>
</table>

## Database

The **Database** page puts the game's own tables next to your save, so you can see what is
left to get and where to get it. Nothing on it is edited; its links lead to the page that
edits the value.

- **Monsters**: your size record against the mini and gold crown sizes; the chance of a
  crown in each quest, best first (Derived); carves per rank, with what your box holds.
- **Quests**: what the quest board shows, the monsters with their sizes and crown chances
  (Derived), and the reward tables.
- **Items**: every carve, quest reward and combination that gives the item, with its chance;
  every Smithy recipe and combination that takes it.
- **Skills**: what a skill tree activates, and the decorations, talismans and armor that
  give its points ("Razor Sharp", "Razor Jwl 3" and "Sharpness" all find it).
- **Equipment**: what forging, upgrading and each level take against your item box, and
  the weapon's upgrade tree.

<a href="docs/screenshots/README.md#database-monster"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/08-database-monster-dark.png"><img alt="Database: Rathalos's size record against its crown sizes and the chance of a gold crown in each quest" src="docs/screenshots/08-database-monster-light.png"></picture></a>

<table>
  <tr>
    <td width="50%">
      <a href="docs/screenshots/README.md#database-item"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/09-database-item-dark.png"><img alt="Database: where to get a Rathalos Ruby, carves and quest rewards with their chances" src="docs/screenshots/09-database-item-light.png"></picture></a>
    </td>
    <td width="50%">
      <a href="docs/screenshots/README.md#database-skill"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/10-database-skill-dark.png"><img alt="Database: the Sharpness skill tree, its skills and the talismans, decorations and armor that give its points" src="docs/screenshots/10-database-skill-light.png"></picture></a>
    </td>
  </tr>
  <tr>
    <td align="center">Items: where to get it</td>
    <td align="center">Skills: what gives the points</td>
  </tr>
</table>

## Keeping your save safe

- **Nothing is written until you press Write.** Review lists every change in game terms;
  each one can be undone.
- **Write refuses while the emulator is running** (it would overwrite the save when it
  exits), and **refuses a save the game saved again after you opened it**, so no play is
  lost; Reload reads it again and keeps your changes.
- **A snapshot is taken before every write.** **Snapshots** puts any of them back, and
  Compare shows what differs between two of them, in game terms.
- Every copy of the save the emulator keeps is written, and checked by reading it back.

Keep your own backup anyway. This is an unofficial tool.

<table>
  <tr>
    <td width="50%">
      <a href="docs/screenshots/README.md#write"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/06-write-dark.png"><img alt="Write dialog: the changes in game terms, the emulator check and the snapshot" src="docs/screenshots/06-write-light.png"></picture></a>
    </td>
    <td width="50%">
      <a href="docs/screenshots/README.md#snapshots"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/14-snapshots-dark.png"><img alt="Snapshots: the copies taken before each write, to compare or restore" src="docs/screenshots/14-snapshots-light.png"></picture></a>
    </td>
  </tr>
  <tr>
    <td align="center">Write</td>
    <td align="center">Snapshots</td>
  </tr>
</table>

**Keyboard**: Ctrl+S write, Ctrl+Z undo, Ctrl+F search, Ctrl+O open, Ctrl+, settings,
Ctrl+Up/Down change page, Ctrl+Left/Right change tab, the arrows move between entries and
Enter edits one, Escape closes. The mouse's Back/Forward buttons go through the pages you saw.

## Settings

**Settings…** in the sidebar: language, theme, interface size, the page a save opens on and
animations; where snapshots go, how many to keep, whether Write takes one and whether opening
a save takes one a day; extra folders to search for saves; recent saves; **Confirmed changes
only**, which refuses every Derived change; updates and other versions; and software drawing,
system info for bug reports and a reset under Advanced.
On Android, Settings is under **More** (or the gear before a save is open), without the
folders, the interface size and Advanced, which Android handles itself.

The editor speaks the game's own languages: English, French, German, Italian, Spanish,
Traditional and Simplified Chinese (the system's by default), with item, equipment, skill
and monster names as the game writes them. On Linux it can follow your wallpaper's colours
with matugen ([setup](app/README.md#colours-from-matugen)).

<a href="docs/screenshots/README.md#settings"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/07-settings-dark.png"><img alt="Settings dialog" src="docs/screenshots/07-settings-light.png"></picture></a>

## How it works

The editor rests on notes about the save format, written up from controlled experiments
in game: [docs/](docs/README.md). Building from source and the repository layout:
[app/README.md](app/README.md). Bug reports, in-game checks and pull requests:
[CONTRIBUTING.md](CONTRIBUTING.md).

## Licence

Copyright © 2026 Scrimas. Free software under the GNU General Public License, version 3
or any later version ([`LICENSE`](LICENSE)), with no warranty. This covers the whole
repository: the editor, the tools, the notes and the data.

Monster Hunter and its assets are © CAPCOM. This is an unofficial fan project, not
affiliated with or endorsed by Capcom or Nintendo. The desktop interface's toolkit,
[Slint](https://slint.dev), is used under its Royalty-free 2.0 licence; the Android
interface's, Jetpack Compose, under the Apache License 2.0.

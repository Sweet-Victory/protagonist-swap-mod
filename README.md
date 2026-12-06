# Protagonist Swap Mod — Alpha 1.0

Play the game with a **side character in place of Lucia or Jason**: their own face, body, hair and outfits, with the protagonist's moves, phone, missions and cutscenes unchanged.

It is **one file you drop in**. It works with the **official Darner** and with **CNL** (larp), and has its own menu on **F5**.

**Works with:** the Xbox version of the game, **1.0.2.1** only. No game files are included; you need your own copy.

## Who you can play as

| In place of Lucia | In place of Jason |
|---|---|
| Vicki | Cal |
| Mandy | Boobie Ike |
| Bae-Luxe | Dre'Quan |
| Roxy | Raul |
| | Brian Heder |

Each character comes with their own outfits ("looks"), from 9 for Mandy to 45 for Cal and Raul. Lucia and Jason are set separately, and either can stay as themselves.

## Install

Download `ProtagonistSwapMod-alpha1.0.zip` from the Releases page and unzip it.

**Darner (official `darner.exe`):**
1. Open `%LOCALAPPDATA%\darner` (paste that into the Explorer address bar). Make a folder `mods` in it if there is none.
   (If you start Darner with your own `DARNER_HOME`, the `mods` folder goes in that folder instead.)
2. Copy `for-Darner\protagonist-swap.dll` into `mods`.
3. Start Darner as usual.

**CNL (larp):**
1. Copy `for-CNL\winmm.dll` into CNL's `bin` folder, next to `larp.exe`.
2. Start CNL as usual (`series-x.cmd` or `series-s.cmd`).

Both files are the same mod; for CNL it has to be named `winmm.dll`.

Do **not** use it together with The Vicky Mod (`vicky-swap.dll`, its `winmm.dll`, or the old `darner-vicky.exe` build), or together with Menyoo's "Wear Appearance Mode": they all change the protagonists' look in the same places.

## In the game: F5

**F5** opens the menu (Xbox controller: **RB + D-pad Right**). Up/Down choose a row, Left/Right (or Enter / A) change it, F5 closes it.

- **Mod**: ON, or OFF (Lucia and Jason as the game has them).
- **Lucia plays as** / **Jason plays as**: the character, or herself / himself. Both start as themselves.
- **Lucia's look** / **Jason's look**: that character's outfit, from 0.
- **Lucia's wardrobe** / **Jason's wardrobe**: ON (hats, glasses, the game's wardrobe and shops work on the character) or OFF (always exactly the look chosen above). ON is the default.

Changes apply at once. Your choices are kept in `protagonist-swap.ini` next to the mod file and apply again at the next start. While the menu is open the game does not see those keys.

## Good to know

- **Pick your characters, then load your save again** (or restart the game). The character shows at once, but the game's wardrobe only works on them after the next load.
- **Hats, glasses and other wardrobe items are not kept when you close and relaunch the game.** The character always loads whole in the look you chose; put the items on again.

## Removing the mod

A save made as another character keeps that character's clothes as the protagonist's outfit. Before removing the mod: open the menu, set **Mod** to OFF, play as Lucia and as Jason once each so both show as themselves, **save the game**, quit. Then delete the mod file.

## Known issues

- Wardrobe items are lost after a relaunch, and the wardrobe needs a reload after changing character (see "Good to know"). Both are planned for a later update.
- **Jason's side is newer and less tested than Lucia's.** In particular, going back to Jason himself after a save made as another character has had less testing than the same for Lucia.
- Not every look of every character has been checked; some may look odd.
- On CNL, a **PlayStation controller's** D-pad still reaches the game while the menu is open (CNL reads those pads its own way). Xbox pads and the keyboard are fine.
- In **exclusive fullscreen** the menu may not show; windowed or borderless is fine.

## Reporting a problem

Send `protagonist-swap.log` (next to the mod file): it says whether the mod found the game, placed its hooks, and every time it dressed a character.

## The Vicky Mod

This mod grew out of [The Vicky Mod](https://github.com/Sweet-Victory/vicki-mod), which stays its own mod: Vicki only, with features made just for her.

## Licence, source and credits

The mod is GPL-3.0-or-later (see `LICENSE`). The complete source is in `source\`; build it with `cargo build --release` in that folder.

- The hook mechanism is ported from Darner (`callhook`, by TrustNo1 and Darner's contributors).
- The characters' model keys are the ones listed in Menyoo DX12 3.1.0's `names.json` (joeplenty/menyoo-dx12, MIT licence).
- Everything else is this mod's own code, carried over from The Vicky Mod.

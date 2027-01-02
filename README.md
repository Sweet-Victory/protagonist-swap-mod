# Protagonist Swap Mod — 4.0

Play the game with **any story character in place of Lucia or Jason**: their own face, body, hair and outfits, with the protagonist's moves, phone, missions and cutscenes unchanged.

**New in 4.0**
- **Women in Jason's place.** Vicki, Mandy or any other woman can now play as Jason on her own body, with no stretching or hair out of place. The game still treats her as Jason.
- **Couple moments.** With a woman on her own body in Jason's place, the game is told she is Jason for its couple checks, so she and Lucia can be a pair. Holding hands works; kisses and hugs have not been tested enough yet.
- **Character voices on both leads.** Vicki's and Mandy's voices now work on Lucia's lines **and** on Jason's. Each voice is its own optional download (`vicki.pack`, `mandy.pack`) for the `voices` folder next to the mod, so the mod file itself is small again.
- **Works on more launchers, with no setup.** The mod and the voices find your game folder by themselves on every launcher: **VODKA**, **Larp More Better**, **Darner**, **Tequila** (Classic and Native) and **Hustler**. No `game_dir` line needed.

**From 3.1: Hustler support.** The same one file also works in **Hustler**. Use **`Install for Hustler.cmd`**: it puts the mod in `bin\mods\` and turns mods on in Hustler's `START.cmd`, which has them off by default.

**From 3.0: the wardrobe update.**
- **Instant wardrobe:** after you switch character in the menu, the game's wardrobe, clothes shops, barber and body armour work on the new character right away. No more save and load.
- **Outfits per character:** every character keeps their own clothes, hair and saved outfits. Switch from Vicki to Mandy to Roxy and back, and each one comes back dressed as you left her, even after you save and load.

It is **one file you drop in**, plus a `voices` folder for the voices you want. It works with **VODKA**, **Larp More Better**, **Darner**, **Tequila** and **Hustler**, and has its own menu on **Page Up** (or a key of your choice).

![Lucia playing as Vicki in a story scene, with the menu open](images/vicki-story-scene-with-menu-2.3.jpg)

**Works with:** the Xbox version of the game, **1.0.2.1** only. No game files are included; you need your own copy.

**VODKA** is a separate project; get it at https://github.com/skuza-oss/vodka

**Larp More Better** is a separate project too; get it at https://github.com/larp-more-better/larp-more-better

**Hustler** is a separate project too, by CoinTosser. **Darner** and **Tequila** are separate projects too.

## Who you can play as

**Everyone.** All 312 of the game's story characters are in the list, for Lucia and for Jason alike. Lucia and Jason are set separately, and either can stay as themselves.

The list is in groups:

- **Main cast**: the tested characters.

  | In place of Lucia | In place of Jason |
  |---|---|
  | Vicki | Cal |
  | Mandy | Boobie Ike |
  | Bae-Luxe | Dre'Quan |
  | Roxy | Raul |
  | | Brian Heder |

  The other protagonist is at the end of this group (Jason for Lucia, Lucia for Jason), marked Experimental.

- **Women** (for Lucia) or **Men** (for Jason): everyone else of the protagonist's own kind.
- **Others**: characters whose name does not say which they are.
- **Women** (for Jason): since 4.0 a woman in Jason's place stands on her own body (see **Their own body**).
- **Experimental**: men for Lucia. The character goes on Lucia's own skeleton, so some look wrong; men on Lucia have stretched hands.

Each character comes with their own outfits, from 9 for Mandy to 45 for Cal and Raul.

## Character voices

Put a voice pack (`vicki.pack`, `mandy.pack`) into the **`voices`** folder next to the mod file. When Lucia or Jason plays as that character, their lines are spoken in the character's voice, in gameplay and in the cutscenes. Turn it on or off with **Voice** in that lead's card in the menu; the row shows only when there is a pack for the character. The packs are optional: download only the voices you want (about 1.4 GB each); the mod works without them. Each pack covers Lucia's and Jason's lines. Many of Jason's cutscene lines are not converted yet and stay in his own voice; grunts and breaths are still in the original voice too. No Raul or Cal voices yet.

The voices find your game folder by themselves. If one ever can't (the log then says `GAMEDIR not found`), set `game_dir` in `protagonist-swap.ini` to the folder that holds `pack\story000\story000.rpf`.

The voices are for personal use only: do not extract them, share them on their own, or use them to train other voices.

## Screenshots

All taken in the game with the mod, in its own story scenes and gameplay.

| | |
|---|---|
| ![Lucia as Vicki and Jason as Raul in a park, in gameplay](images/vicki-and-raul-park-gameplay.jpg) | ![Lucia as Vicki with Jason in a story scene](images/vicki-and-jason-story-scene.jpg) |
| Vicki and Raul in the open world | Vicki and Jason in a story scene |
| ![Lucia as Vicki with Jason, close up in a story scene](images/vicki-and-jason-close-up.jpg) | ![Vicki and Raul in a story scene](images/vicki-and-raul-story-scene.jpg) |
| Vicki and Jason, close up in a story scene | Vicki and Raul in a story scene |
| ![Raul in place of Jason, in gameplay](images/raul-gameplay.jpg) | ![Raul and Vicki in the open world](images/raul-and-vicki-open-world.jpg) |
| Raul in place of Jason, in gameplay | Raul and Vicki in the open world |

## Install

Download **`protagonist-swap.dll`**, the installer for your launcher and any voice packs you want from the **Releases** page. Close the game, then:

| Runtime | Put `protagonist-swap.dll` into |
|---|---|
| **VODKA** | `mods\` next to `vodka.exe` |
| **Larp More Better** | `mods\` in the main folder (the one with `bin\`), or `bin\mods\` |
| **Hustler** | `bin\mods\` next to `hustler.exe`, and take the line `set "LARP_NO_MODS=1"` out of `START.cmd` |
| **Darner** | `mods\` next to `darner.exe` (make the folder) |
| **Tequila** | `mods\` next to `tequila.exe` |

Put the `voices` folder next to `protagonist-swap.dll`, wherever it goes.

Or put the DLL (and any voice packs) next to **`Install for VODKA.cmd`** / **`Install for Larp More Better.cmd`** / **`Install for Hustler.cmd`** / **`Install for Darner.cmd`** / **`Install for Tequila.cmd`** and drag your runtime's folder onto the installer. It copies the file, and the voice packs into `voices`, to the right place and keeps your old one as `protagonist-swap.dll.before-4.0`. It also turns off any other copy of the mod it finds there (renamed to `.old-copy`). The Hustler installer also turns mods on in `START.cmd` and keeps the original as `START.cmd.before-protagonist-swap`.

**Updating from an earlier version:** install the same way; your settings and saves carry over. Keep only one `protagonist-swap.dll`. If you picked an extra mods folder in the VODKA launcher (Mods tab), VODKA loads mods from there **first**, so delete any old copy there too. If the menu gets stuck, close the game, delete `protagonist-swap.ini` in your `mods` folder and start again.

Do **not** use it together with The Vicki Mod or with Menyoo's "Wear Appearance Mode": they change the protagonists' look in the same places.

## How to use it

1. **Start the game and load your save.**
2. **Press Page Up** (Xbox controller: RB + D-pad Right) and choose who **Lucia plays as** and who **Jason plays as**: Left/Right steps through the main cast, and **Enter** (or A) opens the pictures of everyone, with a search. They change at once.
3. **Dress them.** Use the game's wardrobe, clothes shops and barber right away, or pick one of the character's own outfits on the **Outfit** row in the menu.
4. **Switch freely.** Every character keeps what they wore, also through a save and load. The outfits are kept in the `protagonist-swap-wardrobe` folder next to the mod file.

Good to know:

- **Continue loads the autosave.** A manual save made just before quitting is not what Continue opens; pick it under Load Game.
- **The pictures on the character switch screen (RB)** update by themselves a few seconds after a switch.
- **Going back to Lucia or Jason:** set them to herself or himself in the menu.

## Their own body

Set **Body** to the character's own in the menu, then **save and load**, and they play on their own skeleton: their own height and proportions. The game still treats them as Lucia or Jason, couple moments included. With their own body, dress them from the **Outfit** row in the menu; the game's wardrobe is not used.

**A woman in Jason's place always gets her own body** (unless `female_body = off` in `protagonist-swap.ini`), so she never looks stretched.

**Walk and run:** for now a woman in Jason's place still walks and moves like Jason, whatever this is set to. `jason_walk` / `lucia_walk` in `protagonist-swap.ini`: `auto` (the default: the character's own walk for a woman as Jason, otherwise the lead's), `own` (the lead's), `other` (the other lead's) or `theirs` (the character's). It applies after a load.

## Moves

The **Moves** row picks how the protagonist fights: their own moves, the other protagonist's, or, with their own body, the character's own. It applies after a load.

## Swap places

Set **Swap places** to **On** in the menu and the game's own copy of the character you play as is shown as Lucia (or Jason) instead, so nobody is doubled in scenes. It shows the next time the game brings that character in.

## The menu

Lucia and Jason each have a card. Up/Down choose a row, Left/Right change it, Page Up (or your menu key) closes it. The line at the bottom says what the row you are on does.

- **Lucia plays as** / **Jason plays as**: the character, or Herself / Himself. **Enter** (or A) opens the grid of everyone, with the game's own portraits for the main characters and initials for the rest.
- **Outfit**: that character's own outfit, from 0. Vicki has one more after her last, **Base skin**.
- **Wardrobe**: **On**, clothes from the game's wardrobe and shops go on the character; **Off**, the character stays in the outfit above.
- **Voice** (in a lead's card, when there is a voice pack for who they play as): On or Off.
- **Body**, **Moves**, **Swap places**, **Mod** and **Menu key**.

Your choices are kept in `protagonist-swap.ini` next to the mod file.

## Removing the mod

A save made as another character keeps that character's clothes as the protagonist's outfit. Before removing the mod: open the menu, set Lucia and Jason to themselves, save the game, load that save once, dress them at the wardrobe if anything looks off, **save again**, quit. Then delete the mod file. A one-press **Clean up for removal** is coming.

## Known issues

- **Clothes the swapped character wears from the start are not "owned"**, so saving an outfit made of them at the wardrobe says "Not all clothes are owned".
- **Larp More Better has had less play than VODKA, and Hustler the least.**
- **The saved-outfit list at the wardrobe** is shared between characters; what each one wears is kept per character.
- **Right after a switch,** the previous character's clothes can show for a moment before the right ones go back on.
- **Most of the 312 characters have not been tried.**
- **Jason's side is less tested than Lucia's.**
- **Couple moments with a character on their own body:** while one plays as Jason on her own body, other people of the same character in the world also count as Jason for the game's couple checks.
- **Darner and Tequila have had the least play;** cutscenes have only been checked on VODKA.
- **Men after a woman in Jason's place:** after a woman has played as Jason, switching Jason to a man (Jason himself, Cal and others) in the same session can make his body look wrong. It is not yet known whether a save and load fixes it.
- **A woman in Jason's place:** the wardrobe is off for her (she stays in the outfit she comes with), and she walks and moves like Jason.
- **Kisses and hugs** with a woman in Jason's place have not been tested enough yet.
- **Voices:** many of Jason's cutscene lines are not converted yet in the Vicki and Mandy packs, grunts and breaths are in the original voice, and some of Lucia's lines were missed.

## Coming next

- **Every NPC in the game** in the character list, not just the story characters.
- **Clean up for removal:** one press in the menu puts Lucia and Jason back to normal in your save.

## Reporting a problem

Send `protagonist-swap.log` (next to the mod file): it says which version loaded and from where, whether the mod found the game and placed its hooks, and every switch and dress. For the voices, also send `vicki-voice.log`.

## Licence, source and credits

The code is GPL-3.0-or-later (see `LICENSE`). The complete source is in `source\`. The licence covers the code only; it gives no rights to any game audio or voices.

- The hook mechanism is ported from Darner (`callhook`, by TrustNo1 and Darner's contributors).
- Everything else is this mod's own code.

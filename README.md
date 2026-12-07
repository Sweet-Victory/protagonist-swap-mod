# Protagonist Swap Mod — Alpha 1.4

Play the game with a **side character in place of Lucia or Jason**: their own face, body, hair and outfits, with the protagonist's moves, phone, missions and cutscenes unchanged.

It is **one file you drop in**. It works with the **official Darner** and with **CNF** (larp), and has its own menu on **F5**.

![Vicki and Raul in a story scene, with the mod's F5 menu open](images/vicki-and-raul-story-scene.jpg)

**Works with:** the Xbox version of the game, **1.0.2.1** only. No game files are included; you need your own copy.

**CNF** is a separate project; get it and its source code at https://github.com/gamingwithhomie/larp

## Who you can play as

| In place of Lucia | In place of Jason |
|---|---|
| Vicki | Cal |
| Mandy | Boobie Ike |
| Bae-Luxe | Dre'Quan |
| Roxy | Raul |
| | Brian Heder |

Each character comes with their own outfits, from 9 for Mandy to 45 for Cal and Raul. Lucia and Jason are set separately, and either can stay as themselves.

## Screenshots

All taken in the game with the mod, in its own story scenes and gameplay.

| | |
|---|---|
| ![Raul in place of Jason, in gameplay](images/raul-gameplay.jpg) | ![Raul and Vicki in the open world, with the F5 menu open](images/raul-and-vicki-open-world.jpg) |
| Raul in place of Jason, in gameplay | Raul and Vicki in the open world, with the F5 menu |

## Install

Download `ProtagonistSwapMod-alpha1.4.zip` from the Releases page and **unzip the whole thing**.

**CNF (larp):** drag your CNF folder onto **`Install for CNF.cmd`**. (Or double-click it and paste the folder's path.)

**Darner (official `darner.exe`):** double-click **`Install for Darner.cmd`**.

Windows may ask whether to run a file that came from the internet: choose Run. Each installer only copies the mod file to the right place and tells you where it put it. They are plain text; open them in Notepad to see what they do.

**Updating from an earlier alpha:** install the same way; the new file replaces the old one, and your settings and saves carry over.

<details>
<summary>Installing by hand</summary>

**CNF:** copy `for-CNF\winmm.dll` into CNF's `bin` folder, next to `larp.exe`.

**Darner:** open `%LOCALAPPDATA%\darner` (paste that into the Explorer address bar), make a folder named `mods` in it if there is none, and copy `for-Darner\protagonist-swap.dll` into `mods`. If you start Darner with your own `DARNER_HOME`, the `mods` folder goes in that folder instead.

Both files are the same mod; for CNF it has to be named `winmm.dll`.
</details>

Do **not** use it together with The Vicky Mod (`vicky-swap.dll`, its `winmm.dll`, or the old `darner-vicky.exe` build), or together with Menyoo's "Wear Appearance Mode": they all change the protagonists' look in the same places.

## How to use it

1. **Start the game and load your save.**
2. **Press F5** (Xbox controller: RB + D-pad Right) and choose who **Lucia plays as** and who **Jason plays as**. They change at once.
3. **Save the game, then load that save once.** After a change of character, the game's wardrobe only works on the new character after one load. You don't need to restart the game. The character and their own outfits in F5 work at once; only the game's wardrobe, shops and body armour need this.
4. **Dress them.** There are two ways, and the one you used last is the one that counts:
   - **One of the character's own outfits:** change the **outfit** row in F5 (it is named after the character, for example **Raul's outfit**). That outfit is kept, through saves and restarts. The Wardrobe row switches itself to **OFF (keeps the outfit)**.
   - **The game's wardrobe:** set **Wardrobe** to **ON (game's clothes)** in F5, then use the in-game wardrobe and shops as usual. The character wears those clothes on their own body.
5. **To keep an outfit, save it as an outfit at the in-game wardrobe**, then save the game. A hat or glasses you only put on from the quick menu is dropped by the game itself when you quit; that is how the game works, with or without the mod.

Good to know:

- **Continue loads the autosave.** A manual save made just before quitting is not what Continue opens; pick it under Load Game.
- **The pictures on the character selection screen** follow a change of character at the next load.
- **Fullscreen on CNF:** press **Alt + Enter** in the game window. The menu shows over it.
- **Going back to Lucia or Jason:** set them to herself or himself in F5. They come back in their default look; clothes and haircuts picked as the other character do not carry over, so dress them at the in-game wardrobe.

## Swap places

Without it, a scene with the character you play as shows them twice: you, and the game's own. Set **Swap places** to **ON** in F5 and the game's own one is shown as Lucia (or Jason) instead. Play as Mandy, and Mandy's place in the story is taken by Lucia.

- It shows the next time the game brings that character in: load a save, or reach the next scene with them.
- The stand-in wears Lucia's or Jason's default outfit.
- Voices stay as they are.

## The F5 menu

Up/Down choose a row, Left/Right (or Enter / A) change it, F5 closes it. While the menu is open the game does not see those keys.

- **Mod**: ON, or OFF (Lucia and Jason as the game has them).
- **Lucia plays as** / **Jason plays as**: the character, or herself / himself. Both start as themselves.
- **The outfit row**, named after the character you picked (**Vicki's outfit**, **Raul's outfit**): that character's own outfit, from 0. Picking one keeps it.
- **Lucia's wardrobe** / **Jason's wardrobe**: **ON (game's clothes)** or **OFF (keeps the outfit)**. ON is the default.
- **Swap places**: **ON (no doubles)** or **OFF**. ON, the character you play as is shown as Lucia or Jason wherever the game has them, so the two really trade places. OFF is the default.

Your choices are kept in `protagonist-swap.ini` next to the mod file and apply again at the next start.

## Removing the mod

A save made as another character keeps that character's clothes as the protagonist's outfit. Before removing the mod: open the menu, set **Mod** to OFF, save the game, load that save once, play as Lucia and as Jason once each so both show as themselves, **save again**, quit. Then delete the mod file.

## Known issues

- **After changing character, the wardrobe needs one save and load** before it applies outfits to the new character (step 3 above). Without it, the wardrobe shows the outfit but does not put it on, and body armour does not show on the character.
- **Jason's side is newer and less tested than Lucia's.**
- Not every outfit of every character has been checked; some may look odd.
- On CNF, a **PlayStation controller's** D-pad still reaches the game while the menu is open (CNF reads those pads its own way). Xbox pads and the keyboard are fine.
- On Darner in **exclusive fullscreen** the menu may not show; windowed or borderless is fine.
- If you set Lucia or Jason back to themselves on an older version and they look wrong after updating: pick any character for them once in F5, then switch back.
- **Swap places** is new: seen working with Vicki and Mandy in place of Lucia. Jason's side works the same way but has not been played yet.

## New in alpha 1.4

- **Fixed: Jason came back without a body** (only his clothes and hair showed) when you had played as another character, set him back to himself, and loaded a save. He now comes back whole.
- **Fixed: a crash on the loading screen on some CNF builds right after installing the mod**, before any character was chosen. The mod now leaves the game completely alone until you pick a character. (Thanks to Gungus for the log and for testing the fix.)

## New in alpha 1.3

- **Swap places:** a new switch in F5. The character you play as is shown as Lucia or Jason wherever the game has them, so scenes no longer show the same character twice. (Thanks to 5L4Y3R for asking.)

## New in alpha 1.2

- **Fixed: taking out the stash bag put the character back in their default clothes and hair**, and the bag's straps did not show. The outfit you chose at the wardrobe now stays on. The same fix covers other gear the game adds on top of an outfit, such as the parachute.
- **The outfit row in F5 is named after the character** you play as ("Raul's outfit" instead of "Jason's look").

## New in alpha 1.1

- **Fixed: characters loading invisible, or as floating clothes**, and the saved outfit coming back wrong after a load.
- **Fixed: a load that never finished** after using the wardrobe.
- **A look picked in F5 is now kept**, and the menu says what the Wardrobe setting does.
- **One-click installers** for CNF and Darner.

## Reporting a problem

Send `protagonist-swap.log` (next to the mod file): it says whether the mod found the game, placed its hooks, and every time it dressed a character.

## The Vicky Mod

This mod grew out of [The Vicky Mod](https://github.com/Sweet-Victory/vicki-mod), which stays its own mod: Vicki only, with features made just for her.

## Licence, source and credits

The mod is GPL-3.0-or-later (see `LICENSE`). The complete source is in `source\`; build it with `cargo build --release` in that folder.

- The hook mechanism is ported from Darner (`callhook`, by TrustNo1 and Darner's contributors).
- The characters' model keys are the ones listed in Menyoo DX12 3.1.0's `names.json` (joeplenty/menyoo-dx12, MIT licence).
- Everything else is this mod's own code, carried over from The Vicky Mod.

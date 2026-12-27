# Power menu

Part of the shell's surfaces: [DESIGN.md, "Components"](../../DESIGN.md#components) has the rules every component keeps.

## `PowerMenu`

QML `PowerMenu`, `PowerRoom`, `PowerSplash` and `PowerBlocker` in `config/quickshell/modules/powermenu/`, the shell's alone, with their moves and words as data in `room.js` and `facts.js`. Its mockup page is the source of truth: Shell surfaces, Power menu, in `design/mockups/` ("Leaving the room"). It is built from library parts only: a [Sheet](sheet.md), [Banner](banner.md)s, [Chip](chip.md)s, [IconTile](icon-tile.md)s, a [ProgressBar](progress-bar.md), [Tooltip](tooltip.md)s and the [Lock](lock.md) template, which draws the desktop behind it.

**The card** is a Sheet `size.gap` above the middle of the screen's bottom edge, its glass blurring the desktop behind it, `space.s16` in: a line in `body_strong` saying what the action the keyboard is on does, its facts as chips 8 under it, and 16 under them the five tiles, Lock, Suspend, Log out, Restart and Shut down, `size.power_tile` wide and `space.s8` apart, each its symbol over its name. A tile's tooltip names it and its letter (`Shut down, held` and D); Restart's and Shut down's add "No undo once the sign shows." Lock and Suspend act at once; Log out, Restart and Shut down are held for `duration.hold`, their fill rising with the hold, and let go early they act not at all.

**The desktop behind it** plays what the action would do before it does it (`PowerRoom`, the Lock template in its desktop phase over the window stills, `Stills`, taken as the menu opens and let go once it has closed). Opening, the picture pushes in and the windows step back to `scale.behind` as the card rises. The keyboard or the pointer onto a tile plays its look; none plays as the menu opens.

- **Lock:** the lock as it is awake, the windows gone, the bar slid up and the clock lifted out of it, the picture blurred and dimmed. Locked from this look, the lock starts where it stands ([Lock](lock.md), "Motion"): the room stands at the look until the lock covers the screen, at most a `long`, so the desktop never shows between.
- **Suspend:** the lights down to `opacity.scrim`.
- **Log out:** the windows leave one after another, a `micro` apart, each dropping `space.s64` as it fades; a window of an app that won't quit stays, a `warning` tube round it and its app's own words on a Warning chip at its top end.
- **Restart:** the lights cycle, down to `opacity.power_cycle` and the bar to `power_cycle_glass` over `medium`, a `long` there and back up, again every two `scene`s and a `long`.
- **Shut down:** the windows and the bar go and the lights go down to `opacity.power_dusk` over `slow`.

Holding Restart or Shut down darkens the room with the tile's fill, linear over `hold`, to `power_restart_held` or `power_held`; let go early, it comes back to the look, Restart's lights cycling again at once.

**Held to the end**, Restart and Shut down take the room dark over `long` as the boot splash's sign comes up over it already lit, so the dark never arrives empty. The sign is the splash's own pictures (`system/files/plymouth/kubaos/`, from the installed theme), drawn at the size the splash draws them, at 1 or, on a screen `boot.plymouth_2x_from` device pixels tall or taller, at 2, in the exact centre on whole device pixels. It holds lit a `slow`, then a group of tubes goes out every `short`, OS first and ク last, each through `neon.strike` played backwards over `medium`; once ク is out its dead glass fades over `medium`, and the screen stays black. Log out takes the windows, the card and the bar dark over `medium`; Suspend fades the card and brings the lights to black over `slow`. The sign never shows for either. The action runs once its move has played; until then, and after a log out or a suspend until the session ends or the machine sleeps, a fresh key (not the hold's own, still repeating) or a press anywhere brings the desktop back, the black lifting over `slow` as the windows step in from behind. A restart or shut down once sent is under way and nothing cancels it: the black stays, a key does nothing, a close leaves it, and the menu opened again, on any screen, takes no other action, its line "Already restarting." or "Already shutting down." where its card shows; refused, the desktop comes back with the refusal's critical toast, and one the system took that a minute later still hasn't gone gives the desktop back too. Locked over the menu (its key, idle, or hypridle's lock as a Suspend from the menu goes to sleep), the room stands as it was, the dark or the look, until the lock covers the screen, at most a `long`. The Overview opened over the menu closes it, and the room goes at once, unseen, so the Overview's flight in shows. The menu asked for over an open Overview waits for the Overview to close, as its Esc closes it, and opens once it is shut, so nothing of the room is ever drawn over the Overview.

**What it says** comes from what the system knows, nothing guessed:

| Fact | Shown | From |
|---|---|---|
| Up 3 d 4 h | Lock, Restart, Shut down | `/proc/uptime` |
| The battery's level, only with a battery | Lock, Suspend | UPower |
| About 9 days asleep, on Suspend's battery chip | Suspend | The last sleeps the battery drained through (logind's `PrepareForSleep`, UPower), once one is measured |
| 3 windows close | Log out | Hyprland's windows |
| Finishes an update, An update waits for a restart, "Off, update, back on." | Restart, Shut down | `/run/reboot-required`, which names no release |
| "Takes about 40 s." | Restart | The last start, from systemd's firmware and finish timestamps; left out where a disk asks for its passphrase at start |
| 2 apps aren't done: Zed, kitty | Log out, Restart, Shut down | logind's inhibitor locks that block a shut down, read again as a hold starts |

An app's words (its name, its lock's reason) keep to one line, cut at an ellipsis where the chip or the row runs out of room. A read of the locks that fails says nothing of them. A held action whose locks couldn't be read reads them once more as it ends; still unread, it doesn't run: the tiles come back, the look playing again, and the line says "Couldn't check which apps won't quit." until the keyboard or the pointer moves on or a tile is held again. While the card asks first, a read that fails keeps the apps it names.

**Apps that won't quit** are those holding a logind lock that blocks a shut down. Held to the end while any does, the card asks first: a Warning banner over the line naming them, each its icon on an IconTile where its desktop entry names one and its initial where it names none, its name and its lock's own words, and Show where it has a window, on any workspace or screen, which closes the menu and brings that window forward (over an open Overview, the Overview closes onto it); under it a Danger banner, "Quit them anyway", "They close at once; anything unsaved in them is lost.", whose Quit anyway is held, its timed bar along its foot. They rise `space.s24` into the card over `long`; the line says "Waiting on 2 apps. They won't quit on their own." Quit anyway goes on with the action held, past the apps' locks; Esc goes back to the tiles, the look playing again, and an app that quits meanwhile leaves the list. If logind still won't take it, nothing is stopped and the desktop comes back.

**Keys:** ← → or Tab and Shift+Tab move along the tiles, round; L and S lock and suspend at once, O, R and D are held; Enter or Space is the tile's own; Esc closes it, or in the blocker goes back to the tiles, where Tab and the arrows go round its buttons. The pointer over a tile puts the keyboard there. `SUPER + Escape` opens it, as does the control center's Power and the Command menu's Power menu Item.

**With reduce motion** nothing moves: the looks fade over `short`, Log out's windows don't drop, Restart's lights don't cycle, and the room and the sign crossfade over `short`, the sign holding a `slow` and fading over `short`. With the signs off the groups fade where they would strike.

*Not built yet: the bar over the room is the room's glass, not blurred by the compositor.*

*Not checked yet: the mockup page isn't among the checked pages. The check reads the boxes inside the windows' `scale.behind` picture as Chrome measures a scaled box, a hair off whole pixels; the specimen hangs the card beside the Lock where the page hangs it inside, as the Lock has no slot for a layer over its desktop that its scale leaves alone; and the specimen draws none of the page's three Keycaps.*

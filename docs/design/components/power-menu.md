# Power menu

Part of the shell's surfaces: [DESIGN.md, "Components"](../../DESIGN.md#components) has the rules every component keeps.

## `PowerMenu`

QML `PowerMenu`, `PowerRoom`, `PowerSplash` and `PowerBlocker` in `config/quickshell/modules/powermenu/`, the shell's alone, with their moves and words as data in `room.js` and `facts.js`. Its mockup page is the source of truth: Shell surfaces, Power menu, in `design/mockups/` ("Leaving the room"). It is built from library parts only: a [Sheet](sheet.md), [Banner](banner.md)s, [Chip](chip.md)s, [IconTile](icon-tile.md)s, a [ProgressBar](progress-bar.md), [Tooltip](tooltip.md)s and the [Lock](lock.md) template, which draws the desktop behind it.

**The card** is a Sheet `size.gap` above the middle of the screen's bottom edge, `space.s16` in: a line in `body_strong` saying what the action the keyboard is on does, its facts as chips 8 under it, and 16 under them the five tiles, Lock, Suspend, Log out, Restart and Shut down, `size.power_tile` wide and `space.s8` apart, each its symbol over its name. A tile's tooltip names it and its letter (`Shut down, held` and D); Restart's and Shut down's add "No undo once the sign shows." Lock and Suspend act at once; Log out, Restart and Shut down are held for `duration.hold`, their fill rising with the hold, and let go early they act not at all.

**The desktop behind it** plays what the action would do before it does it (`PowerRoom`, the Lock template in its desktop phase over the window stills, `Stills`, taken as the menu opens and let go once it has closed). Opening, the picture pushes in and the windows step back to `scale.behind` as the card rises. The keyboard or the pointer onto a tile plays its look; none plays as the menu opens.

- **Lock:** the lock as it is awake, the windows gone, the bar slid up and the clock lifted out of it, the picture blurred and dimmed. Locked from this look, the lock starts where it stands ([Lock](lock.md), "Motion").
- **Suspend:** the lights down to `opacity.scrim`.
- **Log out:** the windows leave one after another, a `micro` apart, each dropping `space.s64` as it fades; a window of an app that won't quit stays, a `warning` tube round it and its app's own words on a Warning chip at its top end.
- **Restart:** the lights cycle, down to `opacity.power_cycle` and the bar to `power_cycle_glass` over `medium`, a `long` there and back up, again every two `scene`s and a `long`.
- **Shut down:** the windows and the bar go and the lights go down to `opacity.power_dusk` over `slow`.

Holding Restart or Shut down darkens the room with the tile's fill, linear over `hold`, to `power_restart_held` or `power_held`; let go early, it comes back to the look.

**Held to the end**, Restart and Shut down take the room dark over `long` as the boot splash's sign comes up over it already lit, so the dark never arrives empty. The sign is the splash's own pictures (`system/files/plymouth/kubaos/`, from the installed theme), drawn at the size the splash draws them, at 1 or, on a screen `boot.plymouth_2x_from` device pixels tall or taller, at 2, in the exact centre on whole device pixels. It holds lit a `slow`, then a group of tubes goes out every `short`, OS first and ク last, each through `neon.strike` played backwards over `medium`; once ク is out its dead glass fades over `medium`, and the screen stays black. Log out takes the windows, the card and the bar dark over `medium`; Suspend fades the card and brings the lights to black over `slow`. The sign never shows for either. The action runs once its move has played; until the machine goes, any key or a press brings the desktop back, the black lifting over `slow` as the windows step in from behind.

**What it says** comes from what the system knows, nothing guessed:

| Fact | Shown | From |
|---|---|---|
| Up 3 d 4 h | Lock, Restart, Shut down | `/proc/uptime` |
| The battery's level | Lock, Suspend | UPower |
| 3 windows close | Log out | Hyprland's windows |
| Installs Shinjuku 0.1.3, 0.1.3 waits for a restart, "Off, update, back on." | Restart, Shut down | `/run/reboot-required` and the release `/var/lib/kubaos/release` names |
| 2 apps aren't done: Zed, kitty | Log out, Restart, Shut down | logind's inhibitor locks that block a shut down |

**Apps that won't quit** are those holding a logind lock that blocks a shut down. Held to the end while any does, the card asks first: a Warning banner over the line naming them, each its initial on an IconTile, its name and its lock's own words, and Show where it has a window on the desktop, which closes the menu and brings that window forward; under it a Danger banner, "Quit them anyway", whose Quit anyway is held, its timed bar along its foot. They rise `space.s24` into the card over `long`; the line says "Waiting on 2 apps. They won't quit on their own." Quit anyway goes on with the action; Esc goes back to the tiles.

**Keys:** ← → or Tab and Shift+Tab move along the tiles, round; L and S lock and suspend at once, O, R and D are held; Enter or Space is the tile's own; Esc closes it, or in the blocker goes back to the tiles, where Tab and the arrows go round its buttons. The pointer over a tile puts the keyboard there. `SUPER + Escape` opens it, as does the control center's Power and the Command menu's Power menu Item.

**With reduce motion** nothing moves: the looks fade over `short`, Log out's windows don't drop, Restart's lights don't cycle, and the room and the sign crossfade over `short`, the sign holding a `slow` and fading over `short`. With the signs off the groups fade where they would strike.

*Not built yet: the Danger banner says "What they hold is lost." where the page names what each app loses, since a lock's words say why it holds on, not what quitting loses; a blocking app shows its initial where the page draws a symbol for it; Suspend's line doesn't say how long the battery lasts asleep, which nothing measures; the bar over the room is the room's glass, not blurred by the compositor.*

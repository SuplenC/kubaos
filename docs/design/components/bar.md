# Bar

The shell's top edge, an organism of the shell built from `Pill`s: not a library component, so it has no specimen section. Its mockup pages are the source of truth: Shell surfaces, Desktop, Bar, Bar contents, Workspaces, Tray, Recording and Keep awake, and Clock popup, in `design/mockups/`. This page is the current design, for Kuba to try and change.

## Layouts

The screen has no frame round it: the bar lies along its top on the shell's glass (`docs/DESIGN.md`, "Opacities"), in one of three layouts, a setting in Settings › Desktop › Bar with its Command menu Item, the same items in all three:

- **Bar**, the default: a band `size.bar` (40) tall touching the top edge, full width, flush with the screen's edges.
- **Floating**: one strip `size.bar_strip` (36) tall, its ends round, `size.gap` (4) from the top and the sides.
- **Islands**: the start, the clock and the end each a strip of their own, as far from the edges; the Command menu button is a small round island of its own.

The bar is not shown while the Overview or the wallpaper picker is up: it slides up off the screen's top as either opens, over `medium` on `emphasized_accel`, and back down as it closes, over `long` on `emphasized_decel`. Everything else on the desktop keeps `size.gap` from the screen's edges, from the bar and from each other: a window, a maximised one too (under the Bar layout's band as well), and every card. A full-screen window is the whole screen with the bar hidden; the pointer touching the top edge slides the bar back in over the window over `medium`, and leaving the bar slides it out.

## What sits where

The bar's items lie flat on the glass in a row `size.bar_row` (28) tall, with no fill and no ends of their own (`space.s4` round a lone symbol), in groups parted by a hairline `size.bar_divider` tall, `on_surface` at `opacity.bar_divider`, `space.s12` from the ink either side. The start is spaced by eye: the strip's end `size.bar_start` from the Command menu button's mark, the mark `size.bar_mark_air` from the hairline after it, and that hairline `size.bar_start` from the first workspace's mark.

- **The Command menu button** starts the bar: the クバ mark, `size.bar_mark` (20) in a `size.bar_row` square target, its tubes unlit glass at rest (`primary_unlit`, the dakuten `cold_unlit`); hovered the glass warms to `primary_glass` and `cold_glass` over `short`; pressed the mark dips to `scale.press_dip`. Opening the Command menu, by a click or by its key, lights the strokes in writing order (ク, バ, the dakuten), each over `short`, `duration.swap_lag` after the one before; closing, the sign goes off at once over `short`. It takes no edge light, and the Command menu itself stays centred on the screen.
- **The workspaces** follow it, each in a cell `size.ws_cell` (24) wide whatever its mark, so a switch moves nothing. Their marks are a setting in Settings › Desktop › Workspaces with its Command menu Item: Numbers (digits or kanji, with an option to show only the current one), Dots, Dashes, or Dot and dash, the default. Digits are `workspace_digit` (13, medium), the kanji's size and stroke, one weight lit or not, with windows or empty, so nothing moves as they change: an empty workspace's is `outline`, one with windows `on_surface_variant`; a dot is `size.ws_dot` round, an empty workspace's a ring `stroke.thin` thick; a dash is `size.ws_dash` long and `size.ws_dash_thick` thick, the shown one `size.ws_dash_lit` long. The shown workspace's mark itself lights in `primary`, with no edge light under the workspaces; an urgent one lights in `error` (in Dot and dash, a lit dot). Switching, the leaving mark turns off over `short` and the arriving one turns on `duration.swap_lag` later; dashes also narrow and widen over `medium`. The add buttons and a borrowed group's name show only while the pointer is on the workspaces; at rest a borrowed group is set off by a hairline before and after it, `on_surface` at `opacity.bar_divider_strong`.
- **The left holds what you're doing** after the workspaces, in this order: the live preview, recording, Keep awake, the Proxy, the keyboard layout, the update, then the focused window's title, `space.s12` after the last pill, and now playing at the left's end, beside the clock `space.s8` away, as the bar's pills stand from each other, the title between the pills and it.
- **Now playing** shows while a player plays or is paused: the player's icon, which opens the players Menu under it, the song and its artist in a `Marquee` `size.now_playing` (192) wide, then previous, play or pause on the accent's fill, next, each a circle a chip tall, `space.s4` in and apart; the song's room stands `space.s8` from the circles either side. It has two widths, wide and folded (the icon and the controls), and nothing else changes it: a song that runs past its room scrolls in it, and a new song fades in where the old one was. Between the two widths the song fades as its room closes or opens, over `medium` on `standard_decel`, as a pill whose content changes does. Paused, the song holds at its start: moving words would say it still plays.
- **The clock's time is the bar's exact centre**, whatever either side holds. The clock is the [ClockPill](clock-pill.md) (`design/mockups/src/lib/clock-pill.ts`, which the Lock's bar draws too): the weekday's seal, the date, the time and home's weather, flat like every other item; the time sits in a capsule of `primary` only while its card is open. Its parts, its press targets and its settings are on its page.
- **On-air marks.** A recording, the screen shared and the camera in use each sit in a small filled capsule inside the glass, `size.bar_capsule` (20) tall on their meaning's container, so they are found across the room; every other item lies flat.
- **The right holds what opens a card**: the tray (or its ⋯), the system monitor, the mute pill, then the bell and status, which end the bar.
- **The edge light** answers the pointer on an item that opens a card or a menu: a stretch of the Tabs' lit rail with no unlit rail, `primary_core` with the content glow, square ends, lying 2 px inside the glass's lower edge under the item, its width and `size.gap` either side. Hovered it shows dimmer, `primary` at `opacity.track_lit`, fading in over `short` and travelling from item to item; pressed it goes to full brightness while the item's content dips to `scale.press_dip` over `micro`; while the item's card is open it lies there lit, and its echo lies along the card's top edge. Moving to another item, it travels there over `short`. Near a rounded end it stays straight and stops where the curve begins. By day it follows the Tabs' day rule: `tabs.rail_day` thick in `primary`, with no glow. A control that opens nothing (the keyboard layout, Keep awake, the update marker, now playing's previous, play and next) shows the same dim rail hovered, and only that. The workspaces and the Command menu button take none.
- **A card** opens `size.gap` under the bar, centred under the item that opened it and stopped `size.gap` from the screen's sides ([Sheet](sheet.md)).
- **The bell carries the unread dot**: the accent's `Badge` dot on its symbol's top right corner while any notification is unread, under Do not disturb too, where the bell is crossed out. The popups carry no dot of their own, since a popup is new by being one; the notifications panel's and the peek's cards keep theirs, where read and unread sit side by side.
- **No power button.** Power is in the control center.
- **The live preview is its `code` symbol alone**, on its `cold` tint, a lone-symbol pill at every width; the branch is in its hint.
- **The tray's menu** is our `Menu` on a popover `space.s12` under the app's icon, padded 4 round the menu as every menu is; an entry that opens a submenu ends in a chevron (see Menu).
- **⋯ (`more`)** is a KubaOS Symbol, three dots on the set's grid: a lone-symbol pill holding the tray's apps once they fold, and whatever folds in with them. A click lists them in the tray's menu: an entry per app, opening its own menu in place, then one per folded item, doing what a click on the item does.

Each side keeps `space.s40` clear of the clock at every width; now playing, a pill, stands `space.s8` from it, and keeps the title its clear space away. A symbol and its own value sit `space.s4` apart (see Pill).

## How it narrows

As the bar narrows, its parts give way in one order, the same at every width and in every layout, measured against the row's real room inside its glass, a part only while its own side runs closer to the clock than its clear space allows (a part of the clock's own, or one on both sides, while either side does). The quiet items fold first, where they are one click away, so the words and every control that shows state stay as long as they can. The title isn't a step of its own: it shrinks with its room, and goes once it has under `space.s48` × 2; now playing folds before the title is cut, when the left runs short or the title would have less room than its own width or the song's room, whichever is less, and its song comes back whenever that no longer costs the title anything. In order:

1. The quiet items fold into ⋯: the tray's apps, the update, the preview, Keep awake, the Proxy, the keyboard layout and the counters.
2. A borrowed group's name goes.
3. Now playing folds to its controls.
4. The title goes.
5. The system monitor turns compact: one `control_sm` circle of rings edge to edge, CPU the rim, RAM inside it, temperature innermost, each ring `space.s4` less a device hairline thick and `space.s4` from the next, over its track at `opacity.spinner_track`. Every ring has one palette, its place saying which reading it is: `primary` at ease, `warning` near its limit, `error` past it. Its hint names each with its number.
6. The clock's weather goes (the clock's card has it).
7. The date drops its month, then goes; the seal keeps the weekday.
8. Recording joins the clock; its time is in its hint.
9. Now playing goes where even folded it doesn't fit: its player's own window and the media keys have it.
10. Status sheds: the battery's share, then the power mode, the network and Bluetooth; the battery's symbol stays.
11. The mute pill keeps the mic alone; the output is left to its keys and the OSD.
12. The clock's seal goes, last of all: the time never goes.
Never gone: the clock's time, the system monitor, status's battery symbol, the bell, ⋯ once there is anything behind it, and the recording's dot. The steps are 3840, 2560, 1920, 1440, 1280, 1024, 640 and 540, a portrait screen at scale 2: with every pill showing, the bar fits all of them with the clock centred. A phone's width is a topic of its own.

When recording merges into the clock, the clock's capsule stays filled in the recording's colours ([ClockPill](clock-pill.md)).

*Not built yet: the Settings app has no rows for the layout and the workspaces' marks; the Command menu's "Bar layout", "Workspace marks" and "Only the current workspace's number" change them. The shell's bar has no now playing and no mute pill: until the mute pill comes, status holds the output's volume symbol after Bluetooth, which shows its mute and sheds after the power mode, before the network, and the microphone's mute shows nowhere on the bar. It has nothing to hold home's weather, so its clock shows none. There is no Overview for the bar to make way for.*

The shell works the order out in `config/quickshell/modules/bar/fit.js`, from what each item takes at rest. The workspaces' `+`s and a borrowed group's name, which open only under the pointer, count on the left as if they showed: the left gives way for them too, so opening them never brings the workspaces into the clock's clear space.

*Not built yet: the steps of now playing and of the mute pill, which the shell's bar doesn't have. The power menu's dialog dim (`opacity.scrim`) is the library's screen's; the power menu itself is drawn elsewhere.*

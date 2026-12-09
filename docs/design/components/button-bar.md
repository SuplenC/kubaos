# Button bar

Part of the closed set of components: [DESIGN.md, "Components"](../../DESIGN.md#components) has the rules every component keeps.

## `ButtonBar`

Rust `button_bar::button_bar` and QML `ButtonBar` once built: neither library has it yet (below). Its mockup page is the source of truth: Molecules, Button bar, in `design/mockups/`.

The row of buttons that ends a surface (a dialog, a form in a well). It holds the rules of their roles, order, kinds, keys and spacing in one place, so every surface ends the same way.

**Roles.** Every button in it has one of two roles, and each role is a group of one or more buttons with one lead:

- **Protagonists** go forward: Save, Save as, Copy and close. They sit at the end, the lead last: the one Enter presses.
- **Antagonists** back out or throw away: Cancel, Close, Close and forget, Delete. They sit at the start, the lead first: the one Esc presses.

A bar holds at least one protagonist. It may hold protagonists and no antagonist (a lone OK), never antagonists alone. There is no third role.

**Kinds follow from the role.**

| Button | Kind |
|---|---|
| The lead protagonist | `Filled`; `Danger` where the surface is about destroying something, naming what it does (Erase and install) |
| Every other protagonist | `Tonal` (Shut down beside Restart) |
| An antagonist | `Text` |
| An antagonist that destroys something (Delete) | `Text` in the error's colour (`button.md`); never the lead, since Esc presses the lead and Esc never destroys anything |

A caller may name another kind for a protagonist where its surface's own rule asks for one: a card's lone action is `Tonal`.

**Order.** Start to end: the lead antagonist, the other antagonists in order, the room between the groups, the other protagonists in reverse order, the lead protagonist. The mockups' `buttonBar` takes each group lead first and places it.

- **Spacing.** Buttons are 8 apart (`space.s8`) within a group, regular (`md`) unless the surface's controls are small (`sm`). The two groups are apart by the room the line has spare: the fill between them takes a gap at each side, so never less than two gaps (16).
- **No inset of its own.** It sits in its surface's padding like any other content, as wide as the room its surface gives it, a step of the surface's own spacing under what is above it (24 in a dialog, whose bar is set in, below).
- **A Text button hangs its padding.** A `Text` button at the bar's start or end hangs its own horizontal padding (its reach: `space.s12` at sm and md, `space.s16` at lg) outside the bar, so its label, or its leading symbol, is on the content's edge like everything above it; its lit tube and its press fill reach into the surface's padding.
- **Both ends and the foot sit alike.** Where the lead antagonist hangs so, the lead protagonist, of any other kind, hangs its reach at the end, so the two end boxes sit the same distance in from the surface's sides; a surface that ends with the bar keeps that distance under it too, its padding there the content padding less the reach. Judged by the boxes: at rest a `Text` button's box doesn't show, so its label reads on the content's edge against the last button's box 12 in. A bar with no antagonist keeps its lead protagonist's box on the content's edge.
- **Set in as one box, where a surface asks** (`inset`). The bar is one box, and every button in it takes the bar's button padding (BP: `space.s16` at md, `space.s12` at sm), the `Text` antagonists too, so both end labels' outer ends land on the content's edges. The box reaches BP past those edges, so in a surface that ends with it the box sits DP − BP from the surface's sides and from its foot, DP being the surface's content padding: in a dialog 32 − 16 = 16. It keeps `space.s8` between its buttons and stacks the same way, a stacked box sitting at the same inset. Nothing hangs in an inset bar. The Dialog sets its bar in so; every other surface keeps the hanging rules below.
- **Only into room.** An end hangs only into padding at least twice its reach, so its box keeps as much room to the surface's edge as it hangs (24 for a reach of 12). Where the padding at an end is less, that end's box stays on the edge: a card's 16 would leave it 4 from its edge, and the wallpaper picker's toolbar, a pill `space.s8` round its controls, keeps Done's box on its edge. A banner keeps both ends on the edge, its padding being its rail's lane.
- **Rows that hold more.** A row of buttons that ends a surface but holds more than buttons (Kōbō's footer, with its note; its rail's foot, with the battery; the setup page's actions) hangs a `Text` button at its ends the same way and keeps any other button's box on the edge.
- **Where the inset would land elsewhere.** The surfaces that keep the hanging bar, and what DP − BP would give them, for a decision: a card (16) with an md bar, 0, a sm bar, 4; a banner (16 inside) with an md bar (the disk-erase and download banners), 0, a sm bar (Settings' restart, proxy and power-menu banners), 4; a small banner (12) with a sm bar, 0; a Settings card's sm bar (Updates), 4; the wallpaper picker's and clock editor's toolbars, a pill `space.s8` round their sm controls, −4.
- **Stacked, nothing hangs.** Each button's box spans the bar's width, on the content's edges, and the surface keeps its whole padding under it.
- **Variants.** One protagonist alone; one of each; two or three protagonists; three antagonists, one destroying; both groups full, which stacks in a dialog; a `Danger` lead.
- **States.** None of its own: each button keeps its own.
- **A small room.** Where its buttons don't fit on one line (a narrow room, a long translation, both groups full), they stack 8 apart, each the bar's full width: the lead protagonist on top, the lead antagonist at the bottom, the others between in order (the other protagonists under the lead, the other antagonists over theirs). They go back to one line as soon as they fit. Tab keeps its order, antagonists first, so stacked it runs from the bottom up.

**The keyboard.** Tab and Shift+Tab go through its buttons in order, and Enter or Space presses the one the keyboard is on. On its surface, Enter presses the lead protagonist and Esc the lead antagonist; where the keyboard lands is the surface's.

**Motion.** None of its own: it arrives and leaves with its surface, and stacking cuts from one line to the stack as the room narrows.

*Not built yet: neither `kubaos-ui` nor `KubaOS.Components` has a `ButtonBar`. A dialog lays its buttons out itself, in Rust `dialog::dialog` and `dialog::prompt` and in QML `Dialog`, taking the roles by name: one `antagonist` at most (no list, no destroying colour) and its `protagonists` lead first, as the mockup's are. It draws one line 8 apart, the antagonist first and a fill pushing the protagonists to the end, its Cancel's box on the content's edge, and sets no kinds itself: the caller passes each button made. Neither hangs a Text button's padding or stacks in a small room. The mockup draws the rule.*

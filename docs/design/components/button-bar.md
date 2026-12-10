# Button bar

Part of the closed set of components: [DESIGN.md, "Components"](../../DESIGN.md#components) has the rules every component keeps.

## `ButtonBar`

Rust `button_bar::button_bar(lead)`; QML `ButtonBar`. Its mockup page is the source of truth: Molecules, Button bar, in `design/mockups/`.

A caller makes each button with its label, icon and action, and gives it to the bar by its role; the bar sets its kind and size. In Rust, `button_bar(lead)` takes the lead protagonist (a bar always holds one), then `.protagonist(button)` for each other, `.antagonist(button)` for each antagonist, lead first, a destroying one made with `.colour(ButtonColour::Error)`; `.protagonist_as(kind, button)` and `.lead_as(kind)` name another kind where a surface's rule asks for one; `.tone(Tone::Danger)`, `.size(ButtonSize::Sm)`, `.inset()` and `.no_hang()` as below; then `.view(look)`. In QML, `protagonists` and `antagonists`, each a list of `Button`s lead first, a destroying one with `wears: "Error"`; `protagonistKinds` names another kind by index; `tone`, `size`, `inset` and `hangs`.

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
- **Two ways to end a surface.** A Dialog sets its bar in as one box (below). Every other surface (a card, a banner, a Settings card, a toolbar) ends with the bar as it lies, by the rule after this.
- **The start hangs, the end and the foot don't.** A `Text` button at the bar's start (its lead antagonist) hangs its own horizontal padding (its reach: `space.s12` at sm and md, `space.s16` at lg) outside the bar, so its label, or its leading symbol, is on the content's edge like the text above it; its lit tube and its press fill reach into the surface's padding. The box at the bar's end (its lead protagonist) stays on the content's edge, nothing else hangs, and the surface keeps its own padding under the bar. A card's `space.s16` leaves a hung box 4 from its edge (the Settings keyboard card's Cancel). A bar with no antagonist keeps every box inside the content's edges.
- **Set in as one box, where a surface asks** (`inset`). The bar is one box, and every button in it takes the bar's button padding (BP: `space.s16` at md, `space.s12` at sm), the `Text` antagonists too, so both end labels' outer ends land on the content's edges. The box reaches BP past those edges, so in a surface that ends with it the box sits DP − BP from the surface's sides and from its foot, DP being the surface's content padding: in a dialog 32 − 16 = 16. It keeps `space.s8` between its buttons and stacks the same way, a stacked box sitting at the same inset. Nothing hangs in an inset bar. The Dialog sets its bar in so; every other surface keeps the hanging rules below.
- **Rows that hold more.** A row of buttons that ends a surface but holds more than buttons (Kōbō's footer, with its note; its rail's foot, with the battery; the setup page's actions) hangs a `Text` button at its ends the same way and keeps any other button's box on the edge.
- **A banner keeps its start on the edge.** Its padding at the start is its rail's lane, and a hung box would meet the rail: a banner's (rail 12 to 16 in) at 16, a small banner's (rail in 8 to 12) at 8, across it. Its `Text` button's box stays on the content's edge, its label a reach further in (Back on the disk-erase banner: box 28 in, label 40).
- **Stacked, nothing hangs.** Each button's box spans the bar's width, on the content's edges, and the surface keeps its whole padding under it.
- **Variants.** One protagonist alone; one of each; two or three protagonists; three antagonists, one destroying; both groups full, which stacks in a dialog; a `Danger` lead.
- **States.** None of its own: each button keeps its own.
- **A small room.** Where its buttons don't fit on one line (a narrow room, a long translation, both groups full), they stack 8 apart, each the bar's full width: the lead protagonist on top, the lead antagonist at the bottom, the others between in order (the other protagonists under the lead, the other antagonists over theirs). They go back to one line as soon as they fit. Tab keeps its order, antagonists first, so stacked it runs from the bottom up.

**The keyboard.** Tab and Shift+Tab go through its buttons in order, and Enter or Space presses the one the keyboard is on. On its surface, Enter presses the lead protagonist and Esc the lead antagonist; where the keyboard lands is the surface's. In QML the surface calls the bar's `accept()` and `back()`, which press them, and its `lead` and `leadAntagonist` name them; in Rust the app, which owns the keyboard, sends their messages.

**Motion.** None of its own: it arrives and leaves with its surface, and stacking cuts from one line to the stack as the room narrows.

*Not built yet: the Dialog lays its buttons out itself, in Rust `dialog::dialog` and `dialog::prompt` and in QML `Dialog`, taking one `antagonist` and its `protagonists` lead first: one line 8 apart with a fill before the protagonists, its Cancel's box on the content's edge, the kinds the caller's, not set in and never stacking ([Dialog](dialog.md)). The mockup draws the rule.*

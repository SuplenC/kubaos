# Scroll and HeaderFade

Part of the closed set of components: [DESIGN.md, "Components"](../../DESIGN.md#components) has the rules every component keeps, its variant words and the fixed measures the geometry check holds it to.

## `Scroll`

Rust `layout::scroll`; QML `Scroll`. Its mockup page is the source of truth, with `HeaderFade`: Molecules, Scroll and HeaderFade, in `design/mockups/`.

A page's content taller than its room. The thumb is 4 wide (`scrollbar`), on the right edge of its box and running only along that box, never into the room the scroll reaches above or below it, a pill in the outline variant (the outline while the pointer is on it), floating over the content so it takes no width: content that runs to the edge leaves 16 on its right. A scroll clips what it scrolls, a focus glow included, only at an edge you can see. A page's or a panel's scroll has no edge of its own, so it reaches past its box into the room around it, as far as a glow reaches (`focus.far`, 20), and above and below up to the part of the page there (`room_above`, `room_below`, `roomAbove`, `roomBelow`: Kōbō's header and footer, the wallpaper picker's tabs), never less than a glow's reach, with its content that far in: the content lines up with what is around it, a resting control at its edge keeps its whole glow, content scrolled past its box shows in that room and stops at the part beside it, and the window's own edge cuts whatever passes it. Where the room below ends at a card's foot (`endsCard`, QML), the reach ends there too, a glow's with it, as a card at rest cuts nothing itself ([Sheet](sheet.md)). It reaches a glow at both sides, and the thumb floats over the content's last 4. A scroll with an edge of its own (a list's well, a log, a menu) clips at that edge.

## `HeaderFade`

Rust `Scroll::head_fade`; QML `Scroll`'s `headFade`, or a `HeaderFade` given the list it masks (`view`).

The gap under a panel's header (or the Command menu's field) and the top of the list or form that scrolls beneath it: content scrolled up is faded out, not painted over. While the content is away from its top (`scrolled`) the scroll's view is masked: what passes over the gap (`gap`, a panel's step of 16, or the Command menu's padding under its field) is hidden, and it fades back in over the next 16, instead of being cut flat under the header's words. A mask and not a fill, so everything under the header goes the same, a lit control's tube and its glow included, across the view's whole reach, and the panel's glass shows through as it does round the header, with no band of opaque `surface` over it. It fades in and out over `micro`, so at rest a focused first row keeps its whole glow. The thumb, over the content, is never masked. The system monitor's processes, the notifications panel and the Command menu's forms.

**The foot fade** is its mirror at the bottom, for a page's body above a footer band (Kōbō's question screens): while more of the content is below (`more`), the view is masked out over the room below its box, the gap above the band (24 in Kōbō), and fades out over the 16 above that, so nothing runs under the band and the band keeps its own ground. Scrolled to the end it lifts over `micro`. A control the keyboard reaches scrolls in clear of both fades (`scroll-padding`). Rust `Scroll::foot_fade`; QML `footFade`.

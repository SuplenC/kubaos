# Ring

Part of the closed set of components: [DESIGN.md, "Components"](../../DESIGN.md#components) has the rules every component keeps, its variant words and the fixed measures the geometry check holds it to.

## `Ring`

Rust `ring::ring(size, left)`, then `.of(total)`, `.paused()` or `.ended()`, and `.tone(tone)`; QML `Ring` (`size`, `share`, `phase`, `total`, `tone`). Its mockup page is the source of truth: Atoms, Ring, in `design/mockups/`.

How much of a timer is left: the time-keeping pill's and its sheet's (Shell, Time-keeping). A ring told no length (`total`) holds still at the share it is given.

A circle drawn as the [Spinner](spinner.md)'s is: a full track of its tone at `opacity.spinner_track`, and over it an arc of the time left, the thin stroke (`stroke.thin`, rounded to whole device pixels and never under one) with round ends. The arc starts at the top and empties clockwise, as a clock's hand sweeps, so it reaches the top as the timer rings. At night the arc burns its tone's core with the content glow (`focus.content_near`, `focus.content_glow`); by day it is the tone, with no glow. Its tone is `primary` unless the caller names another role with a core.

**Sizes**

| Size | Measure | For |
|---|---|---|
| `pill` | `icon.s16` | the bar's pill, in a symbol's place before the time left |
| `lead` | `size.control_md` | a timer's two-line row, in its tile's place |

**States**

| State | Look |
|---|---|
| running | the arc in its tone, gliding as the time goes |
| paused | the arc held where it stood, at `opacity.disabled_content`, no glow |
| ended | the track alone |

It isn't a control: it takes no pointer and no focus, and the row or pill it stands in is what is pressed. It moves with its timer's own length, not a design duration: the arc glides linearly to empty over the time left. Reduce motion steps it once a second instead. A shot holds it still where it stands, as it holds a spinner.

It isn't a `Spinner` (work of unknown length) or a `ProgressBar` (a share of work done): it is a length of time running out.

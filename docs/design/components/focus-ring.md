# FocusRing

Part of the closed set of components: [DESIGN.md, "Components"](../../DESIGN.md#components) has the rules every component keeps, its variant words and the fixed measures the geometry check holds it to.

## `FocusRing`

Rust `focus::focus_ring`; QML `FocusRing`. Lit content's glow: Rust `focus::lit_content`; QML `LitContent`.

The neon focus every focusable component draws (see [DESIGN.md, "States"](../../DESIGN.md#states)). An app never draws its own. A component passes its tone (`Tone`; QML `tone`), whether it is filled with it (`filled`), whether a key holds it (`pressed`) and whether its tube runs hot (`hot`); the scene decides the signs, on at night unless a power change has the lights out (`Look::signs`; QML `Look.signs`).

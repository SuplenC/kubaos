# Raised, Sunken, Glass and Shadowed

Part of the closed set of components: [DESIGN.md, "Components"](../../DESIGN.md#components) has the rules every component keeps, its variant words and the fixed measures the geometry check holds it to.

The three edges a part is drawn with, and the shadow alone for a part that brings its own fill, one recipe each in both libraries, so every raised, set-in or glass part draws its edge, its fill and its shadow alike ([DESIGN.md, "Space and shape"](../../DESIGN.md#space-and-shape): "An edge is one of two recipes" and "Elevation is two planes and a ladder"). Their mockup page is the source of truth: Foundations, Elevation, in `design/mockups/`. The specimen's Elevation section draws its samples: each step of the ladder, a part with its own fill casting each shadow alone, a field's sunken edge and a shell card on the glass.

## `Raised`

Rust `elevation::raised` with `elevation::Raised`; QML `Raised`, a background laid under its part.

A part raised on the ladder to a step, 1 to 4 (`elevation::Step`; QML's `step`). It takes the container role it is given by day and the one `elevation.lighter_at_night` above it at night (`Raised::fill`; QML's `Look.lifted()`), and casts its step's two layers of `shadow`: contact, `elevation.contact` (4 blur at every step), and ambient, `elevation.ambient` (4 down and 16 blur per step), at their night or day opacity. Its rim is a hairline inside its edge in the colour of its words, at `elevation.rim` at night and `elevation.light_rim` by day. A toast's inverse fill is `Raised::inverse` (QML's `inverse`): `on_surface` in both modes, its rim in `surface`. Step 0 is the plain surface and draws nothing of its own.

## `Sunken`

Rust `elevation::Sunken`, a `Border` at the part's corner; QML `Look.sunken()`, the line's colour.

One hairline inside the edge of a part set into its surface or lying flat on it, a tone at a strength: `SOFT` (QML `"soft"`), `outline_variant` at `opacity.outline_soft`, for a well, a scroll panel and a card; `INPUT` (`"input"`), `outline` at full, for a field and a shut select; `LOCKED` (`"locked"`), `outline` at `opacity.locked`, for a read-only field.

## `Glass`

Rust `elevation::glass`, a builder round the part's content; QML `Glass`, laid under its part.

The shell's material: `surface` at the glass setting (`opacity.glass` at night, `glass_day` by day, never under `glass_floor` / `glass_floor_day`), a highlight inside its top edge at night (`on_surface` at `opacity.glass_highlight`, one device pixel), a ring inside its edge (`on_surface` at `opacity.glass_ring` at night, the soft hairline by day) and two shadows, `shadow.glass` and `shadow.glass_contact`, which the fill doesn't hide. A flush glass (`flush`), the bar's band, has square corners and keeps its shadows alone. A lifted glass (Rust `lifted`, QML `lifted`), a card carried off what it lay on as the Overview's workspaces are, casts `shadow.lifted` in place of the two. The setting is the user's (`setting`, kept between the floor and full).

Behind it is what the toolkit can see blurred by `size.glass_blur` and saturated by `scale.glass_saturate`. QML blurs the item it is given as `behind`, inside its own window, laid over what that item lies on (`under`, the `surface` of the glass under it, taken whole), so where the item draws nothing the glass still hides what is under it. In the mockups a backdrop filter sees only what is drawn inside its backdrop root (the nearest box with a clip path, a mask, a filter or an opacity: a card's content box clips, and the card's glass lies in a layer of its own), so a floating tooltip lays the same `surface` under its control's box while it shows (`k-tip-under`, `lib/tooltip.ts`). iced blurs a picture it is given, `Backdrop::cover`, once, when it is set: the wallpaper under Kōbō's panel, or what a dialog's dim lies over, seen through the dim. A glass over its own window's parts (a menu, a popover, a dialog) is `over_window`, given a `Snapshot` of the window: the app asks for one with `elevation::snapshot()` as the part opens, and the glass blurs the stretch under it once, when it is first drawn. Until the snapshot comes the part isn't drawn, so it never shows unblurred; a glass in a scroll is given the scroll's offset with `Snapshot::scrolled`. What the window draws under it afterwards isn't seen until a new snapshot is taken, and where the snapshot doesn't hold the stretch under it (the window was resized since, or the part reaches past what it showed) the glass is opaque, `surface` at full. Over anything else, a window or a layer of the shell, the backdrop is the compositor's blur.

## `Shadowed`

Rust `elevation::shadowed` with `elevation::Cast`; QML `Shadowed`, laid under its part.

The shadow alone, with none of a recipe's fill, rim or ring, under a part that brings its own fill: a picture, a window's still in the Overview's miniatures. It casts one of three: the glass's two layers, `shadow.glass` and `shadow.glass_contact` (`Cast::Glass`, QML `"glass"`), as a window casts on the desktop; a step's two, as `Raised` casts them (`Cast::Step`, QML `"step"` at `step`); or `shadow.lifted`, one layer straight under it (`Cast::Lifted`, QML `"lifted"`), a thing lifted off what it lay on. The part's corner is the caller's. As every shadow here, none of it lies under the part's own box; a QML part whose fill is opaque says so (`opaque`), so the shadow runs on under its antialiased edge.

## Shadows

Every shadow falls off as the mockups' do: each layer is the part's rounded box blurred by a Gaussian whose standard deviation is half the layer's blur, as CSS draws `box-shadow`, and none lies under the part's own box. `kubaos-ui` draws it as a picture made once per size, corner and layer and kept, so its two renderers draw the same pixels. `KubaOS.Components` works each pixel out in a shader (`BoxShadow`, `shaders/boxshadow.frag`), the blur in closed form across the box and summed down its corners' arcs, and draws both layers in one pass; the library's build bakes the shader for Qt (`qml/bake-shaders`, with Qt's `qsb`). Measured on the ladder and the glass, at 1× and 2×, dark and light, the three agree within three levels of 255 at the edge and 4, 8, 16 and 32 px out. A part whose shadow moves with something other than a step of the ladder (the wallpaper picker's frames, scaled on their wall, the lamp's glow in its tone) draws `BoxShadow` itself, with its layers' values from the tokens. A light cast on what lies under it, as the gallery's lamp casts one on its wall, is `RadialLight` (`shaders/radiallight.frag`), QML's alone: whole strength in the middle of its box, a quarter at its `falloff`, nothing at the box's edge, in the box's own shape, with under one 8-bit step of noise added so a faint light on a dark surface shows no rings.

## A hairline over its fill

A rim, a ring or a sunken hairline lies over its part's own fill, as CSS draws a border or an inset line. A QML `Rectangle` draws its border where its fill would be, not over it, so a translucent line there would show what is behind the part; each is drawn in `Look.over(line, fill)`, the line laid over the fill as one colour.

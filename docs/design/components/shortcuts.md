# Shortcuts

Part of the closed set of components: [DESIGN.md, "Components"](../../DESIGN.md#components) has the rules every component keeps, its variant words and the fixed measures the geometry check holds it to.

## `Shortcuts` and its button

Rust `shortcuts::shortcuts(groups)` and `shortcuts::shortcuts_button(groups, on_toggle)`; QML `Shortcuts` and `ShortcutsButton`. Its mockup page is the source of truth: Molecules, Shortcuts, in `design/mockups/`.

Every key a surface takes, so the surface shows no key hints of its own (the wallpaper picker's bar): a `Popover` on step 2, on the shell's glass at the control radius, `size.panel` wide (392), 12 inside, its groups 16 apart. A group's name is `label` in `on_surface_variant`, 4 over its rows; a row is at least a compact row tall (28), what its keys do in `body` at its start, filling the room the keys leave and wrapping in it, and the keys at its end, a `Keycap` each, 4 apart, in one column, at least 16 from the words.

A surface passes its groups, each a name and its `(combination, what it does)` pairs. In iced the app keeps whether it is open: `shortcuts_button(groups, on_toggle).open(open).focused(focused)` publishes `on_toggle` on a press of the button or outside the open popover, and the app toggles on `?` and shuts on Esc. Over the app's own content the glass blurs a snapshot of the window, `.over_window(snapshot)`, as every glass does (`docs/DESIGN.md`, "Elevation"). In QML `ShortcutsButton` keeps `open` itself; the surface hands it its keys first, `if (button.take(event)) return;`, and `behind` names what the glass blurs over a window's own content.

- **The button** is a Text `IconButton` (md) with `info`, at the surface's foot. Its tooltip is the name and its key on one line (`Tooltip`, "A name and its key"): Shortcuts, `?`. The popover opens 8 above it from its start, fading in over `long` (`emphasized_decel`) and out over `medium` (`emphasized_accel`); the button's tooltip stays away while it is open.
- **It opens** on a press of its button or `?` anywhere on the surface, and **closes** on a press of its button again, a press outside it, or Esc. Esc closes it first: the surface under it takes Esc only once it is shut.
- **Reduce motion** fades it over `short`.

*Not built yet: iced shows and hides the popover at once, with no fade.*

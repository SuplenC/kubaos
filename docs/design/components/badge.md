# Badge and BadgedIcon

Part of the closed set of components: [DESIGN.md, "Components"](../../DESIGN.md#components) has the rules every component keeps, its variant words and the fixed measures the geometry check holds it to.

## `Badge`

Rust `badge::badge`, `badge::accent_badge`; QML `Badge`, `accent` for the second.

What is new about something, over its icon's top right corner: a count in a pill 16 tall (`badge`), `label` type, a circle for one digit and 4 either side for more, 99+ past 99; or a dot, 8 (`badge_dot`). In `error`, with `on_error` on it, so it reads over any icon: waiting updates, a proxy that failed.

`accent` draws it in `primary`, with `on_primary` on it, where it marks something unread rather than something wrong: an unread notification's dot on its app's tile, or past the tile's edge on what is behind it. Red there would make every new message look like a failure.

In a fixed meaning of the palette (`meaning`: `success`, `warning`, `sharing`, `microphone`, `recording`) it is only a dot, in that meaning's colour: those meanings have no `on_*` role a count could be drawn in. The bar's mic carries the `microphone` dot while an app records from it. *Not built yet: neither library draws a badge in a fixed meaning.*

## `BadgedIcon`

QML `BadgedIcon`. Its mockup page is the source of truth: Molecules, BadgedIcon, in `design/mockups/`. *QML only: the bar's. Its badge hangs past the top of its box, which iced lays out only inside it, so `kubaos-ui` gets it as a widget of its own with the first app that badges a symbol. Until then it is on the QML specimen's "Shell only" page, which the parity check leaves out.*

An `Icon` (`name`, `size`, `color`; 16 in `on_surface_variant` by default, 20 or 24 beside a row's words) with a `Badge` centred on its top right corner while `badged`, at every size: a count, or a dot when `count` is 0. Its box is the symbol's height; while the badge shows, it takes the half of the badge past the symbol as room on both sides, so the badge keeps the row's gap to the symbol beside it and the symbol stays centred in a pill of its own. The bar's updates (how many security updates wait, or a dot while only a release or an upgrade does) and proxy (a dot while something is wrong with it).

**A sign.** An app's sm `IconTile` (32, its icon, else its initial) can carry a sign instead: a symbol 16 (`badge`) in the role that says what it is, centred on the tile's top right corner on whole device pixels. The tile is cut away round the sign by 2 (`stroke.thin`), its edge spread over a device pixel, so the sign stands on whatever the tile sits on and has that surface's contrast, never the tile's: a dialog's signs (`info` or a symbol of the program's own in `primary`, the warning sign in `warning`, `error` in `error`) are the pairs a dialog's symbol already keeps on the dialog, by night and by day, and the cut parts them from the tile's picture or tint. Its box is the tile's: the sign hangs 8 past it above and beside, into the row's gap (the dialog's 12) and the padding above, and takes no room. It is a mark: the tile's label is the app's name, for a screen reader, and the sign is left out of it. Another program's dialog shows the app that asks this way ([Dialog](dialog.md)). *Not built yet: neither library draws a sign.*

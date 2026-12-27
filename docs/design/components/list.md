# List, ScrollingList, ListRows, ListRow, LiveList and EmptyList

Part of the closed set of components: [DESIGN.md, "Components"](../../DESIGN.md#components) has the rules every component keeps, its variant words and the fixed measures the geometry check holds it to.

## `List`

Rust `list::list`; QML `List`. Its mockup page is the source of truth, with `ListRow` and `ListRows`: Molecules, List, ListRow and ListRows, in `design/mockups/`.

Rows in a well: the content radius (16), padding 8, rows 4 apart, so the rows take 16 − 8 = 8, the row radius (concentric). A plain `List` keeps the 8 for those corners. A list may **flow** (`flow`): its rows fill as many columns, each two thirds of a text column wide at least, as its width holds, each line of them a `Grid` of whole-pixel columns 16 apart, the lines 4 apart, a label or a note standing between them; ↑ ↓ move to the row above or below, ← → to the one before or after, and Space takes a row as Enter does (first boot's apps, ticked). In Rust `flowing_list`, in the columns `flow_columns` counts; in QML `flow`, its rows `delegate`s of `model`, and `columns`. *Not built yet: neither holds a label or a note between its lines.* An index beside a list can put the list's keys on a row (`put`). Only a list whose rows scroll (`ScrollingList`, `LiveList`) pads them 12, as its section says. The focus tube lights the well's edge; the row shows where the keyboard is.

**States:** resting, and focused: the tube on the well's edge while the list has the keyboard.

## `ScrollingList`

Rust `list::scrolling_list`; QML `ScrollingList`. Its mockup page is the source of truth: Molecules, ScrollingList, in `design/mockups/`.

A `List` whose rows scroll inside its well, as tall as its place makes it. Unlike a plain `List`'s 8, the well pads its rows 12 (`space.s12`), its rows cut by its rounded edge as they scroll rather than set concentric in it: in from its sides, and the 12 above the first row and below the last as the scroll's padding (`DESIGN.md`, "Rules every component keeps"). The padding is the list's own, `ScrollingList`'s and `LiveList`'s alike, and whatever else the well holds keeps it too: the keyboard layouts' toolbar at its foot, the add view, a form that takes the list's place. The rows scroll right up to the well's edge and are cut by its own rounded shape. The well's hairline and focus tube are drawn over the rows. In QML it holds a `ListRows` (or a `LiveList`) beside whatever else the well holds, 12 in at the sides and down its whole height, and the view's `topMargin` and `bottomMargin` are the 12. A `LiveList` keeps 8 under its last row: its rows carry the 4 after them, and the last one's is part of the scroll's padding.

A flush one (QML `ScrollingList { flush: true }`) has no well, as a flush `List` has none: no fill, edge or padding, its rows straight on the surface under it from edge to edge, the thumb `space.s4` in from its end over them. Its rows scroll on `space.s8` past the last one, as its own room (the view's `bottomMargin` in QML): the reach of a lit control's near glow, so a focused button on the last row keeps its glow whole at the end of the scroll, where the list has no edge to cut it at. A sheet of counters past eight rows is one, as tall as eight rows, their gaps and 24 more, so the ninth row shows it goes on. *Not built yet: `kubaos-ui` has no flush scrolling list.*

**States:** resting, and focused: the tube on the well's edge while the list has the keyboard.

Its thumb floats `space.s4` in from the well's edge, along the rows' room `space.s8` clear of the top and bottom, so no corner cuts it. The row the keys reach stops the well's padding clear of the edge. A wheel's notch scrolls a row and its gap in `kubaos-ui`, the toolkit's own distance in QML.

## Between the rows: `ListLabel`, `ListNote`, `ListDisclosure` and `ListDropLine`

Rust `list::list_label`, `list::list_note`, `list::list_disclosure` and `list::dropping`; QML `ListLabel`, `ListNote`, `ListDisclosure` and `ListDropLine`. Their mockup is the List page (Molecules, List, ListRow and ListRows, in `design/mockups/`).

A well may hold more than rows; the keys pass over all of these but the disclosure line.

- **A section's label** (`ListLabel`): a few words over the rows of one kind (Known, Nearby), one line of `label` in `on_surface_variant`, 12 in as the rows' words are. After rows it stands 12 clear of them besides the 4 the row above carries.
- **A note** (`ListNote`): a line where rows would be, saying why there are none (No other networks in range), one line of `body` a one-line row tall (`row`), 12 in; in `error` when it says something failed (Discovery failed).
- **A disclosure line** (`ListDisclosure`): a note's words over a drawer of rows (3 unnamed devices), with a Text sm `Button` at the line's end saying Show or Hide, holding the wider label's width and ending in a chevron that turns with the drawer (`alternatives`, `disclosure`). The keys reach it as a row's, lighting its button, and Enter opens or closes the drawer, as a press does.
- **A drop line** (`ListDropLine`): where a dragged row lands, a pill `stroke.thin` thick in `primary`, inset 12 as the rows' words are, centred in the gap it lands in and taking no room.

## `ListRows`

QML `ListRows`; in iced the app owns the keys and moves its list's `selected` row. The specimens show it in a `ScrollingList`, at rest and with the keyboard on it.

A list's rows that scroll, 4 apart, moved through with the keys (`DESIGN.md`, "The keyboard"): ↑ ↓, Ctrl+N, Ctrl+P, Ctrl+J, Ctrl+K, j and k, Home and End, Page Up and Page Down, and Enter once per press, which presses the current row; in a list laid out across, ← → and h and l. A step past either end wraps round; Home, End and a page stop at the ends, and a page is as many rows as show whole. Rows that can't be selected (a section's label, a note) are passed over (`selectable`). `vimKeys: false` leaves the plain letters to the list's owner, and `fieldKeys: true` leaves Home and End to a text field that forwards its keys to the list; Alt and a key are the owner's too (a list that reorders moves its row with Alt+↑ ↓). The current row shows itself selected while `highlightShown`, as a rule while the list has the keyboard. A list with `highlightFollowsCurrentItem: false` scrolls only for the keys, which bring the row they select into view.

**`ListHighlight`** (QML; the mockups' `slides`) is one lit fill behind a view's rows, which draw none of their own and take only its colours, the Command menu's list: it glides to the row the keys or the pointer reach over `short` on `standard`, and stands there at once where the rows themselves changed (`slides: false`). A view takes it as its `highlight`.

**Flush** (Rust `list::flush_list`; QML `List { flush: true }`): the rows 4 apart straight on the surface under them, with no fill, edge or padding of the well's, for a surface that holds the list alone (a sheet of counters), where a well would be a box round the whole surface. The rows keep their 8 corners, and the focus tube still lights the list's edge, at the rows' 8: the list's edge is its rows', so the tube and a lit or hovered row at it are one shape.

## `ListRow`

Rust `list::list_row(title)`; QML `ListRow`.

44 tall with one line (`row`), 56 with a subtitle (`row_two_line`), at the row radius (8). Padding 16 at its sides, so its words start 24 from the well's edge, a 20 icon (24, `icon.two_line`, beside a title over a subtitle, so it spans both lines) or the icon on an `IconTile` (`tile`: sm beside one line, md beside two), where the symbol is what tells the rows of one kind apart (a network's signal, a device's kind), the title in `body_strong`, subtitle in `small`, each one line that ends in an ellipsis, the subtitle optionally after a 16 symbol 4 from its words (`subtitle_icon`: the lock of a secured network, a device's battery); chips near the end for facts that matter at a glance (Default, Too small, To do), a detail in `mono` at the end; and last, a chevron or a check, never both. A row ends in a chevron when it opens a page of its own, in a check (its room kept when unchecked, so row ends line up) when it is picked from the list, and in neither when taking it simply does something. A row ticked in a set where any number may be (`box`: first boot's apps) ends in a `CheckBox` instead, empty or ticked, so every row shows it can be taken. A composed row (a counter's value and its − and +) holds its controls at its end, after the detail, `space.s12` apart, and the title ends in an ellipsis before them (QML `end`, its default content; `kubaos-ui` has no composed row yet). Where what leads the row is live rather than a symbol (a timer's `Ring`), it stands in the tile's place (QML `lead`, a component). Each part is centred on the row's whole height, so a chip moves nothing else. The selected row takes `secondary_container`, or `error` on a row whose action can't be taken back (Shut down). A list taller than its room scrolls inside its well (`list::scrolling_list`), its thumb in the well's padding. A list whose order means something (the keyboard layouts, the first the default) marks it by order alone: the first row is the default by its place, with no fill, symbol or word of its own; the row in use is ticked, its tile's symbol in the accent as a network in use is, and a row is lit only while the keys are on it, and hovered while the pointer is, as in every list. It is reordered by dragging any row, with no handle: past the drag threshold the row follows the pointer, drawn over the others at `subdued` so the row it passes over shows through, and a thin line in `primary` (`stroke.thin`, a pill, inset 12 as the rows' words are) in the gap where it will land; the list changes once, on the drop.

**A row that can be forgotten** (`forget`: a network saved, a device paired) keeps a quiet × in its check's room: a Text sm `IconButton` (Forget) centred on the room, hidden at rest and shown, fading over `micro`, while the row is lit (the pointer or the keys on it) or the × itself is. A press on it forgets the row and doesn't take it; Delete with the keys on the row does the same, so the keyboard reaches it with no stop of its own. A row in use is never forgettable: it shows its check instead.

**A row that adds** (`adds`: the matches of the keyboard layouts' add view) shows a + in its check's room while it is the current row, in its title's colour: what Enter or a press does to it.

**A row's control** stands at its end on its first line, centred on it: a `Switch` (24), a compact `Slider` (24), a choice's `Tabs` well (32), a small `Button` (32), a value and its chevron, or a `Field` or a `Select` at their sm size (32, `body`), never their md (40, `body_large`), so a page of mixed rows reads as one family and no control is larger than the row's title (`ROW_CONTROL` in the mockups' `lib/list.ts`). A lit row lights the control the keys on it reach, as the keyboard in the control would: a field's or a select's edge, a choice's picked stretch.

**A row with a tip** (`tip`: a Settings row teaching a faster or hidden way to do what it is about, so it is no secret) keeps its own line at its height, its control in its place, and grows downward to hold the tip on a line of its own under the whole row: a `Tip` [Banner](banner.md) Line, the rail in `cold`, the `lightbulb` and one whole sentence naming its keys where they fall, across the row inside its padding (16 in at either side, whatever leads the row), straight under the row's line, and under it 8 to the row's foot in a two-line row, 12 in a one-line one, as the row's line keeps under its words. A row whose control has gone under its words (Settings' narrow rows) puts the tip after the control's line, 8 under it. A press on the tip leaves the row as it is. A tip about a whole Section is the titled Small one, outside the cards, the first of its content (`layout.md`). In Rust `tip` (`plain_tip` without its symbol); in QML `tip` (`tipSymbol: false` without it).

**A lifted row** (`lifted`) is the one a drag carries, drawn at `opacity.subdued` (see the reordering above).

A row still being found (`loading`) keeps the place of the tiled two-line row that will take it: its tile and its two lines as `Skeleton`s, the lines as much of the words' room as `share` says, so rows one under another don't read as one block, and it takes no press. A Wi-Fi or Bluetooth scan with nothing found yet shows them. Rust `list::loading_row`; QML `loading`.

**States:** resting, hovered (the pointer on it: the state layer, `on_surface` at `opacity.hover`, a faint shape at the row radius), pressed (`opacity.press`), selected (the keys on it: the secondary container, or the error colour when `danger`), checked, and loading.

## `LiveList` and `LiveRow`

Rust `list::live::live_list` and `live_scrolling_list`, over the `Live` the app keeps; QML `LiveList`, its delegates `LiveRow`s. Its mockup page is the source of truth: Molecules, LiveList and LiveRow, in `design/mockups/`.

A list a scan updates while it shows, which never jumps (`DESIGN.md`, "Motion"), in a `ScrollingList`'s well, or with no height of its own in a `List`'s, as tall as its rows, the page round it doing the scrolling: a list whose rows (in QML `rows`, each with a `key`) are kept in step by key (`Keyed`, the fewest removes, inserts and moves), so only what changed changes. A section's label (`ListLabel`, with a `key` of its own) is kept and moves as a row is, standing as a label after rows does, `space.s12` clear of the row before it, and on the well's padding alone when it is first. A row that arrives opens its room over `medium` (`standard_decel`) and fades in over `slow`; one that leaves fades and gives its room back over `medium` (`standard_accel`), taking no press while it goes; one that changes place glides there over `medium` (`standard_decel`). Only while the list shows: an update nobody sees draws nothing. It scrolls only when the person scrolls it or moves with the keys, so a re-sort never carries the rows they were looking at out of sight. The `folded` rows at its end are a drawer under a disclosure line (`ListDisclosure`), open while `unfolded`: its edge slides over `medium` and its rows fade in together a `micro` after, or at once with reduced motion. The keys pass over rows that are neither a `row` nor a `disclosure`, and a closed drawer.

The row under the pointer is held still: the list scrolls with the rooms above it, or, where it can't scroll that far or the row itself would move or leave, the update waits until the pointer leaves the row. It is held still only for what arrives from elsewhere: a change the person's own press caused shows at once, whichever row the pointer is on. The update that takes away the row last pressed, or moves it to another place or under another label, is that press's answer: its × or Delete forgot it, or its network connected and goes to the top. The keyboard holds nothing: an update shows at once, and the keyboard stays on its row wherever that goes. A list as tall as its rows scrolls nothing of its own, so it holds no row still. In Rust `Live::update` takes the row under the pointer as `Pointed`, the app names the row a press took with `Live::press`, and `Live::release` plays what waited; in QML the list knows both (`LiveRow`'s `pointed`, `LiveList`'s `press`).

*Not built yet: `kubaos-ui`'s live list has no drawer. The mockup draws one on the List page and in the control center's Bluetooth tab, where Show and Hide open and close it.*

## `EmptyList`

Rust `list::empty_list`; QML `EmptyList`. Its mockup page is the source of truth: Molecules, EmptyList, in `design/mockups/`.

The well with nothing in it: one centred line.

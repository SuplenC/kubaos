# OrderList

A molecule: [DESIGN.md, "Levels and where they live"](../../DESIGN.md#levels-and-where-they-live) says what a molecule is. Its mockup page is the source of truth: Molecules, OrderList, in `design/mockups/`.

## `OrderList`

Rust `order_list::order_list(items)`, with `order_list::moved_by_key` for Alt+↑ and Alt+↓; QML `OrderList`. Its mockup page is the source of truth: Molecules, OrderList, in `design/mockups/`.

Things in an order that matters, each offered or not: first boot's Kotodama card lists the web search's engines in it, the order the menu offers its web rows in, an engine switched off not offered at all.

A row each, `size.control_md` (40) tall, its sides 16 in, as a list row's are, so its switch ends where theirs do: a grab handle (`swap_vert`, `type.body`'s symbol) in `on_surface_variant`, 12, the thing's name in `body`, filling, 12, a [Switch](switch.md). Rows stand back to back with a hairline in `outline_variant` between them.

- **Lifted** (mid-drag): the row on `surface_container_highest` with the raised shadow (`space.s8` down, `space.s24` blur, `surface_container_lowest` at `opacity.scrim`), over the others.
- **Disabled:** the whole list at `opacity.disabled_content`, taking no pointer, its rows kept where they are, so nothing jumps when what it depends on is turned back on.
- **Focus:** a row takes the keyboard, the cold tube round it; on its switch, the switch lights as its own page says and the row takes no tube. `kubaos-ui` is told which part has it (`Keyboard::Row`, `Keyboard::Switch`).

**Motion:** a row moved glides to its new place and the row it passed to its own, each over `medium` on `standard_decel`; reduce motion moves them at once.

**Keys:** Tab reaches each row, then its switch. Alt+↑ and Alt+↓ move the focused row a place, the focus moving with it. A row is dragged by its handle, a place at a time as the pointer passes a row's height.

**The order:** the owner keeps it. A move is told as a row's place before and after (`on_move`, `moved`), a switch as the row's place and its new value (`on_toggle`, `toggled`). In `kubaos-ui` the list draws the order it is given, so the owner moves its things and hands them back. QML's list moves its rows itself as it tells the move: handed back `items` holding the same things, by their names, in any order and with any switches, it keeps each thing's row, with its focus and a drag on it, moved to the place and switch `items` gives it, so a move handed back changes nothing; `items` with other things it lays out afresh, in their own order. To refuse a move, a `kubaos-ui` owner leaves its order as it was; a QML owner hands `items` back in the old order, since the list has already moved the row.

# Table and TableRow

Part of the closed set of components: [DESIGN.md, "Components"](../../DESIGN.md#components) has the rules every component keeps, its variant words and the fixed measures the geometry check holds it to.

## `Table`, `TableRow`

Rust `table::table`, `table::table_row`; QML `Table`, `TableRow`. Its mockup page is the source of truth: Molecules, Table and TableRow, in `design/mockups/`.

Readings in columns: a header in `label`, then a row per entry, each a line of body text with 4 above and below (28, `row_compact`), so many fit. Columns take set shares of the width, 12 apart, 12 in from the row's ends; words sit at their column's start on one line, ending in an ellipsis; numbers at its right edge in `mono_large`, so their digits line up. The whole row is one control at the row radius (8) on the shared state model: the pointer over it lays the state layer across every cell, the picked row takes `secondary_container`, and the row the keyboard is on lights its tube, run to its core while a key holds it down unless it is picked. A table is never narrower than its columns, at their shares, need to hold their widest numbers, with the gaps between them and the 12 at either end: in less room it keeps that width, and its place scrolls or cuts it, so numbers never run into each other. The system monitor's processes.

A row may open its details under it: a `Stack` its owner gives, 8 above and 12 below it, 12 in from either end, opening to its height over `medium` on `standard_decel` as the rows under it move down, and closing the same way. The system monitor's process, with End and Kill. *Not built yet: iced's table opens no details, so the Table page draws none; the system monitor's page draws them.*

**States:** a row resting, hovered, pressed, lit and picked (the secondary container).

**Keys:** the table is one stop for Tab. The keyboard lands on the row it was last on, else the picked one, else the first; ↑ ↓ (and j k, Ctrl+J/K/N/P) move it, wrapping round, Home and End go to the ends, and Enter picks, once per press. The pointer moving onto a row puts the keyboard there quietly, with no tube. In iced the app keeps the row and moves it with `table::reached`.

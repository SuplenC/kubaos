# KubaOS: look and behaviour

How every KubaOS surface looks and behaves: the shell, the Command menu, Kōbō, the apps to come, the terminals, Plymouth and GRUB. Agents: read this before you build or change anything a person sees, in any toolkit. A rule here has a reason and a picture; follow the rule, and when the reason doesn't fit your case, change the rule here for everyone (see "Changing the design") instead of working round it.

Five places hold the design, each owning one thing:

| File | Owns |
|---|---|
| `design/tokens.toml` | Every value: colour roles, lengths, type styles, durations, curves, opacities, shadows, the list of symbols, the elevation ladder, the neon sign's stutter and the クバ mark's strokes. `kubaos-tokens` checks its rules and writes each toolkit's copy, where it is read (see "Where the outputs are generated"): `kubaos-ui`'s `tokens.rs`, `Tokens.qml` and `Symbols.qml` in `KubaOS.Components`, the boot screens' values (Plymouth's script and theme file, GRUB's `theme.txt`), the terminals' settings and matugen templates, Hyprland's `tokens.lua`, Kōbō's `done/neon.rs`, `kubaos-cursor`'s `tokens.rs` and the mockups' `tokens.css`. |
| `docs/DESIGN.md` (this file) | The rules and their reasons: which value is for what, the rules every component keeps, the keyboard, focus, scaling; and the index of the components. |
| `design/mockups/` | The mockups, the single source of truth for every UI: each part, surface and screen as it is meant to be, complete and live, in every state, size, motion and scale (`just mockups`). A build matches its mockup; `.claude/skills/mockup/SKILL.md` says how one is made. |
| `docs/design/components/` | One page per component: its constructors in both libraries, how it looks and how it behaves. |
| `docs/BRAND.md` | The words: name, voice, and how errors and buttons read. |

A rule marked *Not enforced yet* is decided but not built: no code follows it today. The marker names the issue that builds it, or says that none does yet. Every other rule here is what the code does.

Values below are shown so this file reads on its own. Each one names its token, and the token wins: when they disagree, `design/tokens.toml` is right and this file is stale.

The pictures are the specimen, `kubaos-specimen`, which draws every token and component with `kubaos-ui`. The repo doesn't keep its pictures: `kubaos-specimen shots DIR [PAGE...]` renders every page, or the pages named, at 1, 1.25, 1.5 and 2, light and dark, `just shots` a PR's before and after of the pages it touches, and on each push to main CI publishes the 1× pages shown here to the image-only branch `chore/shots-specimen` (`.github/workflows/specimen.yml`). The Command menu's "Design specimen" Item opens it live.

## Principles

In priority order: when two conflict, the higher one wins.

1. **Details.** Every pixel is decided, including the ones nobody sees. An edge between two device pixels, a gap that is 13 instead of 12, an icon half a pixel off centre: each is a bug, and the checks below fail on them.
2. **Fast.** Performance is a feature. Every frame lands on time at the display's full refresh rate; a dropped frame is a bug and is measured, not guessed at.
3. **Simple.** One way to do a thing. A closed set of components and values, so the choice is small.
4. **One thing.** Every surface, in every toolkit, is the same surface: the same names, sizes, colours, keys and motion in iced and QML.
5. **Keyboard first.** Everything the mouse does, keys do, with a visible focus. The mouse works; you never need it.
6. **Quiet until needed.** Nothing moves, blinks or pops up unless it has something to say. Notifications are for what you'd want to be interrupted for.
7. **Your windows are yours.** KubaOS never resizes, moves or covers your windows on its own. Panels float over them and go.
8. **For devs and users.** Dense, never cramped: the information a developer wants, at sizes everyone can read.

## Reference look

Kōbō is the reference. Kuba designed it; the shell's look was inherited from someone else's config. Every front end aligns towards Kōbō. Its look became `kubaos-ui`, its own drift (off-grid paddings, hand-made buttons) fixed on the way, and Kōbō is now built from `kubaos-ui` alone: every install and setup screen is the components below, held to the geometry check at every scale, light and dark (see "Checks"). When a shell surface and Kōbō disagree on something this file doesn't settle, Kōbō is right until this file says otherwise.

## Colour

![Colour roles and contrast pairs, dark](https://raw.githubusercontent.com/SuplenC/kubaos/refs/heads/chore/shots-specimen/colour-dark-1x.png)

*The roles as swatches, then each foreground and background pair with its contrast ratio and the minimum it needs. Light: [colour-light-1x.png](https://raw.githubusercontent.com/SuplenC/kubaos/refs/heads/chore/shots-specimen/colour-light-1x.png).*

- **Roles, never hex.** Code names a role (`primary`, `on_surface`, `surface_container_high`, `error`, `cold`, `warning`, `success`), never a colour. The roles are Material 3's, plus `cold` and the fixed palette below. The palette changes with the wallpaper, so a hex value in a component is wrong the moment the wallpaper changes.
- **Matugen derives them from the wallpaper** (`scripts/dot-theme`, `scheme-fidelity`). `[color.source]` in the tokens names the matugen colour each role comes from. `[color.dark]` and `[color.light]` are the fallback: matugen's output for the default wallpaper, used until a theme exists and in the specimen.
- **Cold accent** (`cold`, from matugen's tertiary): the blue of the sign's dakuten. With `scheme-fidelity` tertiary is the wallpaper's complement, so cold follows the wallpaper. Use it rarely: the focus tube on picked cards, where the accent already means picked, and a demo or preview badge. It is never a second primary. It is configurable: the complement is the default, and the user may pick another. *Not enforced yet: lands in #154.*
- **The fixed palette** is ours (Material 3 has none of it but `error`) and has no matugen source: it keeps its colours whatever the wallpaper, so one meaning has one colour on every desktop. Each meaning has a burning tone, decided in OKLCH and fitted into sRGB at its hue and lightness: neon-bright at night, deeper by day. A Danger, Success or Warning button burns on its tone ("States"). Every other role carrying the meaning is a recipe over the tone (`[color.derived]`): its text role, the tone with its lightness moved only as far as it takes to hold 4.55:1 on every surface text sits on (`surface` and the five containers); its core, `_core`, 50% toward white; and its unlit form, `_unlit`. The error family is in the palette too: Material 3's error is the same pastel `#ffb4ab` for every wallpaper, which reads rose beside the Danger button's red and is a red wallpaper's primary's twin, so `on_error`, `error_container`, `on_error_container` and the lit danger menu item's pressed fill `error_pressed` (the error a small step lighter at night, darker by day, as every pressed fill is) are recipes over the error's tone as well. `[contrast]` holds every text role as text and as a mark on all six surfaces in both fallback palettes. iced and QML get the text roles and the error family as values, computed from the fallback palettes. **The fit holds a margin.** A text role is fitted once, on the fallback palettes' surfaces, and drawn as that value on every wallpaper, whose surfaces sit a little apart, so it is fitted to 4.5:1 and `fixed_text_margin` (`[color]`, 0.05) more: fitted to 4.5:1 exactly, the night `recording` fell to 4.48:1 on a pink wallpaper's highest container. The margin is room in the fit, not the requirement: `[contrast]` still needs 4.5:1 of every pair. *Not enforced yet: no component draws `success`, `sharing`, `microphone` or `recording`, and no tube is violet; Hyprland, GTK, yazi and hyprlock still read matugen's error.*

  | Meaning | Tone | Night | Day | Text role | For |
  |---|---|---|---|---|---|
  | Error | `burn_error` | `oklch(0.66 0.25 27)` `#ff413c` | `oklch(0.56 0.21 27)` `#d42325` | `error` | Something failed, and the action that destroys something. |
  | Success | `burn_success` | `oklch(0.74 0.18 150)` `#3cc96a` | `oklch(0.62 0.16 150)` `#20a04e` | `success` | Done and installed. Its night chroma is a step under 0.21, which read too loud. |
  | Warning | `burn_warning` | `oklch(0.85 0.17 88)` `#fcc618` | `oklch(0.84 0.16 85)` `#fac131` | `warning` | Amber, between fine and an error: a reading close to its limit, an action with a cost. |
  | Sharing | `burn_sharing` | `oklch(0.68 0.21 300)` `#ad74ff` | `oklch(0.57 0.28 300)` `#9628fe` | `sharing` | Violet: anything shared off the machine, the screen above all. Its tube marks what is shared, with `sharing_core` along its middle; every on-air mark is drawn in `sharing_line`, by day the tone itself, held to 3:1 beside the window and the wallpaper. Tonal and Text Buttons come in it for what shares off the machine ([button.md](design/components/button.md)). |
  | Microphone | `burn_microphone` | `oklch(0.74 0.19 55)` `#ff8505` | `oklch(0.70 0.18 55)` `#ed7b00` | `microphone` | The privacy dot of a microphone that is listening: orange, clear of the warning's amber and the error's red. |
  | Recording | `burn_recording` | `#ff0000` | `oklch(0.55 0.22 29)` `#d40f0c` | `recording` | The privacy dot of anything recording, the camera watching or the screen being recorded: pure red at night, the REC light, a step deeper and purer than the error's red. |

- **Derived roles are recipes over the live tone, never values.** `[color.derived]` computes every role that follows from another: a tone's lit core (`primary_core`, `cold_core`, and the fixed palette's `error_core` and the rest), its tone mixed 50% of the way to white, each channel rounded half up; its unlit tone (`primary_unlit` and the rest), deep rather than pale, at 60% of its OKLCH lightness and 1.2 times its chroma; and every colour of a control's states ("States"). A recipe starts from a role, mixed toward white or black in sRGB or as it is, may move its OKLCH lightness and chroma, may be drawn at an `[opacity]` `over` another role (a tint as it is seen on the surface under it, blended in sRGB: `primary_tint_container` and `secondary_tint_container`, `primary` and `secondary` at `opacity.tint` over `surface_container`, which hold the bar's workspace numbers on the menu's mark and in a borrowed group's tint to their pairs), and may fit its lightness until it holds 4.5:1 on every background it is text on (a fixed text role on the surfaces, `fixed_text_margin` more). **Gamut fitting** lowers chroma alone, at a fixed hue and lightness, until sRGB holds the colour, so a hue never shifts: a yellow darkens to olive, never orange. A role that is only a mix toward white or black is a formula every output computes from the live tone: QML binds it (`Tokens.towardWhite`, `Tokens.towardBlack`), iced computes it from the palette it draws with (`color::derived`), and CSS mixes it from the tone's variable (`color-mix`). With the default wallpaper's palettes `primary_core` is `#ffdbbc` in dark. *Not built yet: the contrast pairs with a derived role are held only by the tokens' own check; the iced output's `CONTRAST` leaves them out.* The logo keeps its own fixed, paler cores, `logo_core_warm` (`#ffe6cf`) and `logo_core_cold` (`#dcf1ff`), brand art that only the クバ mark draws.
- **The burning tones are a Danger, Success or Warning button's fill**, `burn_error`, `burn_success` and `burn_warning`, each with its label, `on_burn_error` and the rest, fitted to it ("States"). The accent guard keeps a wallpaper's accent from landing next to them (#323). *Not built yet: the guard is #323.*
- **Contrast minimums** (WCAG 2.1 AA, `kubaos_ui::color::Contrast`): 4.5:1 for body text and labels; 3:1 for large text (24 px and up, or 19 px semibold and up) and for icons, outlines and other shapes that carry meaning. Decoration (a divider, a well's edge, a disabled control) carries no meaning and has no minimum, as WCAG exempts it.
- **Every pair is listed and checked.** `[contrast]` in the tokens lists every foreground role the front ends draw on a background role, at the opacity it is drawn at, with what it needs and where it is drawn. `kubaos-tokens` refuses a pair under its minimum in either fallback palette, `kubaos-ui`'s tests hold it, and `kubaos-design contrast` lists every pair with its ratio (see "Checks"). A new pairing adds its line there in the PR that draws it. The fixes that held: a field's placeholder is text, so it takes `placeholder_text`, 0.85 (0.80 left it 4.4:1 on a focused field's fill in light), not the 0.55 of `placeholder`, which a ghost shape keeps (2.8:1 in light); a selected row's subtitle takes `subdued_text`, 0.85, not the 0.75 of `subdued`, which a thumbnail sitting back keeps (4.0:1 in light); `outline` is a graphic's colour, never text's (4.3:1 on light `surface`), so a key hint's words are `on_surface_variant`.
- **Pictures carry their own contrast.** The logo's wordmark is drawn in `on_surface` and its mark in `primary` and `cold`, so it reads on either mode's surface; the photo of the neon sign is only ever shown over the dark backdrop. An app's icon in the tray is a picture too: one drawn dark on the dark bar is lifted to the content colour (see "Iconography").
- **Opacities** come from `[opacity]`: the state layer of the libraries' controls (hover 0.08, focus 0.12, press 0.14; the state model has none, "States"), disabled content 0.38 and container 0.10, the scrim, tints, the shell's glass over a blurred wallpaper (`glass`, 0.80 by night and `glass_day`, 0.90, by day: one setting for every glass surface, Kōbō's questions among them, from its floor, `glass_floor`, 0.73, by night and `glass_floor_day`, 0.80, by day, up to full) and the backdrop that turns a wallpaper toward the surface behind full-screen text (`backdrop`, 0.90, fading to nothing away from the words: Kōbō's welcome and done screens), at which every text role keeps 4.5:1 over any wallpaper, black or white. The lock screen's clock has no backdrop at all: its digits and its kicker take a light tint of the picture behind them, the kicker's date at `clock_date` (0.85) of it, and the kicker stands off the picture on a halo of `surface` round each letter, `halo_edge` (0.50) and `halo` (0.35), the same on every wallpaper (`docs/design/components/lock.md`). A component never picks its own alpha. The bar, its cards (a panel, the Command menu, the power menu, the share picker, the OSD), the notifications, the small popups (a menu, a select's open list, a tooltip, a dialog) and the shell's app windows are one material, the glass (`docs/design/components/sheet.md`): `surface` at the glass setting over the compositor's blur, a highlight inside its top edge (`on_surface` at `glass_highlight`, by night only), a ring inside its whole edge (`on_surface` at `glass_ring`; by day the soft hairline) and the glass's shadow. A card never dims the desktop. Hyprland blurs behind the shell's layer where it is more opaque than `frame_blur` (0.70), which lies between the glass's shadows and its floor, so it blurs under the glass and never under a shadow; behind a layer that dims the screen, polkit's prompt, the cut-off is `dim_blur` (0.88), between the scrim with those shadows on it and the scrim under the glass's floor. *Not built yet: the Command menu's surface is `surface` at `frame`, 0.94, and the glass setting itself has no row and no Item; the mockups draw the glass.* A list behind something floating over it fades toward the panel's own surface rather than darkening, every other row at 1 − `recede` (0.60), so it sits back in light as in dark with no edge of its own, and a row the floating thing covers any of fades out whole, so no cut-off piece of it shows through the gaps: a notification group's preview. A row a find on its page doesn't match stands back at `miss` (0.45), in its place, so the page doesn't move and the matches read (SidebarPage's find box).
- **Custom colours:** a seed colour, overrides of single roles, and presets (KubaOS neon among them). The contrast minimums hold for all of them: a custom colour that breaks one is refused, not drawn. *Not enforced yet: lands in #154.*

### Light and dark

- Both ship in v1. Dark is the default. The switch is manual, with an optional sunset and sunrise schedule. *Not enforced yet: lands in #154.*
- Each mode has its own wallpaper: a pair the user picks, or one image for both. *Not enforced yet: lands in #154.*
- The switch is a sequence on one clock for every screen, the theme change's with its own colour path, dawn: the signs lit at night go out, the room brightens, and they stay off in daylight; or the room darkens and every sign strikes on (see "Motion", "The dark ⇄ light switch"). Reduce motion swaps at once. *Not built yet: the mockups play it; no library or the shell does.*
- In dark mode the neon is lit: a control rests unlit and lights up. In light mode the signs are off and nothing glows: a lit control shows a line and no glow (see "States").
- Plymouth and GRUB are always dark. Kōbō is dark on the live ISO.
- Geometry never changes with the mode: the light and dark shots of a page are the same boxes, and the geometry check holds them to it.

## Type

![Type styles, dark](https://raw.githubusercontent.com/SuplenC/kubaos/refs/heads/chore/shots-specimen/type-dark-1x.png)

*Every style, largest first; the tint behind each is its line box, so the line height is visible. The lock screen's clock at rest, 384, sits on top, then the same clock awake, 80, then the hero's 64. Light: [type-light-1x.png](https://raw.githubusercontent.com/SuplenC/kubaos/refs/heads/chore/shots-specimen/type-light-1x.png).*

**Families** (`[font.family]`), and nothing else draws text:

| Family | For |
|---|---|
| Geist (`sans`) | The interface. Geist 1.8.1 is also the system font (`geist-font` in the curated set), so the shell, the iced apps and GTK draw the same letters. |
| Geist Mono (`mono`) | Anything typed or read by a machine: logs, paths, commands, the keys on keycaps, timings. The terminals too (on trial). |
| M PLUS 1 Accents (`jp`) | The Japanese accents above titles, and every other kana and kanji KubaOS writes itself: M PLUS 1 Medium cut to the characters in the folders `crates/kubaos-ui/assets/accent-sources` names, under a name of its own (`kubaos-accents-font` in the curated set, for the shell). |
| M PLUS 1 (`jp_names`) | A kana or kanji KubaOS can't know, at the weight its style asks for: an app's name's initial. The whole family, which the system installs; a machine without it draws the initial in its fallback. |

`kubaos-ui` embeds the fonts its type styles use, so an app draws the same on a machine with none installed, and its own text loads them before it measures anything. A test holds the accents font to the sources: every kana and kanji written there has a glyph in it.

**Sizes:** 11, 12, 13, 14, 16, 20, 24, 32, 48, 64, 80, 384 (`rules.font_sizes`). 64 is the hero's alone, 384 the lock screen's clock's at rest, and 80 the clock of the shell's lock surface as it is built. **Every line height is a multiple of 4**, so text boxes stay on the grid. `kubaos-tokens` refuses any other size, and any line height off the grid.

**Styles** (`[type.*]`, the `Type` enum). Pick by what the text is, never by how big you want it:

| Style | Size / line | Weight, family | For |
|---|---|---|---|
| `clock_rest` | 384 / 384 | light | The lock screen's clock at rest, with only the wallpaper round it: digits about 280 tall, which the city's cut-out may stand in front of. Its line is its size, so the digits sit on the grid wherever the wallpaper places them. |
| `clock` | 80 / 88 | light | The clock of the shell's lock surface as it is built (`modules/lock/LockSurface.qml`), over its password field: a step above the hero, light like every big figure. The lock's mockup has no awake size of its own: its awake clock is the rest clock `scale.clock_awake` along its flight to the bar. The clock popup's time stays `hero_number`. |
| `clock_place` | 20 / 24 | medium, M PLUS 1 Accents | Where and which day in Japanese, the first half of the kicker above the lock screen's clock. |
| `clock_date` | 20 / 24 | medium | The date, the kicker's second half after where and which day: one line with `clock_place`, a style each since Geist draws no kanji. |
| `hero` | 64 / 72 | semibold | Words at the hero size: Kōbō's welcome line and its done screen's headline, nothing else. The first and the last thing an install shows get the same size. |
| `hero_number` | 64 / 72 | light | Numbers at the hero size: the install percent, the clock popup's time. Light, so a big figure doesn't shout. |
| `display` | 48 / 56 | semibold | The heading of a full-screen moment other than Kōbō's welcome and done screens. |
| `title` | 32 / 40 | semibold | A screen's or page's title. |
| `headline` | 24 / 32 | semibold | A big number. |
| `heading` | 20 / 28 | semibold | A section's title inside a page; a dialog's title. |
| `subheading` | 16 / 24 | semibold | A card's or an error's first line. |
| `body_large` | 16 / 24 | regular | A lede under a display line; the text in a field. |
| `body` | 14 / 20 | regular | Running text, explanations, toasts. |
| `body_strong` | 14 / 20 | medium | A list row's title; a value next to its label. |
| `button_large` | 16 / 24 | semibold | A large button's label (48 control). |
| `button` | 14 / 24 | semibold | A regular button's label (40 control). |
| `button_small` | 12 / 16 | semibold | A small button's label (32 control). |
| `label` | 12 / 16 | medium | A field's label, a chip, a hint. |
| `label_number` | 12 / 16 | medium, tabular figures | A number that changes in place: a slider's value. |
| `small` | 12 / 16 | regular | A note under a field, a subtitle under a row's title. |
| `caption` | 11 / 16 | regular | What a key hint's key does, version lines, the smallest print. |
| `accent` | 13 / 20 | medium, M PLUS 1 Accents | The Japanese accent above a title. |
| `workspace_digit` | 13 / 20 | medium | The bar's workspace digit, the kanji's size, one weight lit or not. |
| `mono` | 12 / 16 | regular, Geist Mono | Logs, device paths, timings. |
| `keycap` | 11 / 20 | medium, Geist Mono | The key on a `Keycap`, on the keycap's 20 line so it centres in it. |
| `mono_large` | 14 / 20 | regular, Geist Mono | A command or key that is the subject of its line. |

**A line of text is centred for the eye:** in a control, a pill, a row or any box that centres one line, the centre of its ink's mass above the baseline sits in the middle of the box (so "21:47" centres on its figures and "Continue" nearer its lowercase, descenders left out), lines side by side in one row share one baseline on their combined ink, and the baseline lands on the nearest whole device pixel.

**Tabular figures** (`tabular` on a style, OpenType `tnum`) make every figure one width, so a number that changes in place keeps its width: `label_number` has them. A clock keeps its proportional figures: the lock's two clocks and the bar's time, which the lock's clock flies into, are drawn with Geist's own figures, the bar's time centred in a slot as wide as the widest time its clock shows, so the pill keeps its width as the minutes turn (`docs/design/components/bar.md`). QML turns the feature on (`font.features`, which Qt applies only to shaped text, so such a style is always shaped). iced's text (0.14) has no font features and draws the figures proportional, so there a component showing a changing number shapes it itself with the feature on, as the slider does its value.

A single-line control's label takes the control's content box as its line height (a 40 button has a 24 line inside 8 + 8 padding), so the label centres on the grid with no centring arithmetic.

### Icons by type

Every style names the icon that sits beside it on its line (`icon` in `[type.*]`, `Type::icon()` in Rust, `Tokens.type.<style>.icon` in QML). A component takes its icon's size from its text's style, never a size of its own: a `ListRow`'s symbol is `body_strong`'s, a `Chip`'s `label`'s, an md button's `button`'s. An icon picked by a free number is how icons came to scale badly against the text beside them.

| Icon | Beside |
|---|---|
| 16 | `caption`, `small`, `label`, `mono`, `keycap`, `accent`, `workspace_digit`, `button_small` |
| 20 | `body`, `body_strong`, `body_large`, `mono_large`, `button` |
| 24 | `subheading`, `heading`, `button_large`, `clock_place`, `clock_date` |
| 32 | `headline`, `title` |
| 48 | `display`, `hero`, `hero_number`, `clock` |

- **The box is one or two icon sizes above the font size**, so a symbol's ink (its box less Tabler's 2 unit margin) stands a little taller than the letters' capitals, and its stroke reads as heavy as their stems. A semibold style takes a step more than a regular one of its size, since its stems are heavier: at 16, `subheading` and `button_large` take 24, `body_large` 20.
- **Never taller than the line**: `kubaos-tokens` refuses an icon taller than its style's line, so an icon never makes a line taller and a row with one is as tall as a row without.
- **Crisp at every scale**: the sizes are the icon sizes, so the stroke is whole device pixels at 1, 1.25, 1.5 and 2 (the table in "Iconography").
- **Beside two lines**, a title over a subtitle (`body_strong` over `small`, a 40 block), the icon spans both: 24 (`icon.two_line`). A two-line `ListRow` and the Command menu's rows take it, so an app's icon reads at the size of the words beside it.
- **An icon above text, not beside it**, takes the size its place names: an `EmptyState`'s 32, a page's one big symbol, 48.

## Space and shape

![Spacing, radii, icon sizes, component sizes, hairlines, the focus tube, concentric corners and columns, dark](https://raw.githubusercontent.com/SuplenC/kubaos/refs/heads/chore/shots-specimen/space-dark-1x.png)

*Top to bottom: the spacing scale as bars, the radii, the icon boxes, every fixed component size, the hairline and thin stroke, the focus tube and its glow (accent, and cold on a picked card), concentric corners, and a grid split in device pixels. Light: [space-light-1x.png](https://raw.githubusercontent.com/SuplenC/kubaos/refs/heads/chore/shots-specimen/space-light-1x.png).*

**The 4 px grid** (`rules.grid`). Every spacing, size, radius, icon size, line height, shadow offset and non-hairline border is a multiple of 4 logical pixels. The reason is the supported scales, 1, 1.25, 1.5 and 2 (`rules.scales`): 4 × 1.25 = 5 and 4 × 1.5 = 6, so a multiple of 4 is a whole number of device pixels at every one of them. A 6 px gap is 7.5 device pixels at 1.25 and blurs. `kubaos-tokens` refuses an off-grid length. The one exception is a mark drawn centred on a point that moves with a value, whose edges land between device pixels whatever its size: a slider's step dot (6) and its regular anchor dot (10), listed in `rules.off_grid`. It also lists what has no edge to land (the lock kicker's halo, the glass's blur and its two shadows) and the bar's measures set by eye, each centred on its row: its start spacing (`bar_start`, `bar_mark_air`), the hairline between its groups (`bar_divider`) and the workspaces' dot and dash (`ws_dot`, `ws_dash_thick`).

| Scale | Tokens |
|---|---|
| Spacing (`[space]`) | 4, 8, 12, 16, 20, 24, 32, 40, 48, 64 |
| Radii (`[radius]`) | five roles, small 4, row 8, control 12, content 16, surface 24, and `full`; below |
| Icon sizes (`[icon]`) | 16, 20, 24, 32, 48 |
| Component sizes (`[size]`) | control sm 32, md 40, lg 48; a boxed button's least width sm 48, md 64, lg 80; row 44, two-line row 56, three-line row 72, compact row 28; menu 240; a tooltip at its widest 320; chip 24; badge 16, its dot 8; keycap 20; switch 44 × 24, knob 12 off, 16 on; slider 28, compact 24, its step dot 6, its anchor dot 10 and 8 (compact), its sticky point's hold 12; a collapsible's rail's strip 12; check 20, radio dot 8; progress 8; dialog 500; a password field alone on a screen (the disk passphrase prompt's) 320; column 560; rail 236 (Kōbō's); an app's sidebar 264, its find box 320; a canvas page's settings beside its canvas 400, from a page 1000 wide; an app's window 1120 × 720, at least 720 × 480; log 232; scrollbar 4; the shell's panel 392; the bar's band 40, its strip in the Floating and Islands layouts 36 (`bar_strip`) and the row its items sit in 28 (`bar_row`); the gap between the desktop's floating parts 4 (`gap`); the lock's wallpaper's blur once it is awake, 8; a wallpaper's thumbnail 256 × 160; an audio file's cover in the media player at its largest, 400; sparkline 48; the mockups' motion plot, from 0 to 1, 160 |
| Container padding (`[container]`) | 16 under 640, 24 from 640, 32 from 1024 |
| Aspect ratios (`[aspect]`) | wallpaper 16:10, dialog 5:2 (its least height), dialog_tallest 4:5 (its most), a canvas page's canvas 50:21 (42% of its width tall) |

- **An app's window** (`app_width` × `app_height`, 1120 × 720) opens centred and floating at that size. Tiled, it takes its tile, and never goes below its minimum (`app_min_width` × `app_min_height`, 720 × 480), so its layout is built to hold at the minimum. Its sidebar (`sidebar`, 264), its list of pages, is wider than Kōbō's step rail (`rail`, 236), since it lists settings' names, not a step's few words. *Not enforced yet: no app opens at these sizes, and no window rule places or limits an app's window yet.*

- **Boxes land on device pixels.** Lengths on the grid do so by themselves. A box sized by its text (a label, a chip, a toast) is a fraction of a pixel wide; `kubaos-ui` rounds every such box up to the next device pixel (`snap`), and centring rounds its offset to a whole one (`centre`): half the spare room to the nearest device pixel, a tie toward the start, so an odd spare device pixel goes after the centred box, never before it, in both toolkits and the mockups. A grid splits its width in device pixels, each column its share rounded down and the spare pixels one each to the first columns, so its columns differ by one device pixel at most (`grid`).
- **Hairlines are one device pixel** at every scale (`stroke.hairline_device_px`): dividers, the edges below, the switch track. They are the one length not on the grid.
- **An edge is one of two recipes.** *Raised*, a part raised on the ladder (a popover, a menu, a toast, a dialog, a select while it is open): the rim, a hairline inside its edge in the colour of its words (see "Elevation" below); a `Danger` dialog lays its edge of `error` over it. *Sunken*, a part set into its surface or lying flat on it (a list well, a scroll panel, a card, a field, a shut select): one hairline inside its edge, a tone at a strength. A well's, a scroll panel's and a card's is the soft outline, `outline_variant` at `opacity.outline_soft`, decoration with no minimum. A field's and a shut select's is `outline` at full: what takes input keeps 3:1 against what is round it, counting its fill, which the soft line (1.6:1 in dark, 1.4:1 in light) and even `outline_variant` at full (2.0:1, 1.6:1) miss; `[contrast]` holds `outline` on every surface a field sits on. A read-only field's is the same at `opacity.locked`. Marks keep lines of their own: a checkbox's box and a switch's track in `outline`, a keycap's edge and foot.
- **The thin stroke** (`stroke.thin`, 2) is the spinner's, a field's caret's and a partial checkbox's dash. It is drawn as whole device pixels, rounded half up: 2, 3, 3, 4 at 1, 1.25, 1.5, 2. A tick (a full checkbox, a checked `ListRow`) is the `check` symbol, drawn with the symbol stroke like every other icon (see "Iconography"), so it matches the icons beside it.
- **The tabs' rail** (`tabs.rail`, 2 at night; `tabs.rail_day`, 3 by day) runs along the bottom edge of `Tabs`' well, the picked choice's stretch of it lit. It is drawn as whole device pixels, rounded half up: 2, 3, 3, 4 at night and 3, 4, 5, 6 by day. By day the lit stretch is the tone with no glow, so it takes the extra pixel to read as picked. A `Collapsible`'s rail, down its open content, is as thick.
- **The focus line is inside the control's own edge** (the tube, `focus.tube`, 1.5, drawn as whole device pixels rounded half up: 2, 2, 2, 3 at 1, 1.25, 1.5, 2; on a filled control its core, `stroke.thin`), with its glow outside it, and neither takes layout space: focus moving never moves anything, and a focusable control's edge lines up with a plain one's. Whatever clips the control clips its glow too (see "States").
- **Elevation is two planes and a ladder** (`[elevation]`, `[shadow]`). The desktop plane is the wallpaper and the windows: every window is the glass, casting its shadow, two layers of `shadow`: `shadow.glass`, 10 down and 30 blur, which lifts it off what is under it, and `shadow.glass_contact`, 1 down and 3 blur, which keeps its edge crisp; the active window's glow (the focus family, below) is laid over it, never changing it. The shell plane is the bar, its cards (the panels, the Command menu, the power menu, the share picker, the OSD), the notifications and the system dialogs (the password prompt, the share-screen prompt): always above every window, each is the glass and casts the same shadow over a window and over the wallpaper alike. The lock screen is above everything and casts nothing. Inside every window and every card a part rises on the ladder, which restarts from 0 in each, so a menu in a window and a menu in a card are one: 0 the window's or the card's own surface, 1 a tucked notification or a card being dragged, 2 a menu, a popover, an open select, a toast or a lifted notification, 3 a dialog inside an app or a card, 4 a tooltip. Only what floats above the page rises: a card is part of the page and lies flat on it, with no shadow and no rim (see `Card`), and being dragged is the one time a card is raised. A toast floats over its window or card as a popover does, so it stands at 2 with them. A menu, a popover, an open select, a dialog and a tooltip are the glass: their step orders what floats over what, and the glass draws every step alike, its ring and its shadow in place of a step's rim and shadow. Every other step casts one shadow, measured from the plane's surface rather than from what it lies on, in two layers of `shadow`: contact, 4 blur at every step, and ambient, 4 down and 16 blur per step, both on the grid at every step. At night the layers are 0.70 and 0.80 and a raised part takes the container role one above its day one; a toast keeps its inverse fill, `on_surface`, in both; by day they are 0.24 and 0.28. Every raised part off the glass draws a rim, a hairline inside its edge, at `elevation.rim` (8 %) at night and `light_rim` (6 %) by day, in the colour its words are in: `on_surface` on a surface's fill, `surface` on a toast's inverse one, where `on_surface` would be the fill itself. The rim is the fill's own ink catching its edge, so it is the same faint line on every raised part; a toast's edge already stands on its fill's contrast with what is under it, and the rim keeps it drawn as every other raised part is. A menu or a tooltip that reaches past its window's edge keeps its glass's shadow. `glow` under a progress bar's fill, in the fill's own colour, is light, not a shadow. Each library holds these as one recipe for every part: in `kubaos-ui`, `elevation::raised` (a step's fill, its two layers and its rim, `Raised::inverse` for a toast's fill), `elevation::Sunken` (the soft, input and locked hairlines), `elevation::glass` and `elevation::shadowed` (the glass's, a step's or the lifted shadow alone, under a part with its own fill); in `KubaOS.Components`, `Raised`, `Look.sunken()`, `Glass` and `Shadowed`. The glass blurs what the toolkit can see behind it: in QML the item it is given as `behind`, blurred by `glass_blur` and saturated by `glass_saturate`; in iced a picture it is given (`Backdrop`, a wallpaper), blurred once when it is set, or a snapshot of its own window (`over_window`), blurred once when it is first drawn; over anything else, a window or a layer of the shell, the compositor's blur is the backdrop. *Not built yet: every window casts one constant neutral shadow, 16 down and 48 blur in `shadow` at `opacity.window_shadow`, and Hyprland's window shadow is the glow's falloff in `shadow`; the shell and `kubaos-ui` still cast `tucked` and `lifted` for a notification group's cards; the mockups draw the glass and the ladder.*

### The container

Every page and every panel's body is padded by the container at its sides, so the body is always spaced out the same way: `Page` (a whole page on the surface) and `Container` (a panel's body, a toolbar band) put their content the container padding in at the left and the right.

- **The padding is Tailwind's container** (`px-4 sm:px-6 lg:px-8`) on Tailwind's default breakpoints: 16 under 640, 24 from 640, 32 from 1024 (`[container]`). It goes by the container's own width, not the screen's, so a 392 panel takes 16 on any screen and Kōbō's content pane beside its rail takes 32 on a 1080p screen and 24 on a 1280 one. A panel as wide as its content takes the padding its padded width reaches (`Tokens.containerPaddingAround`).
- **Sides only, as Tailwind's is.** Above and below, the content keeps the spacing steps it is laid out with at its natural height: a `Page` 32 below its top and 24 above its foot, where a footer's buttons sit; a toolbar band a small control's 16 above and below; a panel 16.
- **On the 4 px grid**: every padding is a spacing step and every breakpoint a multiple of 4, which `kubaos-tokens` checks.
- **A container inside a container** doesn't pad again: a card or a list inside a page keeps its own padding (16, 8), and the page's padding is the only one around them.
- **A panel whose body is something else keeps that thing's own padding**: one list (Kōbō's rail, 12 in so its corners are concentric with the panel's), a dialog (polkit, 32 at the top and sides, 16 under its buttons), a stack of cards (the bell's peek, 16 in, so its cards run concentric with it), the OSD's one bar, the power menu's line and tiles (16 in, the tiles' corners concentric with it).
- The geometry check's `container-padding` rule holds every `Page` and `Container` to it (see "Checks").

### No wasted space

Dense, never cramped (principle 8): room that holds nothing is a bug, as an edge off the device grid is.

- **Bands are their content and a step of space.** A footer, a toolbar or a header band is as tall as what is in it and one spacing step above and below, and no taller: the specimen's bar is a 32 control with 16 above and below.
- **No side gutter past the container padding.** Content runs to the container padding at either side; it may stop short (a column of text at `column`, 560), but nothing pads it in further.
- **Rows are their type's natural height**: a `ListRow` is 44 (`row`) or 56 (`row_two_line`), a menu item or a select option whose description wraps to its second line 72 (`row_three_line`), a line of text its style's line. A row taller than that holds air.
- **A page's or a panel's content runs out where it ends.** A panel that scrolls shows no "more content" strip besides its scroll; a panel shows all of its content or scrolls, never both.
- The `container-padding` rule fails a page or a container whose content sits further in than its padding at the left, or runs into it at the right. An empty band is measured by eye in the shots: a band's height can't be told from a deliberate gap by the boxes alone, so no rule judges it.

### Radii by role

Every radius means something: what the shape is. There are five, plus full, on one ladder of boxes, and a component takes the one its role names.

| Role | `Radius` | px | For |
|---|---|---|---|
| Small | `Small` | 4 | Marks inside controls: the checkbox, a keycap, a skeleton's line, a field's selection, focus details. |
| Row | `Row` | 8 | A row inside a small or a content box, the box's corner less its padding: a menu's and a select's items, a list well's rows, a table's rows; and a hint. |
| Control | `Control` | 12 | Everything you click or type in: buttons, fields, chips, tiles, a calendar's title and months; and the small floating things, raised over what opened them: a popover, a menu, a select's open list, a toast. |
| Content | `Content` | 16 | A content box inside a window or a panel: a card, a list well, a dialog. A step under a surface, so a box inside reads as a part of what holds it, not a second window. |
| Surface | `Surface` | 24 | The shell's big surfaces alone: a window and every card on the glass (a panel, the Command menu, the power menu, the share picker, the OSD). |
| Full | `Full` | half the shorter side | Pills and circles: switches, icon buttons, radios, progress bars, sliders, the tabs' well, avatars, badges. |

- **A row follows the box it sits in.** A row's corner is the box's corner less the box's padding, so both corners share a centre: `nested(outer, inset)`, which refuses an inset that reaches the outer radius (in a `const`, that stops the build). The rows of the small and the content boxes all come to 8, `radius.row`. A pill in a pill is a pill.
- **A box's padding goes with what it holds:**

  | Padding | Round | In |
  |---|---|---|
  | 4 (`space.s4`) | rows in a floating box | a menu, a select's open list |
  | 8 (`space.s8`) | rows in a content box | a list well |
  | 12 (`space.s12`) | words in a small floating thing | a popover holding words, a toast |
  | 16 (`space.s16`) | content in a content box, or in a panel | a card, a shell panel |
  | 32 (`space.s32`) | a dialog's content, top and sides; 16 under its buttons | the dialog alone |

  A hint, the smallest floating thing, keeps 8 by 4: at 12 a one-line hint would be 44 tall, too heavy for a name.
- **Worked examples:**
  - A list well is a content box, 16, with 8 inside: its rows take 16 − 8 = 8, the row radius, and are 16 inside their sides, so their words start 24 from the well's edge.
  - Every raised list (a popover's menu, a select's open list) is built one way: the surface at the control radius, 12, with 4 inside, so its rows, 32 (`control_sm`) tall, take 12 − 4 = 8 and run parallel to it; a row is 8 inside, so its words start 12 from the surface's edge, and a hairline between groups is inset to the words. A popover holding words of its own is 12 inside, at the same 12.
  - A window is a surface, 24, drawn by its glass's own edge with no compositor border round it, and so is every card: one corner for all of them. *Not built yet: Hyprland still draws its 2 px border round a window, inside that corner: its `rounding` is 24 less the border; the mockups draw the rule.*
  - A picture filling a card less its 16 would take 16 − 16, nothing: `nested` refuses it, and the picture takes the row radius, 8.
  - The focus tube takes its control's own corner, 12 on a button, 16 on a card; each ring of its glow is concentric with it, its radius the control's plus its distance out. A pill's glow is a pill.
- **A control placed inside content keeps its role.** A button in a card or a field in a dialog isn't filling its parent, so it keeps the control radius; nesting is for a shape that fills one less an inset. The marks (a checkbox, a keycap) keep the small radius wherever they are.
- **Why roles:** radii with no reason to pick one over another meant every surface picked its own, and nothing told a 16 card from a 16 button. A role says what the shape is, so the same thing has the same corner everywhere, and a corner that differs says it is a different thing.
- The lint fails on a radius written as a number, a shell radius that isn't a role (`Theme.rounding.lg`), and a radius derived by hand (`outer - inset`); see "Checks".

## Motion

![Durations, curves and two animations frame by frame, dark](https://raw.githubusercontent.com/SuplenC/kubaos/refs/heads/chore/shots-specimen/motion-dark-1x.png)

*Each duration as a bar (32 px per 100 ms), each curve as a graph and as nine evenly timed frames, then a switch and a toast frame by frame. Light: [motion-light-1x.png](https://raw.githubusercontent.com/SuplenC/kubaos/refs/heads/chore/shots-specimen/motion-light-1x.png).*

Beautiful and fast. Every animation takes a duration and a curve **by what it is**, never by feel:

| Duration (`[duration.*]`) | ms | For |
|---|---|---|
| `instant` | 0 | The caret, text appearing as it is typed, reduce motion's moves. |
| `micro` | 100 | A control pressed, a state layer's press. |
| `short` | 200 | A control lighting up or going back to rest (hover and focus), a switch's knob, a check mark, a toast fading in, a slider settling on its step and its anchor dot popping in. |
| `medium` | 300 | A panel or popup leaving, a log opening, a list reordering, a toast fading out, a neon tube striking on. |
| `long` | 500 | A panel or dialog arriving, a page sliding in. |
| `slow` | 800 | A wallpaper fading in, a live list's new row fading in. |
| `scene` | 1200 | A whole scene changing once: the lock arriving, Kōbō's welcome settling. |
| `recolour` | 700 | Every colour role changing together in a theme change or the dark ⇄ light switch. |
| `settle` | 400 | The dark beat in the new colours after a theme change's colours change, before the lights strike. |
| `strike` | 600 | Every light striking on together at the end of a theme change or a switch to dark. |
| `swap_lag` | 50 | How long after a twin panel's content starts leaving the arriving one starts moving in: half a `micro`. |
| `swap_fade` | 150 | The arriving twin panel's content fading in, from when the leaving one is gone until it lands: `short` less `swap_lag`. |
| `marquee_hold` | 2400 | Words that run past their fixed room (`Marquee`) holding at their start before each pass, so the start is read first. Reduce motion doesn't scroll them at all. |
| `marquee_pace` | 1000 | Scrolling words travelling `space.s32`: 32 a second, slow enough to read in the corner of the eye. A rate, not a move's length: a pass takes as long as its words are wide. |
| `toast` | 3600 | A toast staying once it has arrived, long enough to read its line twice. Not a move: reduce motion doesn't cap it. |
| `hold` | 1100 | A held button held until it acts, its body filling meanwhile: a Reset, a held menu item, and Kōbō's Install, the hold that erases a disk, whose banner's foot fills instead. Not a move: reduce motion doesn't cap it. |
| `lock_idle` | 20000 | The awake lock left alone until it goes back to rest: time to find a key or a finger, short enough that an empty field doesn't sit lit. Not a move: reduce motion doesn't cap it. |
| `controller_rest` | 2000 | A player's controller over a playing picture, the pointer still on it, until it goes and the pointer with it, as mpv's does; the pointer leaving the window takes it at once. Not a move: reduce motion doesn't cap it. |

| Curve (`[easing.*]`) | Bézier | For |
|---|---|---|
| `standard` | 0.2, 0, 0, 1 | Small changes that stay on screen: toggles, colour, focus. |
| `standard_decel` | 0, 0, 0, 1 | Something already moving settling in: a list reordering, a slider settling on its step. |
| `standard_accel` | 0.3, 0, 1, 1 | Something small leaving for good: a toast fading out. |
| `emphasized_decel` | 0.05, 0.7, 0.1, 1 | Things arriving: panels, dialogs, pages, the log opening. |
| `emphasized_accel` | 0.3, 0, 0.8, 0.15 | Things leaving: panels and dialogs closing. |
| `linear` | 0, 0, 1, 1 | Progress that tracks a real quantity, and spinners. |
| `pop` | 0.2, 0.9, 0.3, 1.3 | A small mark popping in, a little past its size and back: a slider's anchor dot. |
| `spring` | 0.34, 1.25, 0.64, 1 | Something gliding into place with a small overshoot, over `long`: the wallpaper carousel's step. *Not enforced yet: nothing moves on it.* |
| `gather` | 0.11, 0, 0.5, 0 | A colour change gathering speed: the theme change and the dark ⇄ light switch. *Not built yet: only the mockups move on it.* |

- **A surface that steps back shrinks to `scale.behind`** (0.96) round its middle as it fades, and grows back from it: the desktop's windows as the lock comes up and gives way. A wallpaper that comes toward you grows to `scale.push` (1.025) round the middle of the screen's bottom edge, and its city, where it has depth, further, to `scale.near` (1.05), so the city stands off the sky: the lock's picture as it comes up, back to 1:1 as it gives way. The lock's clock, awake, stands `scale.clock_awake` (0.2) of the way along its flight to the bar's clock, its size, its place and its colour together. A play or pause symbol a press sets in the middle of a picture blooms to `scale.bloom` (1.4) round its middle as it fades: the media player's. A scale factor, and a share of a flight, is a token of `[scale]`, never a number of its own.
- **Arriving is slower than leaving** (`long` in, `medium` out): you look at what arrives, and what leaves is already done with.
- **A surface a key summons to act and go is one step quicker**: the Command menu arrives over `short` and leaves over `micro`, its Action panel the same, and its Views slide in over `medium`. A key opens and closes it many times an hour, and what it runs waits for it to be gone, so a panel's `long` and `medium` would be felt on every run.
- **A panel swapped for its twin keeps its card** (the system monitor, the notifications panel and the control center, `docs/design/components/sheet.md`): the one card moves and resizes to its place under the new item over `long` on `emphasized_decel`, the edge light travelling with it, and the content moves `space.s24` sideways. What leaves goes over `micro`, what arrives comes over `short` half a `micro` later (`swap_lag`, 50) and fades in over `swap_fade` (150) once the other is gone, about 250 ms in all, so switching straight from one to the other feels like one surface changing its mind, not two panels passing.
- **Speed** 0.5× to 2× divides every duration (`kubaos_ui::motion::Motion`). *Not enforced yet: lands in #154, the setting; `Motion` applies it once there is one.*
- **Reduce motion** caps every duration at `short` and turns moves into fades, or into nothing. A spinner keeps turning: one standing still reads as work that has hung. *Not enforced yet: lands in #154, the setting; `Motion` caps the durations once there is one.*
- **A choreographed scene** (Kōbō's done screen, `crates/kubaos-kobo/src/done.rs`) starts its parts on cues, the times its picked draft set. A cue says when a part starts; how long it then moves, and on which curve, is a token. A neon tube strikes as the boot splash's do, the same stutter (`neon.strike`) through even steps over `medium`. A neon tube's hum is a slow pulse, 2.4 s, not a move: it redraws only when the glow has changed by a couple of levels (about 30 times a second on the GPU, 10 in software, where each redraw costs more), and it never rebuilds the view. Reduce motion shows every part in place and holds the hum still.
- **Flicker means power; light-up is a fade.** Two motions, each with its own use:
  - **The flicker** (`neon.strike`'s stutter) plays when a sign really turns on for the first time or goes off for good, a boot-up: the theme change (lights out, the colours change, lights on), dark ⇄ light, a new window or surface appearing, its tube striking on for the first time, and a definite off, a window or surface closing. With the stutter off, the same steps are fades on the same timings.
  - **Light on and off** is a quick fade with no stutter, on something already powered: hover, focus and press on a control (`short` to light up or go back to rest, `micro` to press, on `standard`), focus moving between controls, and focus moving between windows that are already open.

  So a control's focus never strikes: it lights up. This holds for every component, the window border and every sequence.
- **A lit control is lit with the signs on or off, never gone; a control at rest just recolours,** in every sequence. At night a lit control has its signs on while the lights burn, so as they flicker out it flickers down to its signs-off look, step for step, its line turning to glass and staying, and as they strike it strikes back to its signs-on look. By day the signs are off, so a lit control keeps its daylight lit look through a theme change. With the stutter off the steps are fades on the same timings; reduce motion swaps at once.
- **The theme change** is a new wallpaper's accent or a custom colour, played as one sequence on one clock for everything on every screen, 2.3 s in all:
  1. **Flicker out,** `medium` (300 ms). Every light goes dark together, `neon.strike`'s steps played backwards, like a sign switching off. The lights are a lit control's line, glow and burning label, the glow of a switch that is on and of a slider's fill, and the active window's border; fills and text aren't lights. At each step every lit control goes to its signs-off look and back, its line glass.
  2. **Pause,** `medium` (300 ms). Everything is dark and still, every lit control in its signs-off look.
  3. **Colours change,** `recolour` (700 ms) on `gather`, through grey, all together. In OKLCH, every colour role's lightness moves from its old value to its new over the whole fade; its chroma drains from the old value to 0 by the middle, then rises from 0 to the new value; its hue jumps at the grey middle, so nothing passes through an odd in-between colour. The derived roles go from the old theme's to the new's on the same path, a lit control's glass with them.
  4. **Pause,** `settle` (400 ms). Dark, in the new colours.
  5. **Strike in,** `strike` (600 ms). Every light strikes on together through `neon.strike`'s steps, in the new colours, and every lit control strikes back to its signs-on look.

  In light mode the same clock runs with nothing to flicker, so only the colours are seen to change.
- **The dark ⇄ light switch** is the theme change's sequence with the signs lit at night and off in daylight, on its own colour path, **dawn**. To light, about 1.7 s: flicker out (`medium`), every lit control flickering down to its signs-off look; pause (`medium`); colours change on dawn (`recolour`, `gather`) as the night turns to day, the signs-off look becoming the daylight lit look, the same look in daylight colours; then a closing pause (`settle`); the signs stay off. To dark, about 2 s: pause (`medium`); colours change on dawn (`recolour`, `gather`), a lit control holding its daylight lit look, its glass following the palette into the night; pause (`settle`); then strike in (`strike`), every lit control striking to its signs-on look. **Dawn** runs in OKLCH so the room brightens or darkens before the colours are seen to change: lightness moves first, over the first 60% of the fade, while each colour keeps its own chroma and hue; chroma and hue then settle over the last 60% (from 40% to 100%), the hue the short way round.
- **Both sequences keep one clock.** Nothing lights on its own during one: a control lit or a switch turned on mid-way waits for the strike and strikes with the rest. Reduce motion swaps the colours at once, with nothing going dark. The speed scales the whole sequence. The mockups' Button, Colour, Focus and Motion pages play each with its recipe as data (`design/mockups/src/site/sequences.ts`), and the toolbar's theme and mode play them across the page. *Not built yet: no library or the shell plays either.*
- **A pick travels.** Picking a tab sends its lit stretch from the old choice to the new one: the leading edge over `short`, the trailing edge a `micro` later over `medium`, both on `emphasized_decel`, so it stretches and catches up; as it lands its core flashes to `primary_flash` over `micro` and settles over `long`, on `standard`. The flash is not the flicker: nothing powers on, the tube only lands somewhere new. Reduce motion puts the stretch on the new choice at once and keeps the flash, settling over `short` (`docs/design/components/tabs.md`).
- **A live list never jumps.** A list a scan updates while it shows (`LiveList`: the control center's Wi-Fi and Bluetooth tabs) keeps each row by its key and changes only what changed: a row that arrives opens its room over `medium` (`standard_decel`) and fades in over `slow`; one that leaves fades and gives its room back over `medium` (`standard_accel`), taking no press while it goes, so a click can't land on the row that slides under the pointer; one that changes place glides there over `medium` (`standard_decel`). A list the user reorders takes the same glide.
- **What never animates:** typed text and the caret (`instant`), layout around a control's state (its line and glow take no layout), a window's size or place, and anything while the user drags it.
- **Full refresh rate, always.** An animation that drops a frame is a bug, measured with the frame times, not judged by eye. *Not enforced yet: nothing measures frame times today, and no issue builds it yet.*

## Iconography

![KubaOS Symbols, the ones we drew beside their Tabler relatives, the stroke table, and the comparison that picked Tabler, dark](https://raw.githubusercontent.com/SuplenC/kubaos/refs/heads/chore/shots-specimen/icons-dark-1x.png)

*Every symbol at 16, 20 and 24; "Drawn by us" with each of ours above the Tabler symbols it borrows from, all one colour, at 16, 20, 24 and 48; the stroke at each size and scale; then the comparison sheet, kept as the record of the choice. Light: [icons-light-1x.png](https://raw.githubusercontent.com/SuplenC/kubaos/refs/heads/chore/shots-specimen/icons-light-1x.png).*

- **One set: KubaOS Symbols.** They are Tabler's outline icons (`@tabler/icons` 3.49.0, MIT), picked by Kuba from a sheet of the same 40 glyphs in Material Symbols Rounded, Phosphor, Lucide and Tabler. `[symbols]` lists each, named for the Material Symbol it replaced; `crates/kubaos-ui/assets/make-symbols.sh` fetches them, hash-pinned.
- **SVGs, not a font.** A font's stroke scales with its size: Tabler's 2 unit stroke on its 24 unit grid is 1.33 px at 16 and 1.67 px at 20, between device pixels, so every line blurs. Each symbol is drawn from its SVG at runtime, with the stroke set for its size and scale: 2 units scaled to the size, rounded half up to whole device pixels, never under one (`stroke.symbol`, `kubaos_ui::icon::device_stroke`):

  | Size | 1× | 1.25× | 1.5× | 2× |
  |---|---|---|---|---|
  | 16 | 1 | 2 | 2 | 3 |
  | 20 | 2 | 2 | 3 | 3 |
  | 24 | 2 | 3 | 3 | 4 |
  | 32 | 3 | 3 | 4 | 5 |
  | 48 | 4 | 5 | 6 | 8 |

  16 at 1× stays 1 px: 1.33 rounds to 1, and 2 px would make the small symbols heavier than the text beside them.
- **Twenty are ours**: `hard_drive`, `wifi_lock`, `wifi_find`, `bluetooth_searching`, `star_filled` and `stopwatch`, where Tabler has none; the weather's, `cloud`, `fair_day`, `fair_night`, `foggy`, `partly_cloudy_day`, `partly_cloudy_night`, `rainy`, `thunderstorm`, `weather_hail` and `weather_snowy`, so they share one cloud; and the weather readings' `air`, `humidity`, `sunrise` and `sunset`, as the mockups draw them. They are drawn on Tabler's 24 grid with its 2 unit stroke, round caps and joins, and built the way Tabler builds its own badged icons: Tabler's Wi-Fi fan at full size, its arcs stopped 2 units clear of folder-lock's lock badge or the search badge; bluetooth-x with a magnifier where its x is; server-2's proportions, light and slot for the drive; Tabler's star filled, its outline kept so it is the outline star's size, for the one item of a list that comes first (the default keyboard layout); alarm's face a unit lower with a crown and two buttons for the stopwatch; one cloud with a flat foot for the weather's, over what falls from it or before Tabler's sun or moon made small. Their ink density matches their Tabler relatives'. A new symbol Tabler lacks is drawn the same way and shown beside its relatives on the icons page before it ships.
- **Sizes** are `[icon]`: 16, 20, 24, 32, 48. A symbol sits in a square box of its size, its ink 2 units clear inside, Tabler's margin. Beside text, the size is the text's style's (see "Icons by type"): 16 beside small text and in chips, 20 in rows, fields and regular buttons, 24 in large buttons and errors, 32 beside a dialog's headline; above text, 32 in empty states and 48 for a page's one big symbol.
- **Colour** is a role. An icon's alpha becomes the SVG's opacity, so a disabled icon dims like its label.
- **An app's tray icon is the app's drawing**, not ours, at the bar's 16. Where it is drawn dark on the dark bar (a monochrome symbolic icon from a light theme), the bar draws it in the content colour instead, so no tray icon is dark on dark; a coloured one keeps its colours.
- **Optically centred.** A symbol's box is centred in its slot on a whole device pixel; the drawing's own optical centre is Tabler's grid, which ours follow.
- **Apps show as uniform tiles** in our UI: the app's icon on a tile of one size and radius, so a list of apps reads as one set, whatever each vendor drew. *Not enforced yet: lands in #93.*
- **An app's icon is measured, then fills the tile or sits inside it.** The `IconTile` measures each icon once when it loads and keeps the result for that icon. The drawing's box is the box of its pixels with alpha above `icon_tile.ink`, so the margin its theme leaves drops away. The icon is a plate when that box is square (`icon_tile.square`, 0.95) and its pixels with alpha above `icon_tile.opaque` cover at least `icon_tile.plate` (85%) of it; a rounded square covers about 95% and a disc 78.5%. A plate fills the tile and the tile's corners cut it, so the two make one edge; a shape fits `space.s4` inside it. Both are kept whole, never cropped or stretched, and snapped to whole device pixels. A fixed scale-up for every icon would be arbitrary; measuring fits each icon to what it draws ([IconTile](design/components/icon-tile.md)).
- **The logo** is two things, as `docs/BRAND.md` says: the neon sign photo wherever it shows large (boot splash, GRUB, Kōbō, the README), and the vector クバ mark at small sizes (icons, tray, fastfetch). The neon sign is never redrawn as a symbol, and the mark is never used large, with one exception: Kōbō's done screen draws it as lit neon tubes (`neon_mark`, 200), writing itself in beside the 完了 hanko (`hanko`, 120), its tubes in `primary` and `cold` with the logo's cores, `logo_core_warm` and `logo_core_cold`, along their middles (`crates/kubaos-kobo/src/done.rs`). The mark has one drawing: its strokes, their order and tones, and its tubes' and cores' widths are tokens (`[neon.mark]`), which the logo's SVGs (`branding/make.py`) and the done screen both draw from, and the boot splash's sign strikes with the same stutter (`neon.strike`).
- **The system icon theme** for GTK and Qt apps is Colloid, its orange variant, picked by Kuba from `test/shots/icon-themes`' sheet of the same 24 icons in Papirus, Adwaita, MoreWaita, Colloid, Fluent and Tela (#152). Its symbolic icons are thin rounded outlines, the closest to KubaOS Symbols, and its orange sits beside the amber palette; it covers the apps', Files' and the tray's icons itself. GTK and Qt take `Colloid-Orange-Dark`, as their colour scheme is dark; the light mode's switch takes `Colloid-Orange-Light` with it. *Not enforced yet: lands in #154.*

## Components

![Every component, every kind, size and state, dark](https://raw.githubusercontent.com/SuplenC/kubaos/refs/heads/chore/shots-specimen/components-dark-1x.png)

*The button and icon-button matrices first (kind × size × resting, hovered, pressed, focused, disabled), then fields, switches, checkboxes and radios, lists, a page's scroll, chips, cards, dialogs, toasts and progress, empty states and errors with a log. Light: [components-light-1x.png](https://raw.githubusercontent.com/SuplenC/kubaos/refs/heads/chore/shots-specimen/components-light-1x.png). The checks draw the page a part at a time, its head and then each section alone, and these pictures are those parts joined one under another. The same page drawn with `KubaOS.Components`: [1×](https://raw.githubusercontent.com/SuplenC/kubaos/refs/heads/chore/shots-specimen/qml/components-dark-1x.png) and [1.5×](https://raw.githubusercontent.com/SuplenC/kubaos/refs/heads/chore/shots-specimen/qml/components-dark-1.5x.png), dark.*

Two libraries implement one spec, with the same names:

- **`kubaos-ui`** (Rust, iced): the apps, Kōbō, Screens and the updater. `crates/kubaos-ui`.
- **`KubaOS.Components`** (QML): the shell and the Command menu. `qml/KubaOS/Components`, on Quickshell's import path (`home/curated.nix`), so `import KubaOS.Components as K`. Its values are the generated `Tokens` singleton, by their names in `design/tokens.toml` (`Tokens.size.control_md`, `Tokens.color.on_primary`); `Look` nests corners, blends colours and puts lengths on device pixels. The layout primitives (`Page`, `Stack`, `Row`, `Grid`, `Fill`, `Gap`…) lay out as iced's do, so a page built from them is the iced page's boxes; `qml/specimen/` is the components page drawn with it, held to the iced one by the parity check (see "Checks").

**The shared name** of each component is the PascalCase of its `kubaos-ui` constructor (`icon_button` is `IconButton`); `progress::bar` is `ProgressBar`. The QML type has that name, and the geometry check reports components by it. A front end uses only these; a raw toolkit widget (iced's `button`, Qt Quick Controls' `Button`) in an app is a lint failure.

### Levels and where they live

Everything a person sees is built from a few levels, each made only from the ones above it in this list:

| Level | What it is | Examples | Where it lives |
|---|---|---|---|
| **Tokens** | Every value: colour, length, type, duration, curve | `control_md`, `primary`, `short` | `design/tokens.toml` |
| **Atoms** | The smallest parts, which don't split further | `Text`, `Icon`, `Button`, `Switch`, `Field`, `Chip`, `Divider`, `Keycap`, `Spinner` | The library |
| **Molecules** | A few atoms doing one job together | `ListRow`, `Step`, `Tile`, `Slider`, `Select`, `Tabs`, `ButtonBar`, `Toast`, `EmptyState`, `ErrorBlock` | The library; an app-only one in its app |
| **Organisms** | A part of a screen, from molecules and atoms, doing one of the app's jobs | Wi-Fi's network list, a notification group, a page of settings | The app |
| **Templates** | A screen's layout, empty: its regions, how it reflows as its window resizes, and how it moves between its pages | a sidebar beside a page, a step rail beside a page (Kōbō), a panel | The library |
| **Apps and surfaces** | A template filled with organisms and real data | Kōbō, Screens; the control center | An app's own crate; a surface's shell module |

"The library" is both libraries below, with the same names. A part only the shell has (`LiveList`) may be in `KubaOS.Components` alone: its page says so, and it stays out of the variants table and the components page until `kubaos-ui` has it, since parity holds the two components pages to each other box for box. It shows in its states on the QML specimen's "Shell only" page instead (`qml/specimen/ShellOnly.qml`, a section per part in `qml/specimen/shell/`), which `qml-specimen` lays out beside the components page, a part at a time, in frames of its own: the parity check leaves it out, and the mockups' check holds the mockups to it; when `kubaos-ui` gets the part, its section moves onto the components page, on both sides. The page, its parts joined as the components page's are: [1×](https://raw.githubusercontent.com/SuplenC/kubaos/refs/heads/chore/shots-specimen/qml/shell-only-dark-1x.png) and [1.5×](https://raw.githubusercontent.com/SuplenC/kubaos/refs/heads/chore/shots-specimen/qml/shell-only-dark-1.5x.png), dark. A template is a whole screen, too big for the components page: the shell's are on "Shell only", `kubaos-ui`'s on `kubaos-specimen`'s `templates` page, and the mockups' check holds the mockups to both. A molecule may stay in its app only when it means something only there and is unlikely to be needed elsewhere; when a second surface needs it, it moves into the library. An app never builds a part of a lower level itself: `docs/agents/building-ui.md` is how a new UI gets the parts it needs, and in what order.

*Not enforced yet:* the library has the first of the templates, [ListDetail](design/components/list-detail.md), and the Command menu is built on it; every other screen still lays itself out (no issue yet).

**Which library:**

- **An app**, a window you work in for a while (Kōbō, Screens, the updater, Settings), is built with `kubaos-ui` in Rust and iced. It is a normal window: Hyprland tiles or floats it by its rules, it moves and resizes, and Super+Q closes it.
- **A shell surface**, something you glance at or call up and dismiss (the bar, the panels, the Command menu, notifications, the lock screen), is built with `KubaOS.Components` in QML.

### What the geometry check compares

Each component reports its shared name, its variant (the words below that apply, in this order, joined by spaces) and the measures it fixes. One that fixes its height or none fixes none where its words set it: an open select's list, an item with a description, a row with a tip. The corner column is its radius role. The `identical` rule holds every instance of one name and variant to the same fixed measures, at every scale, with its icons and label in the same place along them; the one exception is the `initials` and `count` variants, whose label is centred across whatever its width, so its middle, not its left edge, is held to within half a device pixel. A text with no words places nothing. A measure a component doesn't fix follows its content or its parent. `KubaOS.Components` reports the same names, words and measures. `kubaos-specimen`'s tests fail when this table and the code disagree.

<!-- variants:start -->
| Name | Variant words | Fixed | Corner |
|---|---|---|---|
| `Button` | kind `Filled`, `Tonal`, `Text`, `Danger`, `Success`, `Warning`; size `Sm`, `Md`, `Lg`; `leading-icon`, `trailing-icon` or `disclosure` | height | control |
| `ButtonBar` | `stacked` | none | none |
| `IconButton` | kind `Filled`, `Tonal`, `Text`, `Danger`, `Success`, `Warning`; size `Sm`, `Md`, `Lg` | both | full |
| `Hint` | none | height | row |
| `Chip` | kind `Neutral`, `Selected`, `Accent`, `Cold`, `Warning`, `Filled`; `icon` or `icon-only`; `removable` | height | control |
| `IconTile` | size `Sm`, `Md`, `Lg`; `initials` | both | control |
| `Badge` | `count` or `dot`; `accent`, or a dot's meaning `success`, `warning`, `sharing`, `microphone`, `recording` | height | full |
| `BadgedIcon` | `count` or `dot`; size `16`, `20`, `24` | height | none |
| `Figure` | its text's style, as `hero_number`, `headline`, `body_strong`, `label_number` or `mono` | height | none |
| `Skeleton` | `line`, `circle` or `block` | none | small, full, or the caller's |
| `ListRow` | `one-line` or `two-line`; `icon` or `tile`; `danger`, `subtitle-icon`, `title-alone` or `tight`; `loading`; `tip` | height or none | row, nested 8 in a content box |
| `ListLabel` | `after-rows` | height | none |
| `ListNote` | `failed` | height | none |
| `ListDisclosure` | `open` | height | row, nested 8 in a content box |
| `ListDropLine` | none | none | full |
| `Field` | size `Md`, `Sm`; `icon` | height | control |
| `Select` | `inline`; `icon`, `two-line`, `open`; size `Md`, `Sm` | height or none | control |
| `Scroll` | none | none, holds content | none |
| `HeaderFade` | none | none | none |
| `Popover` | none | none, holds content | control |
| `Tooltip` | `key` | none | control, its popover's |
| `Shortcuts` | none | width | control, its popover's |
| `Menu` | none | none | none |
| `MenuItem` | `icon`, `check`, `danger`, `submenu`, `two-line` | height or none | row, nested 4 in a popover |
| `MenuHeading` | none | none | none |
| `Prompt` | `menu` | width | control, its popover's; none in a menu |
| `Table` | none | none | none |
| `TableRow` | none | height | row |
| `Collapsible` | `open` | none, holds content | control, its header |
| `Spinner` | size `16`, `20`, `24`, `32`, `48` | both | none |
| `Switch` | none | both | full |
| `Slider` | size `regular`, `compact`; `stepped`, `knob` | height | full |
| `Checkbox` | none | height | small |
| `Radio` | none | height | full |
| `ProgressBar` | `danger` | height | full |
| `Keycap` | none | height | small |
| `Sentence` | none | none, holds content | none |
| `KeyPrompt` | none | height | control |
| `RollingNumber` | its figures' style, as `mono_large`, `label_number`, `body_strong`, `button_small` or `accent` | height | none |
| `Ring` | `pill` or `lead`; `running`, `paused` or `ended` | both | full |
| `Marquee` | its room, as `now_playing` | both, holds content | none |
| `Pill` | none | height | full |
| `Tabs` | none | height | control |
| `Tile` | `detail`; `alone` | height | control |
| `Calendar` | `year`; `unnumbered`; `week` `line`, its week told by a line | both, holds content | full, its days; control, its title and months |
| `Meter` | none | height | full |
| `Sparkline` | `inline` | height | none |
| `Sheet` | none | none, holds content | surface |
| `Backdrop` | `band`, `dim` or `glass` | none, holds content | none; surface, its `glass` |
| `Dialog` | tone `Normal`, `Danger` | width | content |
| `Scrim` | none | none | none; its window's over an app |
| `Banner` | tone `Info`, `Warning`, `Danger`, `Tip`; size `Regular`, `Small`, `Line` | none, holds content | content; `Line` none |
| `Step` | `todo`, `current`, `done` or `action`; `icon`; `two-line`; `mark`; `failed`; `running` | none | row in a well, nested 12 in a surface |
| `Stepper` | `2-steps`, `3-steps`, `4-steps` or `5-steps` | height | full, its beads |
| `Task` | `done` | none | content |
| `DescriptionList` | `actions` | none | none |
| `ErrorBlock` | `long` | none | content |
| `List` | `Flush` | none | content; none when flush |
| `ScrollingList` | none | none | content |
| `EmptyList` | none | none | content |
| `Toast` | none | none, holds content | control |
| `Log` | none | none | content |
| `ProgressPanel` | `running`, `succeeded` or `failed` | none | none |
| `Media` | none | none | the caller's: control in a picker, row in a card |
| `PictureChoice` | `name-over` or `name-under` | none, holds content | control |
| `Card` | none | none, holds content | content |
| `ChoiceCard` | size `Lg` | none, holds content | content |
| `OrderList` | none | none, holds content | small, a lifted row |
| `Raised` | `Step` and its number, `0` (the plain surface), `1`, `2`, `3` or `4` | both | the caller's |
| `Sunken` | `Soft`, `Input` or `Locked` | both | the caller's |
| `Glass` | none, or `Lifted` (carried) | none, holds content | the caller's |
| `Shadowed` | `Glass`, `Step` and its number, `1`, `2`, `3` or `4`, or `Lifted` | both | the caller's |
| `Page`, `Container`, `Section` | none | none, holds content | none |
| `EmptyState` | `action` | none | none |
| `Header`, `Divider`, `Labelled`, `Note`, `KeyHints` | none | none | none |
| `ListDetail` | `setup`, an app's window, or `menu`, the shell's panel | none, holds content | none; surface for `menu` |
<!-- variants:end -->

The set is **closed**. Every component takes the look (colours, mode, scale) and tokens, never a length, colour or duration of its own. A new kind, size or component changes its page here first (and the table above), then both libraries. **Composed blocks** (a settings row with a switch, a Wi-Fi row with its lock) are built from these, shadcn-style, in the app or the library, and add no new look.

Every interactive component has these states, shown in the specimen: **resting, hovered, pressed, focused, disabled**. Hover and press lay a state layer of the content colour over the fill (`opacity.hover` 0.08, `opacity.press` 0.14). The layer fades in and out over `micro`. Focus is the neon focus tube. Disabled dims the content to 0.38 and the container to 0.10 and takes no input.

### The components

Each component has a page of its own under `design/components/`: its constructors in both libraries, how it looks and how it behaves. A new component adds its page and its line here, and, once both libraries have it, its row in the table above.

**Layout**

- [Layout](design/components/layout.md): `Page`, `Container`, `Header`, `Section`, `Stack`, `Row`, `Grid`, `Split`, `Divider`, `Fill`, `Gap`, `Flow`
- [Scroll and HeaderFade](design/components/scroll.md)
- [Beside](design/components/beside.md)

**Buttons**

- [Button](design/components/button.md)
- [Button bar](design/components/button-bar.md)
- [IconButton and Hint](design/components/icon-button.md)
- [Tooltip](design/components/tooltip.md)

**Text and icons**

- [Text](design/components/text.md)
- [Icon](design/components/icon.md)
- [Figure](design/components/figure.md)

**Keys**

- [Keycap, Sentence, KeyHints and KeyPrompt](design/components/keycap.md)
- [Shortcuts](design/components/shortcuts.md)
- [RollingNumber](design/components/rolling-number.md)
- [Marquee](design/components/marquee.md)

**Inputs**

- [Field, Labelled and Note](design/components/field.md)
- [Switch](design/components/switch.md)
- [Checkbox](design/components/checkbox.md)
- [Radio](design/components/radio.md)
- [Slider](design/components/slider.md)
- [Tabs](design/components/tabs.md)
- [Tile](design/components/tile.md)
- [Calendar](design/components/calendar.md)
- [Select](design/components/select.md)
- [ColourPicker](design/components/colour-picker.md)

**Menus, tables and collapsibles**

- [Popover, Menu and MenuItem](design/components/menu.md)
- [Prompt](design/components/prompt.md)
- [Table and TableRow](design/components/table.md)
- [Collapsible](design/components/collapsible.md)

**Lists, chips and cards**

- [List, ScrollingList, ListRows, ListRow, LiveList and EmptyList](design/components/list.md)
- [OrderList](design/components/order-list.md)
- [Chip](design/components/chip.md)
- [IconTile](design/components/icon-tile.md)
- [Badge and BadgedIcon](design/components/badge.md)
- [Skeleton](design/components/skeleton.md)
- [Card and ChoiceCard](design/components/card.md)
- [NotificationCard and NotificationPopup](design/components/notification-card.md)
- [NotificationGroup](design/components/notification-group.md)
- [Media](design/components/media.md)
- [CameraPreview](design/components/camera-preview.md)
- [PictureChoice](design/components/picture-choice.md)
- [DepthPicture](design/components/depth-picture.md)
- [WeatherSky, HomeWeatherCard, WeatherBanner, CityCard and CityRow](design/components/weather-sky.md)
- [DayStrip](design/components/day-strip.md)

**Feedback**

- [Dialog and Scrim](design/components/dialog.md)
- [Toast](design/components/toast.md)
- [ProgressBar](design/components/progress-bar.md)
- [ProgressPanel](design/components/progress-panel.md)
- [Spinner](design/components/spinner.md)
- [Ring](design/components/ring.md)
- [EmptyState](design/components/empty-state.md)
- [ErrorBlock](design/components/error-block.md)
- [Log](design/components/log.md)
- [Meter](design/components/meter.md)
- [Sparkline](design/components/sparkline.md)
- [Banner](design/components/banner.md)
- [Step](design/components/step.md)
- [Stepper](design/components/stepper.md)
- [Task](design/components/task.md)
- [DescriptionList](design/components/description-list.md)
- [FocusRing](design/components/focus-ring.md)
- [Raised, Sunken, Glass and Shadowed](design/components/elevation.md)

**Templates**

- [PanelPage](design/components/panel-page.md)
- [Backdrop](design/components/backdrop.md)
- [Lock](design/components/lock.md)
- [StepRailPage](design/components/step-rail-page.md)
- [ListDetail](design/components/list-detail.md)
- [SidebarPage and SidebarRow](design/components/sidebar-page.md)
- [CanvasPage, Canvas and CanvasObject](design/components/canvas-page.md)

**Panels and the bar**

- [Sheet](design/components/sheet.md)
- [PopupStack](design/components/popup-stack.md)
- [Wallpaper picker](design/components/wallpaper-picker.md)
- [Overview](design/components/overview.md)
- [Power menu](design/components/power-menu.md)
- [Audio panel](design/components/audio-panel.md)
- [Pill](design/components/pill.md)
- [ClockPill](design/components/clock-pill.md)
- [Bar](design/components/bar.md)

### Rules every component keeps

A search over a list in the shell is a `KotodamaSearch` over a Kotodama app's Items, never a hand-rolled filter: see the QML rules in `docs/agents/code-quality.md`. A field that parses what is typed (a time, a password) isn't a search.

**A list in a well, a group in a card, the panel's own controls bare.** One rule for what a section's content sits in, so a panel doesn't put one list in a box and the next on the panel:

- **A list of like items** (networks, devices, outputs, layouts, notifications) sits in a well, `List`: 8 inside (12 where its rows scroll), rows 4 apart, each row's corners the well's nested 8 in. It is a list because you move through it with ↑ ↓.
- **A group of controls that belong together but aren't a list** (Capture's buttons beside what they do, a proxy's details) sits in a `Card`: 16 inside.
- **The panel's own controls** (its header, the quick toggles, the sliders) sit on the panel, with nothing around them: wrapping them would put a box round the whole panel.
- A card or a well is never inside another; the container padding is the only padding around them.
- **A form takes its list's place.** Connecting to an item of a list (a Wi-Fi network's password, a Bluetooth pairing) turns the list's well into the form, the two cross-fading over `short` (`standard`), so nothing floats over the list. The form is centred in the well: the item's lg icon tile, its name in `headline` 12 under it, a `small` line under that (Secured · WPA2, what to do on the device), then 16 under it what it asks for (a `Field`, or a pairing code in `headline`), a `small` status line under that (Connecting…, or the error, which keeps the form open), and the buttons 16 under it: Cancel (`Text`) on the left, the action (`Filled`) on the right. Enter does the action and Esc cancels, with no key hints; Tab goes field, Cancel, action. Success goes back to the list. Wi-Fi and Bluetooth share it (`modules/controlcenter/ConnectForm.qml`).
- **What scrolls in a well or a card is cut by its own shape**, not by a rectangle inside its padding: the rows scroll right up to the well's rounded edge, and the padding is the scroll's padding, the room above the first row and below the last. In the shell the well clips to its rounded shape (`ScrollingList`). iced 0.14 clips only to rectangles, so `kubaos-ui`'s scrolling list cuts at the well's own rectangle, with the padding inside the scroll; at its rounded corners a row passing the curve, and the thumb at either end of its rail, show past it until iced clips to shapes. In both, the well's hairline and focus tube are drawn over the rows, so a row scrolled to the edge never covers them. A grid of pictures scrolls a whole row at a time, so no picture is ever cut.

Rules the feedback components carry:

- **Destructive actions confirm.** Erasing, deleting or overwriting asks first in a `Dialog` with tone `Danger` and a `Danger` button naming the action ("Erase and install"), with Cancel as its lead antagonist. Where the destruction is the screen's whole point and the screen already says exactly what goes (Kōbō's Last chance), a held `Danger` button confirms instead: no dialog asks the same question twice. The sentence naming what goes is exact and calm (`docs/BRAND.md`, rule 4).
- **Errors carry a hint and a log.** An `ErrorBlock` says what broke and the next action; the `Log` behind it holds the detail, with a way to save it. An error with no next action isn't finished.
- **One `Filled` button per screen**, so the next step is never in doubt.

## Behaviour

### The keyboard

Everything works from the keyboard, in every app, the same way. Shortcuts are on screen where they're needed, as `KeyHints`: each key a `Keycap`, what it does beside it (the specimen's bar shows them). The mouse works, but you never need it.

| Key | Does |
|---|---|
| Tab, Shift+Tab | Focus to the next or previous control, in reading order. |
| ↑ ↓ | Move in a list, a menu or a column of choices. In a text field with a list under it (the Command menu, a search), they move in the list. |
| ← → | Move between choices side by side, cards in a row, cells in a grid; in a text field, the caret (Ctrl or Alt by word, Shift selecting). |
| Ctrl+N, Ctrl+P / Ctrl+J, Ctrl+K | Down and up in a list, also from inside a text field. |
| h j k l | Left, down, up, right in a list or grid that has no text field taking the keys. |
| Home, End | First and last item of a list; start and end of a field's text. |
| Page Up, Page Down | A page of a list at a time. |
| Enter | Press the focused button or open the focused row; elsewhere, go on: the screen's `Filled` action. Fires once per press, never on key repeat. |
| Space | Toggle the focused switch, checkbox or radio; press the focused button. In a text field, a space. |
| Esc | Go back one step: close the popup, the dialog (as its lead antagonist), the panel, the menu. Never destroys anything. |

A new surface implements the whole map, not the keys it happens to need. Today neither front end has all of it:

- **Kōbō** (`translate` in `crates/kubaos-kobo/src/app.rs`): Tab and Shift+Tab, the arrows, Ctrl+N, Ctrl+P, Ctrl+J and Ctrl+K (in its search fields too), h j k l where no field takes the letters (on the Language and Time zone screens, typing goes to the search), Home and End, Page Up and Page Down, Enter once per press, Space, Esc.
- **The shell's lists** (`KubaOS.Components`' `ListRows`): ↑ ↓, Ctrl+N, Ctrl+P, Ctrl+J, Ctrl+K, j and k, Home and End, Page Up and Page Down, Enter once per press; in a list laid out across, ← → and h and l. Plain letters and Home and End stay the field's where a text field forwards its keys to the list. `KubaOS.Components` presses a focused control with Enter or Space, once per press.

### States

- **A control's states: rest, hovered, pressed, lit and disabled. Hover and focus are two states, and the neon is focus's alone.**
  - **Rest:** at night, unlit. The control's tone is its deep unlit look: an unlit fill, or a dimmed label.
  - **Hovered:** the pointer over it, quiet enough to see all day: the control's own surface a step lighter, with no line and no glow, and its label at rest. A control with a fill of its own goes `opacity.hover` / `opacity.press` of the way to its pressed fill: a surface toward the next step of the container ladder, Tonal toward `secondary_container_pressed`, Filled, Danger, Success and Warning toward their own `_pressed` fill. A control with no surface at rest (a Text button, a row, a menu item, a list item, a tab) takes the state layer as a faint shape at its own radius: `on_surface` at `opacity.hover`. The bar's items lie flat on its glass and take no fill: one that opens a card or a menu answers the pointer with the bar's edge light (`docs/design/components/bar.md`), and a capsule inside the bar (a recording, the screen shared) takes the state layer over its fill. By night each step is lighter, by day darker, as pressed fills always go. *Not built yet: the shell's bar pills sit on `surface_container` and climb the ladder themselves, `surface_container_high` hovered and `surface_container_highest` pressed, and a workspace cell under the pointer takes that same neutral circle; the mockups draw the flat items.*
  - **Lit:** focused from the keyboard. A pointer over a control never lights it. It has two looks, and the scene picks one, never the user:
    - **Lit, signs on:** at night at rest. The line inside the edge burns (the tone's core on a fill, the tube elsewhere) with the glow outside it, and the label brightens.
    - **Lit, signs off:** the same control still lit with the neon unpowered: by day always, and at night whenever the signs are off, through the theme change and dark ⇄ light. The line stays inside the edge as unlit glass (a `_glass` role: the tone unlit), with no glow, and the label is at its rest colour, holding 4.5:1. Daylight lit is this look in daylight colours: each `_glass` role is by day the daylight lit line.

    A lit control is lit with the signs on or off, never gone.
  - **Pressed:** one step further than hovered, as quiet: the pressed fill (`_pressed`, or the next ladder step), or the state layer at `opacity.press`, with no line and no glow. A key pressed on a focused control keeps the neon and swells its glow to `focus.pressed_glow` (1.25 times the lit one), and a tube with nothing filled under it runs white-hot.
  - **Hovered and focused at once:** the neon, with the hovered fill under it.
  - **Disabled:** grey, with no tone, no line and no glow: content at `opacity.disabled_content` of `on_surface`, a fill at `opacity.disabled_container`.

  Each lit and filled state is its own colours, computed from the live tone; the state layer is only the quiet fill of a control with no surface of its own, or over a fill that is a picture, a tint or a colour to pick. A component's mockup page shows Rest, Hovered, Pressed, Focused and Disabled for every variant and size, by night and by day, with a "Focused · signs off" column after Focused at night (by day Focused is that look). Things that light without being a control keep their light: the neon sign on the Boot and Lock pages, the clock's digits, a decorative glow. *Not built yet: the libraries draw the neon on hover as well as focus; the mockups draw the rule.*
- **Six kinds of button, an emphasis ladder and three meanings.**
  - **Filled:** the one main action, the most emphasis: an unlit fill with lit letters.
  - **Tonal:** medium emphasis, the accent's quieter sibling (matugen's secondary), on `secondary_container`.
  - **Text:** minor actions: a label in the tone, no fill.
  - **Danger, Success, Warning:** carry a meaning, not an emphasis, and burn.

  A Text button may wear the error's colour instead of the accent (`colour: "error"`), the same weight and states in `error_rest` and `error_lit`, lighting in `error`: a button bar's antagonist that destroys something.
- **A button bar has two roles** ([Button bar](design/components/button-bar.md)). The **protagonists** go forward (Save, Save as, Copy and close) and sit at the end, their lead last: `Filled` (`Danger` on a `Danger` surface), the one Enter presses, the others `Tonal`. The **antagonists** back out or throw away (Cancel, Close, Delete) and sit at the start, their lead first: `Text`, the one Esc presses, one that destroys something in the error's colour, never the lead. A bar holds protagonists alone, never antagonists alone. Stacked, the lead protagonist is on top and the lead antagonist at the bottom.
- **Filled at night: the fill stays unlit and the letters light.** At rest the fill is `primary_fill`, the tone at 60% of its OKLCH lightness and 1.2 times its chroma, gamut fitted, so it reads as a dark, rich unlit tube rather than a greyed one; on hues already at the gamut's edge there (cyan, green, yellow) that is the most saturated fill the lightness allows. Its label, `on_primary_fill`, is near white tinted 18% with the tone. Lit, the fill doesn't change: the core (`primary_fill_line`, the tone 50% of the way to white) is the line inside the edge, `stroke.thin` wide, with the glow outside, and the label goes brighter, `on_primary_fill_lit`, tinted 8%, with a tiny glow, the tone at `focus.label_glow` (0.3) over `focus.label_near` (2). Hovered, the fill lifts part way toward `primary_fill_pressed`, and pressed it lifts by 0.035 OKLCH lightness (`primary_fill_pressed`); the label doesn't change. Lit with the signs off, the line is glass the fill's hue, the unlit fill lifted 0.12 in lightness so it shows on it (`primary_fill_glass`), and the label is `on_primary_fill`.
- **Tonal and Text at night.** Tonal's label rests dimmed (`on_secondary_container_rest`, its lightness cut by a fifth, fitted on its container at rest and pressed, since a pointer's press leaves it at rest) and lights to `on_secondary_container`; lit adds the tube, `primary` at `focus.tube`, and the glow; hovered lifts the container part way and pressed by 0.035 (`secondary_container_pressed`). Text's label rests as the tone unlit (`primary_rest`, the accent's `_unlit` lifted only as far as it holds on every surface) and burns lit as the core (`primary_lit`), with a faint near glow round its letters and icon (`focus.content_glow`, 0.4, over `focus.content_near`, 3), and the tube inside its edge; a key's press runs the tube white-hot, to the core. Hovered and pressed by the pointer, it takes the state layer, a faint shape at its radius. Lit with the signs off, each draws its tube as glass, the accent unlit (`primary_glass`), with its label at rest.
- **The burning kinds are always lit.** Danger, Success and Warning rest on the bright neon of their fixed tone (`burn_error`, `burn_success`, `burn_warning`) with a dark label, `on_burn_error` and the rest: the tone at a quarter of its OKLCH lightness, made darker still where it must be to hold. Lit, the fill moves 50% of the way toward the core (the tone 25% toward white, `burn_error_lit`), with the core inside the edge (`burn_error_line`) and the glow outside; pressed takes the lit fill 8% further toward white (`burn_error_pressed`), and hovered goes part way there from the rest fill. The label doesn't change. Lit with the signs off, the lit fill stays, since a fill isn't a light, and the line is glass on it, the tone unlit (`burn_error_glass`). **Why:** with Filled unlit at rest, a burning kind can't be taken for any wallpaper's accent, even one of the same hue (a yellow wallpaper beside Warning), and the accent guard keeps an accent from landing next to them (#323).
- **By day the signs are off, so nothing glows,** and lit is always its signs-off look.
  - **Filled** rests at its full colour lifted to OKLCH lightness 0.80, at the same hue with as much of its chroma as fits, its label the tone's dark (`on_primary_fill`), holding 4.5:1. Lit adds a dark line inside the edge, the fill at 62% of its lightness; pressed goes 0.04 darker. Lightness 0.56 to 0.64 is a dead zone where neither a white nor a dark label reads, so the fill sits above it.
  - **Tonal** is its container; lit adds the tone's 1.5 px line. Hovered goes part way darker, pressed 0.04 darker.
  - **Text** is a tone label; lit adds the tone's line, and hovered and pressed lay the state layer under it, `on_surface` at `opacity.hover` and `opacity.press`.
  - **Danger, Success, Warning burn by day too**, on their deeper daylight tones: lit is 0.035 darker with a dark line inside the edge (the tone at 60% of its lightness), pressed 0.06 darker, and the label is fitted to 4.5:1 (on Danger's red that is a near-white label, since no dark one holds there).
- **Every colour is a formula over the live tone** (`[color.derived]`, "Colour"): the unlit fill, the lit and pressed fills, the labels and the lines, each computed from the wallpaper's tone or the fixed one, with gamut fitting that lowers chroma at a fixed hue and lightness, so a hue never shifts.
- **Every label holds 4.5:1 on every fill it sits on, on every wallpaper.** A label's recipe fits its lightness on each fill it sits on, at rest, lit and pressed, moving it only as far as it takes, so it holds by construction; `[contrast]` lists each pair, and the contrast check holds them in both fallback palettes and in the mockups' sample themes. With the default wallpaper, Filled reads 5.6 at rest, 5.9 lit and 5.1 pressed at night, and the burning labels 5.6, 8.5 and 11.1.
- **One line, inside the control's edge, on every component.** The line is drawn inside the control's box, at the control's own corner, so nothing on a lit control reaches past its box but the glow, and its shape never seems to grow. On a control without a fill, the line is the tube: `focus.tube` (1.5) wide, whole device pixels rounded half up, in the tone, over the control's own outline, so a field, a checkbox, a radio, a select or a card has one line, recoloured, and nothing dark sits between the tube and its glow. A filled control (Filled, Danger, Success, Warning, a tile that is on) draws its line inside the fill's edge, the thin stroke wide (`stroke.thin`, whole device pixels): the core at night, a dark line by day.
- **The glow is outside only**, and only at night: a near glow fading out over `focus.near` (8) from `focus.near_opacity` (0.45), and a far, faint one over `focus.far` (20) from `focus.far_opacity` (0.14), in the tone. It is drawn as bands that all start at the control's edge, each a device pixel wider than the last, laid over one another so that together they give the glow's opacity at the middle of every device pixel out: it lands on device pixels at every scale, no two edges meet along a curve (so the corners show no seams), and it is the same in both toolkits.
- **The neon takes the control's tone.** The line and its glow are the colour of the control they light; a control with no tone of its own takes the accent, and a burning kind its fixed tone. So focus never hides what a control is for or what is wrong with it.

  | Tone | Tube and glow | Core | Unlit | Lights |
  |---|---|---|---|---|
  | Accent | `primary` | `primary_core` | `primary_unlit` | Every control without a tone: `Filled`, `Tonal` and `Text` buttons and icon buttons, fields, selects, switches, checkboxes, radios, sliders, chips, lists, tiles. |
  | Cold | `cold` | `cold_core` | `cold_unlit` | A `ChoiceCard` and a picked `PictureChoice`, where the accent already means picked; a `Cold` chip. |
  | Error | `error` | `error_core` | `error_unlit` | An `Invalid` field. |
  | Burning | `burn_error`, `burn_success`, `burn_warning` | `burn_error_line` and the rest | none: they burn | A `Danger`, `Success` or `Warning` button. |
  | Success | `success` | `success_core` | `success_unlit` | A control in the success tone. |
  | Warning | `warning` | `warning_core` | `warning_unlit` | A control in the warning tone. |
  | Sharing | `sharing` | `sharing_core` | `sharing_unlit` | A control marking what is shared off the machine. |
- **Fixed signals are always lit,** so they stand out against the unlit accent controls. A status message's tone is a rail of neon down its start side, inside the box from the top padding to the bottom one with round ends, the tabs' and the collapsible's rail: the core with the tone's glow at night, the tone by day: a `Banner`'s and an `ErrorBlock`'s.
- **The contrast check holds the tube** against every surface it is drawn on: the page, a well, a panel, a card or a dialog, a field's fill, a picked card's, in the accent, the cold accent and the error colour (`[contrast]`).
- **Focus is a state of the control**, as CSS's `focus:` is: drawn as part of the control, it follows the control's rules. The glow is always its full size, never shrunk to fit; whatever clips the control clips the glow, at rest or while scrolling, so a focused field scrolled half out of view shows its glow trimmed where the scroll cuts it. It sits in the control's place in the draw order: what is drawn after the control (the next tile in a grid) covers its glow, and what is drawn before shows under it.
- **The glow is cut only at an edge you can see**: a well's or a card's outline, a menu's or a log's edge, the panel's or the window's own edge. A scroll with no visible edge of its own (a page's, a panel's) reaches out past its box, so it never cuts a resting control's glow (see `Scroll`); a panel's room that holds its content without scrolling (the control center's tab) doesn't clip at all, so the panel's edge cuts the glow; one that scrolls on a short screen (the Keyboard tab) scrolls in a `Scroll`.
- **Lighting up is a fade, never the stutter** ("Motion"): a control lights up over `short` and goes back to rest over `short`, its hovered fill fades in and out over `short`, and it presses over `micro`. The stutter is a setting for the power changes: `neonFlicker` in the user layer's `desktop/quickshell/settings.json`, and the Command menu's "Neon flicker: on/off" Item, which writes it; each toolkit reads it from its motion settings, `kubaos_ui::motion::Motion` in the `Look` and the `Motion` singleton of `KubaOS.Components`, which the shell sets from its settings; Kōbō runs before the user layer exists and keeps the default.
- **A theme change flickers every lit control down to its signs-off look and strikes it back on its clock** (see "Motion", "The theme change"): its line turns to glass and stays, and a control lit mid-way waits for the strike.
- **Cost.** Only a lit control draws its line and glow, and nothing redraws once the fade is done.
- **The active window is in the focus family.** Its tube, `primary` alone, lies on its glass's edge in the ring's place, and its glow is the window's shadow in `primary`: the near glow alone (`focus.near`, `focus.near_opacity`), tighter than a control's, with one reach and falloff for every window's shadow. Inactive windows keep the glass's ring and shadow, with no border of their own. *Not built yet: Hyprland draws the tube as the window's border, `border_size` wide, and inactive windows keep a neutral border (`surface_container_highest` at `opacity.window_border`) and shadow (`shadow` at `opacity.window_shadow`); the mockups draw the glass's edge.* Focus moving to another window lights its border and glow with a fade, as on a control, since the window is already open; the window's content never dims. A window appearing strikes its tube on for the first time, and a window closing goes off for good, both through `neon.strike`. *Not built yet: Hyprland strikes neither, and fades a new window's border in as on a focus move.* The fade is Hyprland's border and shadow fades, `short`, on `standard`, in `config/hypr/looks.lua`; the colours are `config/hypr/focus.lua`'s.
- **Focus never moves layout.** The tube and its glow take no space; a focused control is the same box as a resting one. The geometry check compares them.
- **One place at a time.** The app owns where focus is and passes it to components as a flag; a list shows its focused row by its own selection, and the tube lights the list's well.
- **The disk passphrase prompt** is the one exception: Plymouth can't draw a glow, so it shows the Field from pictures cut from the Boot mockup (`design/mockups/scripts/boot-pictures.ts`), its neon included.
- **Focus starts on the first thing to do**: the field to type in, or the `Filled` button. Opening a dialog moves focus into it, onto its lead protagonist unless it names another (a `Danger` dialog, or one that makes Cancel the default, starts on Cancel, a prompt in its field); Tab goes round its field and buttons and never leaves it; closing it puts focus back where it was, and Esc closes it as its lead antagonist does. The app owns focus, so it does this: Kōbō's power menu names Cancel, so Enter twice in a row never takes the machine down.
- Focus moves over `short` with `standard`: one control fades back to rest as the next lights up.

### Scaling

- **Sizes are logical pixels.** A display's scale multiplies them; the supported scales are 1, 1.25, 1.5 and 2.
- **Multiples of 4 are whole device pixels at all four**, which is why the grid is 4. Hairlines are one device pixel and thin strokes are rounded to device pixels at each scale, never scaled into fractions. Icons' strokes follow the table in "Iconography".
- **Every page is checked at every scale**, light and dark (see "Checks"). Pixel perfect at 1× and blurred at 1.25× is a failure.
- **Each monitor has its own scale.** A window takes the scale of the output it is on and redraws when it moves to another; the shell's panels are per output. Nothing assumes one scale for the session.
- **Nothing resizes your windows.** Panels, popups, the OSD and notifications float over windows and never push them. The bar reserves a fixed space, its band or its strips and `size.gap` under them; nothing else does.

### Notify or show inline

- **Inline** when the user is looking at the thing: the result of their action shows where they acted. A wrong password is a `Note` under the field; a failed install step is an `ErrorBlock` on the screen; a list with nothing in it is an `EmptyState`.
- **A toast** for a short confirmation of something just done that left no other trace on screen ("Copied. Evidence secured."). It goes by itself and never carries an action the user must take.
- **A notification** only when the user is elsewhere, or the news outlives the view that started it: a download finished, an update is ready, the battery is low. It is worth an interruption, or it isn't sent.
- **Never both** for one event. The same fact twice is noise.

### Pictures that follow sound

- **A picture drawn from music follows the song, never a timer of its own**: the media player's visualisers read an analysis of the song at the audio clock's time, every level against the song's own range, so every song fills them alike. How they are calculated, from the samples to the pixels, and the cases every build is held to, are in `docs/design/visualiser.md`.
- **A visualiser answers the music as hard as it is drawn to**, flashes included: who would rather not see light flash turns it off. With reduce motion on, Water stays as calm water travelling slowly, and the others give way to the song's cover.

## Settings

- **Every setting is a Command menu Item**, and is written to the User layer, so it can be found, changed and kept like any other. A feature ships with its Items (`CLAUDE.md`).
- **Settings holds the system's settings, never an app's own.** What changes how the system behaves is in the Settings app; what changes how one app behaves stays in that app, in its own settings, so no kind of setting is ever half in one place and half in the other. The test for a row: does it change how the system behaves, or how one app behaves? A row about an app belongs in Settings only when what it sets is the system's behaviour toward that app: notifications are the system's, so each app's notification rules are in Settings › Notifications, as starting on login, default apps, where the system's proxy reaches and what an app may do are.
- **A setting's row** is a two-line `ListRow` ending in its control, `size.row_two_line` tall at least: its line wraps under its name where one line would cut it, and the row grows to hold it. A control that needs more than a switch (a choice, a slider, a select, a field) is `size.menu` (240) wide at the row's end, so a page's controls line up. Its reset, a held Text sm `IconButton`, sits right beside its control while the value differs from its default, its room kept when it is gone so the control never moves. A well of rows lays them out by its own width, all at once: from `size.settings_row_one_line` (548) every row is on one line, the words beside the control; under it every row with a wide control stacks, its name and its reset on the first line, its line `space.s4` under it and its control `space.s8` under that, still at the row's end, or across the row in a well `size.settings_row_full` (360) wide or narrower. A row with a switch, a fact or a chevron never stacks, and no control ever shrinks. The rows are `space.s4` apart in a well on one line and `space.s8` apart in a stacked one. Its mockup page is Apps, Settings: Row.
- **A Settings app**, on `kubaos-ui`, groups them: Appearance, Displays, Keyboard, Phone, Updates and the rest. *Not enforced yet:* there is no Settings app (#269).

## Terminals, boot and the rest

What can't use the libraries still follows the tokens as far as it can go:

- **The terminals** (Ghostty, foot, tmux, Neovim, btop, lazygit, bat, fuzzel, oh-my-posh, fastfetch) follow `[terminal]` in the tokens. `kubaos-tokens` writes Ghostty's and foot's settings (`config/ghostty/tokens`, `config/foot/tokens.ini`) and the matugen templates of their palette and of the roles the TUIs read, so every terminal draws the same thing:
  - **Type:** `mono_large`, Geist Mono 14 on a 20 line (10.5 pt, since terminals size in points). Ghostty stretches Geist Mono's own line (1.3 times its size) to the 20, foot sets it outright, so a cell is whole device pixels tall at every scale. Glyphs Geist Mono lacks (the prompt's and the file managers' icons, the pills' round caps) come from Geist Mono's Nerd Font, on the same metrics; a font of KubaOS Symbols would draw Tabler's stroke at a fractional width at a terminal's sizes, the blur "Iconography" avoids.
  - **Space:** 12 at the sides and 8 above and below the cells.
  - **Colour:** the window is `glass` over the blurred wallpaper. The cursor is the accent, a selection a selected row's tinted bar (`secondary_container`), links `cold`, the background and text `surface` and `on_surface`. ANSI 0, 7 and 15 are roles; 1 to 6 are six hues (Tokyo Night's, harmonized toward the wallpaper by matugen); 9 to 14 stand 6 lightness points further from the surface; ANSI 8, dim text (comments, suggestions), is 7 moved 16 points toward it, as far as keeps 4.5:1, since `outline` is never text. tmux and Neovim read every role by name (`#{@color_primary}`, `c.primary`), and every role of our own, with no matugen source (the fixed roles, the tubes' cores), is written out for the mode.
  - **Light and dark:** the mode `dot-theme` runs matugen in (dark by default; `DOT_THEME_MODE=light`, until the Settings panel's switch). Ghostty, tmux, Neovim and oh-my-posh read their file again when it changes; foot holds both palettes and is signalled the one to show.
  - **fuzzel**, the fallback launcher, is a panel of the shell's: body text in rows a small control tall (32), the narrowest container's padding (16), a surface's corners, `surface` at `opacity.frame`. fuzzel gives the prompt the rows' height and centres the text in it, so its `vertical-pad` is the padding less a row's room round its line (10): the prompt's and the last row's text sit 16 in, once, as at the sides.
- **Plymouth and GRUB** are always dark: the dark palette, on `surface_container_lowest`. They run before anything could read the tokens, so `kubaos-tokens` writes the values they need into their own files (the token block of `kubaos.script`, `kubaos.plymouth`, GRUB's `theme.txt` from `theme.txt.in`), and their pictures are cut from the Boot mockup, which draws with the same tokens (`design/mockups/scripts/boot-pictures.ts`), the sign's from `branding/neon.py`. They draw in device pixels, at 1, or 2 on a screen `boot.plymouth_2x_from` (1600) px tall: Plymouth picks per screen as it draws, GRUB, which can't tell a screen's size, by the screen it is installed on (`install_grub_theme`). A boot scale is one of `rules.scales`, so every length is whole device pixels.
  - **The splash** is the neon sign (`docs/BRAND.md`, "Boot"), striking with the done screen's stutter. It ticks at 60 fps; a sprite redraws only when it changes, and the hum steps ten times a second, so a lit sign costs nothing in between.
  - **The disk passphrase prompt** is a `Field` the `password` width with the lock icon, the placeholder, bullets, the caret and the focus ring, and a `Note` under it with the `Enter` and `Caps Lock` keys as keycaps. Busy, it loses the ring and takes the hourglass; wrong, it takes the error colour and the lock screen's shake. It fades in over `short` and out over `medium`. The sign's glow is its clear space, so the field sits right under the sign, and its room is kept while it is hidden, so it never moves the sign. Every word of it is a picture in its type style: the initramfs has one regular and one monospace font and no UTF-8.
  - **The GRUB menu** is the screen's one list, so the screen is its well: the entries are `ListRow`s, `row` tall and `space.s4` apart in `body_strong`, the picked one in `secondary_container`, under the sign; the keys under it are keycaps (`KeyHints`). GRUB can't size a box to its rows, so a well round them would hold air. The editor and the shell are GRUB's own text screens: the whole screen in Geist Mono over the unlit sign, with no box, no menu and no key hints.
- **The cursor** is recoloured from the palette (`kubaos-cursor`). Its size is a multiple of the grid (`kubaos cursor size` refuses others), and its XCursor theme holds it at every one of `rules.scales`, so an XWayland or GTK 3 app on any output gets a pointer drawn at its size, whole device pixels, never the nearest one.
- **GTK and Qt apps** get the colour roles, Geist and Geist Mono, and an icon theme close to KubaOS Symbols: Colloid's orange variant (see "Iconography").

## Writing

The words are `docs/BRAND.md`'s: read its "Voice" before writing anything a person reads. What it means for UI copy:

- **Sentence case** everywhere: titles, buttons, labels, menu Items. "Save log", never "Save Log".
- **Sizes are lowercase abbreviations** in anything a person reads: sm, md, lg (and xs, xl), never "Sm" or "Lg", in labels, headings, descriptions and docs alike, even at the start of a label or a sentence ("md's padding"). An identifier keeps its language's case: `ButtonSize::Lg` in Rust, `size: "Lg"` in QML, and the probes' variant words (`Filled Md`) in the variants table below.
- **A label stays a label.** Field names, settings' titles and buttons that only say what they do are plain; the attitude goes in messages and subtitles (BRAND.md rule 2).
- **Name things with `GLOSSARY.md`'s terms**: a Suite, the User layer, Kōbō, never a synonym.
- **An error says the cause and the next action**: "Fuck. The disk is in use, so nothing got written. Free it and try again." The `ErrorBlock`'s message is the cause, its hint the next action.
- **The expensive sentences stay plain**: the one naming the disk about to be erased, the passphrase prompts (BRAND.md rule 4).
- **Buttons speak as the user, messages as the OS** (BRAND.md rule 6). A button names its action: "Erase and install", not "OK".

## Checks

Five checks keep every front end on this file: the lint, the contrast check, the geometry check, parity and the mockups' check. The first three run in `cargo test --workspace` (`just test`), in `nix flake check` (`crates/checks.nix`) and in `just design-check`, parity in `just design-check` and `nix flake check`; a PR that fails any of those four isn't done. The mockups' check is `just mockups-check`: the site's pages are drawn ahead of the libraries, so not every page passes it yet, and `just design-check` holds every change to it on the pages listed in `design/mockups/checked-pages` ("The mockups", below); CI runs it on a pull request that changes its inputs (`docs/TESTING.md`, "CI").

### The contrast check

Every pair in `[contrast]` (see "Colour"), in both fallback palettes, holds its WCAG 2.1 AA minimum: `kubaos-tokens` refuses the tokens otherwise, so nothing generates from them and every test that reads them fails. `kubaos-design contrast` lists each pair with its ratio, the opacity it is drawn at and where it is drawn; `just design-check` runs it.

```text
$ cargo run -p kubaos-design -- contrast
dark  on_secondary_container at subdued_text on secondary_container: 5.63:1, needs 4.5:1 (A selected row's subtitle)
light on_secondary_container at subdued_text on secondary_container: 5.04:1, needs 4.5:1 (A selected row's subtitle)
…
kubaos-design contrast: 36 pair(s) in 2 modes: ok
```

A pair under its minimum fails with the ratio it has: `contrast on_secondary_container at subdued on secondary_container is 4.00:1 in light, under its 4.5:1` was the selected row's subtitle at the 0.75 it shared with the thumbnails, before it had `subdued_text`.

Words on a picture that changes under them are in no pair: they hold by treatment, not by a ratio to one colour. The weather cards' `on_picture` over a live sky by its two shadows (`opacity.picture_text_edge`, `picture_text_drop`), the lock's kicker over the wallpaper by its halo.

The list must also be complete. `kubaos-design contrast` reads every file the lint reads and finds each role named as a colour (`Tokens.color.<role>` in QML, `c.<role>` or `colors.<role>` in Rust); a role in no pair, as foreground or background, and not in `[contrast] decorative`, fails with where it is drawn:

```text
config/quickshell/modules/lock/LockSurface.qml:28: draws `surface_container_lowest`, which no pair in [contrast] covers; add its pair, or list it as decorative
```

It knows which roles are drawn, not which is drawn on which: a role already in one pair can be drawn on a background no pair names, which review still catches. Matugen's colours from a wallpaper aren't checked yet; the fallback palettes are matugen's for the default wallpaper, so a pairing that fails there fails on the desktop too.

### The lint

`kubaos-design lint` reads every `.qml` file and the sources of every Rust crate that depends on iced. It skips their tests and the files `kubaos-tokens` generates: those are where the values belong. Each rule fails on a value written out where a token belongs:

| Rule | Fails on |
|---|---|
| `colour` | A hex colour string; `Qt.rgba`, `Qt.hsla` and friends; a named colour (`"white"`) bound to a colour; iced's `Color::from_rgb*` with numbers, `Color::WHITE`, `color!`, a `Color { r, g, b, a }` literal. `"transparent"` and a colour converted from a token pass. |
| `space` | A number in a gap, padding, margin or inset: QML's `spacing`, `*Margin`, `padding`; iced's `.padding(`, `.spacing(`, `Padding`. |
| `size` | A number in a width, height, position, stroke or icon size: QML's `width`, `implicitHeight`, `Layout.preferred*`, `border.width`; iced's `.width(`, `Length::Fixed(`, `Length::from(`, `Size::new(`, `Pixels(`, `Pixels::from(`, `40.0.into()` in those places. A size given to iced's window API (`window::Settings`, `min_size`, `max_size`, `with_size(`) is the window's, not layout, and passes. Any other window size, or a canvas program's coordinates in units of its own size, carries a marker. |
| `radius` | A number in a corner radius; a shell radius that isn't a role (`Theme.rounding.lg`, 16); a radius derived by hand (`outer - inset`), which `nested()` computes instead. The finding names the roles. |
| `duration` | A number in QML's `duration` or `…Duration`; iced's `Duration::from_millis(`, `Duration::new(` and friends, up to `scene` (1200 ms), the longest a move runs: any of them could be motion, whatever it is called. A longer one can't, and passes; the duration tokens that aren't moves (`toast`, `lock_idle`) run longer and don't raise that limit. A shorter timeout, poll or caret blink is behaviour, not motion, and carries a `design-allow(duration)` marker saying so. |
| `font` | A family named in a string, a pixel or point size, a weight named in place (`Font.Medium`), a line height, letter spacing, in a binding or a `Qt.font({ … })`. |
| `component` | A toolkit's own control where the library has the component: Qt Quick Controls' `Button`, `TextField`, `Switch` and the rest, in a file that imports them; iced's `button`, `text_input`, `text`, `checkbox`, `row`, `column`, `row!`. `kubaos-ui` and `KubaOS.Components` themselves may build on them. |

**A custom number property** set to a literal counts where it is used: `property int rowH: 44` bound to a `height`, alone or in a sum, is a size, whatever it is called. One that only scales something (`parent.width * remaining`) is a factor, not a length. A property used only inside a product (`cell: 40` read only as `cell * 7`) is missed: the rule can't tell a length times a count from a factor. Fixing one of these files finds it.

Zero is never a literal, and neither is halving or doubling a token (`/ 2` for a centre or a pill's radius, `Theme.spacing.md * 2` for both sides), or a whole count of a named length (`cell * 7` for seven columns). A count of a number (`24 * 7`) is still a literal. Comments and strings that aren't colours or families are never read.

**The baseline.** The front ends that predate this file break these rules hundreds of times, until their alignment issues (#148 to #153) fix them. `design/lint-baseline.toml` holds how many violations of each rule each file may still have:

```toml
["config/quickshell/modules/osd/Osd.qml"]
size = 5
radius = 2
font = 1
```

It only shrinks:

- **A file over its count fails**, and the lint lists every violation of that rule in the file, since any of them may be the new one.
- **A file under its count fails too**, until `just design-baseline` writes the lower count, so a fix can't be quietly undone later.
- **No command raises a count.** `kubaos-design baseline --init` writes the first baseline only when git has never had the file, so deleting it and starting again fails too. A count going up is a hand edit to the baseline, which a reviewer sees and refuses unless the lint's rules changed in the same PR.

```text
$ just design-check
config/quickshell/modules/osd/Osd.qml: 3 radius violation(s), the baseline allows 2; fix the new one, or mark it `// design-allow(radius): why`
  config/quickshell/modules/osd/Osd.qml:36:13: radius: `radius: 6`; a radius is a role (small 4, control 12, surface 24, full) or comes from nested()
  config/quickshell/modules/osd/Osd.qml:87:21: radius: `radius: 4`; a radius is a role (small 4, control 12, surface 24, full) or comes from nested()
  config/quickshell/modules/osd/Osd.qml:93:25: radius: `radius: 4`; a radius is a role (small 4, control 12, surface 24, full) or comes from nested()
kubaos-design lint: 166 file(s), 821 violation(s), 820 in the baseline: FAILED
```

**A justified literal** carries a marker on its own line right above it, in the file's line comment, naming the rule and the reason:

```qml
// design-allow(size): the tray icon's size is the StatusNotifierItem spec's, not ours.
implicitSize: 22
```

A marker sits on the line directly above the code it allows, with no other comment between, and allows the rules it names on that one line. It must say why after the colon. A marker with no reason, an unknown rule, or nothing below it to allow fails the lint, so markers can't pile up unread. A marker is for a value that isn't a design value (a protocol's size, an icon font in the specimen's comparison sheet). A design value that has no token gets a token.

### The geometry check

`kubaos-specimen check` lays every page of the specimen out at 1, 1.25, 1.5 and 2, light and dark: eight frames a page, and the components page's eight for each of its parts (see "Parity"). A frame is the page's boxes, each with what it is, as `kubaos-ui`'s probes report them. Every layout primitive, component, text and icon wraps itself in a probe that lays out and draws exactly as its content. The rules (`kubaos-geometry`):

| Rule | Fails when |
|---|---|
| `device-grid` | An edge falls between device pixels. For a text, only where it starts counts. |
| `scale-grid` | A component's fixed width or height isn't a multiple of 4, a layout's gap isn't on the spacing scale, an icon's box isn't square or on the grid. |
| `sibling-gap` | Two children of a row, stack or grid aren't exactly the layout's gap apart. |
| `alignment` | Children of a stack don't share their left edge, or their centre when centred; children of a row don't share their top, centre or bottom; a grid's cells leave their column or row. Centres may differ by half a device pixel, where an odd one had to go to a side. |
| `identical` | Two instances of one component and variant (`Button`, `Filled Md`) differ in a measure the component fixes (a button's height, an icon button's both), at any scale, or place their icons and label differently along it. A component that holds content (a card, a choice card, a page, a section: "holds content" in the table) holds whatever the app puts in it, so where its parts sit is the content's and isn't compared; it says so in its probe (`fixed.holds`). Focused, hovered and disabled are the same variant, so focus moving anything fails here. |
| `clipped-text` | A text needs more room than its box, or a text or icon sticks out of a box around it. |
| `icon-centre` | An icon alone in its slot, or in a centred row, is more than half a device pixel off the slot's centre. |
| `container-padding` | A `Page`'s or a `Container`'s content isn't the container padding for its width in at the left, or runs into that padding at the right (see "The container"). |
| `mode-invariant` | A page's light frame has other boxes than its dark one. Words may differ; where each box sits may not. |

```text
$ cargo run -p kubaos-specimen -- check
space-dark-1.25x device-grid: 28.8×16 at (66.4, 294.8) has edges between device pixels: top 368.5
    at Stack[2] > Page[0] > Stack[1] > Stack[0] > Section[0] > Stack[1] > Grid[0] > Row[1] > Text "4 px"
kubaos-specimen check: 48 frame(s), 120 finding(s)
```

That run is iced centring a row's children by half a device pixel at 1.25, before `kubaos-ui` moved them onto whole ones. `kubaos-specimen check DIR` also writes each frame to `DIR` as JSON.

**Kōbō's screens** are held to the same rules: `every_screen_keeps_to_the_grid` (`crates/kubaos-kobo/src/shots.rs`, a cargo test) walks the install and setup tours and the states they never reach, and lays every stop out at 1, 1.25, 1.5 and 2, light and dark.

**Optically centred** is two things. A symbol's box is centred in its slot to the device pixel, which the check measures. Its drawing is optically centred in that box by Tabler's grid, which the ones we drew follow and the icons page shows beside their relatives.

**Other toolkits.** The checker reads boxes, not widgets, so any toolkit feeds it the same way: each `KubaOS.Components` item says what it is (its `probe`), the QML specimen prints the page's item tree as a frame, and `kubaos-design geometry FRAME.json…` checks any frames together. A frame is JSON:

```json
{
  "page": "osd", "mode": "dark", "scale": 1.25,
  "root": {
    "role": "layout", "axis": "x", "gap": 8, "align": "centre",
    "bounds": { "x": 0, "y": 0, "width": 96, "height": 40 },
    "children": [
      { "role": "component", "name": "IconButton", "variant": "Text Md",
        "fixed": { "width": true, "height": true },
        "bounds": { "x": 0, "y": 0, "width": 40, "height": 40 },
        "children": [
          { "role": "icon", "name": "volume_up",
            "bounds": { "x": 10, "y": 10, "width": 20, "height": 20 } }
        ] }
    ]
  }
}
```

Bounds are logical pixels from the page's top left. The roles are `box` (a toolkit's container that claims nothing), `scroll` (a box its content scrolls in: text and icons past it are scrolled out of view, not clipped, so they are held to the boxes inside it only), `layout` (`axis` `x` or `y`, `gap`, `align` `start`, `centre` or `end`: a `RowLayout`, a `ColumnLayout`), `grid` (`columns`, `gap`, `align`), `component` (the shared `name`, the `variant`'s words, which measures are `fixed`), `text` (`content`, and `natural`: the size its laid-out text needs, `implicitWidth` and `implicitHeight` in QML), `icon` (`name`), and `spacer` (`fill`). A component's name and variant are this file's, so a `Button` in QML and one in iced are held to the same measures.

**Parity.** The two libraries implement one spec, so the components page drawn with each is the same frames. The page is laid out a part at a time, on both sides: its head (the bar and the page's header), then each section alone, a page of its own named for the section's title (`components-icon-buttons-dark-1x`), then the gaps (`components-gaps-dark-1x`): the head with the last two sections under it, so the gap under the header and the one between two sections are held too. The whole page is about 90,000 pixels tall, more than one render holds. `qml-specimen` lays `qml/specimen/` out headless with Qt's own `qml` runtime, the Qt Quickshell loads, at 1, 1.25, 1.5 and 2, light and dark, with `kubaos-ui`'s fonts and the whole M PLUS 1 an initial draws in, and no others: one render a page, scale and mode, its parts one after another, each made from the page's own file with the other sections taken out and taken down before the next, as many renders at once as the free memory holds. A section that doesn't compile ends the run at once, with its errors where they are, and a message from the QML engine, a binding loop or any other warning, fails it, named with the part and the render that printed it. `kubaos-specimen parity DIR` then holds QML's list of parts, in the order it laid them out, to the iced page's: a part one side has and the other lacks, two sections whose titles give one name, and a part in another place are each a difference. It holds each QML frame to the geometry rules above and to the iced part's frame, node for node: the two are lined up first, by role, name, variant, words and symbol in order, so a node one of them lacks is one difference, where it is, and every node after it is still held to its own counterpart; then each pair has the same role and the same parent, every box within a hundredth of a device pixel of its place in the part around it (so a part moved is one difference, not one for each box it holds), and every text's natural size within a hundredth of a logical pixel, since a fraction there is a device pixel somewhere else. Plain boxes are left out: each toolkit wraps content in containers of its own, and they claim nothing. So are the scrolls held to their box, a list's in its well, which each toolkit scrolls in its own; a page's scroll is kept, with how far past its box it reaches above, below and on its left (on its right iced reaches only the glow past the content's gutter, so its thumb keeps its place, and QML the whole glow). Parity is layout only: it compares where each box is and what it says it is, never how it is drawn, so a colour, radius, stroke, opacity or shadow that differs passes it; the screenshots below are where those show. `just design-check` runs it after the lint and the geometry check, and `nix flake check` as `design-parity`; it is no cargo test, because it needs Qt.

```text
$ just design-parity
kubaos-specimen parity: 472 frame(s), 0 difference(s), 0 finding(s)
```

A difference names the frame, the node's box in each toolkit, and where it sits in the iced page; ten are listed per frame, and the count says how many there are:

```text
components-progress-light-2x parity: Text "1.8 / 4.2 GB" is 64.5×16 at (825.5, 734) in QML and 86.5×16 at (825.5, 734) in iced
    at Stack > Page > Stack > Stack > Section > Stack > Stack > Row > Stack > Stack > Row > Text "1.8 / 4.2 GB"
kubaos-specimen parity: 440 frame(s), 144 difference(s), 0 finding(s)
```

That is Qt drawing `mono` text in a proportional font, from the desktop's own font directories; `qml-specimen` gives it `kubaos-ui`'s fonts alone.

The QML shots come from the same runner, `nix run .#checks.x86_64-linux.qml-specimen -- shots DIR`, drawn as the shell's are: by Qt Quick's GL renderer on Mesa's llvmpipe, in a private headless sway, so every effect the shell draws is in them, the shadows, the glow and the glass's blur and highlight. The frames are laid out on Qt's offscreen platform, whose software renderer draws no effects, which the boxes don't need. Each part but the gaps, which are frames alone, is a picture of its own, `components-PART-MODE-SCALEx.png`, and the "Shell only" page's `shell-only-PART-…`; a shot waits until its part holds still, so two runs give the same pictures.

**The mockups.** Every mocked element in `design/mockups/` carries the same probe, and the site reports a page's boxes as a frame (`scripts/render.ts --frames`, in headless Chromium at every scale, light and dark). `just mockups-check` holds each frame to the rules above (a picture of UI, a gallery's small copy of a screen, is scaled as one and its inside isn't snapped: what it holds is read where it is laid out in it, not worked back from its drawing, and held to neither `device-grid` nor `identical`, while its own box and everything outside it are), and each mocked component to its twin on the specimen's pages, of the same name, variant and words at the same mode and scale, wherever each page puts it (`kubaos-specimen mockup DIR SHELL`, a part only the shell has to its twin on the QML specimen's "Shell only" page, whose frames `qml-specimen shell-frames` writes into SHELL): its boxes to a hundredth of a device pixel and its texts' natural sizes to a hundredth of a logical pixel, as parity does. Where the specimen draws several such twins, the component is held to one it matches, as a hint held to its control's start matches the twin held there and not the centred one; where it matches none, to the twin below. A component whose width or height its parent sets (a tile, a progress bar, a meter, a divider) is held to a twin drawn at the same size where the specimen has one; at another size, each box inside it is held to what the component fixes: the same place from its start, its end, both or its middle, along the measure its parent sets. A component with no twin, whose words the specimen doesn't show (a translation's) or whose part it doesn't draw yet, is held to the rules alone. It is listed after the differences, one line for each name and variant with how many the pages draw (`no twin: Dialog Danger ×11`), and counted in the summary, so a page that passes says what it never compared; it doesn't fail the run, since a page is drawn before its part is built.

`just mockups-check PAGE…` checks the pages named, and with none, the whole site. Pages named are checked together, so the `identical` rule holds their instances to each other's only, and a component on another page is no part of it. The run fails when its pages hold components and not one has a twin, which means the specimen's names or layout no longer reach the mockups. CI runs the check, on a pull request that changes one of the mockups' inputs (`docs/TESTING.md`, "CI"), on the pages that pass it, listed one slug a line in `design/mockups/checked-pages`, together (`just mockups-checked`, by `just design-check`; CI runs its two halves apart, the drawing in one job and the motion players shared out among eight): a page joins the list once `just mockups-check PAGE` passes it with no finding and no difference, and a change that breaks a listed page fails until it is fixed.

**What a mockup's frame says.** The site's frame (`src/site/frame.ts`) reports what a person sees, which the page's boxes alone don't say. Each is a mark on a node of the frame, beside its role:

- `picture`: a box the site draws scaled (CSS `scale`, or a `transform` that scales), such as the Gallery's small screens or the windows stepped back behind a lock, is a picture of UI, not UI on the device grid. It and everything in it are reported at the size they are laid out at, measured from its own top left, which stands on the whole device pixel nearest where it is laid out (its own grid starts at its corner, as the screen it pictures does), and marked with the ratio it is drawn at; the room it is drawn in holds the picture, not its layout, so its texts and icons are held to the boxes from the picture inward. Inside, every rule holds as anywhere else: a picture of a layout off the grid is still off it. One turned or mirrored as well is reported as one box, as drawn.
- Left out: what isn't drawn isn't checked. A box at no opacity or hidden is left out, and so is one parked wholly outside a box that cuts off what it holds (`overflow`, `clip-path`) on purpose: the cut is a part shut to nothing (a closed sheet, a shut section: a box of the page shut to nothing hides what it holds by fault, which is still reported), or the box was moved there (`translate`, a bar slid off the screen, a month sliding out) or placed out of the flow there. A layout's child left out keeps its place as a plain box, marked `unseen` with why, so its siblings' gaps still add up. Content a layout pushes wholly out of a box that cuts it, and content scrolled out of view, past the boxes round its scroll too, are still reported.
- A marquee's words (`Marquee`) are reported at the start of their pass, where it holds, whenever the frame is taken: a pass loops for as long as the page shows, so where they stand is only when the frame was caught.
- A box sliding into place (`data-slides`: the Command menu's body as a View is pushed, a setup card's page as it rises) is reported where it settles, whenever the frame is taken: a slide lasts a moment, and the layout is the one it settles in.
- A row mid-change: a pill's row while its content changes (`Pill`), with rooms opening and closing in it and the gaps beside them closing with them, is reported as a plain box, so its gap isn't held while they move; every box in it is still held to every other rule. At rest it is a row again.
- `over`: a box out of its parent's flow (`position: absolute`), such as the Command menu's sliding highlight, isn't one of its layout's children: the layout's gaps and lines leave it out. It is still held to the boxes around it.
- `floats`: a bubble or card anchored to a control but drawn over the page in a layer of its own (a hint, a tooltip, the shortcuts) says so in its probe (`floats`, `src/lib/probe.ts`); placed out of the flow, it is held to its own boxes, not its control's. Shown on its own in the flow, as a sample, it is held as anything else.
- `scroll`: what a list's rows or a page's content scroll in is a `scroll`, as `kubaos-ui` reports a scrollable, so rows past a well's edge are scrolled out of view, not clipped, while text cut inside what shows still is. A part's scrolling box says so (`scrolls` in `src/lib/probe.ts`, an attribute of its own that the site's parts tree doesn't list); a box that says nothing and whose content runs past it is one too, and a probed box that scrolls its own content (a dialog's middle, a long menu) is reported inside a scroll, as tall as its content.
- A text's `natural`: a line of words in its type style needs its words' advance, measured as iced measures it (`--natural`, `src/lib/text.ts`), and its line. Words that break onto lines (`wrapped`, a clamp to more than one line) need their widest line and every line they break onto, as laid out in the room they have, so a word wider than its box or lines cut off by it still fail. Words the CSS draws at another size than their style's (the lock's clock and its kicker, sized from the screen) need their advance grown to that size, in the line the CSS gives them.
- `across`: a box the site lets scroll sideways, a screen wider than the page under `?all` or a layout's room for a sample wider than it (the bar at a 1440 screen's width), is a `scroll` marked `across`, round a box as wide as its content: content past its sides is scrolled out of view, not clipped, while content past the screen it is on still is.
- A layout drawn in reverse (a stacked button bar, its lead antagonist at the bottom but first for Tab) lists its children in the order they are drawn, as a toolkit's column holds them.
- A slot a part draws its icon in over itself (a field's icon, the circle at a slider's start) is a `box` in its probe, as `kubaos-ui` lays it out, so the icon is held to its slot's centre, not the part's.

Three exceptions are a probe's to declare, by name, for its own box alone (`declare` in `src/lib/probe.ts`); none is a blanket one:

- `variable`: a text whose words are content that varies, a window's title, a notification's body or its app's name, a network's or a device's name, is cut with an ellipsis where it doesn't fit, so needing more room across than its box is how it is drawn, not a clip. Its height and where it sits are held as any text's, and a fixed label that gets cut (a tile's "Wallpaper motion") still fails: only the words declared vary.
- `overhangs`: a count badge hangs past the icon it is placed over by design, and the lock clock's digits, boxed at `type.clock_rest` and drawn at the screen's share, run past a screen smaller than the 1080 tall one; each probe says so, and is held to its own boxes from there. A dot, or any other part past its box, still fails.
- `only`: a sample drawn in one mode only (`dark` or `light`), as a motion player's parts for a move that plays other tracks by day, is left out when the page's modes are compared. A box drawn in the mode it doesn't name fails, so the declaration can't outlive the sample; any other box that differs between the modes still fails.

**Ahead of its twin.** The site is drawn ahead of the libraries, so a part redesigned on its mockup page and in its component's page differs from its twin until the library is rebuilt. Its probe says so, with the doc that says so first (`ahead: "menu.md: …"` in `src/lib/probe.ts`): `kubaos-specimen mockup` lists it under "ahead of their twins", with how many places it differs, and doesn't count those differences. Once it matches its twin, the declaration is stale and fails, so it goes when the library catches up.

```text
$ just mockups-check dialog
no twin: Button Text Sm ×6
no twin: Button Tonal Sm ×2
no twin: Chip Selected ×2
no twin: Dialog Normal ×6
no twin: Keycap ×6
no twin: Page ×1
kubaos-specimen mockup: 8 frame(s), 736 component(s) compared, 0 ahead, 23 with no twin, 0 difference(s), 0 finding(s)
```

That page passes with six of its dialogs not compared: the specimen draws none with their words.

### Screenshot diffs

The specimen's pictures aren't in the repo, so two PRs that change how different things look never touch the same file. A PR that changes how anything looks renders its before and after with `just shots specimen` (`kubaos-specimen shots DIR` and `qml-specimen shots DIR`) and attaches the pairs that changed to the PR (`docs/agents/design-pr-loop.md`), so the change shows in review. On each push to main, CI renders every page and publishes the iced pages at 1×, light and dark, and the QML components page at 1× and 1.5×, dark, to the image-only branch `chore/shots-specimen`, which this file's pictures show (`.github/workflows/specimen.yml`). Kōbō's tour screens, 1× light and dark, are under `design/kobo/`, from `KOBO_SHOTS=DIR cargo test -p kubaos-kobo --release shots -- --ignored`, which draws every screen at every scale. Each front end's alignment issue (#148 to #153) attaches its screens before and after, at every scale, light and dark; diffing them on the test machine comes with those issues. The boot screens and the pointer render headless too: `just shots plymouth grub cursor` (`test/shots/boot`).

## Changing the design

- **Anything a person sees is sketched, then mocked up, then built** (`docs/agents/building-ui.md`, and the mockup skill, `.claude/skills/mockup/SKILL.md`). Its mockup page in `design/mockups/` is the source of truth: Kuba approves it before anything is built, and a change to how something looks or behaves changes the mockup first.
- **A new kind, size, component or value changes its mockup, then this file or the component's page**, then `design/tokens.toml`, then both libraries, in one PR, with the specimen showing it and `just mockups-check` holding the libraries' boxes to the mockup's. A component's samples are a section of their own on each side, by the same name: a module under `crates/kubaos-specimen/src/pages/components/` and a file under `qml/specimen/sections/`, each listed in its page at the same place (`mod` and `SECTIONS` in `components.rs`, the stack in `Components.qml`), so PRs adding different components touch different files and a line of each list. The checks and the screenshots lay each section out as a part of its own, named for its title, which needs nothing more: the two titles are the same words, or parity finds a part on one side only.
- **A rule a front end can't follow changes for everyone.** There is no exception column: if the shell can't keep a rule, the rule changes here and every front end follows the new one.
- **Values change in `design/tokens.toml` only.** The builds write the outputs from it; `just tokens` rewrites the checked-in ones, and a test fails while one is stale.
- **Every decision keeps its reason.** A rule with no reason here is a candidate for deletion, not for following.

### Where the outputs are generated

Each output of `kubaos-tokens` is generated where it is read, so the repo holds the tokens and two branches that change them never touch the same generated file. Only a file read straight from the checkout, outside any build, is checked in. `Kept` in `crates/kubaos-tokens/src/target.rs` says which is which, and its tests hold `.gitignore` to it.

| Output | Generated | Why |
|---|---|---|
| `kubaos-ui`'s tokens module, Kōbō's `done/neon.rs`, `kubaos-cursor`'s tokens | By the crate's `build.rs`, into its `OUT_DIR`; the source file of that name includes it | Only cargo reads them, and cargo runs the build script again whenever the tokens change. |
| `Tokens.qml` and `Symbols.qml` in `KubaOS.Components` | By the Nix build (`design/package.nix`), into the module `qml/package.nix` builds | The shell, the Command menu, parity and the QML logic tests load the module from the store. |
| The terminals' settings (`config/{ghostty,foot,fuzzel}/tokens*`, `config/tmux/colors.conf`, `config/fastfetch/theme.jsonc`, `config/ohmyposh/config.toml`), their matugen templates, `config/hypr/tokens.lua` | By the Nix build, linked into `~/.config` beside `config/`'s own files (`home/links.nix`) | The home links `config/` from the store, never from the checkout. |
| `kubaos.plymouth`, GRUB's `theme.txt` | Checked in, folded in GitHub's diffs (`.gitattributes`); a test fails while one is stale | `system/` installs them as root from the checkout, at install and at every update, before any Nix build. |
| The mockups' `design/mockups/src/tokens.css` | By the mockup site's Vite build (`just mockups`, `just mockups-build`), which runs `kubaos-tokens build` into the checkout, again whenever `design/tokens.toml` changes | Only the site reads it, from the checkout it is served from. |
| The token block of `kubaos.script`, the hues in `config/matugen/config.toml` | Checked in; a test fails while one is stale | A generated block inside a hand-written file. |

**In a checkout**, `just tokens` writes them all: the checked-in ones after a change to the tokens, and the ignored ones for what reads them from the checkout, such as an editor's QML language server. `just shots` writes the ignored ones into each tree it renders. **A merge conflict** in `kubaos.plymouth` or `theme.txt` keeps one side when the clone has `git config merge.ours.driver true`; `just tokens` then writes the merged tokens' version, and the test fails until it has. `kubaos.script` and matugen's `config.toml` merge as text: take either side of the block, and `just tokens` rewrites it.

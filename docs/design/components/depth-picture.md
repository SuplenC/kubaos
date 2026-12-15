# DepthPicture

Part of the closed set of components: [DESIGN.md, "Components"](../../DESIGN.md#components) has the rules every component keeps, its variant words and the fixed measures the geometry check holds it to.

## `DepthPicture`

QML `DepthPicture`. Its mockup page is the source of truth: Molecules, DepthPicture, in `design/mockups/`.

A wallpaper with its depth (ADR 0004, 0005): three layers the size of its box, each laid as `cover` lays the picture. The picture; its plate, the picture with the city painted out a little past its outline, transparent elsewhere; and its city, the picture itself drawn through the cut-out's alpha, so with nothing pushed the three are the picture exactly. A picture without a cut-out is drawn flat. One with a cut-out and no plate, as the cut-outs the wallpaper-depth Suite makes of your own pictures are, keeps its city in front of what stands between, pushed in with the picture rather than off it, since nothing would fill what it uncovered.

- **The push** (`push`, 0 to 1, moved by whatever holds the picture): the picture and the plate grow to `scale.push` and the city to `scale.near`, all round the middle of the bottom edge, where the city stands, so its roofs only grow over the sky and what it uncovers is the plate's band. The plate fades in with the push.
- **Depth on or off** (`depth`): off, the city's scale settles to the picture's and the plate goes, over `long` on `emphasized_decel`, so turning it off moves rather than snaps; once settled, the plate and the city aren't drawn.
- **Sliding past** (`slidePast(side)`, or `cityLead` held by whatever slides it): a picture browsed onto starts with its city `space.s24` ahead of its sky, which eases to nothing over `long` on `spring`, so the city travels faster than the sky.
- **Blur and dim** (`blur`, in logical pixels as CSS's `blur()` takes them, and `dim`, 0 to 1), set by whatever holds the picture: the picture and its city blur alike, their edges held, and the dim, `scrim` at `opacity.panel_scrim`, lies over the picture and under what stands between, the city's brightness lowered by as much, as the awake lock has them.
- **How far it pushes** (`pushedIn`): `scale.push` unless the owner's settings say otherwise (the lock's `push`, `docs/CONTRACTS.md`, "Wallpaper depth"); over its plate the city goes as far again past it as `scale.near` goes past `scale.push`.
- **Reduce motion** holds the picture at 1:1 and swaps depth at once; the layers still stand in front of one another.

The Lock draws these layers with its clock between the plate and the city; the wallpaper picker's wall draws them on every picture.

It takes three files: `picture`, `cutout` (only its alpha is drawn) and `plate`. What is put in it stands between the plate and the city. It decodes each at its box's size in device pixels, as the desktop decodes its wallpaper, so the swap between them shows nothing; `ready` says when the picture has loaded.

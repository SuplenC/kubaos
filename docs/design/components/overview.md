# Overview

The shell's workspace overview: QML `Overview` in `config/quickshell/modules/overview/`, opened by Super+W, three fingers up and the Command menu's "Overview". Every workspace at once, full screen on every screen: windows and workspaces are carried between workspaces, groups and screens. Its mockup page is the source of truth: Shell surfaces, Overview, in `design/mockups/`. It is built from the library: `Glass`, `DepthPicture`, `FocusRing`, `Banner`, `Sentence`, `Icon` and `Text`.

Three fingers up open it and three fingers down close it, whole, as Super+W and Esc do, once the swipe is made: Hyprland hands a gesture's progress to no client.

*Not built yet: a gap held in a group (1, 2, empty 3, 4) shows only while Hyprland keeps the empty workspace, which it destroys once left unless it is the one shown.*

## What it is

One world for every screen (`Overview.qml`), read from Hyprland as it opens and moved by the same calls the bar and the binds make, through the Hypr service: a window to a workspace, beside one of its windows or between two workspaces, a workspace to another place in its group or to another group, a window closed and a workspace deleted. Each screen's frame draws its part of the world (`OverviewSurface.qml`, under the bar, which slides away while it is open), so a thing carried from one screen to another is the same thing all the way. The rules are `overview.js`'s, held to the mockup's cases by `test/qml/tst_overview.qml`.

- **Each screen shows its own group** in the middle, its workspaces as miniatures of the screen in rows, up to a 3 × 3 grid's size, then its new slot (`+`), unless the group holds ten. The groups waiting on a screen (a desk position with no screen of its own) sit under it at half the size, each under its name on a chip.
- **A miniature** is the workspace's glass at the screen's shape, its windows where Hyprland has them, each a frozen picture of it from the set of the whole desk the Overview takes as it opens (the lock's stills service, `services/Stills.qml`), captured once as it first stands on a screen and never live, floating ones over the tiles, each casting a window's glass shadow (`Shadowed`), cut with it at the card's edge, and the lifted shadow while carried, waiting or gliding back into its place. Each workspace's focused window has the lit tube on its edge at the miniature's scale.
- **The wallpaper** stays, blurred by `size.lock_blur` and dimmed as the Overview arrives.

| Part | Token |
|---|---|
| Screen margin | `space.s48` |
| Between miniatures | `space.s24` |
| Between sections | `space.s32` |
| Name over a section | `size.chip` |
| Miniature and slot corners | `radius.control` |
| Window corners, in a miniature | `radius.surface` at the miniature's scale, up to `radius.control` less the gap |
| Window gaps | `space.s8` at the miniature's scale |
| Wallpaper blur | `size.lock_blur` |
| Slit between two | `space.s4` |
| A carried window, of its miniature | `scale.carried` |
| Miniature and slot line | `stroke.thin` |
| New slot lit, carrying / proposed | `opacity.tint` / `opacity.selection` |
| Zone, of a place's sides / at least, of the screen | `scale.snap` / `scale.snap_least` |
| Delete slot's room, margin, place | `size.drop_slot`, `space.s16`, `space.s48` in from the corner |
| Delete slot's timer | `size.progress`, over `duration.undo` |
| Delete slot warmed / its red glass | `opacity.tint` / `opacity.error_fill` |
| Drop reach, of the slot's shorter side | `scale.drop_reach` |

## Carrying

The left button drags a window, the right button a whole workspace; a press that never becomes a drag (`space.s8`) goes to what it was on, closing into it. What is carried has the lit line round it from its lift until it lands, and every other part glides out of its way.

- **A window over a workspace** sits in the half of the window under the pointer it would take, the left or right half of a wide one, the top or bottom of a tall one, the rest of the workspace closing up as it would; over an empty workspace it fills it. Let go, it is moved there by Hyprland's preselect, so it lands in that half.
- **A window in a gutter** between two workspaces opens a slit there: a new workspace at that place, the ones after it shifting along. **Over a group's new slot** the slot lights and the window sits in it alone.
- **A floating window** keeps its own shape at the target's scale under the pointer, and stays floating where it is let go.
- **Off every place** a window is carried at `scale.carried` of its miniature, a workspace as lifted.
- **A workspace** snaps into the room its group opens for it, within its group or another, on any screen; a group with ten refuses it, dimmed, and it goes back.
- **Esc** puts a carried thing back.

## The delete slot

While something is carried, the delete slot arrives in the bottom right corner of the screen under the pointer, its line full red and its glass warmed. Pulled into its reach the thing is held in it, solid red; let go there, it waits in the slot for `duration.undo` as the slot's timer runs out, then the window closes or the workspace is deleted (the bar's Delete workspace: its windows close and the ones after it shift down), and it shrinks to nothing about its middle in the slot as it fades over `medium`, a workspace's windows with it. Dragged back out it is carried again, its timer gone. A second one dropped over it covers it, whose time stands still until the second is let go; then the first goes and the second waits afresh. Closing the Overview while one waits, or the session locking, which closes it, deletes it at once, as its timer would have; while a workspace waits, a move made elsewhere deletes it first. What a delete closes is fixed as it is let go there: a window that opens on a waiting workspace stays open, and keeps the workspace. A delete finds its workspace by those windows, wherever they are by then, so it never takes another's. Once a delete or a close is sent, the desk is read again from Hyprland before anything more is asked of it: the read waits until the windows it closes have gone and Hyprland's workspaces stand otherwise than when it was sent, an empty workspace's delete as much as one with windows, or `duration.slow` at most. A drop, a new workspace or a workspace to go to meanwhile waits for that read, then is worked out on the desk Hyprland gives: a drop lands on the target that was lit as the pointer let go (the workspace, the gap between the same two, the group's "+", the window and the half it was over) where Hyprland still has it, its places counted as Hyprland counts them with what waits in the slot among them; a workspace Hyprland no longer has is never stood in for by the one that moved into its place, and the drop glides back where it is and asks nothing. Only for a gap whose neighbours have gone, a "+" whose group has gone or a split whose window has gone does it go by the place the pointer let go: the half under it on that same workspace, or for the others whatever is under it, by the same hit test as a drop in hand. A workspace only a waiting drop drew is never a target to find again. With nothing there to take it, or with its target the thing now waiting in the slot, it glides back where it is and asks nothing, and a workspace carried and then put in the slot before the read is only deleted, never moved first; none lands on a guess of how Hyprland numbered the rest, and a window whose app would not close comes back. What a workspace in the slot closes is what Hyprland has on it, never a window a drop still waiting for that read was drawn onto. Reopened before the read ends, the Overview draws Hyprland's desk afresh, and nothing the closed one asked for reaches it. A pinned window and a tab not shown are on no workspace, for the Overview as for the bar.

## The keys

| Keys | What |
|---|---|
| Super+W | Opens it; again, or Esc, closes it |
| Three fingers up / down | Open it / close it |
| ← → ↑ ↓ | The next workspace that way, across screens, its tube lit; the first key lights the one shown |
| Shift + ← → ↑ ↓ | Carries the lit workspace's focused window that way |
| Enter | Goes to the lit workspace: it grows into the screen |
| Esc | Puts a carried thing back, or closes |

There is no stop for Tab: the arrows move the keyboard across screens. It opens on the focused screen's shown workspace, its tube off until a key. It doesn't open over the lock, nor under the dark of a restart or shut down the power menu sent. It takes the keyboard as a panel does, so opening it while a panel is open closes the panel first, as opening one panel closes another, the time-keeping sheet that opened by itself for a ringing alarm or timer among them, which stops the ring as another panel opening over it does; only the surface on the screen the keyboard is on takes a key, and a panel opened over it holds the keys until it closes. The power menu is the one panel never opened over it: asked for, the Overview closes as its Esc closes it, and the menu opens once it is shut, over the desktop, the bar there; closing the menu lands on the desktop.

## The tip

On the focused screen, in the bottom margin's left end, a Tip line on the shell's glass: "Drag a window with the left button, a whole workspace with the right button." It shows every time until both drags have been made with the pointer, then sinks `space.s16` as it fades over `medium`, for good. The drags made are kept in the shell's state (`overviewLearned` in `~/.local/state/quickshell/kubaos.json`).

## Motion

Opening, the screen's own workspace flies from the whole screen into its miniature over `long` on `emphasized_decel` as the wallpaper blurs and dims, the rest arriving after it by how far they stand from it (`swap_lag` and `micro` apart). Closing, the workspace gone to flies back to the whole screen. A drop glides what moved from where it is drawn to its new place over `medium` on `emphasized_decel`, and the rows reflowing round it on `standard_decel`.

## Reduce motion

Opening and closing fade over `short`, and nothing glides: what moves is where it goes at once.

## Not verified yet

What only a real session can show, to try on one:

- **A drop beside a window splits that window.** On one workspace open three tiled windows, A, B and C, in that order, with C focused. In the Overview drop A on the left half of C: A must land left of C, not of B. Again with a floating window over the middle of C, and with A coming from another workspace that it filled.
- **The keyboard with a prompt open.** With polkit's prompt or the Command menu open, open the Overview: the prompt must still take typing, and the Overview its keys once the prompt closes.

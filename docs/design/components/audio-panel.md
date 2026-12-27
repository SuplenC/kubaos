# Audio panel

The shell's Audio panel: QML `AudioPanel` in `config/quickshell/modules/audio/`, a `Sheet` holding a `PanelPage` (`AudioView`) that comes down from under the mute pill. A right-click on the mute pill opens it, as do a press on a side with no device, `SUPER+CTRL+A`, "Audio" in the Command menu and `qs ipc call audio toggle`. Opened by a key (`SUPER+CTRL+A`, the Command menu, `qs ipc`) the keyboard lands on the output's slider, lit, its number showing; opened by the pointer nothing is lit, and the first Tab or arrow lands on that slider. Its mockup page is the source of truth: Shell surfaces, Audio panel, in `design/mockups/`. It is built from the library: `Sheet`, `PanelPage`, `Slider`, `Meter`, `Card`, `Select`, `Tabs`, `Tooltip`, `IconTile`, `EmptyState` and `List`.

## What it holds

- **The levels.** The output's `Slider` with its knob, sticky at 100% and reaching `boost` (150%), and the mic's, each with its mute; under the mic the live `Meter`. The meter reads `dot-audio level` only while the panel shows, and stops as it closes.
- **The Device card.** The default device, one `Select` of the machine's defaults: what plays with the mic that comes with it, the built-in speakers and mic as one ("Built-in"), each with its kind's symbol and a line on how it connects. A Bluetooth headset adds Calls and Music (`Tabs`, each with its `Tooltip`) and its codec, an inline `Select` of the codecs its mode has, best first.
- **Output, Input, Options.** `Tabs` over their cards; keys 1 to 3 pick one, and Input is dimmed while a headset is in Music. A pick fades the new tab's cards in over `short`.
  - **Output:** the output's own device over the default's ("Default" while it follows), the balance's knob (Centre, Left N%, Right N%), and the apps playing, each an `IconTile`, its name over an inline `Select` of where it plays, and its own level.
  - **Input:** the mic's own device and the apps recording. A headset in Music has no mic: an `EmptyState` with "Switch to Calls" in the tab's place.
  - **Options:** noise suppression, echo cancellation and new devices taking over, a `List` of switch rows.
- **The subtitle** says how things stand, the first case that holds, in this order: no output ("Nowhere to send the noise"), both muted, the output muted, an app recording from a muted mic, an app recording, the mic muted, no mic to hear, Music, Calls, the output past 100%, at 0%, a side or an app moved off the default, the balance off centre, an app playing, noise suppression on, and "Loud and clear" (`modules/audio/panel.js`).

## The one default device

Picking a default makes its output and its mic the defaults and clears each side's own; giving a side a device of its own keeps the default for the other. A default with no mic (a screen, the jack) keeps the mic in use live, and Input names it as its own device rather than "No mic on" the default; "No mic on" stands only when there is no mic to hear. An app follows its side unless it is moved; moving it back to Default lets it follow again. The shell keeps the pick and each side's own in its state (`docs/CONTRACTS.md`, "Audio").

*Not built yet: an app moved to a device shows "Default" while that device is its side's default, since PipeWire doesn't say where a stream was sent once it plays there.*

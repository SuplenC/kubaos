# Using and hacking on KubaOS

Keys, updates, daily commands, how it is built, the repo map and known limitations. The front page is [`README.md`](../README.md).

## Keys that matter

Every bind is in the Command menu, found by what it does: type "move to workspace 3" and the bind shows with its keys beside it. `SUPER + F1` lists them all. These are the ones you'll use every day:

| Keys | What |
|---|---|
| `SUPER + Return` | Terminal (Ghostty). It opens with the クバ logo and a few lines of system facts; "Terminal greeting off" in the Command menu, `dot-greeting off` or `KUBAOS_GREETING=0` turns that off |
| `SUPER + CTRL + Return` | Terminal in tmux session `main`. It closes without asking, as do the projects the Command menu opens in tmux: the session lives on, and opening it again brings it back |
| `SUPER + Space` | Command menu (Kotodama): apps, projects, scripts, windows, binds, KubaOS's actions and the system toggles ("wifi", "volume 40", "next wallpaper"). Type a sum to calculate, or `>` and a command to run it in a floating terminal that stays open on its output ("> journalctl --user -b -p err"; your aliases work). It opens on the focused screen |
| `SUPER + SHIFT + F` | Files (Nautilus) in your home folder |
| `SUPER + CTRL + F` | yazi in your home folder, in Ghostty |
| `SUPER + Q` | Close window |
| `SUPER + h/j/k/l` | Focus the window left, below, above, right. `+ SHIFT` moves the window, `+ CTRL` resizes it |
| `SUPER + ←/↓/↑/→` | Focus the screen that way |
| `SUPER + 1..0` | Workspace 1-10 of the focused screen, or of the waiting group it shows. `+ SHIFT` takes the window along, `+ SHIFT + ALT` sends it without following |
| `SUPER + SHIFT + CTRL + →` | Move the window to a new workspace after the last workspace the group's other windows are on; a window already alone there stays |
| `SUPER + Tab` / `SUPER + CTRL + →/←` | Next / previous workspace on the focused screen, through the groups waiting there, as the three-finger swipe does (`+ SHIFT` on Tab for previous); `SUPER + CTRL + Tab` its former one |
| `SUPER + CTRL + ALT + →/←` | First workspace of the next / previous group on the focused screen |
| `SUPER + ALT + Tab` | Next window in a group (`+ SHIFT` for previous) |
| `SUPER + CTRL + A` / `B` / `W` | Control center: audio, Bluetooth, Wi-Fi |
| `SUPER + M` | Mute or unmute the microphone (the laptop's mic-mute key too) |
| `SUPER + SHIFT + M` | Push to talk: the microphone is on only while you hold it |
| `SUPER + N` | Notifications |
| `SUPER + CTRL + Space` | Wallpaper picker (the colors follow) |
| `SUPER + SHIFT + Space` | Next keyboard layout, with two or more |
| `Print` / `SUPER + SHIFT + S` | Screenshot a region, copied and saved; the screen freezes when you press the key, so menus and hover states stay as they were |
| `SUPER + SHIFT + R` | Record a region, same key stops |
| `SUPER + Escape` | Power menu |
| `SUPER + CTRL + Escape` | Lock |
| `SUPER + ALT + Return` / `SUPER + ALT + Space` | foot and fuzzel: the emergency terminal and app menu, for when the shell is dead |

The layouts are yours, the first the default: the ones you picked in Kōbō to begin with, then whatever you change them to (`layouts` in `~/.config/kubaos/desktop/keyboard/keyboard.toml`; `us` if there is nothing at all). The console and the disk passphrase prompt type with the default, from `/etc/default/keyboard`. With two or more, the bar shows the one in use ("US", "IT"); click it, press `SUPER + SHIFT + Space` or pick "Next keyboard layout" in the Command menu for the next. The control center's Keyboard tile switches too, and its arrow opens the Keyboard tab: make a layout the default, move it up or down, remove it, or "Add a language…" from every layout and variant by name. That search is the Command menu's, so a typo or a missing accent still finds the layout ("czeh" finds Czech): a click picks one and the Add button under the list adds it, Enter adds the selected one at once. "Keyboard layouts" in the Command menu opens that tab. The Command menu has each layout ("Keyboard: Italian") to switch to it, make it the default, move it or remove it, plus "Keyboard: add a layout", "Keyboard: set layouts" and the "Add a keyboard layout" app (type `layout`, then Enter) that searches every layout and variant you don't type with yet and adds the one you pick. `kubaos keyboard show|set|add|remove|default|move` does the same from a terminal and reloads Hyprland. Only a new default asks for anything: it goes to the console and the disk prompt through a root helper that pkexec runs, which needs no password for an admin at the machine and may ask anyone else for one. If that's refused, your layouts change anyway and the tab says the console keeps the old default. Number keys are bound by keycode, so they're the top-row keys whatever the layout says.

Accents work as Option does on a Mac, whatever the layout: Left Alt + e, then a letter, types it with an acute (é), Left Alt + ` a grave (à), Left Alt + u a diaeresis (ö), Left Alt + i a circumflex (ô) and Left Alt + n a tilde (ñ). Shift with the letter gives the capital, and Space the mark alone. Let go of Alt before the letter. Every other Left Alt chord is plain Alt, ALT + Tab included, and Right Alt is untouched. The Shortcuts View (`SUPER + F1`) lists the chords. Turn them off with "Mac accents on Left Alt: off" in the Command menu or the control center's Keyboard tab (`mac_accents = false` in `~/.config/kubaos/desktop/keyboard/keyboard.toml`).

Workspaces follow where a screen stands, not which screen it is. The laptop panel has its group, and the externals are counted from the left: whatever screen is leftmost shows the first external group, the next one the second. Two screens beside the laptop at work and two others at home show the same groups, so unplug at work, plug in at home and the windows are where they were, left and right. Fewer screens than groups, and the extra groups wait on the laptop, set off by a hairline in the bar, until a screen takes their place again; a new place on the desk gets a new group. The order comes from where Hyprland places the screens, so put them in the order they stand (`config/hypr/README.md`, "Your screens"). Type "workspace group" in the Command menu to see which group sits where, and on which screen. A pinned window comes along to every workspace you go to, so it never makes one count as used: the bar draws a workspace holding only it as empty, and the empty workspace after a group's last stays where it is. `SUPER + SHIFT + ALT + ←/↓/↑/→` moves the workspace to the screen that way, into its group under the same number, or the first free one; when that group has all ten, nothing moves.

Or pin a screen to a group, and it shows that group whatever port it's on, wherever Hyprland places it and whatever order the screens come up in: "Pin <screen> to group N" in the Command menu, for the screen you're looking at, or `~/.config/kubaos/desktop/workspaces/groups.toml` ("Open workspace groups settings"). Pin the BenQ at home and the left Dell at work to group 1, the LG and the centre Dell to group 2, and each desk's left and centre screens get the same groups every time. When two screens of a group are plugged in together, the first listed wins; screens without a pin take the groups left over, left to right. "Name group N…" gives a group a name the menu shows, and the bar too, while the group waits on another screen and the pointer is on the workspaces. The laptop panel can be pinned like any screen: open, it shows the group while no screen listed before it is plugged in, and its own 1-10 waits beside it; closed, it holds no group. A mistake in the file is a notification, and until it's fixed no screen is pinned. `config/hypr/README.md`, "Workspace groups", has the rest.

The bar marks each workspace with a dot, the one you're on a lit dash. "Workspace marks" in the Command menu picks numbers, kanji, dots or dashes instead, and "Only the current workspace's number" leaves just the one you're on until you point at them.

An app opens on the workspace you launched it from, even if you've moved to another screen or workspace while it starts: its window lands there without taking the focus from where you are. If you stayed, it opens and takes the focus as usual; if the workspace you launched it from is gone (an empty one you left), it opens where you are. "Open apps where you are" in the Command menu (or `kubaos-launches off`) opens every app on the workspace focused when its window shows; "Open apps where you launched them" turns it back on. The watcher is the `kubaos-launches` user unit.

## Highlighted text in the Command menu

Highlight text in any window, then press `SUPER + Space`: the first rows of the Command menu are what can be done with it. Highlight the path of a file (`/etc/hosts`, `~/Downloads/report.pdf`, `$HOME/notes.md`) and two rows offer it: "Open <path>", Kotodama's, opens the file in its app, and "Show in Files", KubaOS's, opens Files with the file selected in its folder. "Open" reads a path that starts with `/` or `~/`, and leaves out a file that could run as a program; "Show in Files" reads `~`, `$HOME` and `${HOME}` too. A file always gets "Show in Files"; a folder gets it only when "Open" can't read how it is written, such as `$HOME/Downloads`, since "Open" already opens a folder in Files. A relative path, or one that doesn't exist, gets neither. Kotodama's own Extensions read sums, links and more, and a plain row for the text itself runs a web search on Enter, with the other Actions on text in its Action panel (Ctrl+K). Up to two rows of what was read come first, above the plain row; type a word (`sum`, `files`) to find the rest. A highlight is offered on every open until you highlight something else, also after you've run something on it, however long ago you made it.

What happens to the text:

- The menu reads it only as it opens, never in the background, and never what you highlight in the menu's own search box, text over 64 kB, or text a password manager marks sensitive.
- Neither KubaOS nor the menu logs it or writes it to a file, and the menu drops it when it closes. An Extension gets it only when it signed up for text like it; KubaOS's is sent only text that starts like a path, and keeps nothing of it once it has answered. When you run "Show in Files", the path is handed to Files on its command line, which the system keeps in memory until Files closes. Other Extensions may keep the results of their rows, never the text, for ten minutes at most.
- It leaves the machine only when you run something that needs the network, such as the web search. A result you copy from a row is an ordinary copy, which the clipboard history keeps.

"Selected text in the menu off" in the Command menu turns it all off, and "… on" back on: that is `enabled` under `[selected_text]` in `~/.config/kubaos/menu/kotodama/user.toml`. "Offer selected text for…" (`selected-text-for 600`) sets a limit: a highlight is offered only that many seconds after you made it, any whole number from 1, as `fresh_seconds` there. `selected-text-for always` takes the key's line out of that file, so the highlight is offered until the next one again. Both keep the rest of the file as you wrote it, comments and line endings included. They change only that file: a `fresh_seconds` set in another file the menu reads, such as one your own home-manager writes to `~/.config/kotodama/`, stays in force until you take it out there. The menu says so when it does, naming that file, and `kotodama config` shows where each value comes from. In the same table, `refused = ["web-search"]` keeps an Extension from ever getting the text, and `primary_action` names what Enter runs on the plain row; `kotodama check` says which Extensions get it.

## Files

The file manager is Files (GNOME's Nautilus), with [yazi](https://yazi-rs.github.io/) in Ghostty a key away for when the mouse is too far. Files opens from:

- `SUPER + SHIFT + F`, or "Files" in the Command menu: your home folder.
- "Files: Downloads", "Files: Documents" and the rest in the Command menu: each XDG user folder that exists (the ones in `~/.config/user-dirs.dirs`, or the English names without it). The Item's second Action opens the folder in yazi instead.
- "Recent files" in the Command menu: what you opened lately.
- `xdg-open <folder>`, and every app's "Open folder". Files is KubaOS's default for folders, in `~/.local/share/applications/mimeapps.list`. Set another with `xdg-mime default <app>.desktop inode/directory`, which writes `~/.config/mimeapps.list`, and that one wins.
- An app's "Show in folder" (Chrome's downloads, VS Code, Telegram): Files opens the folder with the file selected.

In Files:

- `Space` previews the selected file (Sushi): photos, videos, PDFs, text, fonts. `Space` again closes it.
- Double-clicking an archive (zip, 7z, RAR, tar) extracts it next to itself. "Open With" → File Roller looks inside first.
- Select several files and press `F2` to rename them in one go: a pattern with a running number, or find and replace in the names.
- Right-click: "Open in Ghostty" on a folder or the background; "Copy Path" puts the paths of the selection on the clipboard; on images, "Convert Image" to JPG, PNG or WebP and "Resize Image" to half, a quarter or at most 1920 px, each a new file next to the original; on a folder, "Open as Administrator" opens it at `admin://` after a password prompt, for editing what belongs to root; on a camera card's or phone's folder with a `DCIM` folder, "Import Photos" (below).
- `Ctrl + H` shows hidden files, `Ctrl + L` takes a path, `Ctrl + 1` / `Ctrl + 2` switch list and grid.
- The list view's Total Size column shows a file's size and, for a folder, the size of everything inside it. Folders on this machine are added up in the background at idle priority, two at a time; the cell fills in when one is done, and leaving the folder stops the rest. A total is kept for ten minutes while the folder's own contents stay the same, so a change deep inside it can take that long to show. On network shares and phones the column stays empty, so nothing is walked or read over the wire. "Count items in folders instead" in the Command menu shows a folder's item count instead, as Nautilus's own Size column does, and "Show folder sizes in Files" turns the totals back on; from a terminal, `kubaos-files folder-sizes on|off`. It sorts by its text, not by bytes: for either, add Nautilus's own Size back from Visible Columns in the view menu.
- Thumbnails cover images (HEIC and AVIF too), videos, PDFs and fonts, on network shares and phones as well. Files picks up the wallpaper's colours when it starts.

Images open in Loupe, videos in Showtime, PDFs in Papers. The codecs come installed: H.264, HEVC, AV1, VP9, ProRes, MPEG-2 and WMV video, and AAC, MP3, FLAC, Opus, AC-3 and WMA audio, in MP4, MKV, WebM, MOV, AVI, MPEG-TS and the rest, decoded on the GPU where it can. `ffmpeg` converts between them, and `gst-inspect-1.0` lists what the machine can play.

yazi opens from `SUPER + CTRL + F` or "Yazi" in the Command menu (your home folder), "Open folder in yazi…" (`open-folder` then a path, any folder, or a file, which opens in its folder with the cursor on it), "Open With" → Yazi in Files, or `y` in a shell: yazi in that terminal, and when you quit it, the shell `cd`s to where you ended up. Plain `yazi` leaves the shell where it was. `kubaos-files open [PATH|URI]...` does the same from a terminal: paths, `~`, and `file://` URIs, several at once as tabs.

### Drives and photos

A USB stick or SD card mounts when you plug it in, and a notification offers Open and Eject. Internal disks and drives that are already mounted are left alone; an encrypted drive waits in the Files sidebar, which asks for its passphrase when you click it. "Eject STICK" in the Command menu (type "eject") unmounts a drive and powers it off, so it can be pulled; if a file on it is still open, the notification says so and the drive stays. "Don't mount drives when plugged in" in the Command menu (or `kubaos-automount off`) leaves new drives in the Files sidebar until you click them; "Mount drives when plugged in" turns it back on.

When the drive has a `DCIM` folder (a camera's card, a phone), the notification also offers Import photos: the photos and videos are copied into `~/Pictures/<year>/<month>/` by the date they were taken (from EXIF, else the file's date), and the notification says how many. A file already imported, the same name and size in that month, is skipped, so importing the same card twice copies only what's new. Nothing on the card is ever deleted or changed. A phone over USB shows up in the Files sidebar instead of mounting; right-click its `DCIM` folder for "Import Photos". `kubaos-automount import <folder>` does it from a terminal.

The service is the `kubaos-automount` user unit: `systemctl --user status kubaos-automount`, logs in `journalctl --user -u kubaos-automount`.

### Tidy Downloads

"Tidy Downloads" in the Command menu sorts `~/Downloads` into `Images`, `Documents`, `Archives`, `Installers`, `Video` and `Audio`, by file extension. Files that arrived in the last day stay where they are, as do folders, hidden files and anything it doesn't recognise; a name already taken gets ` (1)`. "Tidy Downloads daily" does it once a day (a user timer, `kubaos-tidy-downloads.timer`); it is off until you turn it on, and "Stop tidying Downloads daily" turns it off again. From a terminal: `kubaos-files tidy`, `kubaos-files tidy on|off`.

| Key in yazi | What |
|---|---|
| `Enter` / `l`, `h` | Open, go up |
| `Space` | Select; `v` for a visual selection |
| `y`, `x`, `p` | Copy, cut, paste |
| `d` / `D` | Trash / delete for good |
| `a`, `r` | Create (a trailing `/` makes a folder), rename |
| `/`, `s` / `S` | Find in the folder, search names (fd) / contents (ripgrep) |
| `z` / `Z` | Jump with fzf / zoxide |
| `Ctrl + N` | Drag the selected files, or the hovered one, out of yazi (ripdrag): into Chrome, an upload form, anything that takes a drop |
| `~` or `F1` | Every key |

Image, video and PDF previews show in the right pane: yazi draws them with the kitty graphics protocol, which Ghostty speaks. Inside tmux they pass through as well (`allow-passthrough` in `config/tmux/tmux.conf`).

The drag key lives in your own `~/.config/kubaos/tools/yazi/keymap.toml`, which KubaOS seeds with it: change it or delete it there. yazi reads a single keymap file, so KubaOS can't ship keys of its own beside yours. If your file had its own keys before the drag key existed, the update left it alone; add this yourself:

```toml
[[mgr.prepend_keymap]]
on = "<C-n>"
run = 'shell --orphan -- ripdrag --and-exit --all --no-click "$@"'
desc = "Drag the selected files out"
```

## Notifications

A new notification pops up under the bell as a two-line popup on its own glass, its time running down along its foot, and rises away when its time is up. Several from one app make one popup with their count, its time starting again with each; a critical one shows as its whole card and stays until you act on it or dismiss it. While the pointer is on the popups, every one's time stops; they go on when it leaves. A click or Enter opens a popup into its card, where its buttons are; another click on its words or Esc folds it, and Delete or its × dismisses it. With a panel open where they stand, they stand beside it, or wait until it closes when there is no room. Opening the panel counts as seeing them: they leave, and nothing pops up over it, then or after it closes. Everything lands in the notifications panel too, which opens under the bell (`SUPER + N`, the bell in the bar, or "Notifications" in the Command menu): New on top, what you've seen under Earlier. Several from one app are a group: the newest card with the others tucked under it as one or two narrower edges, and its count. Rest the pointer on a group for a moment and up to three of its cards fan out over the list, which recedes behind them without moving, with "+N more · click to open" under them when there are more; move away and they tuck back in. A click, Enter or → opens the group: its cards take their places in the list under a heading with the app, the count and Show less, and only what is below it moves down; Show less, ← or Esc tucks them back in. In an opened group each card is on its own. A card shows two lines of its text; when there is more, a chevron sits by its ×, and a click, Enter or Space unfolds it to the whole text (another click, Esc, or unfolding another card folds it again). Clicking a card never runs anything: its main action is the filled button under the text, its other actions sit beside it, then Mark read while it is unread. Shift+Enter runs the main action of the card the keyboard is on, in a group too. Delete dismisses it, Clear all empties the panel. The peek's groups fan out, open and unfold the same way, by the pointer. Where a group opened leaves them taller than the room under the bar, they scroll, by the wheel or the thumb, the group just opened brought into view, and Mark all read and Clear stay under them. The bell shows only while there is something in there ("Always show the bell" in the Command menu keeps it), and resting the pointer on it shows the three most recent unread ones on a card under it, with Mark all read and Clear.

Do not disturb holds the popups back, all but critical ones (a battery about to die); notifications still land in the panel, and the bell stays in the bar, crossed out, even with none. Turn it on with the moon in the panel, the control center's tile, `SUPER + CTRL + ,` or "Do not disturb: on" in the Command menu, and it stays on until you turn it off. It also turns on by itself while you share your screen (Meet, Discord, OBS) or a window is fullscreen (a video, a game; a maximised window doesn't count), and off again when that ends. Turn it off during one and it stays off for that one only.

## Wi-Fi

"Wi-Fi networks" in the Command menu, or `SUPER + CTRL + W`, opens the control center's Wi-Fi tab. Saved networks in range are under Known, the one in use first and checked ("Connected · 5 GHz"); the others in range are under Nearby, strongest first, a lock on the secured ones. While the tab shows, its connection form included, it scans about every 10 seconds, and a network out of range drops off the list.

A press on a known network connects to it; the × that shows under the pointer, or Delete, forgets one that isn't in use. A nearby network turns the list into its form: type the password and press Enter (or Connect), or Esc (or Cancel) to go back. A wrong password keeps the form open with the error; once connected, the network moves up into Known. A saved password that stops working opens the form too.

With a cable and Wi-Fi both connected, the cable carries the traffic and Wi-Fi stands by; a cable with no internet behind it hands over to Wi-Fi until it has internet again. NetworkManager logs every step of this in detail: each internet check on each link and its answer, which link carries the traffic and why, addresses, DHCP and Wi-Fi roaming. Read it with `journalctl -u NetworkManager`; the levels are in `/etc/NetworkManager/conf.d/50-kubaos-logging.conf`.

## Bluetooth

"Pair a Bluetooth device" in the Command menu, or `SUPER + CTRL + B`, opens the control center's Bluetooth tab. Paired devices are under Known, the connected ones first and checked, with their battery; devices in range are under Nearby, nearest first ("Very close", "Nearby", "Far"). Devices that send no name are left out of Nearby: a line under it says how many ("12 unnamed devices"), and its Show button opens a drawer under the line with them, by their address, until Hide. The choice is remembered, and "Show unnamed Bluetooth devices" and "Hide unnamed Bluetooth devices" in the Command menu change it too; paired devices are under Known whether they have a name or not. Neither this list nor Wi-Fi's scrolls by itself while a search finds devices: it stays where you left it, and opens at its top, Known first. While the tab shows it searches for devices for 20 seconds every 45, often enough that a device in range never drops off the list between searches. A press on a known device connects or disconnects it; the × under the pointer, or Delete, forgets one that isn't connected.

Put a new device in pairing mode, then pick it under Nearby: the list turns into its form, and Pair (or Enter) starts pairing. Then:

- A keyboard shows a six-digit code: type it on the keyboard, then Enter. The form counts the digits as you type.
- A phone shows a code to compare: check it matches, then Pair, or Cancel.
- A device that wants a PIN or passkey from you gets a field to type it in.

Cancel or Esc stops a pairing. A pairing gives up after a minute and a half, and a prompt nobody answers after 50 seconds. A failed one keeps its reason in the form ("Wrong code, or the device said no", "Couldn't reach it. Is it in pairing mode?"), and Pair tries again. Once paired, the device moves up into Known; it is trusted, so it reconnects by itself. A pairing the device starts opens its form by itself.

The codes come from KubaOS's pairing agent, the `kubaos-bluetooth` user service: `systemctl --user status kubaos-bluetooth`, logs in `journalctl --user -u kubaos-bluetooth`. Without it the tab says so and can't pair. `bluetoothctl` works beside it; its own `agent on` takes over the prompts until it quits.

When the adapter is off, the tab has a Turn on button. When it is blocked (airplane mode), it says to run `rfkill unblock bluetooth`. When bluetoothd stops answering (it can after a pairing that hung), the tab says "Bluetooth isn't responding": run `sudo systemctl restart bluetooth`.

## Audio

Muting the microphone: `SUPER + M`, or the laptop's mic-mute key. Push to talk: hold `SUPER + SHIFT + M` and the microphone is on until you let go (of any of the three keys), then muted again; between presses it stays muted. On a laptop with a mic-mute light, the kernel lights it while the built-in microphone is muted; a USB or Bluetooth microphone doesn't light it.

Three switches live in the Command menu (type "noise", "echo" or "headset"), and stay as you leave them, login after login:

- **Noise suppression** cleans the background out of your microphone (RNNoise): typing, fans, the street. Apps recording from the default microphone get the clean one; the microphone you pick stays the one listed as in use, and the cleaning follows it when you pick another.
- **Echo cancellation**, for calls on the speakers: what the speakers play is taken out of what the microphone hears, so the other side doesn't hear itself. It works on what apps play to the default output and record from the default microphone. With noise suppression on too, the echo goes first.
- **New devices take over**: a headset you connect, over Bluetooth or USB, becomes the default output, and the default microphone once it has one, as if you had picked it; unplug it and the one before comes back. A screen's HDMI sound never takes over. Off by default. Turned on, it works from the next login after the update that brought it.

A Bluetooth headset has two modes. **Calls** (HFP) makes its microphone work, and the default microphone, but music sounds flatter; **Music** (A2DP) sounds full and has no microphone. "Headset mode" in the Command menu switches (Calls, Music, or the other one).

`dot-audio` does the same from a terminal: `dot-audio headset calls|music|toggle|status`, `dot-audio noise|echo|takeover on|off|status`. The switches are flag files in `~/.config/kubaos/desktop/audio`. When one misbehaves: `systemctl --user status kubaos-noise-suppression kubaos-echo-cancellation`, and `journalctl --user -u wireplumber` for the takeover.

## Mirroring the screen

"Mirror screen to a TV" in the Command menu opens GNOME Network Displays, which lists the screens nearby that take a cast: Chromecast and Google TV, a meeting-room box that speaks Chromecast, and TVs with Miracast (Screen Mirroring, Screen Share), over Wi-Fi Direct or over the network. Pick one, then pick the monitor or window to send in the screen-sharing dialog. Stop it from the same window. A screen that speaks only AirPlay doesn't show: no open-source sender speaks AirPlay's screen mirroring.

It comes with the `cast` package group, on unless you turn it off ("Remove screen mirroring", or `kubaos packages disable cast`). The screens are found through Avahi (`systemctl status avahi-daemon`); a screen on another network, or behind a network that blocks mDNS between devices, doesn't show.

## Your phone

The phone link shares the clipboard and files between the laptop and your phone (iPhone, iPad or Android) through KDE Connect. It is off until you set it up: until then nothing on the laptop listens for phones or announces itself on the network.

"Set up a phone" in the Command menu opens Kōbō's "Your phone" card (the first-boot setup has it too):

1. Get KDE Connect on the phone: the App Store on iPhone and iPad, Google Play or F-Droid on Android. Same Wi-Fi as the laptop.
2. "Set up a phone" on the card. KDE Connect starts, and the card says what name the laptop shows up as.
3. In the phone's app, tap the laptop, then Request pairing. The card shows the request within a few seconds, with a key: check the phone shows the same one, then "Accept the pairing". Other KDE Connect devices on the network can show up and ask too; accept only the phone in your hand.
4. "Send a test copy", then paste on the phone. Then copy something on the phone, send it (below), and "Check what the phone sent".

What works each way:

- **Laptop to phone.** Copy on the laptop and it is on the phone's clipboard, on iPhone and Android alike. "Send a file to the phone…" in the Command menu sends a file by its path; "Send the clipboard to the phone" sends it again by hand.
- **Phone to laptop, iPhone.** Always by hand: open KDE Connect and tap Send Clipboard, or share to KDE Connect from any app (a photo, a link, text). iOS doesn't let an app read the clipboard in the background, so it never syncs on its own.
- **Phone to laptop, Android.** From the app, its quick tile or its notification. Android 10 and later keep apps from reading the clipboard in the background too, so it is by hand there as well.
- "Ring the phone" rings it even on silent. "Unpair the phone" forgets it. "Phone link status" (or `kubaos-phone status`) shows the name, the addresses and the paired phone with its battery. "Turn the phone link off" stops KDE Connect; setting a phone up again turns it back on, and the pairing is kept.

A paired phone can share the clipboard, send files and text both ways, ping, ring the laptop, be rung, and report its battery and signal; nothing else. It can't move the pointer, type, run commands, control media, lock the screen or keep it awake, or browse the laptop's files: KubaOS turns every other KDE Connect plugin off for every device, at setup, at pairing and each time KDE Connect starts, new plugins from later versions included. To allow one anyway, put its name (`kdeconnect_mousepad`, say; `busctl --user get-property org.kde.kdeconnect /modules/kdeconnect/devices/<id> org.kde.kdeconnect.device supportedPlugins` lists them) on a line of its own in `~/.config/kubaos/desktop/phone/plugins`, then turn the phone link off and on again and switch the plugin on in KDE Connect's settings for the device (or with `busctl --user call org.kde.kdeconnect /modules/kdeconnect/devices/<id> org.kde.kdeconnect.device setPluginEnabled sb kdeconnect_mousepad true`).

On a company or hotel network the phone may not see the laptop: some networks block discovery, and the app sometimes needs a restart before it looks again. After 30 s without a phone the card shows the laptop's address: in the phone's app, add the laptop by IP with it. KubaOS turns no firewall on; with one, KDE Connect needs TCP and UDP 1714-1764 and mDNS open on the local network.

The daemon is the `kubaos-phone` user unit: `systemctl --user status kubaos-phone`, logs in `journalctl --user -u kubaos-phone`. The switch is the file `~/.config/kubaos/desktop/phone/phone-link`.

## Startup apps

Apps can start with the session: in the Command menu, find the app and pick **Start on login** from its Actions (Ctrl+K), or type `autostart solaar`. An app that starts has **Don't start on login** in the same place. Its own setting works too: Bitwarden's "Start automatically on login", for one, is the same switch. The change is for the next login; nothing starts or stops now.

Bitwarden desktop, once you add it (`kubaos app add bitwarden`), starts at login, since its SSH agent is what `ssh` and `git` sign with; turn it off like any other. Packages can ship their own: Solaar starts hidden in the tray, and Ubuntu's `xdg-user-dirs` checks your user folders. An entry for another desktop (`OnlyShowIn=GNOME`) stays off.

`kubaos autostart list` prints what starts, `kubaos autostart on|off <app>` changes it. Each is an XDG autostart entry, yours in `~/.config/autostart` and the system's in `/etc/xdg/autostart`; your entry of the same name wins, and one with `Hidden=true` keeps a system entry from starting. Each startup app runs as a unit of its own: `systemctl --user status 'app-solaar@autostart'`, its log in `journalctl --user -u 'app-solaar@autostart'`.

## Idle, Keep awake and the lid

Out of the box the screen locks after 5 minutes idle, the screens go off after 10, and the laptop suspends after 30 on battery and never plugged in. Closing the lid suspends on battery and does nothing plugged in or docked (a dock, or a second screen connected).

Change any of it from the Command menu: "Lock after…", "Screens off after…", "Suspend after…" and "When the lid closes…". Enter lists the usual choices with the ones in use marked; Enter on a choice sets it on battery and plugged in, and its other Actions (Ctrl+K) set one of them. Or type a time after the word: `lock after 2m`, `screens off after 1h30m`, `suspend after never ac`, `lid lock battery`. A time is what the clock's timer takes (`90s`, `2m`, `1h30m`, `5h`, a number alone in minutes) or `never`; a trailing `battery` or `ac` sets that power source alone, both otherwise. The lock and screens off take 30 s at the least, suspend a minute, and a day at most; a toast says what changed ("Lock after 15 min idle on battery, 30 min plugged in") or why it was refused. The file is `~/.config/kubaos/desktop/idle/idle.toml`; after a hand edit run `kubaos-idle apply`. "Idle: KubaOS defaults" puts it all back. `kubaos-idle status` prints what is set.

If you change the power source while idle, the other source's time takes over within a minute: unplugging a laptop that has been idle longer than its battery time locks or suspends it then.

The lid setting works without root: while it differs from what logind does, or a Keep awake holds the lid, your session holds the lid away from logind and does it itself, and logind's own rule comes back when you log out. Docked, closing the lid never does anything; pull the dock with the lid closed and the lid's setting takes over, with a lock at once whenever the setting is anything but nothing. While the lid is closed and the laptop stays awake, its panel is off; your windows stay where they are, and opening the lid lights it again. A key press or a mouse move under the closed lid lights it too.

**Keep awake** (`SUPER + CTRL + I`, or "Keep awake for 1 hour", "for 2 hours", "for…", "until turned off" in the Command menu) holds the auto-lock, screens off and suspend off, on battery and plugged in. Closing the lid still does what the lid setting says, so on battery it suspends; after the resume Keep awake is still on if its time isn't up. It runs as long as you asked, whatever the battery. It ends by itself when its time is up, says so, and shows a cup in the bar while on; click the cup or run "Stop keeping awake" to end it sooner. Once it ends, the idle times apply again. Locking by hand still works.

**Keep awake with the lid closed** ("Keep awake with the lid closed", or "…until the battery is at 20 %", or `keep-awake-lid 2h`, `keep-awake-lid 25%` in the Command menu; `kubaos-idle awake lid on|2h|25%` in a terminal) does all that and holds the lid too: closing it does nothing, on battery and plugged in. Ask for a battery level if it may run on battery, since it never ends for the battery otherwise. The cup looks the same, and its tooltip says the lid is held. Once it ends with the lid still closed, the session locks at once unless the setting is nothing, and a suspend setting suspends 30 s later.

"Keep awake until the battery is at 40 %", "at 20 %" and "at 10 %", or any level from 1 % to 99 % typed after the word (`keep awake 25%`), keep awake the same way until the battery falls to that level, then end and say so; the laptop then locks and suspends when idle as usual. Plugged in it stays on, until you unplug and the battery drains to the level. On battery at or below the level already, it refuses. The cup's tooltip shows the level.

**Lock, suspend, shut down or reboot in… / at…** do it once, whether you're working or not: `lock-in 10m`, `lock-at 20:00`, `suspend-at 23:00`, `shutdown-at friday 17:00`, `reboot-in 5m` (an "at" is the next time it comes round). Shut down and reboot ask you to confirm first, and close the session the way the power menu does; a suspend locks first. Toasts warn a minute and 10 s before, each with a Cancel button, the bar counts down with the action's icon, and Keep awake doesn't stop any of them: you asked for it. One at a time, whichever it is; a new one replaces the old, and the toast says what it replaced. "Cancel scheduled action", Cancel on a warning, or a click on the countdown cancels it. They are systemd user timers: `systemctl --user list-timers 'kubaos-scheduled*'`.

## Weather

The clock card shows home's weather and each extra clock's city's; the bar's clock shows home's beside the time. It comes from [Open-Meteo](https://open-meteo.com), read every half hour while you're at the screen, every hour in the saver power stops, and not at all while the screen is locked or off; a network coming back or a changed setting reads it at once. When a read fails it tries again later without a toast: the card says how old the weather is, and past a day says No connection.

Home is your time zone's city until you pick another: "Home city…" in the Command menu searches as you type, and each place found says its region and country. An extra clock's city is found by its name once and kept. "Turn the weather off", "Hide the weather in the bar", "Temperature unit" (`c`, `f` or `auto`) and "Wind speed unit" (`km/h`, `m/s`, `mph` or `auto`) are in the menu too, all under `date & time`; auto follows your locale's region. They live in `~/.config/kubaos/desktop/clock/clock.toml` beside the clock's other settings.

What leaves the machine: the coordinates of home and of the extra clocks' cities, to read their weather, and the words you type into "Home city…" or an extra clock's city name, to find a place. Nothing else, and nothing at all with the weather off. KubaOS never locates the machine. The last reading is kept in `~/.cache/kubaos/weather/`. `kubaos-weather state` prints what the card shows, and `kubaos-weather fetch` reads it now.

## Counters

Count anything by name: push-ups, coffees, cigarettes not smoked. "New counter" in the Command menu makes one at 0, named as you type it after its title (`new counter Pushups`); with nothing typed after it, it asks for the name. Each counter is an Item of its own: type its name and Enter adds 1; its other Actions (Ctrl+K) take 1 away, set it to a number, reset it to 0, rename it, set its auto reset, show its history and remove it. A counter never goes below 0, and each change says where it is now in a toast. `SUPER + CTRL + =` (the "+" key, right of "-") adds 1 to the counter you changed last, or to your only one.

**In the bar.** While there is a counter, the bar holds a pill with tally marks, beside the system monitor's. Click it for the counters' sheet, which grows down from the bar's corner: a row per counter with its name, how it resets, its value, − and +. At its stop, + resets it instead. Double-click a name to rename it, or a value to set it, in a prompt under it: Enter saves, Esc cancels. Right-click a row for Rename, Reset now, Auto reset, History and Hold to remove, which takes the counter and its history once held for a second. History shows inside the sheet, by change, day, week or month, newest, oldest or highest first, with Back. New counter, under the list, asks for a name. From the keyboard: ↑ ↓ move between the rows, + and - count, F2 renames, Shift+F2 sets the value, Menu or Shift+F10 opens the row's menu, Tab goes on to New counter, Esc closes. A click on the pill again, or anywhere outside, closes the sheet.

**Auto reset…** sets it back to 0 by itself. Type when, the way the clock reads times: "every day at 9", "daily", "mondays 8am", "every week", "1st of the month", "every month on the 15th", "every 2 hours", "every 30 minutes". The list shows what it read and the next reset as you type, or examples when it can't read it. A day without a time is at midnight; a week alone is Monday; the 31st is the month's last day in a shorter month; every so many hours or minutes is on the clock from midnight (every 2 hours is 0:00, 2:00, 4:00…). Type a number instead and the counter stops there: it counts up to it and no further until you reset it, and a value set above it is the stop. Never takes either away. A reset that came due while the laptop slept happens as it wakes, and one due while it was off happens at login.

**History** lists every change with its time and the value after it, newest first: +1, −1, set, reset and auto reset. The log is kept forever; removing a counter removes its history with it.

From a terminal, `kubaos-counters` does all of it: `list`, `new NAME`, `add NAME` (or `--last`), `sub`, `set NAME N`, `reset`, `rename NAME NEW`, `rule NAME every day at 9` (or `never`), `stop NAME N`, `move NAME POSITION`, `remove`, and `log NAME --group day|week|month --sort newest|oldest|highest`, where a group shows how much was added in it (each +1 less each −1). `kubaos-counters check mondays 8am` says what a rule reads as and when it next comes. The counters are in `~/.local/state/kubaos/counters.toml` and their changes in `counters.log` beside it.

## Timers, alarms and countdowns

**In the bar.** While a timer or the stopwatch runs, an alarm is set for today or a countdown is pinned, the bar holds a pill before the counters: the first of them in full (a timer's ring and the time left, the stopwatch's minutes and seconds, an alarm's time, a pinned countdown's name and days), the rest by their symbols, timers first, then the stopwatch, alarms and the countdown. It folds into the ⋯ with the counters as the bar narrows. Click it for its sheet, which grows down from the bar's corner.

**Making one.** Type into the box at the sheet's top and Enter: `10 min` or `pasta 10 min` starts a timer (several run at once, each with its name), `7:30`, `7:30 weekdays`, `alarm 6pm` or `friday 17:00` sets an alarm, `vacation 30 jan` adds a countdown, and `stopwatch` starts the stopwatch. The line under the box says what it read and when it rings before you press Enter, and what to try when it can't read it. While the box is empty, chips start a 5, 10 or 25 minute or an hour's timer.

**The list.** The stopwatch with its laps (20 kept, newest first, the fastest and slowest marked), then Today, Later and Paused, in the order they ring. A timer pauses, resumes or restarts from the button at its end, and × removes it; a click on an alarm turns it on or off; the stopwatch takes laps, pauses, resumes and resets. Right-click a row, or Menu or Shift+F10 on it, to rename it, pin a countdown to the bar or unpin it, or remove it. From the keyboard: ↑ ↓ (j k) move between the rows, Space or Enter does a row's main thing (turns an alarm on or off, starts, pauses or restarts a timer or the stopwatch), F2 renames, Esc closes.

**When one rings.** A sound plays for up to three minutes, a notification says so, and the sheet opens by itself with what rings on top and the time since it rang, without taking the keyboard from the window you are in. Stop answers it; an alarm snoozes (10 minutes unless you change it: "Snooze length" in the Command menu) and a one-off alarm turns off once stopped; a timer takes a minute or five more, or restarts. Closing the sheet, Esc, a click on the pill or anywhere outside it answers it as Stop does. A new ring takes over from the one before. It rings with Do not disturb on and over a full-screen window too: you set it. While the screen is locked it rings with its notification, and the sheet opens once you unlock. Something that came due while the laptop slept or was off never rings late: it reads "Missed at 7:30" in the list, and a notification says it was missed.

**From the Command menu.** Type `timer 10 min`, `alarm 7:30 weekdays`, `countdown vacation 30 jan` or `stopwatch` and Enter makes it, the top row saying what it will make. Each timer, alarm and countdown is an Item of its own, found by its name, whose Actions (Ctrl+K) pause, resume, stop, turn on or off, pin or remove it. "Timers and alarms" opens the sheet. From a terminal: `kubaos-clock make WORDS`, `kubaos-clock keep pause timer:1`, `kubaos-clock keeping` prints them all. They are kept in `~/.local/state/kubaos/time-keeping.json`; countdowns stay in the clock's settings with the others.

## Power

The control center's power slider has five stops: **Super Saver · Power Saver · Balanced · Performance · Max Performance**. Drag it (it moves freely and settles on the nearest stop when you let go), click it, scroll it a notch at a time, focus it and press Left and Right, or press its icon, which steps one stop from Max Performance down to Super Saver and back up. The bar's power icon shows the stop: a moon, a leaf, scales, a bolt, a rocket. The Command menu has an Item for each stop too ("Super Saver", "Max Performance", …), and `kubaos power set balanced` does it from a terminal.

Each stop sets every layer of the machine at once:

| | Super Saver | Power Saver | Balanced | Performance | Max Performance |
|---|---|---|---|---|---|
| power-profiles-daemon | power-saver | power-saver | balanced | performance | performance |
| CPU energy preference, boost | power, off | power, off | balance, on | performance, on | performance, on |
| CPU clock cap | 1.6 GHz | none | none | none | none |
| Firmware profile (power limit, fans) | low-power | low-power | balanced | performance | performance |
| GPU (amdgpu DPM) | low | low | auto | auto | high |
| Laptop panel | 60 Hz | native rate with VRR | native rate with VRR | native rate | native rate |
| Panel power saving | strong | medium | off | off | off |
| PCIe ASPM | powersupersave | powersave | default | performance | performance |
| USB autosuspend | on | on | on | on | off |
| Wi-Fi power saving | on | on | on | off | off |
| Background work | indexer paused, monitor every 10 s | the same | normal | normal | normal |
| CPU scheduler | LAVD powersave on the fewest cores | LAVD powersave | LAVD autopilot | LAVD performance | LAVD performance |

Input devices (keyboards, mice, security keys) and headsets are never autosuspended, and printers and network adapters (a dock's Ethernet) only for a suspend (below), in any stop; a device plugged in takes the stop's settings within a second. External screens are never touched, and switching never moves or rescales anything. "Power: what this stop does" in the Command menu, or `kubaos power status`, lists every row as the machine has it right now, marks what disagrees, and says which rows this machine has no knob for. Other tools that switch power-profiles-daemon (`powerprofilesctl`, GNOME's settings) move the slider to the stop named like their profile. A program that holds a profile for a while (GameMode) moves it too, without changing the stop your power source remembers, and its end puts back your stop.

**Suspending drops to sleep-safe settings, whatever the stop.** Just before the laptop suspends, PCIe ASPM `performance` goes to `default`, a GPU held high goes to `auto`, and every USB device but input, security and audio devices may autosuspend, so a suspend from Performance or Max Performance reaches the hardware's deepest sleep (s0i3) and the battery barely drains overnight. Super Saver's and Power Saver's settings already do, and stay as they are. About a second after it wakes, the stop's settings come back: the stop of the power source it woke on, so a laptop that went to sleep plugged in on Max Performance and was unplugged while asleep wakes on its battery stop. Wi-Fi power saving isn't touched. `journalctl -b -u systemd-suspend` shows what each suspend changed (`kubaos-power-write: sleep-safe: …`).

**Battery and plugged in each remember their stop.** Pick Super Saver on battery and Performance at the desk, and unplugging goes back to Super Saver, plugging in back to Performance, with a quiet toast naming the stop. Until you pick, battery is Power Saver and plugged in is Balanced. A dock that drops power for a moment doesn't swing the stop: the source has to hold for 3 seconds.

**Low battery.** At 20 % on battery the stop drops to Power Saver, with a toast whose Undo puts back the stop you had; the drop isn't remembered as your battery stop, and plugging in ends it. "Low battery: drop to Super Saver", "Low battery: don't drop" and "Low battery drop at…" (`low-battery 15`) change it.

**Critical battery.** At 2 % on battery the laptop powers off about 20 seconds later. Ubuntu's UPower does that, and it can't hibernate under Secure Boot; plugging in within those seconds calls it off. At 5 %, once each time the battery runs down, a critical toast and a sound warn you first. The sound plays on the lock screen too; the toast waits for you behind it. "Critical battery warning off", "Critical battery warning on" and "Critical battery warning at…" (`kubaos power critical-warning 8`, from 3 to 20) change it.

**Charge limit.** "Charge limit: 80 %", "90 %" and "full" in the Command menu, or `kubaos power charge-limit 80`, stop the battery charging there: kinder to it on a laptop that lives on a desk. TUXEDO laptops do it through their charging profile, others through the kernel's `charge_control_end_threshold` when the battery has one.

**Colour-accurate work.** The saver stops turn on AMD's panel power saving, which dims the backlight and lifts the contrast to match. "Panel power saving off" keeps true colours in every stop; "Panel power saving on" brings it back.

**CPU scheduler.** scx_lavd schedules the CPU, through the kernel's sched_ext: it puts what you are waiting on first (input, the compositor, audio), and its mode follows the stop, as the table shows. Super Saver's packs the work onto the efficient Zen 5c cores, each core's two threads before the next core wakes. A new stop restarts LAVD in its mode, and Linux's own scheduler runs for that moment. "CPU scheduler: LAVD off" (`kubaos power scheduler off`) goes back to Linux's own EEVDF at once and for every boot after, and "CPU scheduler: LAVD on" brings LAVD back, with no reboot either way.

If LAVD crashes or stalls, the kernel goes back to its own scheduler by itself, a toast says so, and LAVD starts again 5 seconds later, each next time after a longer wait, up to a minute. A sixth crash within 10 minutes leaves it off, with a critical toast, until you run "CPU scheduler: LAVD on" again, or reboot. Alt+SysRq+S also hands the machine back to EEVDF; the next stop starts LAVD again. "CPU scheduler: status" in the Command menu, or `kubaos power scheduler`, says which scheduler runs, why, its mode in this stop, the service's state and LAVD's last error. `kubaos power status` has it as a row. Rolling back to a release from before the CPU scheduler leaves LAVD running with nothing to turn it off: turn it off first, or afterwards run `sudo systemctl disable --now kubaos-scx.service`.

**Background work yields.** The build tools and compilers you start (`cargo`, `rustc`, `make`, `ninja`, `gcc`, `clang`, `go`, the linkers and the rest of "CPU scheduler: status"'s list) and Nix's builds run at nice 19, so the desktop, audio and the app you're in stay smooth while a build uses every core. It matters most under Linux's own EEVDF, where a build started from the same terminal as what you're doing otherwise competes with it as an equal; LAVD already puts what you are waiting on first, and a build's nice makes little difference to it. A build still gets every cycle nothing else wants: it is only slower when you use the machine meanwhile. The power service finds a build tool within 2 seconds of its start, and everything it starts inherits the lower priority, a program `cargo run` starts included. Nix's builds yield through a drop-in for `nix-daemon.service`, from boot on. For a build you're waiting on, "Background work yields: off" (`kubaos power background-yields off`) gives the CPU back at once, the builds already running included; "Background work yields: on" turns it back on, and either stays across reboots. "CPU scheduler: status" lists what yields and what is yielding right now. Audio and the kernel's display threads already run at real-time priority, and the compositor and the shell stay at the normal nice 0. Rolling back to a release from before it leaves Nix's builds at nice 19: turn it off first, or afterwards run `sudo rm /etc/systemd/system/nix-daemon.service.d/kubaos-yields.conf && sudo systemctl daemon-reload`.

**Measuring.** Unplug, pick a stop, leave the machine as it is, and run "Measure power draw" (`kubaos power measure`, 2 minutes; `--seconds 300` for longer). It prints the battery's average draw and what woke the machine most (interrupts and processes, per second), and saves the report in `~/.local/state/kubaos/power/measure/`.

**Battery history.** On battery the power service writes down a sample a minute, every suspend, and every plug, stop change, low-battery drop, lid move and Keep awake change, in `~/.local/state/kubaos/power/history.jsonl`, for 90 days; it stays on the machine. "Battery report" in the Command menu (`kubaos power report`, `--days 30` for longer, `--json` for a program) opens what it comes to: the stretches that went wrong first, each long stretch (asleep and how much of it in deep sleep, or awake with the lid closed or open) with its start and end, the percent and energy lost and the watts or percent an hour, the average draw by stop and lid, and what woke the machine most. "What's draining the battery" answers in the menu: the draw now, the stop and the top wakers.

**When a night went wrong, a toast says so.** On resume or on opening the lid, and only then: a sleep over 30 min with under half of it in deep sleep ("Slept 1 h 25 min and lost 4 %: it didn't reach deep sleep."), or over an hour awake with the lid closed on battery ("Awake 9 h with the lid closed: Keep awake was on. Lost 84 %."). Its button opens the report. A charger in during the sleep keeps it silent, as does a machine that can't report deep sleep. "Battery toasts off" (`kubaos power battery-notes off`) turns them off; the history is written either way.

The settings are `~/.config/kubaos/desktop/power/power.toml`: the panel per stop (`60hz`, `vrr` or `native`), Super Saver's clock cap, the USB devices to keep awake, the charge limit, the low-battery drop, the critical-battery warning, the battery toasts (`battery_notes`), the CPU scheduler (`scheduler = "lavd"` or `"kernel"`) and background work yielding (`background_yields`). After a hand edit run `kubaos power apply`. The stop each power source remembers is in `~/.local/state/kubaos/power/stops.json`. If your own Hyprland rule for `eDP-1` sets its mode, the stop's rate still applies on top of it, keeping your position and scale. The panel's VRR is Hyprland's `misc:vrr`, which the stops own; an external screen's VRR is its own rule's `vrr` (`vrr = 1` to have it), off otherwise. Each stop's PCIe ASPM policy is `aspm` there too: Super Saver's `powersupersave` sleeps the SSD and the Wi-Fi card hardest, and some drop off the bus there (`journalctl -k` shows nvme or Wi-Fi resets); if yours do, set Super Saver's to `powersave`.

Super Saver's 60 Hz needs amdgpu's FreeSync video modes, which the update turns on for the next boot; until you reboot, Super Saver keeps the panel at its native rate with VRR, so the switch never blanks the screen, and `kubaos power status` says so. The panel's VRR starts at the next login after the update.

## The work network (Proxy)

The Proxy is one switch for the work network: IT's VPN, the work DNS, the company's HTTP proxy and its root certificate, all up together or none. It replaces the WireGuard and OpenVPN apps. Each part is optional, and nothing switches on by itself: a login starts with it off. A VPN app of the catalog (Mullvad VPN, Proton VPN, NordVPN) has a kill switch of its own, and each blocks the other's tunnel: run one of them or the Proxy, not both. Mullvad VPN blocks more than its kill switch: once it is installed, its early-boot blocker stops all traffic at every boot until Mullvad's daemon is up, the Proxy's included (the LAN's too, unless Mullvad's "Local network sharing" is on), and if the daemon fails to start the machine stays offline. `sudo "/opt/Mullvad VPN/resources/mullvad-setup" reset-firewall` lifts that block, and `sudo systemctl disable mullvad-early-boot-blocking.service` turns the blocker off until Mullvad's next update turns it on again.

**Set it up.** Get the VPN config from IT (a WireGuard `.conf` or an OpenVPN `.ovpn` file), then run "Import VPN config…" in the Command menu, or in a terminal:

```sh
kubaos proxy import ~/Downloads/work.ovpn
```

The import reads the type from the file; nothing asks which it is. bw asks for the master password (unless `BW_SESSION` is exported), and an OpenVPN config that logs in with a username and password (`auth-user-pass`) asks for them once, unless IT's file holds them. The secrets go to your Bitwarden vault, in a secure note named `kubaos-proxy`, and to the GNOME keyring, which the switch reads them from: WireGuard's private and preshared keys, or OpenVPN's certificate and key, its `tls-auth` or `tls-crypt` key and the login, whether they are inside the `.ovpn` or in files beside it. The rest of the config is written, without its secrets, beside your profile as `vpn.conf` or `vpn.ovpn`. The import says whether it is a split tunnel (only IT's ranges go through it) or a full one (WireGuard's `AllowedIPs = 0.0.0.0/0` or `::/0`, OpenVPN's `redirect-gateway`: everything does); a split OpenVPN tunnel carries the ranges its server pushes, and you can add `redirect-gateway def1` to `vpn.ovpn` for a full one. You can delete the files IT sent afterwards. On a new machine, `kubaos proxy pull` copies the secrets from the vault to the keyring again. TAP configs, PKCS#12 bundles (ask IT for PEM files) and static-key configs aren't supported.

The rest is in your profile, `~/.config/kubaos/desktop/network/proxy.toml` ("Open proxy settings" in the Command menu): the work DNS servers and the domains they answer for (the config's own DNS counts too), the proxy (`http://proxy.corp.example.com:3128`, no user or password) or a PAC file, what goes around it (`no_proxy`), and the company's root certificate (a PEM file beside it). A change takes effect at the next "Proxy on".

**Switch it.** The Proxy tile in the control center (it shows once the profile has a part), "Proxy on" and "Proxy off" in the Command menu, or `kubaos proxy on` and `off`. The first "Proxy on" asks for your password once, to trust the proxy and the company CA (a program running as you can't make the machine trust another or send its traffic elsewhere without it); it asks again only when you change them in the profile. A part that fails takes the others down with it, and a notification says which and why. While it is on, the bar shows a locked globe; the tile's arrow shows the VPN's type and server, when it last received, a WireGuard VPN's last handshake and the bytes moved, and "Proxy status" in the Command menu (`kubaos proxy status --live`) shows them too.

What each part reaches:

| Part | Where it goes |
|---|---|
| VPN | a NetworkManager connection, `wg-kubaos` for WireGuard or `tun-kubaos` for OpenVPN (its OpenVPN plugin), made at each "Proxy on" and gone at "Proxy off"; its secrets are never written to disk, and an OpenVPN certificate and key are in memory only while the VPN comes up |
| Kill switch | a full tunnel only (`kill_switch = false` in the profile turns it off): while it is up, nothing leaves but through the VPN, DNS lookups included, and the VPN's own packets to its server, but the network you're on while "Allow local network" is on (below) |
| Work DNS | systemd-resolved, on the VPN's link: only the work domains go to the work servers, every other name to your network's own; a full tunnel sends every name to the work servers |
| HTTP proxy | new shells and services (`http_proxy` and the like), GNOME's proxy setting and Chrome's policy (so browsers follow), apt, Docker (the daemon and `docker build`/`run`), Nix's daemon, and git; "Proxy off" puts back the GNOME, Docker and session proxy you had before |
| PAC file | GNOME and Chrome only; the rest need the proxy itself |
| Company CA | the system's trust store, which curl, git, Nix, Docker's daemon and most tools read, and Chrome's policy |

**The network you're on.** With the kill switch up, "Allow local network" (on by default) lets the network you're on through beside the VPN, so the phone link, printers, casting and SSH to a machine there keep working; the rest, DNS lookups included, still goes through the VPN. A range the VPN routes (a work network in the same `192.168.x` as your home one, or one an OpenVPN server pushes) stays behind it, so work traffic never leaves outside the tunnel. When you join another network while the Proxy is on, the kill switch follows it. Turn it off for a strict kill switch with the switch in the tile's detail, "Block local network behind the Proxy" in the Command menu or `kubaos proxy lan off` (`lan on` lets it through again); while the Proxy is on, it takes effect at once. `kubaos proxy status` shows the setting and the ranges it lets through.

A terminal or an app already open keeps what it had; open a new one. Docker's and Nix's daemons restart when the proxy changes, and Docker's when the CA does, so running containers stop. While the Proxy is on, apt, Docker and Nix reach the internet through the work proxy: turn it off away from work, or they won't reach anything.

After the laptop sleeps, or when the VPN drops while it is awake, it comes back by itself once the network is up. If it can't, everything goes off but the kill switch, which keeps blocking what would leave outside the tunnel: a notification says so, the next change of network tries again, and "Proxy off" lifts it. Without a kill switch, everything goes off. The service is the `kubaos-proxy` user unit: `journalctl --user -u kubaos-proxy`.

## Updating and rolling back

Nothing updates by surprise. No popups, no "restart to finish installing", no "Later" button. Hyprland and its libraries are held in apt. Your Nix packages are pinned in your flake's lock (`~/.config/kubaos/home/flake.lock`). KubaOS's own (Quickshell, home-manager, the icons, the lock screen's PAM modules, the recorder, the GPU drivers) are pinned in KubaOS's lock and move only with a KubaOS release. The apps you picked from the catalog that come as a vendor's download or `.deb` move to the vendor's newest release on every `kubaos update`, each file held to the digest the vendor publishes; Bitwarden desktop does in a phase of its own, which you can turn off. The Nix daemon moves to the newest patch release of its minor, unless you turn that off; a new minor waits for a KubaOS release. Ubuntu's own updaters (unattended-upgrades and the apt-daily timers) are off: nothing runs apt but `kubaos update`, security updates included. It waits until you run it, or pick Update KubaOS in the menu (`SUPER + Space`), which opens a floating terminal running it. A daily timer runs `kubaos update --check`: it only looks, as you, never as root. When there is something new, a release or apt security updates, it sends one notification and puts a marker in the bar (a click runs `kubaos update`), and the menu's Update KubaOS says what is waiting.

```sh
kubaos update                    # the whole update, after showing what it brings and asking
kubaos update -y                 # without asking
kubaos update --packages-only    # apt and your flake; KubaOS stays at its release
kubaos update --check            # only look; writes ~/.local/state/kubaos/update-available
kubaos update --turn-off nix     # updates leave Nix at its version (bitwarden, firmware too; --turn-on undoes it)
kubaos rollback                  # undo the last update: KubaOS's release, your flake.lock and your Suites' tools
kubaos channel                   # which channel this machine follows
kubaos channel stable            # or edge
kubaos upgrade                   # stable only: move to the next series (Upgrade to <codename> in the menu)
kubaos packages status           # KubaOS's apt packages against the release: installed, missing, held, extra
kubaos packages disable piv      # leave an optional group out for good (enable brings it back)
```

An update, in order:

1. Refuses when another update runs, when `/` or `/nix` has less than 3 GiB free, or when `origin` can't be reached.
2. Picks the release. On **edge** (a machine installed from a build that wasn't a verified release) that's `origin/main`'s head; with `/usr/share/kubaos-keys/allowed_signers` on the machine the head must be signed by one of its keys, without it the update warns once and goes on. On **stable** it's the newest verified `v*` tag of the installed series; with no such tag it says so and only updates packages.
3. Shows what it brings and asks: the release's changes, one per commit that reached `main` (a pull request's commits, never its merge), grouped as Breaking first, then New, Fixed, Faster, Build and Other, each with its scope and its pull request's number (a link to it on GitHub, in a terminal that opens links); docs, tests, CI and chores are only counted, as "+N internal", and past 20 the rest are counted too. Then the apt packages it will upgrade with their versions (the first 8, and how many more), a Hyprland pin change and the system migrations it will run.
4. Switches your home back to the release when it is a live preview ("Hacking on KubaOS", below). Takes a snapper snapshot, copies your `flake.lock` and the lockfile entries of your Suites' tools (`~/.config/mise/mise.lock`) to `~/.local/state/kubaos/locks/`, and adds a line to `/var/lib/kubaos/update-history`.
5. `apt-get upgrade`, then moves `/usr/share/kubaos`'s `release` branch.
6. When the release's `system/files/apt/preferences.d/kubaos-hyprland` differs from the installed one (amd64): unholds the Hyprland stack, installs the pinned versions, holds it again.
7. Brings the apt packages in line with the release's package manifest, `system/packages.toml` (below): installs what its groups list and the machine lacks, holds the held ones, and removes a package no group lists any more, but only one KubaOS installed, nothing else needs and no app of the Apps catalog installs. It does this on every run, so a package a release adds to the base system reaches a machine installed before it.
8. Runs the release's new system migrations (`migrations/system/`, as root), each once.
9. `nix flake update --flake ~/.config/kubaos/home`, `system/relink.sh` (the wallpaper, PAM and recorder links), and a switch. A package you added that can't be built now (its download is unreachable, say) stays at the version you have, and the rest of your home moves on (below). Then moves your Suites' tools to their newest patch releases, as `kubaos suite update --all` does, and lists the minor and major releases waiting (`go: gopls 0.22 → 0.24`), which only `kubaos suite upgrade` installs. When it fails, it warns and the update goes on.
10. Moves Bitwarden desktop, when it is installed, to its newest release on GitHub: the `.deb` is installed only when its sha256 is the digest GitHub publishes for it, and nothing is installed when it isn't or GitHub publishes none. Then moves the Nix daemon to the newest patch release of its minor (`nix upgrade-nix`, from Nix's signed binary cache) and restarts it. A newer minor of Nix is named, never installed. Each is its own phase: when one fails, it warns and the update goes on. "Bitwarden updates off" and "Nix updates off" in the Command menu (`kubaos update --turn-off bitwarden|nix`) skip them; the setting is a flag file in `~/.config/kubaos/desktop/update/`.
11. Runs the new user migrations (`migrations/user/`, as you), each once.
12. Updates firmware through fwupd (below), then writes `/var/lib/kubaos/release`.

In a terminal each of these phases gets one line: a spinner and the program's latest line while it runs, then a tick, a cross or "skipped", its time and what it did. A warning is one dimmed line under its phase. sudo asks for your password only when its cached one has run out, on a clean line. The programs' own output doesn't scroll past: it goes to a log, `~/.local/state/kubaos/update/<date>-update.log` (the last 10 runs are kept). When a step fails you see its last 20 lines and the log's path. At the end a short summary says what changed: the KubaOS release from and to (or that it stayed), its changes, the apt packages upgraded (how many and their names) and what the package manifest installed or removed, your Nix packages that changed (from your home before the switch to after it, the way `nix store diff-closures` lists them), the packages held at the version you had, the Nix inputs that moved, Bitwarden and Nix, the firmware applied, staged, waiting or failed, the migrations that ran, what the session reloaded, whether you need to log in again or reboot and why, and how to undo it. A list with nothing in it says "none"; long ones name the first few and count the rest, and the log has them all. When nothing changed at all, the summary is one line saying so.

```text
  ✓ Firmware            3.1s  1 applied

  Updated       Shinjuku 0.1.0 (1a2b3c4) → Shinjuku 0.1.1 (9f8e7d6), edge
  Changes       fix(hypr): keep each screen's workspaces as a group
  Apt           12 upgraded: firefox, libgtk-4-1, openssl, curl, git, libc6, tzdata, vim, and 4 more
                files: installed loupe, showtime
  Nix packages  btop 1.4.7 → 1.4.8
                jq 1.7.1, new
  Nix inputs    nixpkgs
  Bitwarden     2026.10.1 → 2026.12.0
  Nix           2.35.4, the newest of its series
  Firmware      Dock 1.0 → 1.1: applied
  Migrations    1792765570-backlight-rule.sh
  Session       reloaded Hyprland, restarting Quickshell
  Next          nothing, it's all running
  Undo          kubaos rollback
```

The menu's Update KubaOS and the bar's marker run the update in a terminal that stays open until you close it, so the summary is there to read. An update with no terminal to show it in (a script or a timer of your own, with its output going to a file) sends the summary as one notification instead: the reboot or log-in line first when there is one, then a line a part that changed. With `--json`, the program showing the events shows the summary itself, and no notification is sent.

Piped or in a log, the output is plain lines with no colour; `NO_COLOR=1` drops the colour in a terminal too. `--json` (on `update`, `upgrade` and `rollback`) prints one JSON event per line instead, for a program to show; the events are in [`docs/CONTRACTS.md`](CONTRACTS.md), "Updates and migrations". apt runs without questions and keeps your changed files under `/etc`, leaving the package's new version beside each as `.dpkg-dist`.

### Firmware

The last phase of an update refreshes fwupd's list from the LVFS and installs the firmware updates that need no reboot, a dock's or a receiver's. Firmware that installs only at the next boot (the system firmware, the Secure Boot lists) is named, and in a terminal the update asks "Stage it now?": yes hands it to fwupd, which installs it when you next reboot, and the summary says to reboot. Nothing reboots by itself. With `-y` or `--json` nobody is asked, so it only waits; the next `kubaos update` in a terminal offers it again, or run `sudo fwupdmgr update` yourself. A failure is a warning and the update goes on. "Firmware updates off" in the Command menu (or `kubaos update --turn-off firmware`) leaves firmware out of the update, "Firmware updates on" (`--turn-on firmware`) brings it back. The switch is the flag file `~/.config/kubaos/desktop/update/no-firmware`.

### Apps

KubaOS knows how to install the apps of its catalog well, each from one verified source: Ubuntu's archive, the vendor's signed apt repository with its key pinned, the vendor's newest release checked against the digest the vendor publishes, nixpkgs, or a stack of containers whose images are pinned by digest. Two vendors publish no digest, Navicat and Mojang (the Minecraft Launcher): their newest release comes over HTTPS alone, as their `app.toml` says. `kubaos app list` lists them, by category (`kubaos app list --markdown` as a page). None of them comes with the install: you pick the ones you want; `kubaos update` keeps them installed, and you remove one only by asking. The whole list, with each app's setups, the apps it needs, its source and the machines it runs on, is in [`docs/APPS.md`](APPS.md), which says how to see it.

```sh
kubaos app list                  # the catalog by category, each app's summary, and which you picked
kubaos app add google-chrome bitwarden docker   # pick them and install them: asks for your password (or security key) once; a nixpkgs app asks for none
kubaos app add t3-code --setup service   # an app with setups: say which (desktop or service)
kubaos app remove t3-code        # drop it and remove it
kubaos app configure <id>        # put KubaOS's defaults for an installed app back (its configure stage alone)
kubaos app status                # each app: installed, found (there, not KubaOS's), missing (the next update installs it), unfinished (stopped part way: add or remove it), available
kubaos app status --json         # the same for a program
kubaos app show docker           # what it is, and what it put on this machine, step by step
```

In the Command menu, type the app's name: "claude" offers "Install Claude Code", or "Remove Claude Code" once it's there. An app you installed yourself has no Remove Item: KubaOS didn't put it there, so it leaves it, and `kubaos app remove` says so ("I didn't install T3 Code, so it's not mine to bin: I left it. Remove it the way you put it there.") without asking for a password. An app that can be set up more than one way offers an Install Item for each, and none is the default: "t3" offers "Install T3 Code" and "Install T3 Code as a service". An app with steps as root asks for your password (or security key) once, before its first step, and an app already installed whose steps all stand asks for nothing; then it works in the background: the menu shows each step by name and how far along it is while it runs ("Installing T3 Code as a service: Start the service, 2 of 4", and for an app that brings others, "Installing Penpot: Google Chrome (1 of 2): Install Google Chrome, 1 of 7"), and a notification says when it's done or why it failed, with where its log is. An installed app that KubaOS sets up its own way also has "Configure <name>", which puts those defaults back. One app at a time. An app whose install or removal was stopped part way (a killed job, a power cut) offers both Items, each saying it is unfinished, and every update warns of it until one of them runs. `hide` in `~/.config/kubaos/menu/kotodama/user.toml` takes any of them out (`app-install:<id>`, `app-remove:<id>`, `app-configure:<id>`).

Some apps need another first: Penpot needs Chrome, and on this machine Docker too. Adding one installs what it needs first, each the way it installs on its own, without picking it for you. Removing an app takes along what it brought, once nothing else needs it, unless you picked it yourself (before or after), and so does switching it to a setup that doesn't need it: Penpot moved from this machine to penpot.app takes the Docker it brought; removing something another installed app needs is refused and says which ("Docker is needed by Penpot on this machine: remove that first"). `kubaos app show <id>` says which apps brought it. An app that needs a version the machine can't get is refused before anything is installed.

Penpot, the open-source design tool, comes two ways. **"Install Penpot"** (`--setup web`) puts penpot.app in a window of its own, with your sign-in kept apart from your browser; it needs Chrome. **"Install Penpot on this machine"** (`--setup local`) runs Penpot's own Docker stack here, reachable from this machine only, and opens it in the same kind of window at `http://localhost:9001`; it needs Docker and Chrome. Its first install downloads the stack's images, which takes a while. Docker starts on its first use, and so does Penpot: after a reboot, opening its window starts it, and the first load waits for it. Close Penpot's window before you remove it or switch it: KubaOS refuses while it's open, either setup's, as it takes the window's files away under it. Your sign-in stays in the window's own folder, `~/.local/share/kubaos/web-apps/penpot` (`penpot-local` on this machine), so installing Penpot again finds you signed in. Your designs live in Docker's volumes `penpot_penpot_postgres_v15` and `penpot_penpot_assets`; removing Penpot takes its containers and the images it downloaded (an image you had already stays) and keeps the volumes, and says so, so installing it on this machine again brings your designs back. To delete them for good, remove Penpot, then `docker volume rm penpot_penpot_postgres_v15 penpot_penpot_assets`.

T3 Code comes two ways. **The desktop app** ("Install T3 Code", `--setup desktop`) runs its agents itself while its window is open. **As a service** ("Install T3 Code as a service", `--setup service`) its agents run in a background service of yours that starts at boot and keeps going with the window closed or you logged out, and the desktop app is its client: KubaOS installs T3's `t3` command and its runtime under `~/.t3`, sets the service up for this machine only (no local network, no T3 Connect), and opens T3 Code, which asks once to add the backend on this machine; answer yes and it connects to it from then on. When `kubaos update` sets the service up (you picked it, and it isn't there), or you add it over SSH with no display, it opens nothing and says to open T3 Code and run `t3 pair`. Quit T3 Code before installing it as a service, switching back or removing it: KubaOS refuses while it is open, and only then, so an update that finds the service as it should be goes ahead with T3 Code open. If a step of the install fails, what the install did is undone, so the machine is as before and trying again starts over. The service keeps running while you're logged out because T3 turns lingering on for your user; removing the service turns it off again if it was off before KubaOS set the service up, and otherwise leaves it on. To reach it from your phone or another computer, turn remote access on in T3 Code itself, or with `t3 up`. Installing the other one switches: going back to the desktop app takes the service, the `t3` command and its downloaded versions away, and keeps your projects, threads and settings. The service's saved connection stays in T3 Code's list and shows offline: T3 Code keeps that list encrypted, so KubaOS can't remove it; remove it in T3 Code's Settings. `t3 update` moves the service to a newer release, and KubaOS takes the newer runtime for the one it downloaded rather than fetching that again. A service you set up yourself with `t3 up` counts as T3 Code as a service, and nothing is installed over it: it is taken in as found, so removing T3 Code from KubaOS leaves it as you made it. An app you installed yourself and never picked shows as found, not as one to install.

An app brings what it needs beyond its packages, and takes exactly that along when it goes: KubaOS keeps a journal of what each step of an install did (`kubaos app show <id>` lists it), and a removal undoes it, newest first, leaving what was there before the app came. A removal that can't finish (apt busy elsewhere, say) puts back what it took, so the app is as it was, and says so. Chrome's theme colour follows the wallpaper, Bitwarden desktop starts at login so its SSH agent serves your keys, and Docker puts you in the `docker` group (from your next login) and starts on its first use. What you made with an app, Docker's images or T3 Code's projects and threads, stays. Without Chrome, the browser binds say it isn't installed and how to install it; without Bitwarden desktop, `kubaos bitwarden` and first-boot setup say so and how to add it.

Your picks are `~/.config/kubaos/apps.toml`, with the setup you picked for T3 Code under `[setups]`; editing it by hand works too, and the next `kubaos update` installs what it lists and the machine lacks. T3 Code picked without a setup installs nothing, and each update says so on one line, with the command that picks one. An app you have but didn't pick is left alone. A machine installed when Chrome, Bitwarden desktop and Docker came with the install keeps them, listed as picked, unless you had turned their group off. What the machine had before KubaOS kept journals counts as installed and nothing is run again: an app you picked is taken in as KubaOS's, so removing it removes it; one you installed yourself is taken in as yours, and removing it from KubaOS leaves it. apt apps move with `kubaos update`'s apt upgrade, and a download or a vendor's `.deb` with the update's Apps phase, to the vendor's newest release: when the vendor's feed is down, the app stays at the release it has, the update says so and goes on, and a new install of it fails until the feed is back, having changed nothing. Bitwarden desktop moves with its own phase (above), and T3 Code updates itself. A vendor's package whose conffile KubaOS changed (Steam's `steam-stable.list`, which KubaOS keeps to comments so its own `steam.sources` has the repository) can ask about it when you run `sudo apt upgrade` yourself and the vendor changed the file: keep the version installed, the default. `kubaos update` never asks.

Adding an app to the catalog is one folder, `apps/<id>/app.toml` and the files its steps use, in one PR: what the app is (its category, a few tags people search by, a one-line summary of ours and its own description from upstream, or a plain one of ours, `description_from = "kubaos"`, where upstream's licence doesn't allow copying), the apps it needs (`requires`), then its steps in order, each a typed action KubaOS knows how to do, check and undo, those that set it up the KubaOS way marked `stage = "configure"` (they write only in `~/.config/kubaos/<id>/`, and "Configure <name>" runs them again). [`docs/CONTRACTS.md`](CONTRACTS.md), "The Apps catalog", has the format and the actions.

### KubaOS's apt packages

Every apt package KubaOS installs is listed in one file, `system/packages.toml` in the release, in groups: the base system, the file manager, Hyprland (held), the security key and so on. The Apps catalog's apps aren't in it. The install reads it and so does every `kubaos update`, so a package a release adds reaches your machine with that update, as a Nix package does. `/var/lib/kubaos/apt-installed` records what KubaOS installed; a package you installed yourself is never removed, even when a release drops it from the list.

```sh
kubaos packages status           # each group: installed, missing (the next update installs it), held, or extra
kubaos packages status --json    # the same for a program
kubaos packages enable piv       # turn an optional group on: install it, and keep it in every update
kubaos packages disable u2f      # turn it off: remove what KubaOS installed for it, and leave it out
```

The optional groups are `u2f` and `cast` (on unless you say otherwise), `piv` and `tuxedo` (off until you turn them on; first-boot setup turns `tuxedo` on). The `docker` and `chrome` groups are the Apps catalog's: they install nothing, and `kubaos packages enable docker` says to use `kubaos app add docker`. What you chose at install (`system/75-yubikey.sh --piv`, `system/70-bitwarden.sh --no-u2f`) is kept in `/etc/kubaos/apt-groups`, so no update brings back what you left out. `disable u2f` takes the security key out of sudo, polkit and the lock screen before its packages go. On a machine installed before the record, `disable` names the packages it leaves because KubaOS didn't install them, with the `sudo apt remove` for them. The Command menu has all of it: "KubaOS apt packages", and "Install PIV smart card support", "Remove PIV smart card support", "Install screen mirroring" and the like for each group.

The running desktop follows every switch (`kubaos update`, `kubaos rollback`, a `home-manager switch` of your own) without a new login, and only where the defaults changed: Hyprland reloads, Quickshell restarts (after you unlock, if the screen is locked), hypridle restarts if it was running, Ghostty and tmux reload their config. With no desktop running, a switch from a tty or over ssh leaves that for the next login. New Neovim, lazygit and other terminal app settings apply the next time you start them. The details are in [`docs/CONTRACTS.md`](CONTRACTS.md), "The running session after a switch".

Your Nix packages move with your flake's nixpkgs; KubaOS's keep their exact store paths until its release moves. Ways back, from smallest to largest:

- **Shell broken.** `SUPER + ALT + Return` opens foot and `SUPER + ALT + Space` opens fuzzel. Both come from apt and work without Nix or Quickshell.
- **Shell gone.** Quickshell starts again by itself within seconds of dying, back on its lock screen if the screen was locked; `journalctl --user -t quickshell` has what it said last. If it doesn't come back, `SUPER + CTRL + ALT + R` restarts it. If the screen is left locked with no lock screen, `Ctrl+Alt+F3`, log in and run `hyprctl --instance 0 dispatch 'hl.dsp.exec_cmd("dot-session shell")'`, then `Ctrl+Alt+F1` and unlock.
- **The last update.** `kubaos rollback` (Roll back last update in the menu) moves `release` back to where that update found it, puts back the `flake.lock` it saved and switches, then puts your Suites' tools back at the versions they had before it and deletes the newer ones. A Suite you added, configured, upgraded or removed since stays as you left it. Migrations only go forward: what they changed stays.
- **User environment broken.** `home-manager generations`, then run the previous generation's `activate`.
- **System broken.** Boot the "before kubaos update" snapshot from GRUB's "KubaOS snapshots" menu, then swap `@` by hand ([`system/00-btrfs-subvolumes.md`](../system/00-btrfs-subvolumes.md), "Rolling back the system later"). `snapper rollback` does not work with Ubuntu's GRUB layout. apt runs take their own pre/post snapshots too. Your home isn't in the snapshot: `kubaos rollback` covers your flake.
- **Hyprland won't start.** `Ctrl+Alt+F2`, log in, `touch ~/.config/hypr/no-autostart`.

## Make it yours

Don't edit `/usr/share/kubaos` or the files in `~/.config/<app>`. Those are KubaOS's defaults: read-only, and replaced whole by every update. Your changes go in `~/.config/kubaos`, which every app loads after ours, so what you set there wins. Updates never write to it. When we change a default you haven't touched, you get the new one; when you've set your own, you keep yours.

The folder is grouped by area, and its `README.md` says where to go for what:

```
~/.config/kubaos/
  README.md   want to change X? go here
  desktop/    hypr/ quickshell/ cursor/ clock/ keyboard/ sysmon/ idle/ power/ files/ wallpapers/
  terminal/   ghostty/ foot/ tmux/ zsh/ fastfetch/
  editor/     nvim/
  tools/      git/ lazygit/ yazi/ bat/ bacon/ fuzzel/
  menu/       kotodama/
  home/       your flake
```

In the Command menu, "Settings folder" opens it in Files, and "Settings: Desktop", "Settings: Terminal", "Settings: Editor", "Settings: Tools" and "Settings: Menu" open one group; `dot-config open [group or app]` and `dot-config path [group or app]` do the same from a terminal. Each file starts with the settings people change most, commented out with their defaults, and a link to the app's full docs:

| To change | Edit | Applies |
|---|---|---|
| Hyprland: binds, gaps, monitors, rules | `~/.config/kubaos/desktop/hypr/hyprland.lua` (same Lua API as `~/.config/hypr/`) | `hyprctl reload` (`SUPER + SHIFT + CTRL + R`) |
| Idle times and the lid | `~/.config/kubaos/desktop/idle/idle.toml`, or the Command menu ("Idle, Keep awake and the lid" above) | at once from the menu; `kubaos-idle apply` after a hand edit |
| The power stops: the panel per stop, USB devices kept awake, the charge limit, the low-battery drop, the critical-battery warning | `~/.config/kubaos/desktop/power/power.toml`, or the Command menu ("Power" above) | at once from the menu; `kubaos power apply` after a hand edit |
| Idle listeners of your own, lock screen | `~/.config/kubaos/desktop/hypr/{hypridle,hyprlock}.conf` | `kubaos-idle apply` / next lock |
| Shell aliases, exports | `~/.config/kubaos/terminal/zsh/zshrc` | new shell |
| tmux | `~/.config/kubaos/terminal/tmux/tmux.conf` | `tmux source-file ~/.config/tmux/tmux.conf` |
| Ghostty, foot, fuzzel | `~/.config/kubaos/terminal/{ghostty/config,foot/foot.ini}`, `~/.config/kubaos/tools/fuzzel/fuzzel.ini` | reload or new window |
| git | `~/.config/kubaos/tools/git/config`, `~/.config/kubaos/tools/git/ignore` | at once (`ignore` after `dot-config apply`) |
| Neovim | `~/.config/kubaos/editor/nvim/{options,keymaps,autocmds}.lua`, `plugins/*.lua`; extras with `:LazyExtras` | restart Neovim |
| lazygit, bacon, yazi | `~/.config/kubaos/tools/{lazygit/config.yml,bacon/prefs.toml,yazi/yazi.toml,yazi/keymap.toml}` | next start (lazygit and bacon: in a new shell). The yazi keymap starts with KubaOS's drag key ("Files") |
| bat, fastfetch | `~/.config/kubaos/tools/bat/config`, `~/.config/kubaos/terminal/fastfetch/config.jsonc` | after `dot-config apply` |
| btop, tms | `~/.config/btop/btop.conf`, `~/.config/tms/config.toml`: they rewrite their own file, so it's yours as is | next start |
| Command menu: your own actions, hiding KubaOS's, highlighted text | `~/.config/kubaos/menu/kotodama/user.toml` (below, and "Highlighted text in the Command menu" above) | on save |
| Nix packages and home-manager options | `~/.config/kubaos/home/home.nix`, e.g. `home.packages = [ pkgs.hello ];` | `home-manager switch --flake ~/.config/kubaos/home` |
| A package, without writing Nix | `kubaos package add ripgrep` (`remove`, `list`); `kubaos try cowsay` opens a shell with it and installs nothing | the switch `add` and `remove` queue |
| Unfree packages: allowed (the default) or free ones only | `kubaos package unfree off` (`on`; without either it prints which). In the Command menu: "Free packages only", "Allow unfree packages" | the switch it queues |
| A whole language setup (a Suite) | `kubaos suite list`, `kubaos suite add NAME [--version V] [--extra E]`, `configure`, `remove [--purge-caches]`; `kubaos suite new NAME PROJECT` starts a project in `~/Projects` (another folder: `home.sessionVariables.KUBAOS_PROJECTS` in `home/home.nix`). In the Command menu, type the language's name: "Install the Go Suite", or once it's installed "Go Suite" (Configure…, Remove) and "New Go project…" | the switch `add`, `configure` and `remove` queue |
| Newer releases of a Suite's tools | `kubaos suite update` (patch releases; `kubaos update` does it too) and `kubaos suite upgrade` (minor and major ones, the toolchain's version included), each with the Suites to move named, `--all`, or picked from a list. In the Command menu: "Update Suites…", "Upgrade Suites…" | at once; an upgrade that moves a Suite's version queues a switch |
| A Suite version for one folder (a Project pin) | `kubaos pin node 22 ~/Projects/acme` installs Node 22 with mise and writes `node = "22"` into `~/Projects/acme/mise.toml`; `kubaos unpin node ~/Projects/acme`; `kubaos pins` shows what applies where you are, `kubaos pins --all` every pin under `~/Projects`. In the Command menu: "Pin a Suite version…", "Unpin a Suite version…", "Project pins" | the next prompt in the folder |

- `~/.zshrc` and the other files home-manager links are read-only, so an installer that offers to "update your profile" fails there. Say no, or pass its flag for that (often `--no-profile`), and put any lines it wanted in `~/.config/kubaos/terminal/zsh/zshrc`. Each Suite sets its own PATH entries.
- To see what KubaOS ships for an app, read `~/.local/share/kubaos/defaults/<app>/` (or `config/<app>/` in the repo).
- Delete a file in `~/.config/kubaos` to get the example back on the next `dot-config apply` or update.
- Coming from a release before the groups, the update moves each `~/.config/kubaos/<app>` into its group for you and loses nothing. Where you had edited both the old file and a new one in the group, it keeps the group's and puts yours beside it as `<file>.old`, and says so; merge the two by hand. A user layer under git sees the moves as renames, for you to commit.
- Quickshell's settings, the colors (matugen) and the prompt (oh-my-posh) can't be overridden yet.
- Your own wallpapers go in `~/Pictures/wallpapers/`, the picker's last tab; KubaOS's sets are in `/usr/share/kubaos/wallpapers/`.
- `~/.config/kubaos/home/` is your flake: KubaOS wrote it once, and an update never does again. Put it under git if you like (then `git add` new files of yours before a switch; the `kubaos` command does that for what it writes into `kubaos.d/`).
- The Command menu's KubaOS actions and toggles are listed in `~/.local/share/kubaos/defaults/kotodama/kubaos.toml`, each under `[extensions.kubaos.actions.<id>]`. Add your own in `user.toml` the same way, and hide any of KubaOS's, actions or toggles (`wifi`, `bluetooth`, `volume`, `brightness`, `power-saver`, `power-status` and so on), by id:

  ```toml
  [extensions.kubaos]
  hide = ["screenshot-window", "bluetooth"]

  [extensions.kubaos.actions.notes]
  title = "Open my notes"
  keywords = ["journal"]
  run = ["ghostty", "-e", "nvim"]

  [extensions.kubaos.actions.timer]
  title = "Timer"
  names = ["timer"]   # type "timer 5m"
  arguments = [{ name = "duration", placeholder = "5m" }]   # fills {duration}
  run = ["sh", "-c", "sleep \"$1\" && notify-send Done", "sh", "{duration}"]
  ```

  Keys set under one of KubaOS's ids change only those keys of its action. `terminal = true` runs it in a floating terminal, centred over your windows instead of tiled between them, which stays open until you close it; and `delay_ms` waits that long first, so the menu is gone before a screenshot. `shown_when = { state = "packages.piv", is = true }` lists an action only in that state (`is_not` for every other), which is how only one half of each on/off pair shows, "Remove PIV smart card support" while it is installed and "Install PIV smart card support" while it isn't, and a list of them, `shown_when = [{ ... }, { ... }]`, lists it only while each holds; the states are listed in `docs/CONTRACTS.md`, "The Command menu's KubaOS Extension", and an action whose state can't be read shows. Leave a word of an app's name out of `keywords` on an action about that app: a keyword equal to what you typed ranks the action above the app. The Extension logs what it can't use, such as an id it doesn't know (`journalctl --user -u kotodamad`).
- `kubaos package add` records the package in `~/.config/kubaos/home/kubaos.d/packages.toml`, a file the command owns, and switches. Every switch (`kubaos switch`, or one an `add` queued) runs in a systemd user unit, one at a time: closing the terminal doesn't stop it, and `kubaos job list` and `kubaos job follow <id>` show it. Each switch first builds the packages `kubaos.d` lists; one that fails and that your home already has stays at the version you have, the rest of your home switches as usual, and the switch says so: `discord stays at its current version: it couldn't be built`, with the build's output in its log. The kept version is written to `kubaos.d/held.toml`, which the switch owns. A switch doesn't try a held package again while its build is the same one that failed, so a download that times out doesn't cost minutes on every `kubaos package add`; a switch says it each time, and builds the package again once nixpkgs changes it. Every `kubaos update` tries all of them again, and so do `kubaos switch --retry-held` and "Try held packages again" in the Command menu, listed while a package is held; once a package builds it moves on, and the file goes with the last one. A package you just added that fails has no version to keep, so the switch stops right after the build and says so. A package your nixpkgs no longer has, or refuses, is never held: the switch tells you why it fails, and `kubaos package remove` takes it out. The first `add` on an older install adds `kubaos.stateDir = ./kubaos.d;` to your `home.nix`, after backing it up to `~/.local/state/kubaos/backups/home.nix.bak`. If your flake is under git, the command records each file it writes with `git add --intent-to-add` (and drops the ones it deletes from the index), so Nix sees them; it never commits.
- Unfree packages install like any other: `kubaos package add discord` (or spotify, slack, …) just works, and says `added discord (unfree)`; `kubaos try discord` works too. `kubaos package list` marks each unfree package `unfree`, and `--json` gives every package its `from` files and `unfree` (`true`, `false`, or `null` when it can't tell, such as for a name your nixpkgs doesn't have). Both ask your nixpkgs once per command (`nix eval` of `meta.unfree`): under a second usually, longer the first time after your nixpkgs moves. If that fails they say so and go on unmarked, unless unfree packages are off. For a free-only system, `kubaos package unfree off` writes `allow_unfree = false` to `kubaos.d/nixpkgs.toml` and switches; `kubaos package unfree` prints `on` or `off`. From then on your nixpkgs refuses unfree packages, `home.nix`'s too, and `kubaos package add` refuses one before it records or switches anything, naming the setting and `kubaos package unfree on`, which turns them back on; it refuses too when it can't check. `off` itself refuses while `kubaos.d/` lists an unfree package, and says which and how to remove it, since the switch would fail on it; an unfree package in your `home.nix` fails that switch instead, and `kubaos package unfree on` undoes it. A Suite's packages aren't checked when you add it. Your own `nixpkgs.config` in `home.nix` merges with KubaOS's, so with the setting off an `allowUnfreePredicate` of yours still lets in the packages it names.
- `kubaos suite add` installs a Suite: its toolchain, environment and editor settings, which load before yours in `~/.config/kubaos/editor/nvim/`, so your settings win. It writes `kubaos.d/suites/<name>.toml` and creates any file of yours it has an example for only if that file is missing. `kubaos suite remove` takes it all away again, shows the size of its caches and keeps them unless you pass `--purge-caches`, lists your files that mention the Suite, and never touches your projects. The Command menu does the same: each Suite is one result, found by the language's name, that installs it, or once installed configures it (type the version, and `on` or `off` for an extra; leave one empty to keep it) or removes it, in a terminal that shows the switch; and each "New <Suite> project…" asks for the project's name. `hide` in `~/.config/kubaos/menu/kotodama/user.toml` takes any of them out (`suite:go`, `suite-new:go:<scaffolder>`, `suites:update`, `suites:upgrade`).
- A Suite's tools are tracked one by one, each asked for at a major.minor (Node 24 as `24.22`, in `~/.config/mise/conf.d/kubaos-node.toml`). `kubaos suite update` moves each to its newest patch release and `kubaos suite upgrade` to its newest minor or major release (for a 0.x tool a minor release is an upgrade); the toolchain itself moves too, to the newest version the Suite offers, and the Suite's version with it (Node 24 → 26). Each lists the Suites with something newer, every tool `old → new`, and asks which (their numbers, Enter for all, `n` for none); name the Suites (`kubaos suite upgrade go`) or pass `--all` to skip the list. Both delete the versions nothing uses any more at once. Neither touches a project: a folder's `mise.toml` keeps the versions it pins, and so do they. `kubaos update` runs the update for every Suite and lists the upgrades waiting; "Update Suites…" and "Upgrade Suites…" in the Command menu open the list in a terminal. `--json` only lists what is newer.
- mise reads most of what it needs about a tool's releases from its own mirror, and asks GitHub's API for the rest. Without a token GitHub allows 60 of those calls an hour for everything on your connection, and a Suite command that runs out says so, with when the limit resets; the Suite is then back as it was. To lift the limit, give mise a token: `GITHUB_TOKEN=$(gh auth token) kubaos suite add go` for one command, or `export GITHUB_TOKEN=…` in your own shell settings for all of them (a token with no scopes is enough). mise also reads `MISE_GITHUB_TOKEN`, and the token `gh auth login` keeps in `~/.config/gh/hosts.yml` (when gh stores it there and not in the keyring); `mise token github` shows which one it uses. KubaOS never stores or asks for one.
- The Node Suite, `node`: Node 26, the active LTS, or 24 or 22 (`--version`), vtsls, and Bun (the `bun` extra, on unless you turn it off), through mise, each its own tool with its own version in `~/.config/mise/conf.d/kubaos-node.toml`: current upstream releases, not your nixpkgs's, which `kubaos suite show node` lists. A Suite installed before Node came from mise keeps its version and extras: the update that brings mise installs them. In Neovim, LazyVim's TypeScript and eslint extras on vtsls, eslint's server and the JavaScript debugger rather than Mason's copies; the debugger (js-debug) comes from Nix, since it ships as a VS Code extension rather than a program mise can install, and runs a `.ts` file under Node itself, which strips the types. `npm install -g` and `bun add -g` install into `~/.local/share/npm` and `~/.local/share/bun`, both on PATH, not into the folder of the Node or Bun mise activates, which the next patch update would delete. Both are defaults you can change from your own files: npm's is `prefix` in a global npmrc (`~/.config/npm/npmrc`, `NPM_CONFIG_GLOBALCONFIG`), which `prefix` in your `~/.npmrc` or a project's `.npmrc` overrides, and Bun's is `BUN_INSTALL`, which `[install]` `globalDir` and `globalBinDir` in your global bunfig, `~/.config/.bunfig.toml`, override; Bun's download cache is in `~/.local/share/bun/install/cache`. Pinning a project to another Node is `kubaos pin node 22` (Project pins, above), which writes `node = "22"` into the folder's `mise.toml`; a project's old `use suite node` line in its `.envrc` becomes that with the update. mise reads no `.nvmrc`, `.node-version` or `package.json` for Node unless you turn it on with `idiomatic_version_file_enable_tools = ["node"]` under `[settings]` in your `~/.config/mise/config.toml`; then those files pick a project's Node over the Suite's. `kubaos suite new node acme` makes a Node + TypeScript app (`src/index.ts`; `npm start` runs it, `npm run check` type-checks it with `tsc`), and `--with bun` a Bun app (`bun init`), each with the `node` or `bun` on PATH. Its caches are `~/.npm` and the two global folders.
- The Python Suite, `python`: uv, basedpyright, ruff and debugpy, each a mise tool at its own version (in `~/.config/mise/conf.d/kubaos-python.toml`), so `kubaos suite update` and `upgrade` move them one by one, and LazyVim's Python extra on them rather than Mason's. uv installs the Pythons and each project's `.venv`, so a project's Python is its `.python-version` (`uv python pin 3.12`), and the Suite has no versions or pins of its own; uv's Pythons are its own standalone builds and run as they are. `uv tool install` and `uv python install` put their commands in `~/.local/share/uv/bin`, on PATH; `home.sessionVariables.UV_TOOL_BIN_DIR` (and `UV_PYTHON_BIN_DIR`) in your `home.nix` moves them, and the rest of uv's settings are yours in `~/.config/uv/uv.toml`. Neovim's debugger starts debugpy's adapter, which runs your program on the project's `.venv` with its own debugpy, so the venv needs none. `vim.g.lazyvim_python_lsp = "pyright"` in your `options.lua` picks pyright instead, which Mason then installs with npm (from the Node Suite). `kubaos suite new python acme` runs the `uv init` on PATH. Its caches are `~/.cache/uv` and `~/.local/share/uv` (the Pythons and tools uv installed).
- The PHP Suite, `php`: PHP 8.5, or 8.4, 8.3 or 8.2 (`--version`), with Xdebug and composer, phpactor, php-cs-fixer and phpcs, and LazyVim's PHP extra. Xdebug starts only when asked: Neovim's "Launch current script" runs the file under the debugger, and "Listen for Xdebug" waits for a run with `XDEBUG_TRIGGER=1` set (a request with `?XDEBUG_TRIGGER=1`, a command, a test). `kubaos suite new php acme` makes a composer project (`composer.json` autoloading `src/`, and `index.php`), and `--with laravel` a Laravel app (`composer create-project laravel/laravel`). Its cache is `~/.cache/composer`. A pinned folder gets that version's PHP and a composer that runs on it.
- The proto + moon Suite, `proto`: proto, through mise, and moon through proto. proto is the current upstream release, asked for at `0.63` in `~/.config/mise/conf.d/kubaos-proto.toml`, and moves like any Suite's tool, with `kubaos suite update` and `kubaos suite upgrade`; that is the one way to move it. Don't run `proto upgrade`: it overwrites the proto in mise's folder and leaves another in `~/.local/share/proto/bin`, which proto's shims then run over mise's (deleting `proto` and `proto-shim` there and running `mise install --force aqua:moonrepo/proto` undoes it). A Suite installed before proto came from mise keeps its proto folder, and the update that brings mise installs proto and deletes such a leftover. proto is a version manager itself, so a project pins its tools, moon and proto among them, in its `.prototools` (`proto pin moon 2.6`), and the Suite has no versions or Project pins of its own. `proto install` in a project installs what it pins; a `proto` pin, like other settings that can run code, applies once you `proto trust` the folder, and runs with `proto run proto -- …` (plain `proto` stays the Suite's, since proto switches its own version only through its own shell hook, `proto activate`, which KubaOS leaves out: mise's is the shell's). Everything proto installs goes into `~/.local/share/proto` (`PROTO_HOME`). proto's shims (`~/.local/share/proto/shims`) come first on PATH, in a terminal and for what the launcher starts, ahead of every Suite's tools, so a tool a project pins in its `.prototools` (moon, or Node or Go) runs at that version in the project, and anywhere else, where proto finds no version, its shim runs the next one on PATH: a Suite's. A version pinned in proto's global config, `~/.local/share/proto/.prototools` (`proto pin --to global`), counts everywhere, over the Suite's; `proto unpin node --from global` hands it back. Only tools proto installed have a shim, and where proto finds no version a call through one costs about 50 ms more. Its defaults, both changed in your `home.nix`: `home.sessionVariables.PROTO_HOME` moves proto's folder and every path the Suite writes with it, and `PROTO_VERSION_CHECK` is `"0"`, since the check's advice is `proto upgrade`. In Neovim, LazyVim's YAML extra already checks `moon.yml` and `.moon/*.yml` against moon's schemas. `kubaos suite new proto acme` makes a moon workspace, with the git and proto on PATH: a git repository, a `.prototools` pinning moon (the version a parent folder pins, else the newest, which it installs) and `.moon/workspace.yml` from `moon init`. moon comes per workspace: outside one that pins it, `moon` asks you to pin a version, and `proto install moon --pin global` gives you one everywhere. Its cache is `~/.local/share/proto`.
- The wallpaper-depth Suite (`kubaos suite add wallpaper-depth`, off by default) puts the lock's clock behind the city on your own wallpapers. It installs `kubaos-depth` and the four models it runs, about 700 MB, which Nix fetches pinned. From then on, setting a still of your own (from `~/Pictures/wallpapers/` or anywhere else; not a video, and not one of KubaOS's sets, which ship their own) queues `kubaos-depth` on it, as a systemd user job at the lowest CPU and disk priority, `kubaos-depth-<md5 of the path>.service`. On battery the job waits until you plug in. A run takes about half a minute; the next login queues anything a logout stopped, and a picture done by the same version of the tool is never redone. Its log is in the journal (`journalctl --user -u 'kubaos-depth-*'`), and its results go into `~/.cache/kubaos/wallpapers/<md5 of the path>/`. Its settings are `~/.config/kubaos/desktop/wallpapers/depth.toml`, and while the Suite is installed the Command menu changes each at once ("wallpaper depth"), as `kubaos depth` does by hand: "Turn wallpaper depth off" (`kubaos depth off`) stops every run and leaves the lock's clock in front of your own wallpapers, KubaOS's keeping theirs, and "on" queues the current one again; "Redo this wallpaper's cut-out" (`redo`) runs it again even when it is done; "No cut-out on this wallpaper" (`skip`) stops its run, deletes its cut-out and keeps it off, shipped or your own, until "Cut this wallpaper out again" (`unskip`); "Set the lock's push" (`push 0.025`) is how far the wallpaper comes toward you as the lock comes up, 0 (still) to 0.05. `kubaos depth show` prints them. The skip list stays when the results are purged. `kubaos suite remove wallpaper-depth` takes the tool, the models and the hook away at the next switch; `--purge-caches` deletes the results too.
- A Project pin covers its folder and every folder below it: with `node = "22"` under `[tools]` in `~/Projects/acme/mise.toml`, `node --version` is 22 anywhere under `acme/`, and your installed version everywhere else. It is mise's own file, so you can write it by hand too, and mise reads the configs of every folder above you: a project inside `acme/` keeps the pin unless its own `mise.toml` names `node`, which then wins there. The Suite doesn't need to be installed. `kubaos pin` installs the version first and writes nothing when mise can't install it; it keeps the rest of the file, and a pin with options (`node = { version = "22", … }`) stays yours to edit. mise keeps a pinned version while the file pins it, through `kubaos suite update` and `upgrade`, which never touch a project's file; `kubaos unpin` removes the pin and deletes the version when nothing else uses it. Only a Suite whose toolchain comes from mise can be pinned. Nothing reads an `.envrc` line `use suite node 22` or `use bwenv myapp`: an update moves the ones under `~/Projects` to the folder's `mise.toml`, and `kubaos pins` names any left. For a project shared with people who don't run KubaOS, pin the toolchain in its own `flake.nix` and enter it with `nix develop`.

## Hacking on KubaOS

KubaOS itself is the root-owned checkout `/usr/share/kubaos`. To change it, clone it into `~/Projects/kubaos` and try a branch live on your own home with a **live preview**:

```sh
git clone https://github.com/SuplenC/kubaos.git ~/Projects/kubaos
kubaos switch --from ~/Projects/kubaos          # a checkout, by its folder
kubaos switch --from feature/issue-12-waybar    # or a branch: the worktree of ~/Projects/kubaos that has it
kubaos switch --release                         # back to the release this machine is on
```

`--from` first checks that your home evaluates with the checkout as KubaOS and refuses it, switching nothing, when it doesn't. Then it switches your home with your flake's `kubaos` input overridden to the checkout, as a queued switch job like any other. Your `flake.lock` stays as it is. The build sees the files git knows about, uncommitted changes to them included: `git add` new ones first.

While a preview is on:

- The bar shows a pill in the cold accent naming the branch, beside the workspaces. Its hint gives the commit and since when; a click opens the Command menu at "Back to the release", which runs `kubaos switch --release` in a terminal.
- `kubaos switch` alone is refused and names both ways on: `--from` the same checkout builds it again, with its latest changes, and `--release` goes back. A switch that `kubaos package` or `kubaos suite` queues keeps the preview.
- A second `--from` replaces the first, and says so. There is one preview at a time.
- `kubaos update`, `upgrade` and `rollback` switch back to the release first, once you've said yes and before they change anything, so no update runs on top of a preview.

A preview only changes what your home builds: the shell, Hyprland's config, the Command menu's KubaOS Extension, the configs and the packages of your home. The system stays the release's: apt packages, `system/`, migrations, the boot and the login screen. Try those through a branch's own install or update. `~/.local/state/kubaos/preview.json` records the preview on (`docs/CONTRACTS.md`, "Live previews").

## Daily commands

| Command | What |
|---|---|
| `home-manager switch --flake ~/.config/kubaos/home` | Apply your `home.nix` |
| `dot-theme set <image>` | Set a wallpaper (an image or a loop) and regenerate colors everywhere |
| `dot-theme next`, `prev`, `toggle-folder` | Cycle wallpapers (stills and loops), cycle the folders: the sets you picked, your own `~/Pictures/wallpapers` |
| `~/.config/kubaos/desktop/wallpapers/sets` | What the picker shows, one per line: a set's name for all of it, `<set>/<file>` for one wallpaper (every set in `/usr/share/kubaos/wallpapers` without the file). A set a new release brings shows up once you add it. The Command menu has one Item a set ("wallpaper sets", "Wallpaper set: Shinjuku") to show it whole or hide it, through `dot-theme show-set\|hide-set <set>`; the last set in the picker stays. `dot-theme all-sets` (Command menu: Show every wallpaper set) lists every set again |
| `dot-theme apply [--force]` | Regenerate from the current wallpaper; without `--force` it does nothing when no input changed (login runs it) |
| `kubaos cursor style dark\|accent\|classic`, `kubaos cursor size <16-96>` | The pointer: dark with a light outline, the wallpaper's accent, or plain Bibata black and white, and its size, in steps of 4. Applies at once and is kept in `~/.config/kubaos/desktop/cursor/cursor.toml`; the Command menu has both ("cursor") |
| `kubaos depth on\|off`, `kubaos depth redo\|skip\|unskip [<picture>]`, `kubaos depth push <0-0.05>`, `kubaos depth show` | Wallpaper depth, with the wallpaper-depth Suite: on or off for your own pictures, a picture's cut-out again, none on it, or back (the current wallpaper without one), and how far the wallpaper comes toward you as the lock comes up. Applies at once and is kept in `~/.config/kubaos/desktop/wallpapers/depth.toml`; the Command menu has them all ("wallpaper depth") |
| `kubaos autostart list`, `kubaos autostart on\|off <app>` | The startup apps: print the ones that start on login, or turn one on or off by its desktop id (`solaar` or `solaar.desktop`), for the next login. The Command menu has the same on every app ("Start on login") |
| `kubaos keyboard show`, `kubaos keyboard set us,it(intl)`, `kubaos keyboard add\|remove\|default <layout>`, `kubaos keyboard move <layout> <place>`, `kubaos keyboard list`, `kubaos keyboard accents [on\|off\|apply]` | Your keyboard layouts (`~/.config/kubaos/desktop/keyboard/keyboard.toml`), the first the default; Hyprland reloads after a change. A new default also goes to `/etc/default/keyboard` for the console and the disk prompt, through a root helper and pkexec, which may ask for your password. At most 4, and the last one stays; the Command menu has them all ("keyboard"). `list` prints every layout and variant by name; `accents` turns the Mac-style accents on Left Alt on or off |
| `dot-config apply` | Create missing files in `~/.config/kubaos` and rewrite the merged configs (bat, git ignore, fastfetch) from the defaults plus yours. Every `home-manager switch` runs it |
| `qs ipc show` | List the Quickshell IPC targets Hyprland binds call |
| `dot-hypr-record region\|window\|output [--audio] [--mic]` | Start or stop a recording (gpu-screen-recorder, `~/Videos/Recordings`); `replay` keeps the last 30 s, `replay save` writes them. Run `system/65-recorder.sh` once so monitor capture needs no password |
| `kubaos bitwarden setup`, `refresh`, `check` | Log in to Bitwarden and write SSH keys (public halves), Host blocks, git signing, gh token and project env from the vault; after a vault change, pull again; or just look. The Command menu has "Set up Bitwarden", Kōbō's Bitwarden card (server, login, folders, the SSH keys the vault gave, log out), and "Refresh from Bitwarden". `dot-bw-setup` is the old name, for one release |
| `kubaos bitwarden env pull <project>` | Refresh one project's env secrets in the keyring; `KUBAOS_BWENV` and its `_.source` in the project's `mise.toml` load them on `cd` (`docs/SECRETS.md`). `dot-bwenv` is the old name, for one release |
| `dot-u2f-enroll` | Enroll a FIDO2 key for sudo, polkit and the lock screen (`--list`, `--remove N`, `--test`) |

Secrets, Bitwarden and the YubiKey have their own page: [`docs/SECRETS.md`](SECRETS.md).

## Rust

The Rust Suite: `kubaos suite add rust` installs rustup, cargo-nextest, sccache and codelldb through mise, each its own tool with its own version in `~/.config/mise/conf.d/kubaos-rust.toml` (wild too, with the `wild` extra), and bacon from nixpkgs. It links rustup's proxies (`cargo`, `rustc`, `rustfmt`, `cargo-clippy`, …) and rust-analyzer into `~/.nix-profile/bin`, puts `~/.cargo/bin` on PATH for what `cargo install` builds, and turns on LazyVim's Rust extra (rustaceanvim, crates.nvim, and debugging with the Suite's codelldb, not Mason's). `kubaos suite new rust NAME` starts a binary in `~/Projects/NAME`; `--with lib` starts a library, and `--with workspace` a workspace under git whose members are `crates/*`, with a first library, `crates/NAME`. Each uses the `cargo` on PATH. `kubaos suite show rust` lists each tool with its version; `kubaos suite update` and `upgrade` move them, rustup included.

rustup owns the toolchains, in `~/.rustup`, and cargo keeps its home in `~/.cargo`: KubaOS sets no `RUSTUP_HOME`, `CARGO_HOME` or `RUSTUP_TOOLCHAIN`. The Suite has no versions: a project's `rust-toolchain.toml` pins its own (`[toolchain]` and `channel = "1.90"`), and rustup installs it the first time cargo runs there; everywhere else it's stable. mise brings rustup itself, not its own `rust`, which would set `RUSTUP_TOOLCHAIN` and so override that file. Adding the Suite downloads no toolchain: the first `cargo` or `rustc` does, once. Each toolchain comes with clippy and rustfmt (rustup's default profile), and the first start of rust-analyzer in a toolchain adds it, so the language server always matches the project's toolchain. rustup's self-update is off (`auto_self_update = "disable"` in `~/.rustup/settings.toml`): mise moves rustup, and `rustup update` moves the toolchains. bacon stays on nixpkgs's release: its own is one archive for every platform, which mise can't pick a binary from. A Suite installed before its tools came from mise keeps its extras: the update that brings mise installs them, turns rustup's self-update off unless your settings name it, and leaves the toolchains where they are. A rustup installed by hand from rustup.rs keeps its own copy in `~/.cargo/bin`, which comes first on PATH: delete `~/.cargo/bin/rustup` and the proxies beside it (`cargo`, `rustc`, `rustdoc`, `rustfmt`, `cargo-fmt`, `cargo-clippy`, `clippy-driver`, `cargo-miri`, `rust-analyzer`, `rust-gdb`, `rust-gdbgui`, `rust-lldb`, `rls`) to use the Suite's; the toolchains in `~/.rustup` stay.

The Suite's cargo defaults are in `~/.cargo/kubaos.toml`, which KubaOS writes: sccache as the rustc wrapper, and clang (apt) as the linker driver for x86_64 and aarch64 Linux, with mold (`-C link-arg=-fuse-ld=mold`), or wild with the extra. `~/.cargo/config.toml` is yours: the Suite creates it once with `include = ["kubaos.toml"]` and never writes to it again. What you set there wins over the defaults (`rustc-wrapper = ""` under `[build]` drops sccache, a `linker` under your `[target.…]` replaces clang, and your rustflags come after the Suite's, so your `-fuse-ld` or `--ld-path` wins); deleting the include drops them all. The environment wins over both: `RUSTC_WRAPPER=` skips sccache. Cargo before 1.95 skips the include, so a project pinned to an older toolchain builds with cargo's own defaults. After `kubaos suite remove rust`, `kubaos.toml` stays, empty, so your include still loads. sccache's cache is `~/.cache/sccache`, up to 10 GB; more in `home.nix` with `home.sessionVariables.SCCACHE_CACHE_SIZE = "30G";`. wild is the faster alternative, installed with the `wild` extra; `docs/ALTERNATIVES.md` measured 1.15x to 1.26x faster incremental rebuilds than mold.

Try wild in one project without switching the Suite: install it there with `mise use github:wild-linker/wild@0.11` (it writes the project's `mise.toml`), then, for one build:

```sh
CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS="-C link-arg=--ld-path=wild" cargo build
```

or for every build of that project, in its `.cargo/config.toml` (keep it out of git; teammates may not have wild):

```toml
[target.x86_64-unknown-linux-gnu]
rustflags = ["-C", "link-arg=--ld-path=wild"]
```

Cargo appends these flags to the global `-fuse-ld=mold`, and clang's `--ld-path` takes precedence over `-fuse-ld`, so wild links. Check with `readelf -p .comment target/debug/<bin> | grep -i wild`. Different rustflags mean a full rebuild the first time (cargo and sccache key on them).

Switch for good: `kubaos suite configure rust --extra wild` (`--no-extra wild` to go back to mold). With wild as the default, one build with mold is `CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS="-C link-arg=--ld-path=mold" cargo build` (the last `--ld-path` wins).

Benchmark on a project of yours, with a separate target dir per linker so they don't invalidate each other, and without sccache so clean builds aren't served from its cache:

```sh
cd ~/Projects/myapp
export RUSTC_WRAPPER=   # empty: cargo skips sccache
wild='CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS="-C link-arg=--ld-path=wild"'

# Incremental: touch the binary's crate, so the run is mostly linking.
hyperfine --warmup 2 --runs 10 --prepare 'touch src/main.rs' \
  -n mold 'cargo build -q -p myapp --target-dir target/bench-mold' \
  -n wild "$wild cargo build -q -p myapp --target-dir target/bench-wild"

# Clean: everything rebuilt; the linker is a small share of this.
hyperfine --runs 3 \
  --prepare 'cargo clean -q --target-dir target/bench-mold' \
  --prepare 'cargo clean -q --target-dir target/bench-wild' \
  -n mold 'cargo build -q -p myapp --target-dir target/bench-mold' \
  -n wild "$wild cargo build -q -p myapp --target-dir target/bench-wild"

rm -rf target/bench-mold target/bench-wild
```

`cargo build --timings` on the same two target dirs shows where the time goes.

Your Neovim settings for Rust go in `~/.config/kubaos/editor/nvim/plugins/rust.lua`, which the Suite creates with an example when it's missing. `kubaos suite remove rust` takes the Suite away and keeps `~/.rustup` (the toolchains), cargo's downloads (`~/.cargo/registry`, `~/.cargo/git`) and sccache's cache, showing their sizes; `--purge-caches` deletes them. What `cargo install` put in `~/.cargo/bin` stays.

## Go

The Go Suite: `kubaos suite add go` installs Go with gopls, gofumpt, goimports, golangci-lint and delve through mise, each its own tool with its own version in `~/.config/mise/conf.d/kubaos-go.toml`, puts `~/go/bin` on PATH for what `go install` builds, and turns on LazyVim's Go extra, which uses those tools instead of installing its own through Mason: diagnostics and completion from gopls, formatting with goimports and gofumpt, linting with golangci-lint, debugging with delve (nvim-dap-go). gofumpt, golangci-lint and delve are their projects' release builds; gopls and goimports have none, so mise builds them with the Suite's Go, about 20 seconds the first time. `kubaos suite new go NAME` starts a module called NAME in `~/Projects/NAME`, under git, with a main package, using the `go` on PATH.

Go 1.27 is the default; `kubaos suite add go --version 1.26` (or `configure`) picks another of the lines `kubaos suite show go` lists. A Suite installed before Go came from mise keeps its version: the update that brings mise installs Go and its tools at that line. Go and its tools are current upstream releases, not your nixpkgs's: `kubaos suite show go` lists each with its version. A terminal finds them through mise's hook; Neovim started from the launcher, scripts and anything else outside an interactive shell through mise's shims in `~/.local/share/mise/shims`, which are on the session's PATH.

Go's settings are yours: KubaOS sets no `GOPATH`, `GOBIN`, `GOFLAGS` or `GOTOOLCHAIN`, so `go env -w` works for each. With Go's default `GOTOOLCHAIN`, a `go.mod` asking for a newer Go than the Suite's makes go download that toolchain and run it, as it does everywhere; `go env -w GOTOOLCHAIN=local` makes it fail with a message instead, and then also stops a gopls that needs a newer Go than your line from building, so keep the Suite on the newest line. Pinning a project to another Go is `kubaos pin go 1.26` (Project pins, above), which writes `go = "1.26"` into the folder's `mise.toml`; a project's old `use suite go` line in its `.envrc` becomes that with `kubaos pins --migrate`. One default is KubaOS's, for mise: `go install` puts what it builds in `~/go/bin` (Go's own default), not in the folder of the Go mise activates, which the next patch update would delete. It is `go_set_gobin = false` in `~/.config/mise/conf.d/kubaos-go_defaults.toml`; `go_set_gobin = true` under `[settings]` in your `~/.config/mise/config.toml` brings mise's back.

Your Neovim settings for Go go in `~/.config/kubaos/editor/nvim/plugins/go.lua`, which the Suite creates with an example when it's missing. `kubaos suite remove go` deletes its mise file and, at once, the versions of Go and its tools nothing else asks for (a project's own `mise.toml` keeps its own); it keeps `~/go` (the module cache and what `go install` built), `~/.cache/go-build`, `~/.cache/gopls` and `~/.cache/golangci-lint`, showing their sizes; `--purge-caches` deletes them.

## Under the hood

For the people who care. The reasoning is in [`docs/PLAN.md`](PLAN.md), the interfaces between the parts in [`docs/CONTRACTS.md`](CONTRACTS.md).

- **Base:** Ubuntu Server 26.04 LTS ("resolute"), minimal, with snapd, cloud-init and the Ubuntu Pro adverts ripped out. apt owns the system (kernel, firmware, drivers, Hyprland, PAM) and the packages of the Apps catalog's apps that come from apt repositories. `/etc/os-release` says KubaOS where a person reads it and stays Ubuntu where apt and install scripts look.
- **Disk:** LUKS2, then btrfs with flat subvolumes (`@ @home @snapshots @log @cache @nix @docker @swap`), an 8 GiB swap file behind zswap that grows with more files as it fills, while the disk has room, a memory reserve for the desktop and systemd-oomd, so a build that fills RAM slows or ends before the compositor, the shell and audio do, snapper with timeline and apt pre/post snapshots, grub-btrfs so snapshots are bootable from GRUB.
- **Session:** autologin on tty1 after the LUKS unlock, zsh, `start-hyprland`. No display manager.
- **Compositor:** Hyprland 0.57 from `ppa:cppiber/hyprland`, held in apt at the versions `system/files/apt/preferences.d/kubaos-hyprland` pins, with a Lua config split into files (`config/hypr/`). Dwindle layout, Omarchy 4 keybinds moved to hjkl. hypridle locks after 5 min, turns screens off after 10, and suspends after 30 on battery only, unless you change them (`kubaos-idle`). Every toolkit is asked for Wayland first; an app that still runs through XWayland has a warning before its title in the bar, whose hint says so.
- **Shell:** KubaOS's own, written in QML on Quickshell v0.3.2 (pinned), in the structure of Caelestia: bar, notifications, OSD, control center, power menu, wallpaper picker, lock screen with password, fingerprint and security key in parallel. The Command menu is [Kotodama](https://github.com/SuplenC/kotodama), drawn by the shell in its colors.
- **User environment:** standalone home-manager (nixos-26.05) owns everything in `$HOME`. KubaOS's configs are read-only links from the store into `~/.config`, and yours live in `~/.config/kubaos` (above, "Make it yours"). Nix apps get the GPU through home-manager's `targets.genericLinux.gpu`.
- **Theming:** matugen (`scheme-fidelity`) turns the wallpaper into Material 3 colors and renders 22 files in `~/.local/state/theme/` for every consumer, the pointer included: Bibata, recoloured. Geist, M PLUS 1 for the Japanese bits, KubaOS Symbols (Tabler's outline icons, drawn as SVGs), Colloid icons (orange).
- **Terminal and dev:** Ghostty (foot as the fallback), tmux + tms, Neovim 0.12 (LazyVim), the Suites (Rust through rustup with sccache and clang + mold or wild, Go, and the others `kubaos suite list` shows), lazydocker, and from the Apps catalog Docker Engine, Chrome, Claude Code and T3 Code.
- **Secrets:** Bitwarden desktop's SSH agent (private keys never touch the disk; the app comes from the Apps catalog), `bw` for SSH Host blocks, git signing, the gh token and per-project env through mise. A FIDO2 security key with a fingerprint sensor (the YubiKey C Bio is the tested one) does sudo, polkit and the lock screen; the password stays as the fallback.
- **Hardware:** `tuxedo-drivers` and power-profiles-daemon (no TUXEDO Control Center), fprintd, bolt for the dock.
- **Install:** Kōbō, an iced app, on a casper live ISO, with the Rust engine (`kubaos-core`, also behind the `kubaos` CLI) running inside it. It unpacks a prebuilt image with `/nix` and the home-manager generation already inside, which is why it needs no network.

### Repo map

| Path | What |
|---|---|
| `flake.nix`, `flake.lock` | Inputs (nixpkgs 26.05, home-manager, Quickshell v0.3.2) and the `kuba@tuxedo` / `kuba@vm` outputs |
| `home/` | home-manager modules: packages, zsh, tmux plugins, GPU wiring, GTK/Qt theme, defaults and the user layer (`links.nix`) |
| `config/` | The defaults, one dir per app, linked read-only into `~/.config`: `hypr`, `quickshell`, `nvim`, `tmux`, `tms`, `ghostty`, `foot`, `fuzzel`, `matugen`, `ohmyposh`, `lazygit`, `yazi`, `btop`, `bat`, `bacon`, `git` |
| `scripts/` | `dot-*` commands, linked to `~/.local/bin` (`dot-theme`, `dot-config`, `dot-hypr-*` including screenshots and `dot-hypr-record`, `dot-u2f-enroll`, `dot-ssh-sk-new`, and `dot-bw-setup` and `dot-bwenv`, aliases of `kubaos bitwarden` for one release) |
| `user-layer/` | The starting files of `~/.config/kubaos`, grouped by area: each app's commonly changed settings, commented out with their defaults, and the maps (`README.md`) |
| `system/` | Ubuntu bootstrap scripts (`10-strip.sh` to `75-yubikey.sh`), the package manifest `packages.toml` and its reader `manifest.sh`, `apt-repo.sh` and `relink.sh`, which `kubaos update` runs, files for `/etc` |
| `crates/` | The Rust workspace (root `Cargo.toml`): `kubaos-core`, the engine, `kubaos-git`, the git it runs, `kubaos-cli`, the `kubaos` command, `kubaos-kobo`, Kōbō, `kubaos-cursor`, the pointer recoloured from the wallpaper, `kotodama-kubaos`, the Command menu's KubaOS actions and system toggles, `kubaos-files`, yazi in a terminal window and the Downloads tidy, `kubaos-bluetooth`, the Bluetooth pairing agent, `kubaos-automount`, the automount for removable drives and the photo import, `kubaos-launches`, which opens apps on the workspace they were launched from, and `kubaos-phone`, the phone link through KDE Connect |
| `install/` | Putting KubaOS on a machine: the payload build, the live ISO, the first-boot files and the engine's end-to-end test |
| `test/` | The Docker test harness (`test/run`) |
| `docs/` | `PLAN.md` (why), `INSTALL.md` (how), `CONTRACTS.md` and `INSTALL-INTERNALS.md` (interfaces), `SECRETS.md` (Bitwarden, security key), `TESTING.md`, `BRAND.md` (name and voice), `screenshots/` |

## Testing

Two benches, both on the x86_64 development machine.

- **`test/run`** (`just e2e`) builds an x86_64 Ubuntu 26.04 image with the repo's own `system/*.sh`, keeps the Nix store in a volume, and on every run does a real `home-manager switch` and the checks below. `test/run shots` starts a headless session with Quickshell for screenshots. Commands, caches and timings: [`docs/TESTING.md`](TESTING.md).
- **`test/vm/run`** drives QEMU on KVM: boots the live ISO, runs a headless install, boots the result, takes screenshots and snapshots. See [`docs/INSTALL-INTERNALS.md`](INSTALL-INTERNALS.md), "Test bench".

Verified in the harness's `ubuntu:26.04` container (user `kuba`, hostname `vm`, Nix installed with the official `--daemon` installer, daemon started by hand because there is no systemd):

- `system/10-strip.sh`, `20-base.sh`, `50-hyprland.sh` (the PPA's Hyprland) and `60-nix.sh` run clean; systemd, netplan and snapper steps skip themselves.
- `home-manager switch --flake .#kuba@vm` builds and activates; every file in `~/.config/<dir>` and `~/.local/bin/dot-*` is a link into the store.
- zsh login shell loads without errors (zoxide doctor quiet), PATH order, atuin Ctrl-R, mise's hook, oh-my-posh prompt, `.zprofile` sources the autostart snippet.
- `dot-theme apply` and `dot-theme set` write every file in `~/.local/state/theme/`; tmux, Neovim (LazyVim from the lockfile), Ghostty config validation and tms work with the real configs.
- PAM: through Nix's libpam (the same build Quickshell links), `qs-lock` accepts the right password and rejects a wrong one as a non-root user, using Ubuntu's `unix_chkpwd` linked to `/run/wrappers/bin`. Ubuntu's own modules don't load under Nix's libpam; details in `docs/INSTALL.md`.
- Secrets, against Vaultwarden 1.37 with the official `bw` 2026.10.0 (the standalone binary, sha256-checked by `70-bitwarden.sh`): `kubaos bitwarden setup` from logged-out to done (server prompt, password login, unlock), writes the `.pub` files, Host blocks (`ssh -G` picks the right `IdentityFile`), git signing (a commit verifies with "Good git signature" through an agent on `~/.bitwarden-ssh-agent.sock`) and keyring entries; rejects a vault field that tries to inject an ssh_config line; leaves no secret in plaintext under `$HOME`. a project's `mise.toml` loads 5 variables (multi-line PEM and shell metacharacters intact) on `cd` in zsh and unloads them on leave. The agent was OpenSSH's on Bitwarden's socket path (Bitwarden desktop needs a desktop session and its own unlock); gh login was tested only up to GitHub rejecting a fake token.
- Security key PAM without a key: `sudo`, `sudo-i` and `polkit-1` with the pam_u2f line accept the right password in about 50 ms, reject a wrong one, also with no mapping or no mapping file, and through sudo-rs. Under Nix's libpam, Ubuntu's `pam_u2f.so` fails ("Module is unknown": `libfido2.so.1` not found) and nixpkgs' through the root-owned link loads and fails in 17 ms with no key. The lock screen runs `qs-lock-u2f` every 4 s while locked, stops when the mapping goes away, and shows the hint.
- Hyprland 0.56.2 (nixos-unstable) runs the Lua config unchanged in a NixOS VM (QEMU, virtio-gpu, llvmpipe): `--verify-config` passes, windows round and blur, panels open over windows without resizing them. Slow without KVM, so only a few stills.
- Quickshell v0.3.2 from Nix loads the full config in headless sway (Mesa llvmpipe OpenGL) with no QML errors, and `qs ipc show` lists every contract target. Every panel, the lock screen and the terminal stack were screenshotted there (`docs/screenshots/README.md`).
- Screen recording: `dot-hypr-record` start/stop, the state file and the bar indicator (elapsed time, gone on stop), stopped through `qs ipc call recorder stop`, with wf-recorder under headless sway; gsr's failure path without a GPU ("Recording failed" notification, state back to idle); satty opens from `dot-hypr-screenshot edit`. `system/65-recorder.sh` installs the setcap'd helper and is idempotent, but Docker refuses to exec a file capability, so gsr's KMS capture, VA-API encoding, region crop at scale 1.5 and replay need the laptop.

Needs the real machine: LUKS + Btrfs subvolumes and the rollback drill, Hyprland 0.57 from the PPA (amd64 only), the Lua config under a real compositor, GPU wiring (`non-nixos-gpu-setup`), fingerprint reader, tuxedo-drivers and power profiles, a dock with external monitors, lid and idle behaviour.

## Known limitations

- Smoothness at a high refresh rate, Hyprland's blur behind the shell and the workspace animations can only be judged on the machine.
- Fingerprint unlock in the Quickshell lock screen is untested: no reader in a container. nixpkgs' `pam_fprintd.so` loads and answers like Ubuntu's does without a reader. It's off now (`Settings.fingerprint`); hyprlock is the fallback.
- Untested without hardware: a real FIDO2 touch (sudo, polkit, lock screen), Bitwarden desktop's SSH agent and its polkit unlock (amd64 only), and `bw` with real two-step login. `bw` can't do FIDO2 two-step login; `kubaos bitwarden setup --login apikey` is the way in for a key-only account (`docs/SECRETS.md`).
- The in-shell polkit agent is off; hyprpolkitagent is the agent until the Quickshell one is tested on the machine.
- On ARM machines the session runs nixpkgs' Hyprland: the PPA is amd64 only, and Ubuntu's own build, 0.53, can't read the Lua config.
- grub-btrfs is built from source (not packaged for 26.04) and isn't tracked by dpkg.
- The official Nix installer has no uninstaller; the manual steps are in `docs/INSTALL.md`.

## Credits

- [Omarchy](https://omarchy.org) for the keybinds, per-screen workspaces (`config/hypr/workspaces.lua` adapts its `monitor-workspaces.lua`, MIT) and the idea that installing a desktop should take one stick and a few minutes.
- [Caelestia](https://github.com/caelestia-dots/shell) for the shell's structure and its Material 3 motion. No code was taken; the shell here is written from scratch.
- [Quickshell](https://quickshell.org), [Hyprland](https://hyprland.org), [matugen](https://github.com/InioX/matugen), [home-manager](https://github.com/nix-community/home-manager) and Ubuntu, which do the actual work.
- The wallpapers are by Pema G. Lama, Alex Knight, Jezael Melgoza, Marek Okon, Manuel Cosentino, LoboStudio Hamburg, ayumi kubo, Letian Zhang and Lucius Hunter on Unsplash, and Bobby Brown on Pexels (each set's `CREDITS.md` in [SuplenC/kubaos-wallpapers](https://github.com/SuplenC/kubaos-wallpapers)).
- Built with Claude. Kuba made the calls; the robots typed.

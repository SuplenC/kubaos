# KubaOS

A personal Ubuntu + Nix + Hyprland desktop OS: Ubuntu owns the system, home-manager owns `$HOME`, Quickshell is the desktop shell.

## Configuration layers

**Defaults**:
The configuration KubaOS ships for an app, read-only on the machine and replaced whole by every update.
_Avoid_: Shipped config, base config

**User layer**:
The user's own per-app overrides in `~/.config/kubaos`, grouped by area (desktop, terminal, editor, tools, menu), loaded after the **Defaults** and never written by an update.
_Avoid_: Local config, overrides

**User flake**:
The user's own home-manager flake, which takes KubaOS as an input and adds the user's packages.
_Avoid_: Home config, dotfiles

**Live preview**:
The user's home built from a KubaOS checkout (a branch's worktree) instead of the release the machine is on, by `kubaos switch --from`, until `kubaos switch --release` or an update takes it back; the system stays the release's.
_Avoid_: Dev mode, test build, override

**Package manifest**:
The one list of KubaOS's apt packages, `system/packages.toml`, which the install and every update read, so the machine's apt packages follow the release as its Nix packages do.
_Avoid_: Package list, base packages

**Held package**:
A package of the user's own list (`kubaos.d/packages.toml`, a **Suite**'s packages) that a switch couldn't build, kept at the version the home had while the rest of the home switches. A switch builds it again only once its build changes, every update and "Try held packages again" build it again regardless, and it stops being held once it builds.
_Avoid_: Pinned package, skipped package; apt's holds (`apt-mark hold`), which are a **Package group**'s and another thing

**Package group**:
A named set of the **Package manifest**'s packages for one feature (the file manager, Hyprland, the security key); an optional one the user can turn off or on for good.
_Avoid_: Feature flag, bundle

**Catalog**:
The few essential apps KubaOS knows how to install well, one manifest each in `apps/`, each from one verified source; everything else the user installs themselves.
_Avoid_: App store, software center, repository

**App**:
One entry of the **Catalog**, picked by the user in `~/.config/kubaos/apps.toml` and installed, kept up to date and removed by KubaOS (`kubaos app`).
_Avoid_: Package (an app may be several), program

**Release**:
An **App**'s vendor's newest release, which its `.deb` or download is installed from: where it is found and where the digest each file is held to comes from (`[release]` in its manifest), never a version or hash in the repository. The journal records the release an install took.
_Avoid_: Pin (KubaOS's own parts are pinned; an app's download isn't), bump

**Curated set**:
The packages KubaOS builds and pins itself, which move only with a KubaOS release.
_Avoid_: KubaOS packages, pinned packages

**Secret store**:
The user's password manager as KubaOS sees it: one way to fetch a named secret, whichever password manager is behind it.
_Avoid_: Vault, Bitwarden (as the general term), keyring

**KubaOS CLI**:
The `kubaos` command, which does the actual work of changing a KubaOS machine: updates, rollbacks, **Suites**.
_Avoid_: Kōbō, manager, helper scripts

**Kōbō**:
The graphical front end to the **KubaOS CLI** (工房, "workshop"): it walks the user through putting KubaOS on a machine and, afterwards, through tasks like adding **Suites** and setting up projects. The work itself is always done by the engine behind the CLI, which Kōbō runs in its own process.
_Avoid_: Installer, setup app

## Command menu

**Command menu**:
The single searchable menu, opened with `SUPER+Space`, through which the user finds and runs anything: apps, system controls, KubaOS actions, packages and **Suites**.
_Avoid_: Launcher, spotlight, palette

**Kotodama**:
The standalone, KubaOS-independent program KubaOS ships as its **Command menu**; it knows nothing about KubaOS, which reaches it only through **Extensions**.
_Avoid_: Calling KubaOS's extensions part of Kotodama

**Extension**:
A separately running program that contributes items, **Actions** and **Views** to the **Command menu**; KubaOS's own features arrive as extensions like anyone else's.
_Avoid_: Plugin, module, provider

**Action**:
Something the user can do to a result in the **Command menu**; every result has one primary action and may have more.
_Avoid_: Command, handler

**View**:
A screen the **Command menu** pushes on top of the search, such as a list, a form, a detail pane or a progress display.
_Avoid_: Page, panel, mode

## Suites

**Suite**:
An optional, KubaOS-managed setup that the user can install, configure and later remove whole: one programming language or platform, covering toolchain, editor integration, environment and scaffolding, or a feature heavy enough to be optional, such as wallpaper depth.
_Avoid_: Toolchain, language pack, dev environment

**Project pin**:
A per-folder choice of a **Suite**'s version that applies to that folder and everything below it, overriding the globally installed version. It is the Suite's main tool in the folder's `mise.toml` (`node = "22"`).
_Avoid_: Local version, override, `.tool-versions`

## Workspace

**Projects root**:
The folder (`~/Projects` by default) where the user's projects live, new projects are scaffolded, and **Project pins** are typically set.
_Avoid_: Workspace, code folder

**Scripts root**:
The folder (`~/Scripts` by default) of the user's own executable scripts, each of which the **Command menu** offers to run.
_Avoid_: Bin folder, snippets

## Screens

**Desk position**:
Where a screen stands on the desk: the laptop panel, or the externals numbered 1, 2 and on. A screen pinned to a **Workspace group** stands at that group's number; the others are counted from the left by Hyprland's layout, passing over the numbers of groups that pin a screen. A workspace group belongs to a desk position, so any screen standing at position 1 shows position 1's group.
_Avoid_: Slot, monitor index, pairing

**Workspace group**:
A **Desk position**'s workspaces 1-10, a block of Hyprland ids owned by that position whatever screen stands there; while no screen holds the position its group waits on the primary screen under the same numbers, shown apart in the bar. The user can pin screens to a group by description, in `desktop/workspaces/groups.toml` of the **User layer**, and give it a name: a pinned screen shows its group wherever it is plugged in, the first listed winning when two of a group's screens are; the laptop panel can be pinned too, and holds no group while its lid is closed.
_Avoid_: Group (Hyprland's tabbed windows), merged workspaces, guests

**Overview**:
The shell's full-screen view of every workspace of every **Workspace group**, on every screen at once, where windows and workspaces are carried between workspaces, groups and screens.
_Avoid_: Exposé, Mission Control, workspace switcher

## Devices

**Phone link**:
KubaOS's link between the laptop and the user's phone through KDE Connect: the clipboard and files both ways, and ringing the phone. Off until the user sets up a phone; nothing listens for phones until then.
_Avoid_: KDE Connect (as the feature's name), phone sync

## Network

**Proxy**:
KubaOS's one switch for the work network: a profile of up to four parts (IT's VPN, the work DNS, an HTTP proxy or PAC file, the company's root certificate), which go up together or not at all and never on by themselves.
_Avoid_: VPN for the whole switch (the VPN is one part), work mode

**VPN**:
The Proxy's tunnel: IT's WireGuard `.conf` or OpenVPN `.ovpn`, its type read from the file at the import, its secrets in the vault and the keyring. WireGuard and OpenVPN are its types, never its name.
_Avoid_: WireGuard or OpenVPN for the part itself, tunnel config

## Power

**Power stop**:
One of the five fixed positions of the power slider, Super Saver, Power Saver, Balanced, Performance and Max Performance, each defined across every layer of the machine on top of one of power-profiles-daemon's three profiles. Each power source (battery, plugged in) remembers the stop last picked on it.
_Avoid_: Power profile (power-profiles-daemon's own three), power mode, power plan

## Design

**Button bar**:
The row of buttons that ends a surface (a dialog, a form), holding a **Protagonist** group and, if any, an **Antagonist** group, each with one lead.
_Avoid_: Action bar, footer buttons, dialog buttons

**Protagonist**:
A button bar's button that goes forward: Save, Save as, Copy and close. The protagonists sit at the end, their lead last, the one Enter presses.
_Avoid_: Action, primary button, confirm button

**Antagonist**:
A button bar's button that backs out or throws away: Cancel, Close, Delete. The antagonists sit at the start, their lead first, the one Esc presses; one that destroys something is never the lead.
_Avoid_: Dismiss button, secondary button, cancel button

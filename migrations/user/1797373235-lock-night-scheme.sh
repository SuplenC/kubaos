#!/usr/bin/env bash
# lock-night-scheme: the lock screen draws in the wallpaper's night scheme, colors-night.json, which
# dot-theme renders beside colors.json. A home themed before there was one has none until dot-theme
# next renders, at the next login, and its lock draws in the day's colours until then: this renders
# it now. dot-theme reloads only what runs, so it is safe outside a session; a failure leaves it to
# the next login rather than stopping the update.
# kubaos update runs it once, as the user, after the home-manager switch; KUBAOS_USER_FLAKE is their flake,
# under bash -euo pipefail from the new release's checkout (KUBAOS_DIR). Exiting
# non-zero stops the update; it runs again on the next one, so make it safe to rerun.
# shellcheck source=migrations/lib.sh
source "$KUBAOS_DIR/migrations/lib.sh"

state="$HOME/.local/state/theme"
theme="$HOME/.local/bin/dot-theme"

[[ -e $state/colors.json && ! -e $state/colors-night.json && -x $theme ]] || exit 0
"$theme" apply ||
  echo "lock-night-scheme: dot-theme apply failed, so the lock keeps the day's colours until the next login renders colors-night.json" >&2

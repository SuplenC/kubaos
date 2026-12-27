#!/usr/bin/env bash
# power-menu-quit-anyway: the polkit rule that lets an admin at the machine
# reboot or power off past the apps' blocking locks, on a machine installed
# before it. The power menu's Quit anyway asks logind to skip the locks once
# the screen is dark; since systemd 257 a `block` lock holds its own user too,
# and without the rule polkit would want a password nothing is left to ask for.
# kubaos update runs it once, as root, after apt and before the home-manager switch,
# under bash -euo pipefail from the new release's checkout (KUBAOS_DIR). Exiting
# non-zero stops the update; it runs again on the next one, so make it safe to rerun.
# shellcheck source=migrations/lib.sh
source "$KUBAOS_DIR/migrations/lib.sh"
# shellcheck source=system/lib.sh
source "$KUBAOS_DIR/system/lib.sh"

install_leave_rule

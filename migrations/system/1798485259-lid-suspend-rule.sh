#!/usr/bin/env bash
# lid-suspend-rule: closing the lid suspends even while an app holds a sleep
# block. The session's lid handling suspends past block inhibitors, as logind's
# own does, and the polkit rule lets it do so without an admin's password
# behind a closed lid. install_lid_rule installs the rule beside logind's lid
# policy.
# kubaos update runs it once, as root, after apt and before the home-manager switch,
# under bash -euo pipefail from the new release's checkout (KUBAOS_DIR). Exiting
# non-zero stops the update; it runs again on the next one, so make it safe to rerun.
# shellcheck source=migrations/lib.sh
source "$KUBAOS_DIR/migrations/lib.sh"
# shellcheck source=system/lib.sh
source "$KUBAOS_DIR/system/lib.sh"

install_lid_rule

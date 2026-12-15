#!/usr/bin/env bash
# connectivity-check-gnome: NetworkManager's internet check asks GNOME's
# endpoint, served from a nearby CDN location, instead of Ubuntu's, whose
# answers were sometimes dropped on the way. A single dropped answer moved the
# traffic from the cable to Wi-Fi and back, breaking open connections.
# install_connectivity_check rereads the configuration without touching a
# connection.
# kubaos update runs it once, as root, after apt and before the home-manager switch,
# under bash -euo pipefail from the new release's checkout (KUBAOS_DIR). Exiting
# non-zero stops the update; it runs again on the next one, so make it safe to rerun.
# shellcheck source=migrations/lib.sh
source "$KUBAOS_DIR/migrations/lib.sh"
# shellcheck source=system/lib.sh
source "$KUBAOS_DIR/system/lib.sh"

install_connectivity_check

#!/usr/bin/env bash
# network-logging: NetworkManager logs the internet check, the default route,
# addresses, DHCP and Wi-Fi in detail (install_network_logging), on a machine
# installed before system/20-base.sh shipped it, so a switch between the cable
# and Wi-Fi can be explained from the journal. It applies at once, without
# restarting NetworkManager.
# kubaos update runs it once, as root, after apt and before the home-manager switch,
# under bash -euo pipefail from the new release's checkout (KUBAOS_DIR). Exiting
# non-zero stops the update; it runs again on the next one, so make it safe to rerun.
# shellcheck source=migrations/lib.sh
source "$KUBAOS_DIR/migrations/lib.sh"
# shellcheck source=system/lib.sh
source "$KUBAOS_DIR/system/lib.sh"

install_network_logging

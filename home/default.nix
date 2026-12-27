{
  pkgs,
  username,
  ...
}:
{
  imports = [
    ./links.nix
    ./audio.nix
    ./automount.nix
    ./bluetooth.nix
    ./cli.nix
    ./clock.nix
    ./counters.nix
    ./dev.nix
    ./desktop.nix
    ./files.nix
    ./idle.nix
    ./launches.nix
    ./power.nix
    ./proxy.nix
    ./menu.nix
    ./phone.nix
    ./secrets.nix
    ./session.nix
    ./setup.nix
    ./shell.nix
    ./state.nix
    ./suites.nix
    ./sysmon.nix
    ./terminal.nix
    ./theme.nix
    ./updates.nix
    ./weather.nix
  ];

  home = {
    inherit username;
    homeDirectory = "/home/${username}";
    stateVersion = "26.05";
  };

  programs.home-manager.enable = true;
  # home-manager's changelog of its own options, printed after every switch
  # (kubaos update included). KubaOS pins home-manager and handles its changes,
  # so the count only grows and means nothing to the user.
  news.display = "silent";

  # Ubuntu, not NixOS: session vars, XDG_DATA_DIRS, GPU drivers (see desktop.nix).
  targets.genericLinux.enable = true;
  xdg.enable = true;
  fonts.fontconfig.enable = true;

  nix = {
    package = pkgs.nix;
    settings.experimental-features = [
      "nix-command"
      "flakes"
    ];
  };
}

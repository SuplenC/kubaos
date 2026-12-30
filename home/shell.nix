# zsh: KubaOS's shell, with oh-my-zsh, fzf, atuin, mise, zoxide and the
# oh-my-posh prompt.
#
# programs.zsh writes ~/.zshrc, ~/.zshenv and ~/.zprofile. Order of
# programs.zsh.initContent (lower runs first):
#   540   the session variables and PATH entries the login didn't have
#   550   the init cache (_kubaos_init, below); mise's first hook-env starts
#   800   oh-my-zsh (plugins: git, no theme), compinit from a cached dump
#   900   FZF_CTRL_R_COMMAND="" (keeps fzf off Ctrl-R)
#   910   fzf (Ctrl-T, Alt-C)
#   1000  aliases, oh-my-posh
#   1010  mise's hook, atuin (Ctrl-R)
#   1890  the Proxy's variables, while it is on
#   1900  the user layer's zshrc (~/.config/kubaos/terminal/zsh/zshrc)
#   1950  the greeting: fastfetch in a new Ghostty window
#   2000  zoxide as `cd`, last, so `zoxide doctor` stays quiet
#
# The harness's zsh_start check fails when an interactive start goes over its
# budget. The tools' init scripts and the completion dump are cached in
# ~/.cache/kubaos/zsh; deleting that folder is always safe.
#
# PATH entries live in home.sessionPath, not here: ~/.local/bin and cargo's in
# dev.nix, each installed Suite's in its module under suites/; mise's shims are
# the session variables' last line, below. mise's hook is the exception: before
# each prompt it puts the tools of the Suites' mise fragments
# (~/.config/mise/conf.d/kubaos-*.toml) and of the folder's own mise.toml (its
# Project pins) at the front of PATH, ahead of ~/.nix-profile/bin, so a tool's
# own commands are never shadowed by a Nix one of the same name, and sets the
# folder's [env]. It is the only directory hook: direnv isn't installed, since
# mise calls running the two together unsupported (both rewrite PATH). A
# project with a flake devshell runs `nix develop`.
#
# Only an interactive zsh runs the hook, so a program started any other way
# (Neovim from the launcher, a script, `zsh -c`) finds a Suite's tools through
# mise's shims: the shims folder is on the session's PATH, ahead of
# ~/.nix-profile/bin (config/hypr/env.lua keeps that order in the graphical
# session), and the hook leaves it behind its own entries. A shim runs mise,
# which picks the version the folder's configs ask for.
{
  config,
  kubaosPkgs,
  pkgs,
  lib,
  ...
}:
let
  userLayer = import ./user-layer.nix { configHome = config.xdg.configHome; };
  # The apps' folders relative to the user layer: zsh reads them under
  # $XDG_CONFIG_HOME at run time.
  inherit (userLayer) apps;

  # A tool's `init zsh` output is cached in a file named after a hash of the
  # command, store path included, so an update or new flags write a new file
  # and the old one is never read again.
  cachedInit =
    name: argv:
    let
      command = lib.escapeShellArgs argv;
      key = builtins.substring 0 16 (builtins.hashString "sha256" command);
    in
    "_kubaos_init ${name}-${key} ${command}";

  addMissingVariables = lib.concatStringsSep "\n" (
    lib.mapAttrsToList (name: value: "[[ -v ${name} ]] || ${config.lib.shell.export name value}") (
      lib.filterAttrs (_: value: value != null) config.home.sessionVariables
    )
  );

  omp = lib.getExe pkgs.oh-my-posh;
  # The suffix names the script's format (each print given the config), so
  # scripts cached in an older one are never sourced again.
  ompKey = builtins.substring 0 16 (builtins.hashString "sha256" "${omp}-print-config");
  mise = lib.getExe kubaosPkgs.mise;
  # `mise activate zsh` writes the PATH it was run with into its first two
  # lines; cached, they would bring back that PATH in every later shell. The
  # rest is the same for every shell. Its `_mise_hook --force`, which sets
  # PATH and the folder's [env] from mise's configs as the shell starts,
  # becomes `_kubaos_mise_first`, which takes the run started at order 550.
  # mise's shims folder, as mise finds it: under MISE_DATA_DIR when that is
  # set, else XDG_DATA_HOME's mise.
  miseShims = "\${MISE_DATA_DIR:-\${XDG_DATA_HOME:-$HOME/.local/share}/mise}/shims";
  miseActivate = pkgs.writeShellScript "mise-activate-zsh" ''
    set -euo pipefail
    ${mise} activate zsh | ${lib.getExe pkgs.gnused} -e '/^export __MISE_ORIG_PATH=/d' -e '/^export PATH=/d' \
      -e 's/^_mise_hook --force$/_kubaos_mise_first/'
  '';
in
{
  # mise is the curated set's, so only a KubaOS release moves it.
  home.packages = [
    pkgs.oh-my-posh
    kubaosPkgs.mise
  ];

  # XDG_CONFIG_HOME and friends come from xdg.enable (default.nix).
  home.sessionVariables.EDITOR = "nvim";
  # After the session variables' end, where targets.genericLinux sources
  # Nix's nix.sh, which puts ~/.nix-profile/bin first: home.sessionPath would
  # land behind it. hm-session-vars runs once a session, so this prepends once.
  home.sessionVariablesExtra = lib.mkAfter ''
    export PATH="${miseShims}:$PATH"
  '';

  # A shim is a link to the mise that made it, a store path. mise remakes the
  # shims of the tools it installs or prunes, but not when a release moves
  # mise itself, so the switch remakes them all: 40 ms, nothing downloaded. A
  # mise config it can't read fails the reshim, not the switch.
  home.activation.miseReshim = lib.hm.dag.entryAfter [ "writeBoundary" ] ''
    if [[ -d "${miseShims}" ]]; then
      (cd / && run ${mise} reshim) ||
        warnEcho "mise reshim failed: run it once mise's config reads again"
    fi
  '';

  programs.zsh = {
    enable = true;
    # Keep ~/.zshrc in $HOME (newer home-manager defaults to ~/.config/zsh).
    dotDir = config.home.homeDirectory;

    autosuggestion.enable = true;

    oh-my-zsh = {
      enable = true;
      plugins = [ "git" ];
      theme = ""; # oh-my-posh draws the prompt
      # oh-my-zsh audits every $fpath folder and runs a full compinit at each
      # start: 12 ms of the 51 ms an interactive start took in the harness.
      # The audit is off, and the `compinit` oh-my-zsh calls is this
      # function: it trusts the dump (-C) and rebuilds it once a day.
      # oh-my-zsh deletes the dump itself when $fpath changes, so a new
      # completion folder shows at the next start. `autoload -U compinit` in
      # oh-my-zsh.sh leaves an already defined function alone.
      extraConfig = ''
        ZSH_DISABLE_COMPFIX=true
        ZSH_COMPDUMP="$_kubaos_zsh_cache/zcompdump-$ZSH_VERSION"
        function compinit() {
          unfunction compinit
          autoload -Uz compinit
          local -a fresh=($ZSH_COMPDUMP(N.mh-24))
          if (( $#fresh )); then
            compinit -C -d "$ZSH_COMPDUMP"
            return
          fi
          [[ -d $_kubaos_zsh_cache ]] || mkdir -p -- "$_kubaos_zsh_cache"
          rm -f -- "$ZSH_COMPDUMP" "$ZSH_COMPDUMP.zwc"
          compinit -i -d "$ZSH_COMPDUMP"
        }
      '';
    };

    # Your own aliases go in the user layer's zshrc, which `zshrc` opens.
    shellAliases = {
      zshrc = "nvim ${userLayer.dir "zsh"}/zshrc";
      # `clear` alone leaves tmux's scrollback, so in a tmux pane (every
      # project the Command menu opens) the old output is still a scroll
      # away. Outside tmux there is no history to clear, and no error to show.
      wipe = "clear && { [[ -z $TMUX ]] || tmux clear-history; }";
    };

    initContent = lib.mkMerge [
      # hm-session-vars.sh runs once, at login, and every terminal inherits
      # the login's environment, so a switch that adds a variable or a PATH
      # entry (a new Suite) would show only at the next login. Here an
      # interactive shell adds what it lacks and leaves what is set alone.
      # Before order 550, which hands PATH to mise.
      (lib.mkOrder 540 ''
        () {
          local -a missing=(${lib.concatMapStringsSep " " (dir: ''"${dir}"'') config.home.sessionPath})
          missing=(''${missing:|path})
          (( $#missing )) || return 0
          # Beside ~/.local/bin, a session PATH entry every login has, so they
          # stay behind mise's shims and ~/.nix-profile/bin, as in a login.
          local -i at=''${path[(i)$HOME/.local/bin]}
          path=($path[1,at-1] $missing $path[at,-1])
        }
        ${addMissingVariables}
      '')

      # Forking oh-my-posh, atuin, fzf, mise and zoxide for their init
      # scripts cost 7 ms of each start in the harness. `_kubaos_init NAME
      # CMD...` sources NAME's cached output of CMD, and runs CMD to write it
      # when the file is missing or empty.
      (lib.mkOrder 550 ''
        typeset -g _kubaos_zsh_cache="''${XDG_CACHE_HOME:-$HOME/.cache}/kubaos/zsh"
        function _kubaos_init() {
          local file="$_kubaos_zsh_cache/$1.zsh"
          shift
          if [[ ! -s $file ]]; then
            [[ -d $_kubaos_zsh_cache ]] || mkdir -p -- "$_kubaos_zsh_cache"
            # HAZARD: write a temporary file and rename it. Two shells
            # starting at once would otherwise source each other's half.
            if ! "$@" >|"$file.$$"; then
              rm -f -- "$file.$$"
              eval "$("$@")"
              return
            fi
            mv -f -- "$file.$$" "$file"
          fi
          source "$file"
        }

        # The hook-env run mise's activation starts the shell with (order
        # 1010) is mise's whole cost at start, about 20 ms, nearly all of it
        # mise's own start-up. Started here, it runs beside oh-my-zsh,
        # compinit, fzf and oh-my-posh instead of after them. It is given the
        # variables the activation exports before its own run, since mise
        # keeps a hash of every MISE_* variable in the session it writes, and
        # a different one makes the next prompt's hook a full run.
        typeset -g _kubaos_mise_path=$PATH _kubaos_mise_pwd=$PWD
        exec {_kubaos_mise_fd}< <(MISE_SHELL=zsh __MISE_ORIG_PATH=''${__MISE_ORIG_PATH:-$PATH} \
          __MISE_ZSH_PRECMD_RUN=0 __MISE_ZSH_CHPWD_RAN=0 \
          exec ${mise} hook-env --shell-pid $$ -s zsh --force)
        # The activation calls this where mise's own script runs the hook.
        # HAZARD: the run's output is only right for the PATH and folder it
        # started with: mise puts its entries ahead of that PATH, and an
        # entry added since would be lost. The hook runs again when either
        # changed.
        function _kubaos_mise_first() {
          local out
          if [[ $PATH == "$_kubaos_mise_path" && $PWD == "$_kubaos_mise_pwd" ]]; then
            IFS= read -r -d ''' -u $_kubaos_mise_fd out
            eval "$out"
          else
            _mise_hook --force
          fi
          exec {_kubaos_mise_fd}<&-
          unset _kubaos_mise_fd _kubaos_mise_path _kubaos_mise_pwd
          unfunction _kubaos_mise_first
        }
      '')

      # Keeps fzf off Ctrl-R (atuin owns it). home-manager 26.05 has no option
      # for this; fzf's key-bindings.zsh skips Ctrl-R when it is set but empty.
      (lib.mkOrder 900 ''
        export FZF_CTRL_R_COMMAND=""
      '')

      # Where fzf's own module would run `fzf --zsh`.
      (lib.mkOrder 910 ''
        if [[ $options[zle] = on ]]; then
          ${cachedInit "fzf" [
            (lib.getExe config.programs.fzf.package)
            "--zsh"
          ]}
        fi
      '')

      ''
        function y() {
          local tmp="$(mktemp -t "yazi-cwd.XXXXXX")" cwd
          command yazi "$@" --cwd-file="$tmp"
          IFS= read -r -d ''' cwd < "$tmp"
          [ "$cwd" != "$PWD" ] && [ -d "$cwd" ] && builtin cd -- "$cwd"
          command rm -f -- "$tmp"
        }

        # Wallpaper theme files from dot-theme (~/.local/state/theme). Each
        # tool reads its file at start; only set the variables when the file
        # exists, because lazygit refuses to start with a missing config.
        _dot_theme="$HOME/.local/state/theme"
        [[ -r $_dot_theme/fzf ]] && export FZF_DEFAULT_OPTS_FILE="$_dot_theme/fzf"
        # The user layer (~/.config/kubaos, docs/CONTRACTS.md) goes last, so it wins.
        _dot_user="''${XDG_CONFIG_HOME:-$HOME/.config}/kubaos"
        () {
          local -a lg=("''${XDG_CONFIG_HOME:-$HOME/.config}/lazygit/config.yml")
          [[ -r $_dot_theme/lazygit.yml ]] && lg+=("$_dot_theme/lazygit.yml")
          [[ -r $_dot_user/${apps.lazygit}/config.yml ]] && lg+=("$_dot_user/${apps.lazygit}/config.yml")
          (( $#lg > 1 )) && export LG_CONFIG_FILE="''${(j:,:)lg}"
        }
        [[ -r $_dot_user/${apps.bacon}/prefs.toml ]] && export BACON_PREFS="$_dot_user/${apps.bacon}/prefs.toml"
        # oh-my-zsh exports LS_COLORS (dircolors) and eza lets it override
        # ~/.config/eza/theme.yml; keep LS_COLORS for ls, fd and completion.
        function eza() { LS_COLORS= command eza "$@"; }
        function glow() {
          local style="$HOME/.local/state/theme/glow.json"
          if [[ -r $style ]]; then command glow -s "$style" "$@"; else command glow "$@"; fi
        }

        # oh-my-posh: themed config from dot-theme if present, else the static
        # one. The init runs once per shell. Run again, it wraps the Space and
        # Backspace widgets a second time, around zsh-autosuggestions' own
        # wrappers, and the two then call each other until zsh stops at
        # FUNCNEST. It needn't run again: each print is given the config
        # (_dot_omp_cache) and reads it afresh, so `dot-theme set` shows at the
        # next prompt. The hook before each prompt only switches to the themed
        # config once dot-theme has written it. The init script is cached by
        # oh-my-posh store path, config file and mtime, less the line that
        # exports the session id, which must differ from shell to shell.
        zmodload -F zsh/stat b:zstat
        function _dot_omp_init() {
          local cfg="$_dot_theme/ohmyposh.toml"
          [[ -r $cfg ]] || cfg="$HOME/.config/ohmyposh/config.toml"
          typeset -g _dot_omp_cfg=$cfg
          (( ''${+_dot_omp_ready} )) && return
          typeset -g _dot_omp_ready=1
          local -a st
          zstat -A st +mtime -- "$cfg" 2>/dev/null || st=(0)
          local file="$_kubaos_zsh_cache/omp-${ompKey}-''${cfg:t:r}-$st[1].zsh"
          if [[ ! -s $file ]] && ! _dot_omp_cache "$cfg" "$file"; then
            eval "$(${omp} init zsh --config "$cfg")"
            return
          fi
          export POSH_SESSION_ID="$(</proc/sys/kernel/random/uuid)"
          source "$file"
        }
        # _dot_omp_cache CONFIG FILE: write oh-my-posh's init script for
        # CONFIG to FILE, replacing the one for the config's older mtime.
        # oh-my-posh keeps the config in a cache under the init's session id,
        # and every print looks it up there; a fresh id finds nothing and
        # gets oh-my-posh's default theme. So each print and stream call is
        # given the config itself, and a script left without it isn't kept.
        function _dot_omp_cache() {
          setopt local_options pipefail
          [[ -d $_kubaos_zsh_cache ]] || mkdir -p -- "$_kubaos_zsh_cache"
          rm -f -- "$_kubaos_zsh_cache"/omp-*-''${1:t:r}-*.zsh(N)
          ${omp} init zsh --print --config "$1" |
            sed -e '/^export POSH_SESSION_ID=/d' \
              -e 's/\([$]_omp_executable"\{0,1\} \(print [a-z$]*\|stream\)\)/\1 --config="$_dot_omp_cfg"/' >|"$2.$$" &&
            grep -q -- '--config="$_dot_omp_cfg"' "$2.$$" &&
            mv -f -- "$2.$$" "$2" || { rm -f -- "$2.$$"; return 1; }
        }
        _dot_omp_init
        precmd_functions=(_dot_omp_init ''${precmd_functions:#_dot_omp_init})
      ''

      # Where the atuin module puts its hook.
      (lib.mkOrder 1010 ''
        ${cachedInit "mise" [ miseActivate ]}
        if [[ $options[zle] = on ]]; then
          ${cachedInit "atuin" (
            [
              (lib.getExe config.programs.atuin.package)
              "init"
              "zsh"
            ]
            ++ config.programs.atuin.flags
          )}
        fi
      '')

      # The Proxy's http_proxy and the like, which `kubaos-proxy on` writes
      # and `off` removes (crates/kubaos-proxy). A shell started before the
      # switch keeps what it had.
      (lib.mkOrder 1890 ''
        [[ -r $XDG_RUNTIME_DIR/kubaos-proxy/env ]] && source "$XDG_RUNTIME_DIR/kubaos-proxy/env"
      '')

      # The user layer's zshrc, after everything but the greeting and zoxide,
      # so it wins.
      (lib.mkOrder 1900 ''
        [[ -r $_dot_user/${apps.zsh}/zshrc ]] && source "$_dot_user/${apps.zsh}/zshrc"
      '')

      # The greeting: fastfetch with the logo in the shell a new Ghostty
      # window opens. Never in tmux, Neovim, SSH, `zsh -c`, a shell started
      # from another, or when the output isn't a terminal; a `ghostty -e`
      # window runs its command, not this shell. SHLVL can't tell a nested
      # shell here: Hyprland's environment, which systemd hands on to the
      # Ghostty service, already holds SHLVL=1. So the greeting exports
      # KUBAOS_GREETING=0, and every shell started below it skips. Off for
      # good with `dot-greeting off`, which writes
      # ~/.config/kubaos/terminal/zsh/no-greeting, or with KUBAOS_GREETING=0 in the
      # environment or the user layer's zshrc, which runs just before.
      (lib.mkOrder 1950 ''
        if [[ $TERM_PROGRAM == ghostty && -z $ZSH_EXECUTION_STRING && -t 1
          && -z $TMUX$NVIM$SSH_CONNECTION$SSH_TTY && $KUBAOS_GREETING != 0
          && ! -e $_dot_user/${apps.zsh}/no-greeting ]]; then
          export KUBAOS_GREETING=0
          ${lib.getExe pkgs.fastfetch} --config "${config.xdg.configHome}/fastfetch/greeting.jsonc"
        fi
      '')

      # Must be the very last thing in ~/.zshrc.
      (lib.mkOrder 2000 (
        cachedInit "zoxide" (
          [
            (lib.getExe config.programs.zoxide.package)
            "init"
            "zsh"
          ]
          ++ config.programs.zoxide.options
        )
      ))
    ];

    # Autologin on tty1 starts Hyprland. The snippet is owned by system/
    # and must be the last thing in ~/.zprofile.
    profileExtra = lib.mkOrder 2000 ''
      source ${../system/files/hyprland-autostart.zsh}
    '';
  };

  # Colors: FZF_DEFAULT_OPTS_FILE (generated, see initContent above).
  programs.fzf =
    let
      # Hidden files, but not the noise: VCS dirs, Rust and JS build output.
      fd = "${lib.getExe pkgs.fd} --hidden --follow --exclude .git --exclude target --exclude node_modules";
    in
    {
      enable = true;
      # Initialised from the cache in initContent, where the module would.
      enableZshIntegration = false;
      defaultCommand = "${fd} --type f";
      defaultOptions = [
        "--height=60%"
        "--layout=reverse"
        "--border=rounded"
        "--info=inline-right"
        "--prompt='❯ '"
        "--pointer=▌"
        "--marker=▌"
      ];
      fileWidgetCommand = "${fd} --type f";
      fileWidgetOptions = [
        "--preview '${lib.getExe pkgs.bat} --color=always --style=numbers,changes --line-range=:300 {}'"
        "--preview-window 'right,60%,border-left'"
      ];
      changeDirWidgetCommand = "${fd} --type d";
      changeDirWidgetOptions = [
        "--preview 'LS_COLORS= ${lib.getExe pkgs.eza} --tree --level=2 --icons --color=always {}'"
      ];
    };

  programs.atuin = {
    enable = true;
    # Initialised from the cache in initContent, with these flags.
    enableZshIntegration = false;
    flags = [ "--disable-up-arrow" ];
    # Colors from the wallpaper theme: themes/matugen.toml below.
    settings.theme.name = "matugen";
  };
  # Generated by dot-theme; a dangling link until the first run, and atuin
  # falls back to its plain theme meanwhile.
  xdg.configFile."atuin/themes/matugen.toml".source =
    config.lib.file.mkOutOfStoreSymlink "${config.home.homeDirectory}/.local/state/theme/atuin.toml";

  programs.zoxide = {
    enable = true;
    # Initialised from the cache at the end of initContent (the module's own
    # hook runs at order 851, before fzf/atuin/oh-my-posh).
    enableZshIntegration = false;
    options = [
      "--cmd"
      "cd"
    ];
  };
}

# `qml-specimen`: the QML specimen (qml/specimen/) laid out headless with Qt's
# `qml` runtime, the Qt Quickshell loads, at every supported scale, light and
# dark. The fonts are kubaos-ui's own and the whole M PLUS 1 a KubaOS machine
# installs, which an app's kana or kanji initial draws in, and nothing else, so
# a page measures and draws the same on every machine and in the build sandbox.
#
#   qml-specimen frames DIR   each part's frame of the components page as
#                             DIR/components-PART-MODE-SCALEx.json, and the parts' names in the
#                             order they were laid out as DIR/components-MODE-SCALEx.parts
#   qml-specimen shell-frames DIR
#                             the "Shell only" page's, as DIR/shell-only-PART-MODE-SCALEx.json
#                             and DIR/shell-only-MODE-SCALEx.parts
#   qml-specimen shots DIR    each part of both pages as DIR/PAGE-PART-MODE-SCALEx.png
#   qml-specimen self-test    checks a shot's render can't reach the desktop session
#
# A page is laid out a part at a time (`main.qml`): PART is `head`, the page's header (the
# components page's with the bar above it), a section's title in lower case with hyphens
# (`components-icon-buttons-dark-1x.json`), or, in the frames only, `gaps`: the header with the
# last two sections under it, so the gaps between them are held too. A render is one page at one
# scale and mode, its parts one after another; the renders run side by side, as many as the free
# memory holds as each starts, and at most QML_SPECIMEN_JOBS. Each fails when a part doesn't
# compile, two parts share a name, one pass over a part arranges a layout more than twice, or
# the QML engine prints a message, a warning included, but those `warningsHeld` lists.
#
# The frames are laid out on Qt's offscreen platform, which needs nothing but Qt. Its software
# renderer draws no shader effects, so the shots are drawn the way the shell's are
# (test/shots/shots): in a private headless sway, by the scene graph's GL renderer on Mesa's
# llvmpipe, which draws the shadows, the glass's blur and its highlight as the shell does.
#
# `kubaos-specimen parity DIR` holds the frames to the iced page's parts, box for box
# (crates/checks.nix, design-parity), and `kubaos-specimen mockup` the mockups to both.
{
  lib,
  qt6,
  sway-unwrapped,
  mesa,
  imagemagick,
  coreutils,
  writeShellApplication,
  writeText,
  mplus-outline-fonts,
  kubaos-components,
}:
let
  specimen = lib.fileset.toSource {
    root = ../..;
    fileset = lib.fileset.unions [
      ./main.qml
      ./Components.qml
      ./ShellOnly.qml
      ./sections
      ./shell
      # The clock's card and its words, which the Clock card section draws from the shots' stand-ins.
      ../../config/quickshell/modules/clock/ClockCard.qml
      ../../config/quickshell/modules/clock/words.js
      ../../test/shots/fakes/qs/services/stand-in.js
      # The time-keeping pill's parts and the sheet's inside, which the Time-keeping section draws.
      ../../config/quickshell/modules/timekeeping/PillPart.qml
      ../../config/quickshell/modules/timekeeping/TimeKeepingBody.qml
      ../../config/quickshell/modules/timekeeping/RingBlock.qml
      ../../config/quickshell/modules/timekeeping/ThingRow.qml
      ../../config/quickshell/modules/timekeeping/LapsBlock.qml
      ../../config/quickshell/modules/timekeeping/keeping.js
      # The icons the Dialogs section's callers show.
      ../../crates/kubaos-kobo/assets/logo/kubaos-mark.svg
      # The picture the notifications' samples carry, and the Backdrops section's, with Kōbō's sign.
      ../../crates/kubaos-kobo/assets/wallpaper.jpg
      ../../crates/kubaos-kobo/assets/wallpaper-blur.jpg
      ../../crates/kubaos-kobo/assets/logo/kubaos-sign-1024.png
      ../../design/mockups/src/assets/apps/steam.svg
      # The icons the IconTile's samples show.
      ../../branding/png/kubaos-icon-128.png
      ../../design/mockups/src/assets/icon-tile
      # The depth pictures' wallpapers.
      ../../design/mockups/src/assets/lock
      # The control center's radio wells, which its samples draw as the shell does.
      ../../config/quickshell/modules/controlcenter/RadioTab.qml
      ../../config/quickshell/modules/controlcenter/ConnectForm.qml
      # The power menu's card, the blocker in it, the dark with the boot splash's sign, and the
      # moves and words they play, which the Power menu section draws.
      ../../config/quickshell/modules/powermenu/PowerCard.qml
      ../../config/quickshell/modules/powermenu/PowerTile.qml
      ../../config/quickshell/modules/powermenu/PowerBlocker.qml
      ../../config/quickshell/modules/powermenu/PowerSplash.qml
      ../../config/quickshell/modules/powermenu/room.js
      ../../config/quickshell/modules/powermenu/facts.js
      (lib.fileset.fileFilter (file: lib.hasPrefix "sign-" file.name) ../../system/files/plymouth/kubaos)
      # The Audio panel's inside and the bar's audio pills, which their sections draw as the shell does.
      ../../config/quickshell/modules/audio/AudioView.qml
      ../../config/quickshell/modules/audio/AppRow.qml
      ../../config/quickshell/modules/bar/BarItem.qml
      ../../config/quickshell/modules/bar/PillCircle.qml
      ../../config/quickshell/modules/bar/MuteView.qml
      ../../config/quickshell/modules/bar/PlayingView.qml
      # The apps the audio samples play from.
      ../../design/mockups/src/assets/apps/chromium.svg
      ../../design/mockups/src/assets/apps/discord.svg
      ../../design/mockups/src/assets/apps/firefox.svg
      ../../design/mockups/src/assets/apps/spotify.svg
      ../../design/mockups/src/assets/apps/strawberry.svg
      ../../design/mockups/src/assets/apps/vscode-insiders.svg
    ];
  };
  # HAZARD: nixpkgs' `makeFontsConf` also lists the user's and the system's font directories and
  # /etc/fonts/conf.d. Outside the sandbox Qt then draws mono text in another, proportional font
  # from those, so the frames and the screenshots differ from iced's. The whole M PLUS 1 is the
  # initials' family (`font.family.jp_names`), as on a KubaOS machine and in the shots.
  fonts = writeText "kubaos-ui-fonts.conf" ''
    <?xml version="1.0"?>
    <!DOCTYPE fontconfig SYSTEM "urn:fontconfig:fonts.dtd">
    <fontconfig>
      <dir>${../../crates/kubaos-ui/assets/fonts}</dir>
      <dir>${mplus-outline-fonts.githubRelease}/share/fonts</dir>
    </fontconfig>
  '';
  plugins = lib.makeSearchPath "lib/qt-6/plugins" [
    qt6.qtbase
    qt6.qtsvg
    qt6.qtdeclarative
    qt6.qtwayland
    # WebP: the wallpapers' cut-outs and plates.
    qt6.qtimageformats
  ];
  imports = lib.makeSearchPath "lib/qt-6/qml" [
    qt6.qtdeclarative
    kubaos-components
  ];
  # What one render holds at its peak, in MB, measured over a page's parts at 2x: they are laid
  # out one at a time, each taken down before the next. A frame's layout of the components page
  # holds about 0.7 GB and one of the shell-only page up to 1.9 GB; a shot also holds the band it
  # draws in, and the shell's lock screen, the tallest part, takes one to 3 GB. How many renders
  # run at once comes from these and the free memory, not from the cores: several agents' runs
  # share one machine, and renders sized by the cores alone can take all of its memory.
  frameMegabytes = 800;
  shellFrameMegabytes = 1900;
  shotMegabytes = 3100;
  # Messages from the QML engine a render may print, as extended regular expressions, while the
  # parts that print them are another piece's to fix. Any other fails the render.
  warningsHeld = writeText "qml-specimen-warnings-held" (lib.concatMapStrings (w: w + "\n") [
  ]);
in
writeShellApplication {
  name = "qml-specimen";
  runtimeInputs = [ coreutils ];
  text = ''
    usage() {
      echo "usage: qml-specimen frames DIR | qml-specimen shell-frames DIR | qml-specimen shots DIR | qml-specimen self-test" >&2
      exit 2
    }
    what=''${1:-}
    [[ $what == self-test && $# -eq 1 ]] || [[ ($what == frames || $what == shell-frames || $what == shots) && $# -eq 2 ]] || usage

    # A part is grabbed in bands this many logical pixels tall, their margins with them: llvmpipe's
    # textures are at most 16384 device pixels a side, and a tall part at 2x is taller. A part with
    # its margins inside one band is one band, and most are. The margin, round a part laid out for
    # its frame too, is more than a hint or a tooltip reaches past its control. Multiples of 4, so a
    # band's edge falls on a device pixel at every scale.
    band=4000
    margin=256

    # beside RUNNING: how many renders may run at once now, RUNNING of them already started: those
    # and as many more as the memory free now holds (MemAvailable), at most one a core and at most
    # QML_SPECIMEN_JOBS when it is set, at least one. Asked again before each render starts, as the
    # machine's other work takes and gives back memory while this one runs.
    beside() {
      local free n cores each=${toString frameMegabytes}
      [[ $what != shell-frames ]] || each=${toString shellFrameMegabytes}
      [[ $what != shots ]] || each=${toString shotMegabytes}
      free=$(awk '$1 == "MemAvailable:" { print int($2 / 1024) }' /proc/meminfo)
      cores=$(nproc)
      n=$(($1 + ''${free:-0} / each))
      ((n <= cores)) || n=$cores
      [[ -z ''${QML_SPECIMEN_JOBS:-} ]] || ((n <= QML_SPECIMEN_JOBS)) || n=$QML_SPECIMEN_JOBS
      ((n >= 1)) || n=1
      echo "$n"
    }

    # ended LOG PID: waits for PID, a render, to end, and ends it once LOG says it has reported
    # every part (`parts done`): nothing Qt says while it takes the page down is read. A render
    # past its deadline is ended too, and the parts it didn't report fail it below. A part fails
    # on its own when it doesn't compile, settle or hold still; the deadline is for whatever else
    # waits for ever, a grab that never comes back. A render of the components page's frames takes
    # about a minute; one of the shell's surfaces' frames, at 2x beside three others, past ten, and
    # a shot's up to a quarter of an hour on a busy machine.
    deadline=600
    [[ $what == frames ]] || deadline=2400
    ended() {
      local log=$1 pid=$2 started=$SECONDS
      while kill -0 "$pid" 2>/dev/null; do
        # The render opens LOG in its own shell, so the first look can come before it exists.
        if grep -qs 'parts done [0-9]*$' "$log"; then
          kill "$pid" 2>/dev/null || true
          break
        fi
        if ((SECONDS - started > deadline)); then
          echo "qml-specimen: the render was still running after $deadline s" >>"$log"
          kill "$pid" 2>/dev/null || true
          break
        fi
        sleep 0.5
      done
      wait "$pid" 2>/dev/null || true
    }

    # isolated SCALE LOG CMD...: runs CMD in a private headless sway, from an emptied environment:
    # Qt, Mesa and the fonts, a private home and runtime dir, and that sway's socket, its output
    # in LOG, and ends it as `ended` does. Nothing of the desktop's (WAYLAND_DISPLAY,
    # HYPRLAND_INSTANCE_SIGNATURE, DISPLAY, the D-Bus session) reaches it. The sway and the runtime
    # dir go when it ends, however it ends: a render or a sway that is gone already fails its kill,
    # which must not end the trap before the rest of it. It is run in a shell of its own, `&` or
    # `( )`: its traps are that shell's, so the kill that ends the shell reaches them.
    isolated() {
      scale=$1
      log=$2
      shift 2
      rt=$(mktemp -d "''${TMPDIR:-/tmp}/qml-specimen.XXXXXX")
      sway=
      render=
      trap 'if [[ -n $render ]]; then kill "$render" 2>/dev/null || true; fi; if [[ -n $sway ]]; then kill "$sway" 2>/dev/null || true; wait "$sway" 2>/dev/null || true; fi; rm -rf "$rt"' EXIT
      trap 'exit 130' INT TERM
      # The window is up to a band tall and may be taller than the output; sway would otherwise
      # hold a floating window to the output's size.
      printf '%s\n' 'output HEADLESS-1 resolution 1600x1000 scale 1' 'default_border none' \
        'default_floating_border none' 'floating_maximum_size -1 x -1' \
        'for_window [app_id=".*"] floating enable' >"$rt/config"
      clean=(
        env -i
        HOME="$rt" PATH="${lib.makeBinPath [ coreutils ]}" LANG=C.UTF-8 TZ=UTC
        XDG_RUNTIME_DIR="$rt" FONTCONFIG_FILE=${fonts} XDG_CACHE_HOME="$rt/cache"
        LIBGL_ALWAYS_SOFTWARE=1 GALLIUM_DRIVER=llvmpipe LP_NUM_THREADS="$threads"
        __EGL_VENDOR_LIBRARY_FILENAMES=${mesa}/share/glvnd/egl_vendor.d/50_mesa.json
        LIBGL_DRIVERS_PATH=${mesa}/lib/dri
      )
      "''${clean[@]}" WLR_BACKENDS=headless WLR_RENDERER=pixman WLR_LIBINPUT_NO_DEVICES=1 \
        ${lib.getExe sway-unwrapped} -c "$rt/config" >"$rt/sway.log" 2>&1 &
      sway=$!
      for _ in $(seq 400); do
        [[ -S $rt/wayland-1 ]] && break
        sleep 0.05
      done
      if [[ ! -S $rt/wayland-1 ]]; then
        echo "qml-specimen: the private sway didn't start:" >&2
        cat "$rt/sway.log" >&2
        exit 1
      fi
      # Qt's swap of a picture for its `@2x` file is off, as shell.qml turns it off for the shell.
      "''${clean[@]}" WAYLAND_DISPLAY="$rt/wayland-1" QT_QPA_PLATFORM=wayland QSG_RENDER_LOOP=basic \
        QT_WAYLAND_DISABLE_WINDOWDECORATION=1 QT_FORCE_STDERR_LOGGING=1 QT_SCALE_FACTOR="$scale" \
        QT_HIGHDPI_DISABLE_2X_IMAGE_LOADING=1 QML_XHR_ALLOW_FILE_READ=1 QT_PLUGIN_PATH=${plugins} NIXPKGS_QT6_QML_IMPORT_PATH=${imports} \
        "$@" >"$log" 2>&1 &
      render=$!
      ended "$log" "$render"
      render=
    }

    # frame SCALE LOG CMD...: lays a page out with CMD on Qt's offscreen platform, its output in LOG,
    # without the desktop's own Qt settings (a platform theme, a style, its scaling, its QML
    # imports), which would change what is laid out, and ends it as `ended` does. Each part's frame
    # is one line, whole once `parts done` follows it. Run with `&`, as `isolated` is.
    frame() {
      scale=$1
      log=$2
      shift 2
      export QT_QPA_PLATFORM=offscreen
      export QT_PLUGIN_PATH=${plugins}
      export NIXPKGS_QT6_QML_IMPORT_PATH=${imports}
      export FONTCONFIG_FILE=${fonts}
      export QT_FORCE_STDERR_LOGGING=1
      export QML_XHR_ALLOW_FILE_READ=1
      # As shell.qml has it: no picture swapped for its `@2x` file.
      export QT_HIGHDPI_DISABLE_2X_IMAGE_LOADING=1
      export HOME=''${HOME:-$(mktemp -d)}
      export XDG_RUNTIME_DIR=''${XDG_RUNTIME_DIR:-$(mktemp -d)}
      unset WAYLAND_DISPLAY DISPLAY QML_IMPORT_PATH QML2_IMPORT_PATH QT_QPA_PLATFORMTHEME \
        QT_STYLE_OVERRIDE QT_QUICK_CONTROLS_STYLE QT_AUTO_SCREEN_SCALE_FACTOR QT_SCREEN_SCALE_FACTORS \
        QT_ENABLE_HIGHDPI_SCALING QT_FONT_DPI
      : >"$log"
      QT_SCALE_FACTOR=$scale "$@" >>"$log" 2>&1 &
      render=$!
      trap 'kill "$render" 2>/dev/null || true' EXIT
      trap 'exit 130' INT TERM
      ended "$log" "$render"
    }

    # Runs `env` in a render's place with the desktop's session variables set, and holds what it
    # sees to the render's own.
    self_test() {
      local report bad=0 out
      out=$(mktemp -d)
      (WAYLAND_DISPLAY=wayland-1 HYPRLAND_INSTANCE_SIGNATURE=live DISPLAY=:0 \
        DBUS_SESSION_BUS_ADDRESS=unix:path=/live QS_CONFIG_PATH=/live isolated 1 "$out/env" env)
      report=$(<"$out/env")
      rm -rf "$out"
      if grep -E '^(HYPRLAND_INSTANCE_SIGNATURE|DISPLAY|QS_[A-Z_]*|SWAYSOCK|DBUS_SESSION_BUS_ADDRESS)=' <<<"$report"; then
        bad=1
      fi
      local rt way home
      rt=$(sed -n 's/^XDG_RUNTIME_DIR=//p' <<<"$report")
      way=$(sed -n 's/^WAYLAND_DISPLAY=//p' <<<"$report")
      home=$(sed -n 's/^HOME=//p' <<<"$report")
      [[ $rt == */qml-specimen.* ]] || { echo "runtime dir is $rt" >&2; bad=1; }
      [[ $way == "$rt/wayland-1" ]] || { echo "WAYLAND_DISPLAY is $way" >&2; bad=1; }
      [[ $home == "$rt" ]] || { echo "HOME is $home" >&2; bad=1; }
      [[ ! -e $rt ]] || { echo "the private runtime dir $rt was left behind" >&2; bad=1; }
      if ((bad)); then
        echo "qml-specimen: self-test failed" >&2
        exit 1
      fi
      echo "qml-specimen: self-test passed: no session variable of the desktop reaches a shot's render, and its home, runtime dir and sway are its own and removed after"
    }
    threads=1
    if [[ $what == self-test ]]; then
      self_test
      exit 0
    fi

    dir=$2
    mkdir -p "$dir"
    dir=$(cd "$dir" && pwd)

    # A render lays its page's parts out one after another. The renders run side by side, as many
    # as the free memory holds, the shots' rasterisers sharing the cores out among them.
    # The cores are shared out by the renders the memory holds as they start, and none runs beyond
    # that count however much memory frees later.
    first=$(beside 0)
    threads=$((($(nproc) + first - 1) / first))
    work=$(mktemp -d "$dir/.qml-specimen.XXXXXX")
    trap 'kill $(jobs -p) 2>/dev/null || true; wait; rm -rf "$work"' EXIT
    mkdir "$work/joined"
    pages=(components)
    case $what in
    shell-frames) pages=(shell-only) ;;
    # The shell's surfaces take the longest to draw, so they start first.
    shots) pages=(shell-only components) ;;
    esac
    renders=()
    for page in "''${pages[@]}"; do
      for scale in 1 1.25 1.5 2; do
        for mode in dark light; do
          renders+=("$page $mode-''${scale}x")
          while running=$(jobs -rp | wc -l) && ((running >= first || running >= $(beside "$running"))); do
            wait -n || true
          done
          log=$work/$page-$mode-''${scale}x.log
          if [[ $what != shots ]]; then
            frame "$scale" "$log" ${qt6.qtdeclarative}/bin/qml ${specimen}/qml/specimen/main.qml \
              -- 1280 "$mode" "$page" "$margin" &
          else
            isolated "$scale" "$log" ${qt6.qtdeclarative}/bin/qml ${specimen}/qml/specimen/main.qml \
              -- 1280 "$mode" "$page" "$margin" "$work/$page-$mode-''${scale}x" "$band" &
          fi
        done
      done
    done
    wait || true

    # join PNG PX BANDS...: the bands, top to bottom, their margins cut off, cut to the part's size
    # PX in device pixels, as PNG: a part in one band is that band, cut. The picture is made in the
    # work directory and moved to PNG whole, so a join that fails leaves no PNG, half-written or
    # from an earlier run, and its log says why.
    join() {
      local png=$1 px=$2 width step cut band_png joined
      shift 2
      joined=$work/joined/''${png##*/}
      local -a pieces=()
      width=''${px%x*}
      step=$(((band - 2 * margin) * width / 1280))
      cut="''${width}x$step+0+$((margin * width / 1280))"
      for band_png in "$@"; do
        pieces+=("(" "$band_png" -crop "$cut" +repage ")")
      done
      # A tall part's picture outgrows a render: past the limits, ImageMagick keeps its pixels in
      # the work directory rather than in memory.
      MAGICK_TEMPORARY_PATH=$work ${lib.getExe' imagemagick "magick"} -limit memory 512MiB -limit map 512MiB \
        -limit height 400KP "''${pieces[@]}" -append -crop "$px+0+0" \
        +repage -alpha off -define png:exclude-chunks=date,time "$joined" 2>"$joined.log" &
      # A join runs with `&`, in a shell of its own, and the runner's kill on its way out reaches
      # that shell alone: it passes the kill on to ImageMagick, which would go on writing into the
      # work directory. `magick` is the shell's, not the function's: the trap runs after the
      # function has returned.
      magick=$!
      trap 'kill "$magick" 2>/dev/null || true; wait "$magick" 2>/dev/null || true' EXIT
      trap 'exit 130' INT TERM
      wait "$magick" && mv "$joined" "$png"
    }

    written=()
    warned=0
    slowest=0
    slowest_part=
    for render in "''${renders[@]}"; do
      read -r page at <<<"$render"
      name=$page-$at
      log=$work/$name.log
      count=$(sed -n 's/^.*parts done \([0-9]*\)$/\1/p' "$log")
      if [[ -z $count ]]; then
        echo "qml-specimen: $name didn't report every part:" >&2
        grep -v 'frame {' "$log" >&2 || true
        exit 1
      fi
      frames=$(grep -c 'frame {' "$log" || true)
      if ((frames != count)); then
        echo "qml-specimen: $name reported $frames frames of its $count parts" >&2
        exit 1
      fi
      # The parts' names in the order they were laid out. A part is a file by its name, so two of
      # one name would leave one file and hide the other.
      order=$(sed -n 's/^.*: parts \([a-z0-9 -]*\)$/\1/p' "$log" | grep -v '^done [0-9]*$' | tr ' ' '\n')
      twice=$(sort <<<"$order" | uniq -d)
      if [[ -n $twice ]]; then
        echo "qml-specimen: two sections of $page share a name, from their titles: $(paste -sd ' ' <<<"$twice"); each section needs a title of its own" >&2
        exit 1
      fi
      # A message from the QML engine fails the run, once every render's are listed: a warning is
      # a fault in its part however the part draws. Each is named with the part being made when Qt
      # printed it: one placed in a QML or JavaScript file, or one Qt can't place. What it prints
      # after `parts done`, taking the page down, is not read: `ended` ends the render then, sooner
      # or later.
      mapfile -t parts <<<"$order"
      while IFS=$'\t' read -r index message; do
        if grep -qE -f ${warningsHeld} <<<"$message"; then
          continue
        fi
        part=start
        ((index == 0)) || part=''${parts[index - 1]}
        echo "qml-specimen: $page-$part-$at: $message" >&2
        warned=1
      done < <(awk '
        /parts done [0-9]+$/ { exit }
        /making part$/ { n++; next }
        /(\.(qml|js|mjs):[0-9]+(:[0-9]+)?|<Unknown File>(:[0-9]+)*): / { print n + 0 "\t" $0 }
      ' "$log")
      # One pass over a part arranges each layout once; twice is the most a layout may take, when
      # a child learns only as it lays out that it fills.
      measured=0
      while read -r part passes layouts; do
        measured=$((measured + 1))
        if ((passes > 2 * layouts)); then
          echo "qml-specimen: $part-$at took $passes arrangements in one pass over $layouts layouts" >&2
          exit 1
        fi
      done < <(sed -n 's/^.*passes \([0-9]*\) layouts \([0-9]*\) ms [0-9]* part \(.*\)$/\3 \1 \2/p' "$log")
      if ((measured != count)); then
        echo "qml-specimen: $name measured a pass over $measured of its $count parts" >&2
        exit 1
      fi
      if [[ $what != shots ]]; then
        while IFS= read -r frame; do
          part=$(sed -n 's/^{"page":"\([^"]*\)".*$/\1/p' <<<"$frame")
          echo "$frame" >"$dir/$part-$at.json"
          echo "$dir/$part-$at.json"
        done < <(sed -n 's/^.*frame {/{/p' "$log")
        echo "$order" >"$dir/$name.parts"
        echo "$dir/$name.parts"
        continue
      fi
      # Each part's bands, top to bottom, their margins cut off, cut to the part's size in device
      # pixels: a part in one band is that band, cut.
      shots=$(sed -n 's/^.*shot \([^ ]*\) \([0-9]*x[0-9]*\) in \([0-9]*\) bands.*$/\1 \2 \3/p' "$log")
      if (($(grep -c . <<<"$shots") != count)); then
        echo "qml-specimen: $name drew fewer than its $count parts:" >&2
        grep -v 'frame {' "$log" >&2 || true
        exit 1
      fi
      while read -r part took; do
        if ((took > slowest)); then
          slowest=$took
          slowest_part=$part-$at
        fi
      done < <(sed -n 's/^.*shot \([^ ]*\) .* still in \([0-9]*\) ms$/\1 \2/p' "$log")
      while read -r part px bands; do
        bands_png=()
        for ((i = 0; i < bands; i++)); do
          bands_png+=("$work/$name-$part-$i.png")
        done
        while (($(jobs -rp | wc -l) >= first)); do
          wait -n || true
        done
        rm -f "$dir/$part-$at.png"
        join "$dir/$part-$at.png" "$px" "''${bands_png[@]}" &
        written+=("$dir/$part-$at.png")
      done <<<"$shots"
    done
    wait || true
    if ((warned != 0)); then
      echo "qml-specimen: the QML engine's messages above fail the run" >&2
      exit 1
    fi
    for png in "''${written[@]}"; do
      if [[ ! -s $png ]]; then
        echo "qml-specimen: $png wasn't joined:" >&2
        cat "$work/joined/''${png##*/}.log" >&2 || true
        exit 1
      fi
      echo "$png"
    done
    # A part slow to hold still is the one to look at when a run fails for one that never does.
    if [[ $what == shots ]]; then
      echo "qml-specimen: the slowest part to hold still was $slowest_part, in $slowest ms" >&2
    fi
  '';
}

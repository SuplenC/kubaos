# `qml-specimen`: the QML specimen (qml/specimen/) laid out headless with Qt's
# `qml` runtime, the Qt Quickshell loads, at every supported scale, light and
# dark. The fonts are kubaos-ui's own and nothing else, so a page measures the
# same on every machine and in the build sandbox.
#
#   qml-specimen frames DIR   each frame as DIR/components-MODE-SCALEx.json
#   qml-specimen shell-frames DIR
#                             the "Shell only" page's frames, as DIR/shell-only-MODE-SCALEx.json
#   qml-specimen shots DIR    each page as DIR/components-MODE-SCALEx.png
#   qml-specimen self-test    checks a shot's render can't reach the desktop session
#
# Either fails when one pass over the page arranges a layout more than twice.
#
# The frames are laid out on Qt's offscreen platform, which needs nothing but Qt. Its software
# renderer draws no shader effects, so the shots are drawn the way the shell's are
# (test/shots/shots): in a private headless sway, by the scene graph's GL renderer on Mesa's
# llvmpipe, which draws the shadows, the glass's blur and its highlight as the shell does.
#
# `kubaos-specimen parity DIR` holds the frames to the iced page's boxes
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
    ];
  };
  # HAZARD: nixpkgs' `makeFontsConf` also lists the user's and the system's font directories and
  # /etc/fonts/conf.d. Outside the sandbox Qt then draws mono text in another, proportional font
  # from those, so the frames and the screenshots differ from iced's.
  fonts = writeText "kubaos-ui-fonts.conf" ''
    <?xml version="1.0"?>
    <!DOCTYPE fontconfig SYSTEM "urn:fontconfig:fonts.dtd">
    <fontconfig>
      <dir>${../../crates/kubaos-ui/assets/fonts}</dir>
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

    # A page is grabbed in bands this many logical pixels tall, their margins with them: llvmpipe's
    # textures are at most 16384 device pixels a side, and the page at 2x is taller. The margin is
    # more than a hint or a tooltip reaches past its control. Multiples of 4, so a band's edge falls
    # on a device pixel at every scale.
    band=4000
    margin=256
    # The eight shots are drawn side by side, the cores shared out among them.
    threads=$((($(nproc) + 7) / 8))

    # isolated SCALE CMD...: runs CMD in a private headless sway, from an emptied environment:
    # Qt, Mesa and the fonts, a private home and runtime dir, and that sway's socket. Nothing of
    # the desktop's (WAYLAND_DISPLAY, HYPRLAND_INSTANCE_SIGNATURE, DISPLAY, the D-Bus session)
    # reaches it. The sway and the runtime dir go when it ends, however it ends.
    isolated() (
      scale=$1
      shift
      rt=$(mktemp -d "''${TMPDIR:-/tmp}/qml-specimen.XXXXXX")
      sway=
      trap 'if [[ -n $sway ]]; then kill "$sway" 2>/dev/null; wait "$sway" 2>/dev/null; fi; rm -rf "$rt"' EXIT
      trap 'exit 130' INT TERM
      # The window is a band tall and may be taller than the output; sway would otherwise hold a
      # floating window to the output's size.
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
      "''${clean[@]}" WAYLAND_DISPLAY="$rt/wayland-1" QT_QPA_PLATFORM=wayland QSG_RENDER_LOOP=basic \
        QT_WAYLAND_DISABLE_WINDOWDECORATION=1 QT_FORCE_STDERR_LOGGING=1 QT_SCALE_FACTOR="$scale" \
        QT_PLUGIN_PATH=${plugins} NIXPKGS_QT6_QML_IMPORT_PATH=${imports} "$@"
    )

    # frame SCALE LOG CMD...: lays a page out with CMD on Qt's offscreen platform, its output in LOG,
    # without the desktop's own Qt settings (a platform theme, a style, its scaling, its QML
    # imports), which would change what is laid out. It ends CMD once the frame is reported: Qt
    # takes minutes to take a page this long down, and nothing it says then is read. The frame is
    # one line, whole once the log ends in a new line.
    frame() (
      scale=$1
      log=$2
      shift 2
      export QT_QPA_PLATFORM=offscreen
      export QT_PLUGIN_PATH=${plugins}
      export NIXPKGS_QT6_QML_IMPORT_PATH=${imports}
      export FONTCONFIG_FILE=${fonts}
      export QT_FORCE_STDERR_LOGGING=1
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
      while kill -0 "$render" 2>/dev/null; do
        if grep -q 'frame {' "$log" && [[ -z $(tail -c 1 "$log") ]]; then
          break
        fi
        sleep 0.5
      done
    )

    # Runs `env` in a render's place with the desktop's session variables set, and holds what it
    # sees to the render's own.
    self_test() {
      local report bad=0
      report=$(WAYLAND_DISPLAY=wayland-1 HYPRLAND_INSTANCE_SIGNATURE=live DISPLAY=:0 \
        DBUS_SESSION_BUS_ADDRESS=unix:path=/live QS_CONFIG_PATH=/live isolated 1 env)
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
    if [[ $what == self-test ]]; then
      self_test
      exit 0
    fi

    dir=$2
    mkdir -p "$dir"
    dir=$(cd "$dir" && pwd)

    # A render spends most of its time waiting for the page to hold still, so the shots are drawn
    # side by side, each in its own sway. A frame's layout keeps one core busy all the way and
    # holds a few gigabytes, so the frames are laid out a few at a time: half the cores' worth, and
    # never more than four.
    beside=$(($(nproc) / 2))
    ((beside >= 1)) || beside=1
    ((beside <= 4)) || beside=4
    work=$(mktemp -d "$dir/.qml-specimen.XXXXXX")
    trap 'kill $(jobs -p) 2>/dev/null || true; wait; rm -rf "$work"' EXIT
    renders=()
    page=components
    alone=()
    if [[ $what == shell-frames ]]; then
      page=shell-only
      alone=(shell-only)
    fi
    for scale in 1 1.25 1.5 2; do
      for mode in dark light; do
        name="$page-$mode-''${scale}x"
        renders+=("$name")
        if [[ $what != shots ]]; then
          while (($(jobs -rp | wc -l) >= beside)); do
            wait -n || true
          done
          frame "$scale" "$work/$name.log" ${qt6.qtdeclarative}/bin/qml ${specimen}/qml/specimen/main.qml \
            -- 1280 "$mode" "''${alone[@]}" &
        else
          isolated "$scale" timeout 600 ${qt6.qtdeclarative}/bin/qml ${specimen}/qml/specimen/main.qml -- 1280 "$mode" \
            "$work/$name" "$band" "$margin" >"$work/$name.log" 2>&1 &
        fi
      done
    done
    wait || true

    for name in "''${renders[@]}"; do
      log=$(<"$work/$name.log")
      frame=$(sed -n 's/^.*frame {/{/p' <<<"$log")
      if [[ -z $frame ]]; then
        echo "qml-specimen: $name reported no frame:" >&2
        echo "$log" >&2
        exit 1
      fi
      # One pass over the page arranges each layout once; twice is the most a layout may take,
      # when a child learns only as it lays out that it fills.
      passes=""
      layouts=""
      read -r passes layouts < <(sed -n 's/^.*passes \([0-9]*\) layouts \([0-9]*\).*$/\1 \2/p' <<<"$log") || true
      if [[ -z $passes || $passes -gt $((2 * layouts)) ]]; then
        echo "qml-specimen: $name took ''${passes:-no} arrangements in one pass over ''${layouts:-its} layouts" >&2
        exit 1
      fi
      if [[ $what != shots ]]; then
        echo "$frame" >"$dir/$name.json"
        echo "$dir/$name.json"
        continue
      fi
      # The bands, top to bottom, their margins cut off, cut to the page's size in device pixels.
      size=$(sed -n 's/^.*shot \([0-9]*x[0-9]*\) in \([0-9]*\) bands.*$/\1 \2/p' <<<"$log")
      if [[ -z $size ]]; then
        echo "qml-specimen: $name wasn't drawn:" >&2
        echo "$log" >&2
        exit 1
      fi
      read -r px count <<<"$size"
      parts=()
      width=''${px%x*}
      step=$(((band - 2 * margin) * width / 1280))
      cut="''${width}x$step+0+$((margin * width / 1280))"
      for ((i = 0; i < count; i++)); do
        parts+=("(" "$work/$name-$i.png" -crop "$cut" +repage ")")
      done
      ${lib.getExe' imagemagick "magick"} -limit height 400KP "''${parts[@]}" -append -crop "$px+0+0" \
        +repage -alpha off -define png:exclude-chunks=date,time "$dir/$name.png"
      echo "$dir/$name.png"
    done
  '';
}

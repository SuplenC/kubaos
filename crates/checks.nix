# The flake's checks (`nix flake check`): the design checks of
# docs/DESIGN.md, "Checks", run on the flake's own source.
#
# - design-lint: no literal colour, size, spacing, radius, duration or font,
#   and no toolkit control, in QML and Rust UI code beyond what
#   design/lint-baseline.toml still allows.
# - design-geometry: every page of the design specimen, at every scale, light
#   and dark, held to the geometry rules, with the curated kubaos-specimen.
# - design-parity: the components page drawn with `KubaOS.Components`, laid
#   out headless by Qt (`qml-specimen`), held to the same rules and to the
#   iced page's boxes, node for node, at every scale, light and dark.
# - qml-specimen: that runner, also for screenshots:
#   `nix run .#checks.<system>.qml-specimen -- shots DIR`.
# - qml-logic: the shell's logic in QML and JavaScript (test/qml), as Qt's
#   test runner runs it, headless (`just qml-test`).
#
# `cargo test --workspace` (`just test`) runs the lint and the geometry check
# as tests too, and `just design-check` runs all three outside the sandbox;
# these run them from the built binaries, in the sandbox.
{
  pkgs,
  inputs,
  src,
  kubaos-specimen,
  kubaos-components,
}:
let
  buildCrate = import ./build.nix { inherit pkgs inputs; };
  kubaos-design = buildCrate "kubaos-design" {
    pname = "kubaos-design";
    meta.mainProgram = "kubaos-design";
  };
  qml-specimen = pkgs.callPackage ../qml/specimen/package.nix { inherit kubaos-components; };
in
{
  inherit qml-specimen;
  design-lint = pkgs.runCommand "kubaos-design-lint" { } ''
    ${kubaos-design}/bin/kubaos-design lint --root ${src}
    touch $out
  '';
  design-geometry = pkgs.runCommand "kubaos-design-geometry" { } ''
    ${kubaos-specimen}/bin/kubaos-specimen check
    touch $out
  '';
  # The software renderer: the boxes are what is checked, and the sandbox has
  # no GPU.
  design-parity = pkgs.runCommand "kubaos-design-parity" { QT_QUICK_BACKEND = "software"; } ''
    ${qml-specimen}/bin/qml-specimen frames frames
    ${kubaos-specimen}/bin/kubaos-specimen parity frames
    touch $out
  '';
  # The shell's logic that needs no Quickshell, beside KubaOS.Components: keyed list diffs, a live
  # list's rows coming and going, the scan schedule, how the radio tabs order what is in range.
  # The screenshots' stand-ins (test/shots/fakes) take Quickshell's, Kotodama's and the services'
  # place, so a module of the shell can be tested on its own: the Command menu's Action panel and
  # forms, a notification's menu, the system monitor's readings, the power menu's holds, the
  # Overview, the keys round the frame's panels and the wallpaper picker. The shell's own
  # components, theme and modules are `qs.components`, `qs.theme` and `qs.modules.<name>`, each
  # with a qmldir made as `test/shots/stage.py` makes it, since Quickshell names them and Qt's
  # runner doesn't; a module's `WlrLayershell` bindings are dropped as the harness drops them; the
  # services' scripts sit beside the stand-ins that read them, as the stage puts them. The audio
  # service itself is `AudioService`'s `Audio`, a type a test makes anew, on the stand-ins for
  # PipeWire, its commands and ShellState. Offscreen, as the sandbox has no display.
  qml-logic =
    pkgs.runCommand "kubaos-qml-logic"
      {
        QT_QPA_PLATFORM = "offscreen";
        # The SVG plugin decodes the components' icons, which would fail with a QML message.
        QT_PLUGIN_PATH = pkgs.lib.makeSearchPath "lib/qt-6/plugins" [
          pkgs.qt6.qtbase
          pkgs.qt6.qtsvg
        ];
        NIXPKGS_QT6_QML_IMPORT_PATH = "${pkgs.qt6.qtdeclarative}/lib/qt-6/qml";
        # The IconTile test reads the initials kubaos-ui's tests share from the checkout.
        QML_XHR_ALLOW_FILE_READ = "1";
      }
      ''
        export HOME=$(mktemp -d)
        export XDG_RUNTIME_DIR=$HOME
        cp -r ${src}/test/shots/fakes fakes
        chmod -R u+w fakes
        cp ${src}/config/quickshell/services/*.js fakes/qs/services
        service=$PWD/imports/AudioService
        mkdir -p $service
        sed '/^pragma Singleton$/d' ${src}/config/quickshell/services/Audio.qml > $service/Audio.qml
        cp ${src}/config/quickshell/services/audio.js ${src}/test/qml/stand-ins/ShellState.qml $service
        printf '%s\n' "module AudioService" "Audio 1.0 Audio.qml" "singleton ShellState 1.0 ShellState.qml" > $service/qmldir
        # The files of the shell's folder $1 as the module $2.
        module() {
          local dest=$PWD/imports/$(echo "$2" | tr . /)
          mkdir -p "$dest"
          for file in ${src}/config/quickshell/$1/*.qml ${src}/config/quickshell/$1/*.js; do
            [ -e "$file" ] || continue
            grep -v -E '^[[:space:]]*WlrLayershell\.[[:alnum:]_]+[[:space:]]*:' "$file" > "$dest/$(basename "$file")" || true
          done
          {
            echo "module $2"
            for file in "$dest"/*.qml; do
              [ -e "$file" ] || continue
              name=$(basename "$file" .qml)
              if grep -q "pragma Singleton" "$file"; then
                echo "singleton $name 1.0 $name.qml"
              else
                echo "$name 1.0 $name.qml"
              fi
            done
          } > "$dest/qmldir"
        }
        module components qs.components
        # The shell's theme, which the wallpaper picker sets its room's colours on.
        module theme qs.theme
        # The real Session service, beside UnderWay and the stand-in Panels it closes, as the module
        # RealSession: its lock and its power actions, against the stand-in Quickshell.
        real=$PWD/imports/RealSession
        mkdir -p "$real"
        grep -v '^pragma Singleton' ${src}/config/quickshell/services/Session.qml > "$real/Session.qml"
        cp ${src}/config/quickshell/services/UnderWay.qml ${src}/config/quickshell/services/session.js "$real"
        cp ${src}/test/shots/fakes/qs/services/Panels.qml "$real"
        printf 'module RealSession\nSession 1.0 Session.qml\nUnderWay 1.0 UnderWay.qml\nsingleton Panels 1.0 Panels.qml\n' > "$real/qmldir"
        for dir in ${src}/config/quickshell/modules/*/; do
          name=$(basename "$dir")
          module "modules/$name" "qs.modules.$name"
        done
        # The shell's own Wallpapers and Stills services, run on the stand-ins: their folder
        # beside the shell's others, so its scripts import as Quickshell imports them, and a
        # qmldir naming it a singleton, which Qt's runner reads only from a module.
        shell=$PWD/imports/kubaos/shell
        mkdir -p $shell
        cp -r ${src}/config/quickshell/services ${src}/config/quickshell/modules $shell
        chmod -R u+w $shell
        {
          echo "module kubaos.shell.services"
          echo "singleton Wallpapers 1.0 Wallpapers.qml"
          echo "singleton Stills 1.0 Stills.qml"
          echo "singleton Hypr 1.0 Hypr.qml"
        } > $shell/services/qmldir
        # The ratio a run draws at, `QmlRun.Run.ratio`, so a test drawn at another can tell it isn't.
        ratio() {
          mkdir -p "$PWD/ratio-$1/QmlRun"
          printf 'module QmlRun\nsingleton Run 1.0 Run.qml\n' > "$PWD/ratio-$1/QmlRun/qmldir"
          printf 'pragma Singleton\nimport QtQml\n\nQtObject {\n    readonly property real ratio: %s\n}\n' "$1" > "$PWD/ratio-$1/QmlRun/Run.qml"
        }
        ratio 1
        ratio 1.5
        runner() {
          ${pkgs.qt6.qtdeclarative}/bin/qmltestrunner -import ${kubaos-components}/lib/qt-6/qml -import $PWD/fakes -import $PWD/imports "$@"
        }
        runner -import $PWD/ratio-1 -input ${src}/test/qml 2>&1 | tee log
        # The power menu's sign again on a screen scaled by 1.5, with the environment shell.qml's
        # own pragmas give the shell: without the one that stops Qt swapping a picture for its
        # `@2x` file, the sign is drawn twice its size.
        (
          while read -r pragma; do
            export "$pragma"
          done < <(sed -n 's|^//@ pragma Env ||p' ${src}/config/quickshell/shell.qml)
          export QT_SCALE_FACTOR=1.5
          runner -import $PWD/ratio-1.5 -input ${src}/test/qml/tst_powersplash.qml 2>&1 | tee -a log
        )
        # Tabs made on a pick at 1.5, where Qt reports a binding run again while they are made.
        QT_SCALE_FACTOR=1.5 runner -import $PWD/ratio-1.5 -input ${src}/test/qml/tst_tabs.qml 2>&1 | tee -a log
        # A message from the QML engine fails the check, as it fails the e2e checks: some, as a
        # row whose making outlives its list, are info lines no TestCase can catch.
        if grep -E '^(QINFO|QWARN|QCRITICAL|QSYSTEM) *:.*\.qml(:[0-9]+)*: ' log; then
          echo "QML messages above: the tests logged problems"
          exit 1
        fi
        touch $out
      '';
}

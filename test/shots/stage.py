"""Stages one tree's shell for the shot drivers.

    stage.py TREE HARNESS OUT WALLPAPERS ICONS

TREE holds `config/quickshell` and `qml/KubaOS`, its token outputs written (the working tree, or a rev
extracted from git).
OUT gets `imports/`, the QML import path the drivers run with:

- the stand-ins from HARNESS/fakes (Quickshell's modules, Kotodama and the shell's services and
  settings), with `@WALLPAPERS@` and `@ICONS@` filled in, beside TREE's own JavaScript from its
  services, the logic the stand-ins and the modules share;
- TREE's `KubaOS.Components`, as it is;
- TREE's theme, components and modules as `qs.theme`, `qs.components` and `qs.modules.<name>`,
  each with a generated qmldir.

What can't run under Qt's own `qml` runtime is changed on the way: `WlrLayershell.*` bindings
(an attached object QML can't stand in for) are dropped, and the files in STAND_INS are replaced
by the harness's own (HARNESS/drivers/stand-ins): no video, no exclusive zones, no PAM.

The drivers in HARNESS/drivers go to OUT/drivers, and TREE's boot splash sign (its pictures under
system/files/plymouth/kubaos) to OUT/plymouth, where the power menu's dark draws it from in place of
the installed theme.

The wallpaper picker's stand-in reads its fixtures from `qs/services/fixtures.js`, written over the
harness's empty one: each picture the stand-in lists has its scheme, matugen's JSON as `dot-theme
scheme` makes it (kept in the shots' cache by the picture's path, as the sets are pinned), and the
two pictures the mockup's depth layers are cut for have their `.depth` folder in OUT, the layers
made PNG as the contract names them. One picture is linked under the picker's longest name too
(OUT/named), with its scheme, for the driver's long-name states.
"""

import hashlib
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys

LAYERSHELL = re.compile(r"^\s*WlrLayershell\.\w+\s*:.*$\n?", re.M)
# The shell's files the harness replaces, by their path under config/quickshell.
STAND_INS = {
    "components/WallpaperView.qml": "WallpaperView.qml",
    "modules/frame/Exclusions.qml": "Exclusions.qml",
    "modules/frame/TopEdge.qml": "TopEdge.qml",
    "modules/lock/Auth.qml": "Auth.qml",
}


def fill(path: pathlib.Path, wallpapers: str, icons: str) -> None:
    text = path.read_text()
    if "@WALLPAPERS@" in text or "@ICONS@" in text:
        path.write_text(text.replace("@WALLPAPERS@", wallpapers).replace("@ICONS@", icons))


# The pictures whose depth layers the mockups carry, by their set.
DEPTH = {"japanese": ["shinjuku-purple-hour", "tokyo-tower-blue-hour"]}
# The picker's longest name, 40 letters as the mockup's (`content.text`), on a picture of the sets.
LONG_NAME = "kabukicho-rain-after-the-last-train-home"
LONG_NAME_OF = "shinjuku/kabukicho-red-gate.jpg"
MATUGEN_CONFIG = "[config]\nversion_check = false\ncaching = false\n\n[templates]\n"


def scheme(picture: str, work: pathlib.Path) -> str:
    """matugen's JSON of `picture`, as `dot-theme scheme` makes it, from the cache when it's there."""
    cache = pathlib.Path(os.environ.get("XDG_CACHE_HOME") or pathlib.Path.home() / ".cache") / "kubaos/shots/schemes"
    kept = cache / f"{hashlib.md5(picture.encode()).hexdigest()}.json"
    if kept.is_file():
        return kept.read_text()
    home = work / "matugen"
    home.mkdir(parents=True, exist_ok=True)
    config = home / "config.toml"
    config.write_text(MATUGEN_CONFIG)
    env = dict(os.environ, HOME=str(home), XDG_CONFIG_HOME=str(home), XDG_CACHE_HOME=str(home))
    made = subprocess.run(
        ["matugen", "image", picture, "-c", str(config), "-t", "scheme-fidelity", "--source-color-index", "0", "--json", "hex", "--dry-run", "-q"],
        env=env,
        check=True,
        capture_output=True,
        text=True,
    ).stdout
    cache.mkdir(parents=True, exist_ok=True)
    kept.write_text(made)
    return made


def fixtures(tree: pathlib.Path, harness: pathlib.Path, out: pathlib.Path, wallpapers: str) -> None:
    """The wallpaper picker's schemes and depth layers, for the Wallpapers stand-in."""
    from PIL import Image

    listed = "".join(f.read_text() for f in [harness / "fakes/qs/services/Wallpapers.qml", *(harness / "drivers").glob("*.qml")])
    pictures = sorted(set(re.findall(r'@WALLPAPERS@/[^"`\s]+\.(?:jpg|mp4)', listed)))
    # A video's colours are its poster's, as `dot-theme scheme` takes them.
    source = {p: re.sub(r"\.mp4$", ".poster.jpg", p).replace("@WALLPAPERS@", wallpapers) for p in pictures}
    schemes = {p.replace("@WALLPAPERS@", wallpapers): scheme(source[p], out) for p in pictures}
    # A picture under a name at the toolbar's length, for the placard's and the full screen's longest.
    named = out / "named" / f"{LONG_NAME}.jpg"
    named.parent.mkdir(parents=True, exist_ok=True)
    named.symlink_to(f"{wallpapers}/{LONG_NAME_OF}")
    schemes[str(named)] = schemes[f"{wallpapers}/{LONG_NAME_OF}"]
    depth = out / "depth"
    assets = tree / "design/mockups/src/assets/lock"
    for folder, names in DEPTH.items():
        for name in names:
            made = depth / folder / f"{name}.depth"
            made.mkdir(parents=True, exist_ok=True)
            for layer in ("cutout", "plate"):
                Image.open(assets / f"{name}-{layer}.webp").save(made / f"{layer}.png")
            (made / "depth.toml").write_text('format = 1\nmethod = "sky"\n')
    (out / "imports/qs/services/fixtures.js").write_text(
        ".pragma library\n\n"
        "// Made by stage.py: each listed picture's scheme by its path, and where the depth folders are.\n"
        f"var schemes = {json.dumps(schemes)};\n"
        f"var depth = {json.dumps(str(depth))};\n"
        f"var named = {json.dumps(str(named))};\n"
    )


def module(name: str, shell: pathlib.Path, rel: str, dest: pathlib.Path, stand_ins: pathlib.Path) -> None:
    """Copies the QML and JS files of `shell/rel` into `dest` as module `name`."""
    dest.mkdir(parents=True, exist_ok=True)
    lines = [f"module {name}"]
    for f in sorted((shell / rel).iterdir()):
        if f.suffix not in (".qml", ".js"):
            continue
        out = dest / f.name
        stand_in = STAND_INS.get(f"{rel}/{f.name}")
        if stand_in:
            shutil.copy(stand_ins / stand_in, out)
        else:
            out.write_text(LAYERSHELL.sub("", f.read_text()))
        if f.suffix == ".qml":
            single = "pragma Singleton" in out.read_text()
            lines.append(f"{'singleton ' if single else ''}{f.stem} 1.0 {f.name}")
    (dest / "qmldir").write_text("\n".join(lines) + "\n")


def main() -> None:
    tree, harness, out = (pathlib.Path(p) for p in sys.argv[1:4])
    wallpapers, icons = sys.argv[4:6]
    shell = tree / "config/quickshell"
    stand_ins = harness / "drivers/stand-ins"
    if out.exists():
        shutil.rmtree(out)
    imports = out / "imports"
    shutil.copytree(harness / "fakes", imports)
    for f in imports.rglob("*.qml"):
        fill(f, wallpapers, icons)
    for f in (shell / "services").glob("*.js"):
        shutil.copy(f, imports / "qs/services" / f.name)
    shutil.copytree(tree / "qml/KubaOS", imports / "KubaOS")
    module("qs.theme", shell, "theme", imports / "qs/theme", stand_ins)
    module("qs.components", shell, "components", imports / "qs/components", stand_ins)
    for d in sorted((shell / "modules").iterdir()):
        if d.is_dir():
            module(f"qs.modules.{d.name}", shell, f"modules/{d.name}", imports / "qs/modules" / d.name, stand_ins)
    fixtures(tree, harness, out, wallpapers)
    drivers = out / "drivers"
    drivers.mkdir()
    for f in (harness / "drivers").glob("*.qml"):
        shutil.copy(f, drivers)
        fill(drivers / f.name, wallpapers, icons)
    plymouth = out / "plymouth"
    plymouth.mkdir()
    for f in (tree / "system/files/plymouth/kubaos").glob("sign-*.png"):
        shutil.copy(f, plymouth)


if __name__ == "__main__":
    main()

#!/usr/bin/env bash
# Regenerates the fonts kubaos-ui bundles, so an iced app draws with them on a
# machine that has none installed (Kōbō on the live ISO).
#
#   crates/kubaos-ui/assets/make-fonts.sh
#
# Needs curl, unzip, sha256sum, git, GNU grep and Nix; fontTools comes from the repo's pinned
# nixpkgs. Every source is pinned: Geist by its release zip's hash, M PLUS 1
# by flake.lock's nixpkgs.
# - Geist and Geist Mono 1.8.1 (SIL OFL 1.1): the weights the type styles use,
#   and the slants of the body's two.
# - M PLUS 1 Medium (SIL OFL 1.1), cut to every kana and kanji written in the
#   folders `../accent-sources` names, and named "M PLUS 1 Accents" (the
#   licence reserves no font name): the words KubaOS shows itself ask for it
#   by that name, so it never competes with the whole M PLUS 1 a machine
#   installs, which a name the library can't know draws in.
# KubaOS Symbols are drawings, not a font: make-symbols.sh fetches them.
set -euo pipefail
cd "$(dirname "$0")/fonts"
repo=$(git rev-parse --show-toplevel)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

geist_url=https://github.com/vercel/geist-font/releases/download/v1.8.1/geist-font-v1.8.1.zip
geist_sha256=70f42c1452fb6df12ea183e20a65999157354f91d11dac18b4c713e383808ec2

# Every kana and kanji in the accent sources, and the marks Japanese is written with (、。「」々,
# U+3000 to U+303F), as `kubaos-ui`'s `text::loaded` tests find them. Half-width kana are left
# out: KubaOS never writes them, and M PLUS 1 draws none. A listed folder with no file stops the
# script, so a renamed one can't drop its accents unseen.
mapfile -t sources < <(grep -v '^#' ../accent-sources)
for source in "${sources[@]}"; do
  git -C "$repo" ls-files --error-unmatch -- "$source" >/dev/null
done
jp=$(git -C "$repo" ls-files -z -- "${sources[@]}" \
  | grep -zv -e '/tests\.rs$' -e '/tests/' -e '\.tsv$' \
  | (cd "$repo" && xargs -0 grep -IohP '[\x{3000}-\x{303f}\x{3040}-\x{30ff}\x{3400}-\x{4dbf}\x{4e00}-\x{9fff}\x{f900}-\x{faff}\x{20000}-\x{3134f}]') \
  | sort -u | tr -d '\n')

curl -fsSL -o "$tmp/geist.zip" "$geist_url"
echo "$geist_sha256  $tmp/geist.zip" | sha256sum -c --quiet
unzip -qo "$tmp/geist.zip" -d "$tmp/geist"
for w in Light Regular Medium SemiBold Italic MediumItalic; do
  cp "$tmp/geist/geist-font/Geist/ttf/Geist-$w.ttf" .
done
for w in Regular Medium; do
  cp "$tmp/geist/geist-font/GeistMono/ttf/GeistMono-$w.ttf" .
done
cp "$tmp/geist/geist-font/OFL.txt" Geist-OFL.txt

mplus=$(nix build --no-link --print-out-paths --inputs-from "$repo" nixpkgs#mplus-outline-fonts.githubRelease)
# The space too: an accent of several words takes its gaps from this font, not a fallback's.
nix shell --inputs-from "$repo" nixpkgs#python3Packages.fonttools -c \
  pyftsubset "$mplus/share/fonts/truetype/mplus-outline-fonts/Mplus1-Medium.ttf" \
  --text="$jp " --layout-features='*' --name-IDs='*' --output-file="$tmp/MPLUS1-subset.ttf"
# Its names, family and PostScript, from "M PLUS 1" to "M PLUS 1 Accents", keeping the source's
# timestamp so the same inputs make the same bytes.
nix shell --inputs-from "$repo" nixpkgs#python3Packages.fonttools -c \
  ttx -q -t name -o "$tmp/name.ttx" "$tmp/MPLUS1-subset.ttf"
sed -E -i 's/^( *)M PLUS 1( Medium)?$/\1M PLUS 1 Accents\2/; s/MPLUS1-Medium$/MPLUS1Accents-Medium/' "$tmp/name.ttx"
nix shell --inputs-from "$repo" nixpkgs#python3Packages.fonttools -c \
  ttx -q --no-recalc-timestamp -m "$tmp/MPLUS1-subset.ttf" -o MPLUS1-subset.ttf "$tmp/name.ttx"
curl -fsSL -o MPLUS1-OFL.txt https://raw.githubusercontent.com/google/fonts/main/ofl/mplus1/OFL.txt


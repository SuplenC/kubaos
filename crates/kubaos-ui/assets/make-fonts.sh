#!/usr/bin/env bash
# Regenerates the fonts kubaos-ui bundles, so an iced app draws with them on a
# machine that has none installed (Kōbō on the live ISO).
#
#   crates/kubaos-ui/assets/make-fonts.sh
#
# Needs curl, unzip, sha256sum and Nix; fontTools comes from the repo's pinned
# nixpkgs. Every source is pinned: Geist by its release zip's hash, M PLUS 1
# by flake.lock's nixpkgs.
# - Geist and Geist Mono 1.8.1 (SIL OFL 1.1): the weights the type styles use,
#   and the slants of the body's two.
# - M PLUS 1 Medium (SIL OFL 1.1): a subset with only the characters of `jp`
#   below, the Japanese accents the apps show. It keeps every name the font
#   has: pyftsubset's default drops the typographic family, and without it the
#   face is "M PLUS 1 Medium", which no request for "M PLUS 1" finds.
# KubaOS Symbols are drawings, not a font: make-symbols.sh fetches them.
set -euo pipefail
cd "$(dirname "$0")/fonts"
repo=$(git rev-parse --show-toplevel)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

geist_url=https://github.com/vercel/geist-font/releases/download/v1.8.1/geist-font-v1.8.1.zip
geist_sha256=70f42c1452fb6df12ea183e20a65999157354f91d11dac18b4c713e383808ec2

# Every Japanese character an app shows: Kōbō's accents, then the specimen's.
jp="ようこそ言語と入力時間帯接続アカウントディスク署名確認インストール中完了失敗初期設定壁紙"
jp+="書体間隔色部品動き記号見本日"
# Then every one the mockups (design/mockups) draw ahead of the apps: the weekday and workspace
# kanji and the pages' Japanese, so the site draws them with this font on any machine.
jp+="みシダッドナバプメョラリロ・一七三九二五京代信先八六再前十四土外好指新曜更月木机東概機水源火理画盤知紋網能要観話起通金鍵電霊面音"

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
nix shell --inputs-from "$repo" nixpkgs#python3Packages.fonttools -c \
  pyftsubset "$mplus/share/fonts/truetype/mplus-outline-fonts/Mplus1-Medium.ttf" \
  --text="$jp" --layout-features='*' --name-IDs='*' --output-file=MPLUS1-subset.ttf
curl -fsSL -o MPLUS1-OFL.txt https://raw.githubusercontent.com/google/fonts/main/ofl/mplus1/OFL.txt


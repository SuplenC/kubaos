# shellcheck shell=bash
# test/shots/lib.sh: what `test/shots/shots` renders for a change, and the upkeep of its BEFORE
# cache. Sourced by `shots` and by `test/shots/shots-test`.
#
# - Which surfaces a change renders: `surfaces_touched`, from the table in `test/shots/surfaces`.
# - The cache, `~/.cache/kubaos/shots/<base>/`: a run holds its base's trees (`hold_base`) and
#   `prune` drops the trees no run holds, past the last few bases, each base's cargo target with
#   its trees.

# The surfaces drawn by renderers of their own, not by a line in `scenarios`. The specimen's
# pages are the table's `specimen/PAGE` lines, and the mockups' its `mockups/PAGE` lines.
own_surfaces=(kobo terminals plymouth grub cursor)

# The before-trees of this many base commits are kept. Each agent renders against the main it
# branched from, and the coordinator runs about four at once, so four lets each find its own
# trees again; a base past them costs one cold BEFORE.
keep_bases=4

# In each base kept, the BEFORE shots of this many versions of the harness are kept: main's,
# and that of a branch changing the harness.
keep_harnesses=2

# One render of a shell surface, its Qt and its sway, holds up to about 1.9 GB.
# shellcheck disable=SC2034 # read by `shots`, which sources this file
render_mb=1900

# renders_beside MB [MEMINFO]: how many renders holding MB each the memory free now holds
# (MEMINFO's MemAvailable, /proc/meminfo's by default), at most one a core and at least one. The
# cores alone are no measure: several agents' runs share the machine, and renders started by the
# cores can take all of its memory.
renders_beside() {
  local per=$1 meminfo=${2:-/proc/meminfo} free n cores
  free=$(awk '$1 == "MemAvailable:" { print int($2 / 1024) }' "$meminfo")
  cores=$(nproc)
  n=$((${free:-0} / per))
  ((n <= cores)) || n=$cores
  ((n >= 1)) || n=1
  echo "$n"
}

# renders_now MB FIRST RUNNING [MEMINFO]: how many renders holding MB each may run now, RUNNING of
# them already started: those and as many more as the memory free now holds, never more than
# FIRST, what it held when they began (a render just started has yet to take its memory), and at
# least one.
renders_now() {
  local per=$1 first=$2 running=$3 meminfo=${4:-/proc/meminfo} free n
  free=$(awk '$1 == "MemAvailable:" { print int($2 / 1024) }' "$meminfo")
  n=$((running + ${free:-0} / per))
  ((n <= first)) || n=$first
  ((n >= 1)) || n=1
  echo "$n"
}

# run_renders FILE MB FIRST [MEMINFO]: each line of FILE run by bash in the background, as many at
# once as `renders_now` lets for renders holding MB each, and waits for them all. A line that fails
# is no error here. Only its own renders are counted and waited for: the shell has other children
# (`hold_base`'s holder lives as long as the shell), and waiting for those would never end.
run_renders() {
  local file=$1 mb=$2 first=$3 meminfo=${4:-/proc/meminfo} line pid
  local -a mine=() running
  while IFS= read -r line; do
    while :; do
      running=()
      for pid in $(jobs -rp); do
        [[ " ${mine[*]} " == *" $pid "* ]] && running+=("$pid")
      done
      ((${#running[@]} >= $(renders_now "$mb" "$first" "${#running[@]}" "$meminfo"))) || break
      wait -n "${running[@]}" || true
    done
    # shellcheck disable=SC2016 # $1 is the line, expanded by the inner bash.
    bash -c 'eval "$1"' _ "$line" </dev/null &
    mine+=("$!")
  done <"$file"
  ((${#mine[@]} == 0)) || wait "${mine[@]}" 2>/dev/null || true
}

# scenario_surfaces SCENARIOS: the shell's surfaces, one per line.
scenario_surfaces() {
  awk '$1 !~ /^#/ && NF >= 4 { print $2 }' "$1" | sort -u
}

# specimen_pages TABLE: the specimen's pages, as `specimen/PAGE` lines.
specimen_pages() {
  awk '$1 ~ /^specimen\// { print $1 }' "$1" | sort -u
}

# of_pages FILE PAGE...: whether shot FILE is one of the specimen's PAGEs: specimen-PAGE-*.png,
# or qml-specimen-*.png for qml.
of_pages() {
  local file=$1 page
  shift
  for page in "$@"; do
    if [[ $page == qml ]]; then
      [[ $file == qml-specimen-*.png ]] && return 0
    else
      [[ $file == specimen-"$page"-*.png ]] && return 0
    fi
  done
  return 1
}

# mockup_pages TABLE: the mockup site's pages, as `mockups/PAGE` lines.
mockup_pages() {
  awk '$1 ~ /^mockups\// { print $1 }' "$1" | sort -u
}

# every_surface TABLE SCENARIOS: every surface `shots` can render, one per line.
every_surface() {
  {
    scenario_surfaces "$2"
    printf '%s\n' "${own_surfaces[@]}"
    specimen_pages "$1"
    mockup_pages "$1"
  } | sort -u
}

# changed_paths REPO BASE: the paths that differ between BASE and REPO's working tree, untracked
# files included. A rename counts at both paths.
changed_paths() {
  git -C "$1" diff --no-renames --name-only "$2"
  git -C "$1" ls-files --others --exclude-standard
}

# surfaces_touched TABLE SCENARIOS: the surfaces the paths on stdin render, one per line. A path
# counts for the lines of TABLE that list its most specific match, so a page's own file renders
# that page alone, and the rest of its renderer every page. A line's SURFACE may join several
# with `+`. `*` is every surface, `shell` every shell surface, `specimen` every page of the
# specimen, `iced` every page of kubaos-specimen's (all but `specimen/qml`) and `mockups` every page
# of the mockup site.
surfaces_touched() {
  local table=$1 scenarios=$2 names name
  local -a parts
  while read -r names; do
    IFS=+ read -r -a parts <<<"$names"
    for name in "${parts[@]}"; do
      case $name in
      '*') every_surface "$table" "$scenarios" ;;
      shell) scenario_surfaces "$scenarios" ;;
      specimen) specimen_pages "$table" ;;
      iced) specimen_pages "$table" | grep -vx specimen/qml ;;
      mockups) mockup_pages "$table" ;;
      *) echo "$name" ;;
      esac
    done
  done < <(
    awk '
      NR == FNR {
        if ($1 ~ /^#/ || NF < 2) next
        for (i = 2; i <= NF; i++) { n++; name[n] = $1; path[n] = $i }
        next
      }
      {
        best = 0
        for (k = 1; k <= n; k++)
          if (($0 == path[k] || index($0, path[k] "/") == 1) && length(path[k]) > best) best = length(path[k])
        for (k = 1; k <= n; k++)
          if (length(path[k]) == best && ($0 == path[k] || index($0, path[k] "/") == 1)) print name[k]
      }' "$table" -
  ) | sort -u
}

# The files of the harness no surface is drawn from: its tests, and the icon themes' sheet.
undrawn=(test/shots/shots-test test/shots/icon-themes test/shots/icon-themes.py)

# table_problems TABLE SCENARIOS REPO: what is wrong with TABLE, one problem a line: a surface
# with no line of sources, a line naming no surface or group, a source not in REPO, a path under
# a shared input (the `*` line's) listed by another line, which would take the change there from
# every surface to that line's alone, and a shell module or a file of the harness (but `undrawn`)
# in no line.
table_problems() {
  local table=$1 scenarios=$2 repo=$3
  every_surface "$table" "$scenarios" |
    awk 'NR == FNR { if ($1 !~ /^#/ && NF >= 2) has[$1] = 1; next } !has[$1] { print $1 " has no sources" }' "$table" -
  awk -v known="$(every_surface "$table" "$scenarios" | tr '\n' ' ')" '
    BEGIN {
      n = split(known, k, " ")
      for (i = 1; i <= n; i++) ok[k[i]] = 1
      ok["*"] = ok["shell"] = ok["specimen"] = ok["iced"] = ok["mockups"] = 1
    }
    $1 !~ /^#/ && NF >= 1 {
      m = split($1, part, "+")
      for (i = 1; i <= m; i++) if (!ok[part[i]]) print part[i] " is no surface"
    }' "$table"
  local name path
  while read -r name path; do
    [[ -e $repo/$path ]] || echo "$name lists $path, which isn't in the repo"
  done < <(awk '$1 !~ /^#/ { for (i = 2; i <= NF; i++) print $1, $i }' "$table")
  awk '
    $1 ~ /^#/ { next }
    $1 == "*" { for (i = 2; i <= NF; i++) shared[$i] = 1; next }
    { for (i = 2; i <= NF; i++) { n++; name[n] = $1; path[n] = $i } }
    END {
      for (k = 1; k <= n; k++)
        for (s in shared)
          if (index(path[k], s "/") == 1)
            print name[k] " lists " path[k] ", under the shared " s ": a change there would render " name[k] " alone"
    }' "$table"
  local file
  while read -r file; do
    [[ " ${undrawn[*]} " == *" $file "* ]] && continue
    [[ -n $(surfaces_touched "$table" "$scenarios" <<<"$file") ]] ||
      echo "$file is in no line: a change there would render nothing"
  done < <(
    git -C "$repo" ls-files config/quickshell/modules | cut -d/ -f1-4 | sort -u
    git -C "$repo" ls-files test/shots
  )
}

# hold_base DIR: a shared lock on DIR, a base commit's trees, until this shell ends or
# `release_base`, and DIR marked as just used. `prune` never drops a DIR held. The lock is on fd 9
# of the process `holder`.
hold_base() {
  local dir=$1 fd shell=$BASHPID
  while :; do
    mkdir -p "$dir"
    exec {fd}>>"$dir/.lock"
    flock -s "$fd"
    # HAZARD: a prune can move DIR away between the open and the lock. The lock is then on a file
    # no longer at DIR, and a run that went on would write into a tree being deleted.
    [[ /dev/fd/$fd -ef $dir/.lock ]] && break
    exec {fd}>&-
  done
  # HAZARD: the lock goes to a process of its own, which ends with this shell, and the shell
  # closes its copy. A daemon a build starts (sccache's server) inherits the shell's open fds and
  # outlives the run, and a lock it inherited would keep the base held for good.
  tail --pid="$shell" -f /dev/null 9>&"$fd" {fd}>&- </dev/null >/dev/null 2>&1 &
  holder=$!
  exec {fd}>&-
  touch "$dir/.used"
}

release_base() {
  kill "$holder" 2>/dev/null || true
  wait "$holder" 2>/dev/null || true
}

# by_use DIR...: the DIRs, the last used first: by their `.used` mark, or their own time when
# they have none.
by_use() {
  local dir
  for dir in "$@"; do
    echo "$(stat -c %Y "$dir/.used" 2>/dev/null || stat -c %Y "$dir") $dir"
  done | sort -rn | cut -d' ' -f2-
}

# on_a_branch REPO SHA: whether SHA is a commit of main, origin/main or a local branch.
on_a_branch() {
  git -C "$1" cat-file -e "$2^{commit}" 2>/dev/null &&
    [[ -n $(git -C "$1" for-each-ref --count=1 --contains "$2" refs/heads refs/remotes/origin/main) ]]
}

# written_lately DIR: whether anything in DIR's top two levels, its lock aside, changed in the
# last hour. A branch whose `shots` predates the lock renders without one, and only this shows
# it at work.
written_lately() {
  [[ -n $(find "$1" -mindepth 1 -maxdepth 2 ! -name .lock -mmin -60 -print -quit 2>/dev/null) ]]
}

# drop DIR: moves DIR out of the way and deletes it, unless a run holds it or wrote to it lately.
# Fails when one does.
drop() {
  local dir=$1 lock trash
  written_lately "$dir" && return 1
  { exec {lock}>>"$dir/.lock"; } 2>/dev/null || return 1
  if ! flock -n -x "$lock"; then
    exec {lock}>&-
    return 1
  fi
  trash=$(dirname "$dir")/.trash.$(basename "$dir").$BASHPID
  if ! mv -T "$dir" "$trash"; then
    exec {lock}>&-
    return 1
  fi
  exec {lock}>&-
  # The move keeps DIR's time; the trash's age is that of the prune, for `sweep`.
  touch "$trash"
  rm -rf "$trash"
}

# trim DIR: in a base's trees no run holds, drops all but the `keep_harnesses` harness versions
# last used, and what an interrupted extract left.
trim() {
  local dir=$1 lock old
  { exec {lock}>>"$dir/.lock"; } 2>/dev/null || return 0
  if flock -n -x "$lock"; then
    mapfile -t old < <(
      shopt -s nullglob
      by_use "$dir"/[0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f]/ |
        tail -n +$((keep_harnesses + 1))
    )
    rm -rf "${old[@]}" "$dir"/.extract.*
  fi
  exec {lock}>&-
}

# prune CACHE REPO [OWN]: drops from CACHE the trees of base commits no longer on main,
# origin/main or a local branch of REPO, then those of all but the `keep_bases` bases last used,
# then trims the rest. The base OWN, the run's own, counts as on a branch. Trees a run holds or
# wrote to lately stay, outside the `keep_bases`. Then `sweep`. Nothing else in CACHE is touched.
# Prints how many bases it dropped and kept.
prune() {
  local cache=$1 repo=$2 own=${3:-} dir sha kept=0 busy=0 dropped=0
  local -a bases=()
  if [[ $cache != */kubaos/shots || ! -d $cache ]]; then
    echo "shots: $cache isn't the shots cache: nothing pruned" >&2
    return 1
  fi
  for dir in "$cache"/*/; do
    dir=${dir%/}
    [[ ${dir##*/} =~ ^[0-9a-f]{40}$ ]] && bases+=("$dir")
  done
  if ((${#bases[@]})); then
    while read -r dir; do
      sha=${dir##*/}
      if ((kept < keep_bases)) && { [[ $sha == "$own" ]] || on_a_branch "$repo" "$sha"; }; then
        trim "$dir"
        kept=$((kept + 1))
      elif drop "$dir"; then
        dropped=$((dropped + 1))
      else
        busy=$((busy + 1))
      fi
    done < <(by_use "${bases[@]}")
  fi
  sweep "$cache"
  echo "$dropped dropped, $((kept + busy)) kept"
}

# sweep CACHE: CACHE's scratch. A killed run's in `tmp/` and a killed prune's `.trash.*` go after
# a day, past any run still using them. Qt's compiled QML goes after an hour: Qt keys it by the
# file's path, and each run stages the shell at a path of its own, so only the renders of one run
# read it, and a file one misses is compiled again. The cargo target the bases once shared,
# `target/`, goes once nothing in it was written for a day: each base builds in its own now, and a
# run of an older harness may still be building in it.
sweep() {
  local cache=$1
  if [[ -d $cache/target ]] && [[ -z $(find "$cache/target" -mmin -1440 -print -quit 2>/dev/null) ]]; then
    rm -rf "$cache/target"
  fi
  find "$cache/tmp" -mindepth 1 -maxdepth 1 -mmin +1440 -exec rm -rf {} + 2>/dev/null || true
  find "$cache" -mindepth 1 -maxdepth 1 -name '.trash.*' -mmin +1440 -exec rm -rf {} + 2>/dev/null || true
  find "$cache/xdg/QtProject" -path '*/qmlcache/*' -type f -mmin +60 -delete 2>/dev/null || true
}

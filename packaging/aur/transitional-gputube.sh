#!/usr/bin/env bash
# Push packaging/aur/transitional-unbloatedtube/PKGBUILD to the AUR as the last
# unbloatedtube-bin: an empty package that depends on gputube-bin, so upgrading users are moved to
# the new name. Run it once, by hand, after gputube-bin exists on the AUR.
#
#   packaging/aur/transitional-gputube.sh            # needs an SSH key the AUR knows (GIT_SSH_COMMAND)
#   packaging/aur/transitional-gputube.sh --dry-run  # everything except the push; prints .SRCINFO
set -euo pipefail

dry=${1:-}
aur=ssh://aur@aur.archlinux.org/unbloatedtube-bin.git
author_name=antlis
author_email=antlis@protonmail.com

here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# .SRCINFO from the PKGBUILD, as publish.sh does (no makepkg needed).
# shellcheck disable=SC2154
(
  # shellcheck source=/dev/null
  source "$here/transitional-unbloatedtube/PKGBUILD"
  list() { local key=$1; shift; for v in "$@"; do printf '\t%s = %s\n' "$key" "$v"; done; }
  {
    echo "pkgbase = $pkgname"
    printf '\tpkgdesc = %s\n\tpkgver = %s\n\tpkgrel = %s\n\turl = %s\n' "$pkgdesc" "$pkgver" "$pkgrel" "$url"
    list arch "${arch[@]}"
    list license "${license[@]}"
    list depends "${depends[@]}"
    printf '\npkgname = %s\n' "$pkgname"
  } > "$work/SRCINFO"
)

git clone -q "$aur" "$work/aur"
cp "$here/transitional-unbloatedtube/PKGBUILD" "$work/aur/PKGBUILD"
cp "$work/SRCINFO" "$work/aur/.SRCINFO"
cd "$work/aur"
git add PKGBUILD .SRCINFO
if git diff --cached --quiet; then
  echo "the AUR already has the transitional package"
  exit 0
fi
git diff --cached --stat
git -c user.name="$author_name" -c user.email="$author_email" commit -q -m "Transitional package: renamed to gputube-bin"
if [ "$dry" = --dry-run ]; then
  echo "dry run: not pushing"
  cat .SRCINFO
else
  git push -q origin HEAD:master
  echo "pushed the transitional unbloatedtube-bin"
fi

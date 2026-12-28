#!/usr/bin/env bash
# Verifică dacă un dosar are toate pachetele unei versiuni, înainte de publicare.
#   packaging/release-complet.sh DOSAR            versiunea din Cargo.toml
#   packaging/release-complet.sh DOSAR 3.1.0
# Iese cu eroare și numește fiecare pachet care lipsește sau e gol.
# Un pachet nou se adaugă aici, în site/build.py (ASSET_KINDS) și în docs/releasing.md.
set -euo pipefail
dir="$(cd "${1:?Lipsește dosarul cu pachetele}" && pwd)"
. "$(dirname "$0")/env.sh"
v="${2:-$VERSION}"
v="${v#v}"

missing=0
for suffix in \
    linux-x86_64.AppImage \
    linux-x86_64.deb \
    linux-x86_64.tar.gz \
    macos-universal.dmg \
    windows-x64.msi \
    windows-x64-portable.zip \
    windows-x86.msi \
    windows-x86-portable.zip \
    windows7-x86-portable.zip; do
    file="$APP-$v-$suffix"
    if [ ! -s "$dir/$file" ]; then
        echo "Lipsește sau e gol: $file" >&2
        missing=1
    fi
done
if [ "$missing" -ne 0 ]; then
    echo "Release-ul $v nu e complet: nu se publică." >&2
    exit 1
fi
echo "Toate pachetele versiunii $v sunt aici."

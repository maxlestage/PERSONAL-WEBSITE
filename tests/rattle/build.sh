#!/usr/bin/env bash
# Compile le vérificateur avec le compilateur de référence de Rattle, exécuté par AnTT :
#
#   tests/rattle/build.sh DÉPÔT-DE-RATTLE
#
# DÉPÔT-DE-RATTLE est un clone de https://github.com/anthropics/rattle. Il faut Linux
# x86-64, rustup et gcc. La première fois construit AnTT et compile `core`, ce qui est
# long ; ensuite, seul le vérificateur est recompilé si sa source change.
#
# Cette voie évite les heures d'amorçage du compilateur complet, mais elle ne prouve
# rien : le programme est compilé avec --unproved, sans vérifier de contrat.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
rattle=$(cd "$1/rattle" && pwd)
target=$here/../../target/rattle
mkdir -p "$target"
target=$(cd "$target" && pwd)

if [ ! -x "$rattle/build/cargo/release/antt" ]; then
  (cd "$rattle/../antt" && rustup target add x86_64-unknown-linux-musl)
  # Optimiser moins AnTT suffit pour un petit programme.
  (cd "$rattle" && bash -c 'set -euo pipefail; source bootstrap/steps.sh
    build_antt --config profile.release.lto=false --config profile.release.codegen-units=16')
fi

# stage0.sh reprend ce qui est dans WORK. Si une source change, seul ce qui vient de
# `core` reste valable.
sum=$(cat "$here/src/main.rt" "$here/os/src/lib.rt" | sha256sum | cut -d ' ' -f 1)
if [ -d "$target/work" ] && [ "$(cat "$target/source" 2> /dev/null)" != "$sum" ]; then
  find "$target/work" -type f ! -name '*_core*' ! -name 'core.*' ! -name Lib.antt -delete
  sed -i '/_core$/!d' "$target/work/src/Lib.antt"
fi
echo "$sum" > "$target/source"
cat > "$target/crates" <<END
core $rattle/library/core/src/lib.rt
os $here/os/src/lib.rt
verificateur $here/src/main.rt os
END
ANTT=$rattle/build/cargo/release/antt JOBS=${JOBS:-3} WORK=$target/work \
  "$rattle/reference/stage0/stage0.sh" --unproved "$target/crates" "$target/verificateur"

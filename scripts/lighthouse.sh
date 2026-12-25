#!/usr/bin/env bash
# Mesure l'aperçu avec Lighthouse et compare les scores à l'objectif de 95.
# Un score d'accessibilité insuffisant est une erreur ; les autres scores dépendent
# de la machine et donnent un avertissement. Node.js ne sert qu'à cet outil de mesure.
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p reports

export PORT=4173
base="http://127.0.0.1:$PORT/PERSONAL-WEBSITE"
cargo build --release
target/release/personal-website &
preview=$!
trap 'kill "$preview"' EXIT
curl -sf --retry 30 --retry-delay 1 --retry-connrefused -o /dev/null "$base/fr/"

failed=0
for page in fr/ fr/projets/ en/projects/ryvex/ es/diario/comprendre-ssa/; do
  report="reports/lighthouse-$(echo "${page%/}" | tr / -).json"
  npx --yes lighthouse@12.6.0 "$base/$page" --quiet --output=json --output-path="$report" \
    --only-categories=performance,accessibility,best-practices,seo \
    --chrome-flags="--headless=new --no-sandbox"
  while read -r category score; do
    echo "$page $category : $score"
    if [ "$score" -lt 95 ]; then
      if [ "$category" = accessibility ]; then
        echo "::error::$page : accessibilité $score, minimum 95"
        failed=1
      else
        echo "::warning::$page : $category $score, objectif 95"
      fi
    fi
  done < <(jq -r '.categories[] | "\(.id) \((.score // 0) * 100 | round)"' "$report")
done
exit "$failed"

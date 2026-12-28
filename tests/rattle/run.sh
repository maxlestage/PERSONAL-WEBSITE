#!/usr/bin/env bash
# Teste un export du site avec le vérificateur écrit en Rattle (src/main.rt).
#
#   tests/rattle/run.sh DOSSIER [PROGRAMME]
#
# PROGRAMME est le vérificateur compilé par build.sh, target/rattle/verificateur par
# défaut. D'abord chaque règle est mise à l'épreuve sur une page abîmée exprès : une
# règle qui ne refuserait rien ne prouverait rien. Ensuite tout l'export est vérifié.
set -euo pipefail
export LC_ALL=C.UTF-8
here=$(cd "$(dirname "$0")" && pwd)
out=$(cd "$1" && pwd)
program=$(realpath "${2:-$here/../../target/rattle/verificateur}")
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT

{ echo; (cd "$out" && find . -type f -printf '%P\n' | sort); } > "$work/files"

# check GENRE FICHIER : une ligne par règle enfreinte, et leur nombre en code de retour.
check() { { printf %s "$1"; cat "$work/files"; printf '\0'; cat "$2"; } | "$program"; }

# Le genre de chaque fichier, tel que src/main.rt le lit.
kind() {
  case "$1" in
    index.html | 404.html) echo R ;;
    fr/index.html | en/index.html | es/index.html) echo A ;;
    fr/projets/*/index.html | en/projects/*/index.html | es/proyectos/*/index.html) echo P ;;
    fr/projets/index.html | en/projects/index.html | es/proyectos/index.html) echo L ;;
    fr/parcours/index.html | en/career/index.html | es/trayectoria/index.html) echo C ;;
    */hors-ligne/index.html | */offline/index.html | */sin-conexion/index.html | */404/index.html) echo M ;;
    *.html) echo S ;;
    site.css) echo Z ;;
    *.json | *.xml | *.webmanifest) echo D ;;
  esac
}

# refuse MESSAGE FICHIER SED : la page abîmée doit être refusée avec ce message.
trials=0
refuse() {
  sed -E "$3" "$out/$2" > "$work/damaged"
  if cmp -s "$out/$2" "$work/damaged"; then echo "épreuve sans effet : $3" >&2; exit 1; fi
  local said
  said=$(check "$(kind "$2")" "$work/damaged") || true
  if ! grep -qF "$1" <<< "$said"; then echo "non détecté : $1 (${said:-rien})" >&2; exit 1; fi
  trials=$((trials + 1))
}
home=fr/index.html list=fr/projets/index.html project=fr/projets/ryvex/index.html career=fr/parcours/index.html
for name in RUNIX Brocolis KeyForge Nuage Facile RYFLOW wisq ORCHESTRA ARTEON LUMA Seriously FerroSwift Solidify ADZERO mxTorrent; do
  refuse "un projet n'est pas presente" $list "0,/>$name<\\/a/s/>$name<\\/a/>X<\\/a/"
  refuse "un projet n'est pas presente" $home "0,/>$name<\\/a/s/>$name<\\/a/>X<\\/a/"
done
refuse "une balise n'est pas refermee" $home '0,/<\/section>/s/<\/section>//'
refuse "il faut un seul h1" $home 's/<\/main>/<h1>x<\/h1><\/main>/'
refuse "une page n'a pas le script du mouvement" $project 's/\/motion\.js/\/x.js/'
refuse "il faut un seul main" $home 's/<\/main>/<main><\/main><\/main>/'
refuse "un identifiant est en double" $home 's/<\/main>/<p id="projets"><\/p><\/main>/'
refuse "une ancre ne mene nulle part" $home 's/href="#journal"/href="#absent"/'
refuse "une image n'a pas de texte alternatif" $list 's/ alt="[^"]*"//'
refuse "un lien est casse" $home 's/projets\/ryvex\/"/projets\/absent\/"/'
refuse "un lien est casse" $home 's/href="https:/href="http:/'
refuse "une ressource manque" $list 's/logos\/ryvex.svg/logos\/absent.svg/'
refuse "il faut un seul pied de page" $home 's/<footer/<div/'
refuse "le pied de page n'a pas le nom" $home '/<footer/s/Maxime Nathan Lestage/X/g'
refuse "le pied de page n'a pas tous les projets" $home 's/>VYRON</>X</g'
refuse "le pied de page n'a pas tous ses liens" $home 's/<footer.*LinkedIn/<footer>LinkedIn/'
refuse "une partie de l'accueil ou son lien manque" $home 's/href="#atouts"/href="#journal"/'
refuse "une partie de l'accueil ou son lien manque" $home 's/ id="atouts"//'
refuse "l'accueil doit avoir 11 parties" $home '0,/class="block"/s/class="block"//'
refuse "l'accueil n'a pas ses chiffres" $home 's/class="figures"//'
refuse "le CV n'est pas complet" $home '0,/class="entry"/s/class="entry"//'
refuse "une partie n'a pas sa phrase" $home '0,/class="intro"/s/class="intro"//'
refuse "la page n'a pas de fil d'Ariane" $project 's/breadcrumb"/x"/'
refuse "la page n'a pas de suite" $project 's/container next"/x"/'
refuse "une fiche n'a pas ses captures" $project 's/figure class="phone"/figure class="x"/'
refuse "une fiche n'a pas ses captures" $project 's/figure class="wide"/figure class="x"/'
refuse "une page mene encore a GitHub" $project 's/<\/main>/<a href="https:\/\/github.com\/x">x<\/a><\/main>/'
refuse "une page mene encore a GitHub" $home 's/<\/footer>/<a href="https:\/\/github.com\/x">x<\/a><\/footer>/'
refuse "le mot etape est encore la" $project 's/<\/main>/<p>Étape 1<\/p><\/main>/'
refuse "le mot etape est encore la" $career 's/<\/main>/<p>Deux étapes.<\/p><\/main>/'
refuse "le CSS a une accolade de trop" site.css '1s/^/}/'
refuse "le mouvement ne peut pas etre refuse" site.css 's/prefers-reduced-motion/x/g'
refuse "rien ne suit le defilement" site.css 's/animation-timeline/x/g'
refuse "une transition entre pages retient les clics" site.css '1s/^/@view-transition{navigation:auto}/'
refuse "les parties ne sont pas animees" site.css 's/@keyframes rise/x/g'
refuse "une boucle ne peut pas etre arretee" site.css '1s/^/a{animation:x infinite}/'
refuse "une boucle ne peut pas etre arretee" site.css 's/animation-play-state/x/g'
refuse "rien ne tourne en boucle" site.css 's/infinite//g; s/animation-play-state//g'
refuse "rien n'arrive a l'ecran" site.css 's/\.motion/.x/g'
refuse "le bandeau n'a pas de bouton" $home 's/data-motion-toggle/x/g'
refuse "le parcours est encore numerote" site.css '1s/^/a{content:counter(phase)}/'
refuse "les projets sont encore numerotes" site.css '1s/^/a{content:counter(step)}/'
echo "$trials pages abîmées, toutes refusées."

checked=0 failed=0
while read -r file; do
  [ "$file" ] || continue
  genre=$(kind "$file")
  [ "$genre" ] || continue
  checked=$((checked + 1))
  said=$(check "$genre" "$out/$file") || { failed=$((failed + 1)); echo "$file :"; echo "${said:-arrêt du programme}"; }
done < "$work/files"
echo "$checked fichiers vérifiés, $failed refusés."
[ "$checked" -gt 0 ] && [ "$failed" = 0 ]

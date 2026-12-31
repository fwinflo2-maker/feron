#!/usr/bin/env bash
# De vraies bibliothèques de npm, Packagist, RubyGems, Maven et NuGet,
# installées puis employées. Demande une connexion et les cinq langages.
#   outils/essayer_langages.sh chemin/vers/feron
set -euo pipefail
feron="$1"
dossier="$(mktemp -d)"
cd "$dossier"
: > langages.txt
"$feron" installer npm:lodash@4.17.21 npm:nanoid composer:nesbot/carbon gem:kramdown \
  maven:com.google.code.gson:gson:2.11.0 nuget:Newtonsoft.Json@13.0.3
cat > programme.fe <<'F'
importer lodash depuis javascript
importer nanoid depuis javascript.nanoid
importer Carbon depuis php.Carbon
importer ruby
importer Gson depuis java.com.google.gson
importer JsonConvert depuis csharp.Newtonsoft.Json

afficher(lodash.chunk([1, 2, 3, 4, 5], 2))
afficher(longueur(nanoid()))
afficher(Carbon.create(2026, 12, 31).addDay().toDateString())
ruby.charger("kramdown")
importer Kramdown depuis ruby
afficher(Kramdown.Document("# Bonjour").to_html().nettoyer())
afficher(Gson().toJson(["a", 1]))
afficher(JsonConvert.SerializeObject(["a", 1]))
F
"$feron" programme.fe | tee sortie.txt
diff - <(tr -d '\r' < sortie.txt) <<'F'
[[1, 2], [3, 4], [5]]
21
Fri Jan 01 2027
<h1 id="bonjour">Bonjour</h1>
["a",1]
["a",1]
F
# Un dossier vidé se remplit à nouveau d'après la liste.
rm -rf node_modules vendor bibliotheques composer.json composer.lock package.json package-lock.json
"$feron" installer
"$feron" programme.fe > encore.txt
diff sortie.txt encore.txt
"$feron" désinstaller npm:nanoid maven:com.google.code.gson:gson
"$feron" lister | tee liste.txt
! grep -q "nanoid\|gson" liste.txt

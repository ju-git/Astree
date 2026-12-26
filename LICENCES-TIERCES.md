# Composants tiers

Astree est distribué sous GPL-3.0-or-later (fichier `LICENSE`). Il inclut les
composants suivants, qui gardent leur propre licence.

## Copiés dans ces sources

| Composant | Version | Emplacement | Licence |
|---|---|---|---|
| [Vditor](https://github.com/Vanessa219/vditor) | 4.0.1 | `ui/vendor/vditor` | MIT (`ui/vendor/vditor/LICENSE`) |
| [Lute](https://github.com/88250/lute), inclus dans Vditor | celle de Vditor 4.0.1 | `ui/vendor/vditor/dist/js/lute` | Mulan PSL v2 (`ui/vendor/vditor/dist/js/lute/LICENSE`) |

Les fichiers de Vditor proviennent de
`https://registry.npmjs.org/vditor/-/vditor-4.0.1.tgz`, sans modification
(empreinte SHA-512 vérifiée à la copie). Seuls les fichiers utiles à Astree ont
été repris.

Notice de Lute :

> Lute is licensed under Mulan PSL v2. You can use this software according to
> the terms and conditions of the Mulan PSL v2. You may obtain a copy of Mulan
> PSL v2 at: <http://license.coscl.org.cn/MulanPSL2>

Le texte joint est le fichier `LICENSE` du dépôt de Lute
(<https://github.com/88250/lute>), récupéré le 7 décembre 2026.

## Compatibilité avec la GPL 3 (vérifiée le 7 décembre 2026)

Examen technique, qui ne remplace pas un avis juridique.

| Élément | Licence | Verdict |
|---|---|---|
| 217 des 222 paquets Rust liés à l'exécutable | MIT, Apache-2.0, BSD-3-Clause, Zlib, Unlicense, CC0, Unicode-3.0 (seules ou au choix) | compatibles |
| `cssparser`, `cssparser-macros`, `dtoa-short`, `option-ext`, `selectors` | MPL-2.0, sans mention « Incompatible With Secondary Licenses » dans leurs sources | compatibles |
| SQLite | domaine public | compatible |
| Vditor, et `diff-match-patch` qu'il contient | MIT, Apache-2.0 | compatibles |
| Style `github.min.css` de highlight.js | BSD-3-Clause | compatible |
| GopherJS et bibliothèque Go, compilés dans Lute | type BSD | compatibles |
| Lute | Mulan PSL v2 | **probablement** compatible : licence permissive proche d'Apache-2.0, absente de la liste de la FSF |
| Chargeur WebView2 de Microsoft, lié dans l'exécutable | texte de type BSD-3-Clause | **réserve** : code source non fourni |
| `ui/icon/oiseau-FOSS.png`, image générée avec ChatGPT (indiqué dans le fichier), désignée libre par l'auteur | conditions d'OpenAI, non vérifiées | **à vérifier** |
| Moteur WebView2, polices Segoe, bibliothèques de Windows | propriétaires, non distribués avec Astree | exception « bibliothèques système » |

Référence : <https://www.gnu.org/licenses/license-list.html>.

### Points à régler avant une diffusion

1. **Image de l'oiseau.** Elle remplace une icône Flaticon. Ses métadonnées
   indiquent qu'elle a été générée avec ChatGPT. Vérifiez dans les conditions
   d'OpenAI que vous pouvez la diffuser ; la protection d'une image générée par
   le droit d'auteur est par ailleurs incertaine.
2. **Chargeur WebView2.** La GPL demande les sources de tout ce qui compose le
   programme, hors bibliothèques système. Le classer ainsi se discute. L'auteur
   d'Astree peut lever le doute par une permission additionnelle (article 7 de
   la GPL 3) autorisant la liaison avec ce chargeur.
3. **Mentions obligatoires.** Les textes et avis de droits d'auteur des licences
   MIT, BSD, Apache, Unicode, MPL et Mulan doivent accompagner l'exécutable ;
   ceux des bibliothèques Rust ne sont pas encore rassemblés.

## Pour distribuer l'application

L'exécutable seul ne montre pas ces textes à son destinataire. Joignez-lui :

- `LICENSE` (GPL 3) et ce fichier ;
- `ui/vendor/vditor/LICENSE` (Vditor) ;
- `ui/vendor/vditor/dist/js/lute/LICENSE` (Lute), à renommer pour éviter la
  confusion avec les autres ;
- les sources d'Astree, ou le moyen de les obtenir, comme le demande la GPL.

## Bibliothèques Rust

Téléchargées par Cargo à la compilation ; les versions exactes sont dans
`Cargo.lock`. Les principales : Tauri (MIT ou Apache-2.0), rusqlite (MIT),
SQLite (domaine public), chrono (MIT ou Apache-2.0), pulldown-cmark (MIT),
unicode-normalization (MIT ou Apache-2.0, et Unicode-3.0).

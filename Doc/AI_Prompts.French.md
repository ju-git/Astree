# Commandes utilisées pour créer le programme

**Dates :** 7, 8 et 10 décembre 2026  
**LLM :** Claude Sonnet 5.5 (Claude Code, application de bureau)

*Note : le programme n'a pas été créé avec un seul prompt. Celui ci-dessous regroupe après coup l'ensemble des demandes de l'auteur, dans leur état final et en reprenant sa façon d'écrire (les fautes de frappe sont corrigées). Les demandes abandonnées en route (chiffrement de la base, mot de passe au lancement, « Changer le mot de passe ») n'y figurent plus, pas davantage que les messages qui ne servaient qu'à piloter la session (signal « GOGOGO », confirmations, « Rescan le projet »). Il n'a pas été rejoué tel quel.*

*Avant de l'utiliser : déposer l'image de l'icône dans `Astree\ui\icon\oiseau-FOSS.png`.*

---

## Prompt

> Nous allons travailler sur une nouvelle application en Rust 2024, dans le dossier "Astree". Cette application fonctionnera sous Windows x64.
>
> L'application dispose d'une fenêtre principale, en mode agrandi. Si possible, proposer une disposition adaptative afin que l'affichage soit correct même en mode fenêtré.
>
> L'application est en Français.
>
> Ne pas prévoir d'internationalisation.
>
> Licence = GPL-3.0-or-later (« version 3 ou ultérieure »). Auteur : Julien AILHAUD.
>
> Les informations à persister seront stockées dans un dossier DATA, à côté de l'exécutable.
>
> Les données seront réparties dans :
>
> * Une base SQLITE3.
> * Les images choisies dans la personnalisation.
>
> N'implémente pas le chiffrement.
>
> Fais une copie datée de la base à chaque lancement, et historise les modifications sur 30 jours (durée modifiable dans les réglages).
>
> Ne prévoit pas la reprise d'anciennes bases de données.
>
> Technique
> =========
>
> * Framework graphique : Tauri 2
> * Node.js : Non.
> * Éditeur Markdown : essayer Vditor
>
> Fenêtre principale
> ==================
>
> Prévoir un bandeau d'icônes en haut, haut et confortable (150% d'un bandeau d'icônes ordinaire).
>
> * Icône "Personnes" : Place la liste des personnes dans la colonne de gauche, avec le calendrier en bas.
> * Icône "Calendrier" : même comportement, et affiche en plus un grand calendrier (mois et semaine) à droite.
> * Icône "PDF". Désactivée par défaut. Voir comportement plus loin. Le comportement peut changer selon les contextes.
> * Icône "Export" : exporte toutes les données. Voir la description "Export".
> * Icône "Personnaliser" : place dans la partie principale un écran de réglages. Voir description plus loin.
> * Icône "Aide" : Affiche une boîte à dialogue d'aide
> * Icône "Crédits" : Affiche une boîte à dialogue de crédits
>
> Utiliser des icônes système ou unicode, ne pas générer de nouvelles icônes.
>
> Ajoute l'icône ui\icon\oiseau-FOSS.png comme icône du programme .exe, sur un fond clair aux coins arrondis.
> Ajoute-la également en haut à droite de la boîte à dialogue Crédits.
>
> Partie principale (droite)
> ==========================
>
> Contenu en fonction des instructions ailleurs dans ce prompt.
>
> Colonne de gauche
> =================
>
> Une liste de "Personnes" sur la gauche.
>
> Un bouton "+" permet d'ajouter de nouvelles personnes. Les personnes sont caractérisées par :
>
> * un prénom (obligatoire)
> * un nom (facultatif)
> * un âge (obligatoire, entier. Un âge enregistré devient faux avec le temps, mais enregistrer cette donnée ainsi quand même)
> * une ville (obligatoire, lieu de séance)
> * un numéro de téléphone
> * une couleur icône
>
> Les personnes sont stockées dans la base SQLITE3.
>
> * Clic-droit sur une personne propose un menu contextuel, avec les entrées suivantes :
>    * Modifier
>    * Supprimer : Demande confirmation.
>       * Si la personne a des séances ou des informations associées, la suppression est refusée.
>       * Une fiche ne contenant que les titres automatiques compte comme vide.
> * Clic sur une personne ouvre la fiche de la personne dans la partie principale. Voir la description "Fiche personne"
>
> Ajoute une loupe qui affiche un champ de recherche.
>
> * La valeur saisie est recherchée parmi les informations de toutes les personnes.
>    * Seules les personnes qui matchent sont affichées.
>    * Une icône permet de supprimer le filtre, et de ré-afficher toutes les personnes
>
> Calendrier
> ==========
>
> Un calendrier au bas de la colonne de gauche.
>
> * Contient les numéros de semaine
> * Premier jour de la semaine : lundi
> * Un surlignage des jours où un RDV ou une séance est prévu.
> * Un bouton + pour ajouter un "RDV" (événement arbitraire), ou une "séance" (événement lié à une personne).
> * Clic sur un jour : afficher ses événements, avec modification et suppression.
> * Champs : date, heure et durée (60 min par défaut), plus un titre pour un RDV ou une personne et sa ville pour une séance. Pas de répétition.
> * Séances passées (heure de fin dépassée) : ni supprimables ni modifiables, sinon on pourrait les déplacer dans le futur puis les supprimer.
> * La saisie d'une séance dans le passé est permise, avec avertissement.
> * Sur l'écran "Nouvel événement", ajoute des bulles d'aide sur les choix "rendez-vous" et "séance", qui indiquent :
>    * Un RDV est une activité quelconque
>    * Une séance est un RDV avec une personne identifiée
>
> Fiche personne
> ==============
>
> * La fiche consiste en un document Markdown, dans un éditeur WYSIWYG.
> * Si la fiche est vide, ajouter le prénom de la personne en titre.
> * Si l'on est le jour d'une séance pour cette personne, ajouter un nouveau séparateur et le titre "Séance du <NoJour> <mois> <Année>" (exemple : « Séance du 1er décembre 2026 »).
>    * Le titre est ajouté une seule fois, en fin de fiche, à son ouverture le jour même.
> * Enregistrement automatique.
> * Mise en forme : titres, gras, italique, listes, tableaux et liens, sans images.
> * Icône "PDF" active, permet de générer un PDF à partir de ce document.
>    * Format A4, contenu de la fiche seul, emplacement choisi par « Enregistrer sous ».
>
> Export
> ======
>
> Ajoute une fonction d'export (avec icône "Export"), qui exporte toutes les données sous forme d'un fichier .zip contenant :
>
> * Un dossier "Fiches" contenant les fiches séance au format .md
> * Un dossier "Personnes" contenant les fiches personne
>    * Au format .txt (1 seul fichier contenant 1 information par ligne, et une ligne "=============" entre chaque personne)
>    * Au format vCard (1 seul fichier)
>    * Au format .csv (1 seul fichier)
> * Un dossier "Calendrier" contenant les éléments du calendrier (séances et RDV)
>    * Au format .txt (1 seul fichier contenant 1 information par ligne, et une ligne "=============" entre chaque élément)
>    * Au format .ics (1 seul fichier)
>
> Écran de réglages
> =================
>
> Permet de modifier divers paramètres :
>
> * la couleur de fond de l'application (color picker)
> * le nombre de jours d'historique des sauvegardes
> * une image dans le bandeau d'icônes (accepte les formats JPG, PNG et BMP).
>    * Un curseur permet de choisir l'opacité de l'image.
> * une image dans l'arrière-plan de la fiche Personne (accepte les formats JPG, PNG et BMP).
>    * Un curseur permet de choisir l'opacité de l'image.
> * un mode sombre (ON/Off/Système). Adapte les différents assets de manière harmonieuse.
>
> Les réglages sont enregistrés dans une table Parametres dans la base SQLITE3. Les images sont enregistrées dans le dossier DATA.
>
> Pour finir
> ==========
>
> * Vérifie que l'ensemble des composants est sous des licences compatibles GPL3, et joins les textes de licence des composants copiés dans les sources (dont Lute, inclus dans Vditor).
> * Décris-moi le contenu de la base SQLITE3.
>
> Ne fais pas de tests tant que je ne te le dis pas avec le mot clé TEST.
>
> Limite ce que tu me dis aux questions essentielles pour le développement.
>
> Pose-moi toute question utile.

---

## Résultat

* **Programme :** un seul fichier, `target\release\astree.exe` (environ 13 Mo), qui crée son dossier `DATA` à côté de lui. WebView2 est nécessaire (présent d'origine sous Windows 11).
* **Organisation :** `noyau` (base de données et règles métier, avec leurs tests), `app` (programme Tauri : fenêtre, commandes, export PDF), `ui` (HTML, CSS et JavaScript, sans étape d'assemblage ni Node.js), `ui\vendor\vditor` (éditeur Markdown copié dans les sources, aucun accès réseau).
* **Vérifications :** 21 tests unitaires, `cargo fmt` et `cargo clippy` sans remarque. L'interface a été essayée par des scénarios scriptés, sur des données d'essai. L'import des fichiers `.vcf` et `.ics` dans un autre logiciel n'a pas été essayé.

## Commandes utiles

```powershell
cargo build --release
```

```powershell
cargo test -p astree-noyau
```

Les fichiers de `ui` sont intégrés à l'exécutable : il faut recompiler après les avoir modifiés. Fermer Astree avant de compiler, sinon l'exécutable est verrouillé.

## Contenu de la base SQLite3

| Table | Colonnes |
|---|---|
| `Personnes` | `id`, `prenom`, `nom`, `age`, `ville`, `couleur_icone`, `fiche` (Markdown), `telephone` |
| `Evenements` | `id`, `genre` (`rdv` ou `seance`), `titre`, `personne_id`, `ville`, `date`, `heure`, `duree` |
| `TitresAjoutes` | `personne_id`, `date` : jours où le titre de séance a déjà été ajouté à une fiche |
| `Parametres` | `cle`, `valeur` : mode sombre, couleurs de fond, images et opacités, jours d'historique |

## Ce qu'il a fallu décider en route

* **Chiffrement abandonné :** sa compilation échouait avec le Perl livré avec Git, et l'auteur a préféré s'en passer plutôt que d'installer Strawberry Perl. **La base et ses sauvegardes sont donc lisibles par toute personne ayant accès au dossier `DATA`.**
* **Éditeur :** Vditor a été retenu ; TOAST UI Editor, examiné aussi, est abandonné par ses auteurs.
* **Recherche :** elle porte sur le prénom, le nom, l'âge, la ville, le téléphone et le texte des fiches, sans tenir compte des majuscules ni des accents. Tous les mots saisis doivent être trouvés.
* **Mode sombre :** « Système » par défaut, avec une couleur de fond pour chaque mode. Le PDF reste sur fond blanc, sans l'image de fond de la fiche.
* **Images :** 50 Mo au plus. Elles ne font pas partie des sauvegardes.
* **Anciennes données :** après le renommage de « couleur » en « couleur icône », une base antérieure est refusée à l'ouverture, sans être modifiée. Il faut renommer le dossier `DATA`.
* **Historique :** après plus de jours sans lancement que la durée choisie, seule la copie du jour reste. Un changement de durée s'applique au lancement suivant.
* **Export :** « fiches séance » a été compris comme une fiche `.md` par personne, et le fichier vCard porte l'extension `.vcf`. Le `.zip` n'est ni compressé ni chiffré, et ne contient ni les réglages ni les images.
* **`cargo clean`** efface `target`, donc aussi le `DATA` d'un exécutable lancé depuis là : pour un usage réel, copier `astree.exe` ailleurs.

## À régler avant une diffusion

Détail dans [LICENCES-TIERCES.md](../LICENCES-TIERCES.md) (examen technique, qui ne remplace pas un avis juridique) :

* les droits de diffusion de l'image `oiseau-FOSS.png`, générée avec ChatGPT, sont à vérifier ;
* le chargeur WebView2 de Microsoft est lié à l'exécutable sans son code source ;
* Lute (Mulan PSL v2) est probablement compatible avec la GPL 3, sans confirmation de la FSF ;
* les textes de licence des bibliothèques Rust restent à rassembler.

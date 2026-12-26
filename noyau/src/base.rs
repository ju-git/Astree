//! Ouverture de la base SQLite et sauvegardes.

use std::fs;
use std::path::{Path, PathBuf};

use chrono::{NaiveDateTime, TimeDelta};
use rusqlite::Connection;

use crate::{Erreur, Resultat};

pub const FICHIER_BASE: &str = "astree.db";
pub const DOSSIER_SAUVEGARDES: &str = "sauvegardes";
const NOM_SAUVEGARDE: &str = "astree_%Y-%m-%d_%H-%M-%S.db";

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS Personnes (
    id      INTEGER PRIMARY KEY AUTOINCREMENT,
    prenom  TEXT NOT NULL,
    nom     TEXT NOT NULL DEFAULT '',
    age     INTEGER NOT NULL,
    ville   TEXT NOT NULL,
    couleur_icone TEXT NOT NULL,
    fiche   TEXT NOT NULL DEFAULT '',
    telephone TEXT NOT NULL DEFAULT ''
);
CREATE TABLE IF NOT EXISTS Evenements (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    genre       TEXT NOT NULL CHECK (genre IN ('rdv', 'seance')),
    titre       TEXT NOT NULL DEFAULT '',
    personne_id INTEGER REFERENCES Personnes(id) ON DELETE RESTRICT,
    ville       TEXT NOT NULL DEFAULT '',
    date        TEXT NOT NULL,
    heure       TEXT NOT NULL,
    duree       INTEGER NOT NULL CHECK (duree > 0),
    CHECK ((genre = 'seance') = (personne_id IS NOT NULL))
);
CREATE INDEX IF NOT EXISTS EvenementsParDate ON Evenements(date, heure);
CREATE INDEX IF NOT EXISTS EvenementsParPersonne ON Evenements(personne_id, date);
-- Jours pour lesquels le titre de séance a déjà été ajouté à une fiche.
CREATE TABLE IF NOT EXISTS TitresAjoutes (
    personne_id INTEGER NOT NULL REFERENCES Personnes(id) ON DELETE CASCADE,
    date        TEXT NOT NULL,
    PRIMARY KEY (personne_id, date)
);
CREATE TABLE IF NOT EXISTS Parametres (
    cle    TEXT PRIMARY KEY,
    valeur TEXT NOT NULL
);
";

pub struct Base {
    pub(crate) connexion: Connection,
    /// Dossier des données, pour les fichiers rangés à côté de la base.
    pub(crate) data: PathBuf,
}

impl Base {
    /// Ouvre (ou crée) la base du dossier `data`. Une base existante est
    /// d'abord copiée dans les sauvegardes.
    pub fn ouvrir(data: &Path, maintenant: NaiveDateTime) -> Resultat<Base> {
        fs::create_dir_all(data)?;
        let chemin = data.join(FICHIER_BASE);
        let existait = chemin.is_file();
        let connexion = Connection::open(&chemin)?;
        connexion.pragma_update(None, "foreign_keys", true)?;
        refuser_ancienne_structure(&connexion)?;
        if existait {
            sauvegarder(&connexion, &data.join(DOSSIER_SAUVEGARDES), maintenant)?;
        }
        connexion.execute_batch(SCHEMA)?;
        let base = Base {
            connexion,
            data: data.to_path_buf(),
        };
        // Après le schéma : la durée de l'historique est un réglage de la base.
        if existait {
            let jours = base.jours_sauvegarde()?;
            supprimer_anciennes(&data.join(DOSSIER_SAUVEGARDES), maintenant, jours)?;
        }
        Ok(base)
    }
}

/// Les bases d'une version précédente ne sont pas reprises. Mieux vaut le dire à
/// l'ouverture, sans rien y écrire, que d'échouer ensuite à chaque lecture.
fn refuser_ancienne_structure(connexion: &Connection) -> Resultat<()> {
    let ancienne: bool = connexion.query_row(
        "SELECT EXISTS (SELECT 1 FROM pragma_table_info('Personnes'))
         AND NOT EXISTS (SELECT 1 FROM pragma_table_info('Personnes') WHERE name = 'couleur_icone')",
        [],
        |l| l.get(0),
    )?;
    if ancienne {
        return Err(Erreur::Refus(
            "Ces données viennent d'une version précédente d'Astree et ne sont pas reprises.\n\
             Renommez le dossier DATA, à côté du programme, puis relancez Astree."
                .into(),
        ));
    }
    Ok(())
}

fn sauvegarder(connexion: &Connection, dossier: &Path, maintenant: NaiveDateTime) -> Resultat<()> {
    fs::create_dir_all(dossier)?;
    let copie = dossier.join(maintenant.format(NOM_SAUVEGARDE).to_string());
    // Deux lancements dans la même seconde : la première copie suffit.
    if !copie.exists() {
        let destination = copie
            .to_str()
            .ok_or_else(|| Erreur::Technique("chemin de sauvegarde illisible".into()))?;
        connexion.execute("VACUUM INTO ?1", [destination])?;
    }
    Ok(())
}

/// Supprime les copies de plus de `jours` jours, d'après la date portée par leur
/// nom. Un fichier nommé autrement n'est pas touché.
fn supprimer_anciennes(dossier: &Path, maintenant: NaiveDateTime, jours: u32) -> Resultat<()> {
    let limite = maintenant - TimeDelta::days(i64::from(jours));
    for entree in fs::read_dir(dossier)? {
        let chemin = entree?.path();
        let date = chemin
            .file_name()
            .and_then(|n| n.to_str())
            .and_then(|n| NaiveDateTime::parse_from_str(n, NOM_SAUVEGARDE).ok());
        if date.is_some_and(|d| d < limite) {
            fs::remove_file(chemin)?;
        }
    }
    Ok(())
}

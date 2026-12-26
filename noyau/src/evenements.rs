//! Rendez-vous (événements libres) et séances (liées à une personne).

use chrono::{Datelike, NaiveDate, NaiveDateTime, NaiveTime, TimeDelta};
use rusqlite::{OptionalExtension, Row, params};
use serde::{Deserialize, Serialize};

use crate::{Base, Erreur, Resultat};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Genre {
    Rdv,
    Seance,
}

impl Genre {
    fn en_base(self) -> &'static str {
        match self {
            Genre::Rdv => "rdv",
            Genre::Seance => "seance",
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct SaisieEvenement {
    pub genre: Genre,
    /// Rendez-vous uniquement.
    pub titre: String,
    /// Séance uniquement.
    pub personne_id: Option<i64>,
    /// Séance uniquement : lieu de la séance.
    pub ville: String,
    /// AAAA-MM-JJ
    pub date: String,
    /// HH:MM
    pub heure: String,
    /// En minutes.
    pub duree: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Evenement {
    pub id: i64,
    pub genre: Genre,
    pub titre: String,
    pub personne_id: Option<i64>,
    pub prenom: String,
    pub nom: String,
    pub couleur_icone: String,
    pub ville: String,
    pub date: String,
    pub heure: String,
    pub duree: i64,
    /// Séance terminée : ni modifiable ni supprimable.
    pub verrouille: bool,
}

struct EvenementValide {
    genre: Genre,
    titre: String,
    personne_id: Option<i64>,
    ville: String,
    date: NaiveDate,
    heure: NaiveTime,
    duree: i64,
}

impl SaisieEvenement {
    fn valider(&self) -> Resultat<EvenementValide> {
        let saisie = |m: &str| Erreur::Saisie(m.to_string());
        let date = lire_date(&self.date)?;
        let heure = NaiveTime::parse_from_str(&self.heure, "%H:%M")
            .map_err(|_| saisie("L'heure est obligatoire."))?;
        let duree = self
            .duree
            .ok_or_else(|| saisie("La durée est obligatoire."))?;
        if !(1..=1440).contains(&duree) {
            return Err(saisie(
                "La durée doit être comprise entre 1 et 1440 minutes.",
            ));
        }
        let (titre, personne_id, ville) = match self.genre {
            Genre::Rdv => {
                let titre = self.titre.trim();
                if titre.is_empty() {
                    return Err(saisie("Le titre du rendez-vous est obligatoire."));
                }
                (titre.to_string(), None, String::new())
            }
            Genre::Seance => {
                let id = self
                    .personne_id
                    .ok_or_else(|| saisie("Choisissez la personne de la séance."))?;
                let ville = self.ville.trim();
                if ville.is_empty() {
                    return Err(saisie("La ville de la séance est obligatoire."));
                }
                (String::new(), Some(id), ville.to_string())
            }
        };
        Ok(EvenementValide {
            genre: self.genre,
            titre,
            personne_id,
            ville,
            date,
            heure,
            duree,
        })
    }
}

fn lire_date(texte: &str) -> Resultat<NaiveDate> {
    NaiveDate::parse_from_str(texte, "%Y-%m-%d")
        .ok()
        .filter(|d| (1900..=2200).contains(&d.year()))
        .ok_or_else(|| Erreur::Saisie("La date est obligatoire.".into()))
}

/// Une séance est passée quand son heure de fin est atteinte.
fn terminee(date: NaiveDate, heure: NaiveTime, duree: i64, maintenant: NaiveDateTime) -> bool {
    date.and_time(heure) + TimeDelta::minutes(duree) <= maintenant
}

const SELECTION: &str = "
SELECT e.id, e.genre, e.titre, e.personne_id, IFNULL(p.prenom, ''), IFNULL(p.nom, ''),
       IFNULL(p.couleur_icone, ''), e.ville, e.date, e.heure, e.duree
FROM Evenements e LEFT JOIN Personnes p ON p.id = e.personne_id";

fn lire_ligne(l: &Row<'_>, maintenant: NaiveDateTime) -> rusqlite::Result<Evenement> {
    let genre = if l.get::<_, String>(1)? == "seance" {
        Genre::Seance
    } else {
        Genre::Rdv
    };
    let date: String = l.get(8)?;
    let heure: String = l.get(9)?;
    let duree: i64 = l.get(10)?;
    let verrouille = genre == Genre::Seance
        && match (
            NaiveDate::parse_from_str(&date, "%Y-%m-%d"),
            NaiveTime::parse_from_str(&heure, "%H:%M"),
        ) {
            (Ok(d), Ok(h)) => terminee(d, h, duree, maintenant),
            // Donnée illisible : par prudence on ne la laisse pas disparaître.
            _ => true,
        };
    Ok(Evenement {
        id: l.get(0)?,
        genre,
        titre: l.get(2)?,
        personne_id: l.get(3)?,
        prenom: l.get(4)?,
        nom: l.get(5)?,
        couleur_icone: l.get(6)?,
        ville: l.get(7)?,
        date,
        heure,
        duree,
        verrouille,
    })
}

impl Base {
    /// Événements dont la date est comprise entre `du` et `au` inclus.
    pub fn evenements(
        &self,
        du: &str,
        au: &str,
        maintenant: NaiveDateTime,
    ) -> Resultat<Vec<Evenement>> {
        let mut requete = self.connexion.prepare(&format!(
            "{SELECTION} WHERE e.date BETWEEN ?1 AND ?2 ORDER BY e.date, e.heure, e.id"
        ))?;
        let lignes = requete.query_map([du, au], |l| lire_ligne(l, maintenant))?;
        Ok(lignes.collect::<Result<_, _>>()?)
    }

    pub fn ajouter_evenement(
        &self,
        saisie: &SaisieEvenement,
        passe_confirme: bool,
        maintenant: NaiveDateTime,
    ) -> Resultat<i64> {
        let e = self.verifier(saisie, passe_confirme, maintenant)?;
        self.connexion.execute(
            "INSERT INTO Evenements (genre, titre, personne_id, ville, date, heure, duree)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                e.genre.en_base(),
                e.titre,
                e.personne_id,
                e.ville,
                e.date.format("%Y-%m-%d").to_string(),
                e.heure.format("%H:%M").to_string(),
                e.duree
            ],
        )?;
        Ok(self.connexion.last_insert_rowid())
    }

    pub fn modifier_evenement(
        &self,
        id: i64,
        saisie: &SaisieEvenement,
        passe_confirme: bool,
        maintenant: NaiveDateTime,
    ) -> Resultat<()> {
        self.refuser_si_verrouille(id, maintenant, "modifiée")?;
        let e = self.verifier(saisie, passe_confirme, maintenant)?;
        self.connexion.execute(
            "UPDATE Evenements SET genre = ?1, titre = ?2, personne_id = ?3, ville = ?4,
             date = ?5, heure = ?6, duree = ?7 WHERE id = ?8",
            params![
                e.genre.en_base(),
                e.titre,
                e.personne_id,
                e.ville,
                e.date.format("%Y-%m-%d").to_string(),
                e.heure.format("%H:%M").to_string(),
                e.duree,
                id
            ],
        )?;
        Ok(())
    }

    pub fn supprimer_evenement(&self, id: i64, maintenant: NaiveDateTime) -> Resultat<()> {
        self.refuser_si_verrouille(id, maintenant, "supprimée")?;
        self.connexion
            .execute("DELETE FROM Evenements WHERE id = ?1", [id])?;
        Ok(())
    }

    fn verifier(
        &self,
        saisie: &SaisieEvenement,
        passe_confirme: bool,
        maintenant: NaiveDateTime,
    ) -> Resultat<EvenementValide> {
        let e = saisie.valider()?;
        if let Some(personne) = e.personne_id {
            self.prenom_et_fiche(personne)?;
        }
        if e.genre == Genre::Seance
            && !passe_confirme
            && terminee(e.date, e.heure, e.duree, maintenant)
        {
            return Err(Erreur::ConfirmationPasse);
        }
        Ok(e)
    }

    fn refuser_si_verrouille(
        &self,
        id: i64,
        maintenant: NaiveDateTime,
        action: &str,
    ) -> Resultat<()> {
        let existant = self
            .connexion
            .query_row(&format!("{SELECTION} WHERE e.id = ?1"), [id], |l| {
                lire_ligne(l, maintenant)
            })
            .optional()?
            .ok_or_else(|| Erreur::Refus("Cet événement n'existe plus.".into()))?;
        if existant.verrouille {
            return Err(Erreur::Refus(format!(
                "Une séance passée ne peut pas être {action}."
            )));
        }
        Ok(())
    }
}

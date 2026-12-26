use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};

use crate::{Base, Erreur, Resultat, fiche};

#[derive(Debug, Clone, Serialize)]
pub struct Personne {
    pub id: i64,
    pub prenom: String,
    pub nom: String,
    pub age: i64,
    pub ville: String,
    pub couleur_icone: String,
    pub telephone: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SaisiePersonne {
    pub prenom: String,
    pub nom: String,
    pub age: Option<i64>,
    pub ville: String,
    pub couleur_icone: String,
    /// Facultatif, saisi librement.
    pub telephone: String,
}

struct PersonneValide {
    prenom: String,
    nom: String,
    age: i64,
    ville: String,
    couleur_icone: String,
    telephone: String,
}

impl SaisiePersonne {
    fn valider(&self) -> Resultat<PersonneValide> {
        let saisie = |m: &str| Erreur::Saisie(m.to_string());
        let prenom = self.prenom.trim();
        if prenom.is_empty() {
            return Err(saisie("Le prénom est obligatoire."));
        }
        // Le prénom devient le titre de la fiche : une seule ligne.
        if prenom.contains(['\r', '\n']) {
            return Err(saisie("Le prénom doit tenir sur une ligne."));
        }
        let age = self.age.ok_or_else(|| saisie("L'âge est obligatoire."))?;
        if !(0..=130).contains(&age) {
            return Err(saisie("L'âge doit être compris entre 0 et 130."));
        }
        let ville = self.ville.trim();
        if ville.is_empty() {
            return Err(saisie("La ville est obligatoire."));
        }
        crate::parametres::verifier_couleur(&self.couleur_icone)?;
        let telephone = self.telephone.trim();
        if telephone.chars().count() > 40 {
            return Err(saisie("Le numéro de téléphone est trop long."));
        }
        Ok(PersonneValide {
            prenom: prenom.to_string(),
            nom: self.nom.trim().to_string(),
            age,
            ville: ville.to_string(),
            couleur_icone: self.couleur_icone.clone(),
            telephone: telephone.to_string(),
        })
    }
}

impl Base {
    pub fn personnes(&self) -> Resultat<Vec<Personne>> {
        let mut requete = self.connexion.prepare(
            "SELECT id, prenom, nom, age, ville, couleur_icone, telephone FROM Personnes ORDER BY id",
        )?;
        let lignes = requete.query_map([], |l| {
            Ok(Personne {
                id: l.get(0)?,
                prenom: l.get(1)?,
                nom: l.get(2)?,
                age: l.get(3)?,
                ville: l.get(4)?,
                couleur_icone: l.get(5)?,
                telephone: l.get(6)?,
            })
        })?;
        Ok(lignes.collect::<Result<_, _>>()?)
    }

    pub fn ajouter_personne(&self, saisie: &SaisiePersonne) -> Resultat<i64> {
        let p = saisie.valider()?;
        self.connexion.execute(
            "INSERT INTO Personnes (prenom, nom, age, ville, couleur_icone, telephone)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                p.prenom,
                p.nom,
                p.age,
                p.ville,
                p.couleur_icone,
                p.telephone
            ],
        )?;
        Ok(self.connexion.last_insert_rowid())
    }

    pub fn modifier_personne(&self, id: i64, saisie: &SaisiePersonne) -> Resultat<()> {
        let p = saisie.valider()?;
        let (ancien_prenom, mut texte) = self.prenom_et_fiche(id)?;
        // Une fiche réduite à ses titres automatiques suit le nouveau prénom,
        // sans quoi l'ancien titre passerait pour une information saisie.
        if ancien_prenom != p.prenom && fiche::est_vide(&texte, &ancien_prenom) {
            texte = fiche::renommer(&texte, &ancien_prenom, &p.prenom);
        }
        self.connexion.execute(
            "UPDATE Personnes SET prenom = ?1, nom = ?2, age = ?3, ville = ?4, couleur_icone = ?5,
             telephone = ?6, fiche = ?7 WHERE id = ?8",
            params![
                p.prenom,
                p.nom,
                p.age,
                p.ville,
                p.couleur_icone,
                p.telephone,
                texte,
                id
            ],
        )?;
        Ok(())
    }

    /// Refusée dès que la personne a une séance ou une fiche renseignée.
    pub fn supprimer_personne(&self, id: i64) -> Resultat<()> {
        let (prenom, texte) = self.prenom_et_fiche(id)?;
        let seances: i64 = self.connexion.query_row(
            "SELECT COUNT(*) FROM Evenements WHERE personne_id = ?1",
            [id],
            |l| l.get(0),
        )?;
        let motif = match (seances > 0, !fiche::est_vide(&texte, &prenom)) {
            (true, true) => "des séances lui sont associées et sa fiche contient des informations",
            (true, false) => "des séances lui sont associées",
            (false, true) => "sa fiche contient des informations",
            (false, false) => {
                self.connexion
                    .execute("DELETE FROM Personnes WHERE id = ?1", [id])?;
                return Ok(());
            }
        };
        Err(Erreur::Refus(format!(
            "Impossible de supprimer {prenom} : {motif}."
        )))
    }

    pub(crate) fn prenom_et_fiche(&self, id: i64) -> Resultat<(String, String)> {
        self.connexion
            .query_row(
                "SELECT prenom, fiche FROM Personnes WHERE id = ?1",
                [id],
                |l| Ok((l.get(0)?, l.get(1)?)),
            )
            .optional()?
            .ok_or_else(|| Erreur::Refus("Cette personne n'existe plus.".into()))
    }
}

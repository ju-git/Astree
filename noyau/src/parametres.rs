//! Réglages de l'application, dans la table `Parametres`.

use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};

use crate::{Base, Erreur, Resultat};

const COULEUR_FOND: &str = "couleur_fond";
const COULEUR_FOND_SOMBRE: &str = "couleur_fond_sombre";
const MODE_SOMBRE: &str = "mode_sombre";
const JOURS_SAUVEGARDE: &str = "jours_sauvegarde";
const JOURS_SAUVEGARDE_PAR_DEFAUT: u32 = 30;
const JOURS_SAUVEGARDE_MAXIMUM: u32 = 3650;
const COULEUR_FOND_PAR_DEFAUT: &str = "#f3f4f6";
const COULEUR_FOND_SOMBRE_PAR_DEFAUT: &str = "#0f141b";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ModeSombre {
    Active,
    Desactive,
    /// Suit le réglage de Windows.
    #[default]
    Systeme,
}

impl ModeSombre {
    const TOUS: [Self; 3] = [Self::Active, Self::Desactive, Self::Systeme];

    fn valeur(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Desactive => "desactive",
            Self::Systeme => "systeme",
        }
    }
}

/// Le mode choisi et la couleur de fond de chacun des deux thèmes.
#[derive(Debug, Clone, Serialize)]
pub struct Apparence {
    pub mode: ModeSombre,
    pub fond_clair: String,
    pub fond_sombre: String,
}

/// Couleur au format « #rrggbb », celui du sélecteur de couleur.
pub(crate) fn verifier_couleur(couleur: &str) -> Resultat<()> {
    let valide = couleur
        .strip_prefix('#')
        .is_some_and(|h| h.len() == 6 && h.bytes().all(|b| b.is_ascii_hexdigit()));
    if valide {
        Ok(())
    } else {
        Err(Erreur::Saisie("Couleur non reconnue.".into()))
    }
}

impl Base {
    pub(crate) fn parametre(&self, cle: &str) -> Resultat<Option<String>> {
        Ok(self
            .connexion
            .query_row("SELECT valeur FROM Parametres WHERE cle = ?1", [cle], |l| {
                l.get(0)
            })
            .optional()?)
    }

    pub(crate) fn definir_parametre(&self, cle: &str, valeur: &str) -> Resultat<()> {
        self.connexion.execute(
            "INSERT INTO Parametres (cle, valeur) VALUES (?1, ?2)
             ON CONFLICT (cle) DO UPDATE SET valeur = excluded.valeur",
            params![cle, valeur],
        )?;
        Ok(())
    }

    pub(crate) fn effacer_parametre(&self, cle: &str) -> Resultat<()> {
        self.connexion
            .execute("DELETE FROM Parametres WHERE cle = ?1", [cle])?;
        Ok(())
    }

    pub fn mode_sombre(&self) -> Resultat<ModeSombre> {
        let enregistre = self.parametre(MODE_SOMBRE)?;
        Ok(ModeSombre::TOUS
            .into_iter()
            .find(|mode| enregistre.as_deref() == Some(mode.valeur()))
            .unwrap_or_default())
    }

    pub fn definir_mode_sombre(&self, mode: ModeSombre) -> Resultat<()> {
        self.definir_parametre(MODE_SOMBRE, mode.valeur())
    }

    /// Nombre de jours pendant lesquels les sauvegardes sont gardées.
    pub fn jours_sauvegarde(&self) -> Resultat<u32> {
        Ok(self
            .parametre(JOURS_SAUVEGARDE)?
            .and_then(|v| v.parse().ok())
            .filter(|v| (1..=JOURS_SAUVEGARDE_MAXIMUM).contains(v))
            .unwrap_or(JOURS_SAUVEGARDE_PAR_DEFAUT))
    }

    /// Les copies devenues trop anciennes sont supprimées au prochain lancement.
    pub fn definir_jours_sauvegarde(&self, jours: u32) -> Resultat<()> {
        if !(1..=JOURS_SAUVEGARDE_MAXIMUM).contains(&jours) {
            return Err(Erreur::Saisie(format!(
                "Le nombre de jours va de 1 à {JOURS_SAUVEGARDE_MAXIMUM}."
            )));
        }
        self.definir_parametre(JOURS_SAUVEGARDE, &jours.to_string())
    }

    pub fn apparence(&self) -> Resultat<Apparence> {
        let couleur = |cle, defaut: &str| -> Resultat<String> {
            Ok(self.parametre(cle)?.unwrap_or_else(|| defaut.to_string()))
        };
        Ok(Apparence {
            mode: self.mode_sombre()?,
            fond_clair: couleur(COULEUR_FOND, COULEUR_FOND_PAR_DEFAUT)?,
            fond_sombre: couleur(COULEUR_FOND_SOMBRE, COULEUR_FOND_SOMBRE_PAR_DEFAUT)?,
        })
    }

    /// Change la couleur de fond du thème clair ou sombre ; `None` rétablit
    /// celle d'origine.
    pub fn definir_couleur_fond(&self, couleur: Option<&str>, sombre: bool) -> Resultat<()> {
        let cle = if sombre {
            COULEUR_FOND_SOMBRE
        } else {
            COULEUR_FOND
        };
        match couleur {
            Some(couleur) => {
                verifier_couleur(couleur)?;
                self.definir_parametre(cle, couleur)
            }
            None => self.effacer_parametre(cle),
        }
    }
}

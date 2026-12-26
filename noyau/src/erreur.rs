use std::fmt;

use serde::Serialize;
use serde::ser::{SerializeStruct, Serializer};

pub type Resultat<T> = Result<T, Erreur>;

#[derive(Debug)]
pub enum Erreur {
    /// Saisie incomplète ou incorrecte.
    Saisie(String),
    /// Action interdite par une règle de l'application.
    Refus(String),
    /// La séance serait déjà passée : à confirmer avant d'enregistrer.
    ConfirmationPasse,
    /// Problème de base de données ou de fichier.
    Technique(String),
}

impl Erreur {
    fn code(&self) -> &'static str {
        match self {
            Erreur::Saisie(_) => "saisie",
            Erreur::Refus(_) => "refus",
            Erreur::ConfirmationPasse => "confirmation_passe",
            Erreur::Technique(_) => "technique",
        }
    }
}

impl fmt::Display for Erreur {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Erreur::Saisie(m) | Erreur::Refus(m) => f.write_str(m),
            Erreur::ConfirmationPasse => f.write_str(
                "Cette séance est déjà passée. Une fois enregistrée, elle ne pourra plus \
                 être modifiée ni supprimée, et la personne ne pourra plus être supprimée.",
            ),
            Erreur::Technique(m) => write!(f, "Erreur technique : {m}"),
        }
    }
}

impl std::error::Error for Erreur {}

/// Forme transmise à l'interface : `{ code, message }`.
impl Serialize for Erreur {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut s = serializer.serialize_struct("Erreur", 2)?;
        s.serialize_field("code", self.code())?;
        s.serialize_field("message", &self.to_string())?;
        s.end()
    }
}

impl From<rusqlite::Error> for Erreur {
    fn from(e: rusqlite::Error) -> Self {
        Erreur::Technique(e.to_string())
    }
}

impl From<std::io::Error> for Erreur {
    fn from(e: std::io::Error) -> Self {
        Erreur::Technique(e.to_string())
    }
}

//! Données et règles métier d'Astree.
//!
//! Aucune dépendance à l'interface graphique : tout ce qui est ici se teste
//! avec `cargo test -p astree-noyau`. Les règles qui dépendent de l'heure
//! reçoivent « maintenant » en argument.

mod base;
mod erreur;
mod evenements;
mod export;
pub mod fiche;
mod images;
mod parametres;
mod personnes;
mod recherche;
mod zip;

pub use base::Base;
pub use erreur::{Erreur, Resultat};
pub use evenements::{Evenement, Genre, SaisieEvenement};
pub use images::{Emplacement, ReglageImage};
pub use parametres::{Apparence, ModeSombre};
pub use personnes::{Personne, SaisiePersonne};

#[cfg(test)]
mod essais;

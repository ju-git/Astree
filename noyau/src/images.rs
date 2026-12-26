//! Images de personnalisation : le fichier choisi est copié dans
//! `DATA\images`, et la table `Parametres` retient son nom et son opacité.

use std::fs;
use std::path::Path;

use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

use crate::{Base, Erreur, Resultat};

pub const DOSSIER_IMAGES: &str = "images";
const TAILLE_MAXIMALE: u64 = 50 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Emplacement {
    /// Le bandeau d'icônes.
    Bandeau,
    /// L'arrière-plan de la fiche d'une personne.
    Fiche,
}

impl Emplacement {
    fn nom(self) -> &'static str {
        match self {
            Emplacement::Bandeau => "bandeau",
            Emplacement::Fiche => "fiche",
        }
    }

    fn cle_fichier(self) -> String {
        format!("image_{}", self.nom())
    }

    fn cle_opacite(self) -> String {
        format!("opacite_{}", self.nom())
    }

    /// En pourcentage. Faible sous la fiche, pour que le texte reste lisible.
    fn opacite_par_defaut(self) -> u8 {
        match self {
            Emplacement::Bandeau => 60,
            Emplacement::Fiche => 15,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ReglageImage {
    /// Nom du fichier dans `DATA\images`, s'il y en a un.
    pub fichier: Option<String>,
    /// De 0 (invisible) à 100.
    pub opacite: u8,
}

/// Le format se lit dans les premiers octets, pas dans le nom du fichier.
fn extension(contenu: &[u8]) -> Option<&'static str> {
    if contenu.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some("jpg")
    } else if contenu.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("png")
    } else if contenu.starts_with(b"BM") {
        Some("bmp")
    } else {
        None
    }
}

fn type_mime(fichier: &str) -> &'static str {
    match Path::new(fichier).extension().and_then(|e| e.to_str()) {
        Some("png") => "image/png",
        Some("bmp") => "image/bmp",
        _ => "image/jpeg",
    }
}

impl Base {
    pub fn reglage_image(&self, emplacement: Emplacement) -> Resultat<ReglageImage> {
        let dossier = self.data.join(DOSSIER_IMAGES);
        // Un fichier disparu (déplacé, base restaurée) vaut « pas d'image ».
        let fichier = self
            .parametre(&emplacement.cle_fichier())?
            .filter(|nom| dossier.join(nom).is_file());
        let opacite = self
            .parametre(&emplacement.cle_opacite())?
            .and_then(|v| v.parse().ok())
            .filter(|v| *v <= 100)
            .unwrap_or_else(|| emplacement.opacite_par_defaut());
        Ok(ReglageImage { fichier, opacite })
    }

    /// Copie l'image `source` dans les données. L'original n'est pas touché.
    pub fn definir_image(
        &self,
        emplacement: Emplacement,
        source: &Path,
        maintenant: NaiveDateTime,
    ) -> Resultat<()> {
        if fs::metadata(source)?.len() > TAILLE_MAXIMALE {
            return Err(Erreur::Saisie("L'image dépasse 50 Mo.".into()));
        }
        let contenu = fs::read(source)?;
        let extension = extension(&contenu).ok_or_else(|| {
            Erreur::Saisie(
                "Format non pris en charge : choisissez une image JPG, PNG ou BMP.".into(),
            )
        })?;

        let ancien = self.parametre(&emplacement.cle_fichier())?;
        let dossier = self.data.join(DOSSIER_IMAGES);
        fs::create_dir_all(&dossier)?;
        // Un nom neuf à chaque choix : l'affichage ne peut pas garder l'ancienne.
        let nom = format!(
            "{}-{}.{extension}",
            emplacement.nom(),
            maintenant.format("%Y%m%d%H%M%S%3f")
        );
        fs::write(dossier.join(&nom), contenu)?;
        self.definir_parametre(&emplacement.cle_fichier(), &nom)?;
        if let Some(ancien) = ancien.filter(|a| *a != nom) {
            // Au pire il reste un fichier inutile.
            let _ = fs::remove_file(dossier.join(ancien));
        }
        Ok(())
    }

    pub fn retirer_image(&self, emplacement: Emplacement) -> Resultat<()> {
        let ancien = self.parametre(&emplacement.cle_fichier())?;
        self.effacer_parametre(&emplacement.cle_fichier())?;
        if let Some(ancien) = ancien {
            let _ = fs::remove_file(self.data.join(DOSSIER_IMAGES).join(ancien));
        }
        Ok(())
    }

    pub fn definir_opacite(&self, emplacement: Emplacement, opacite: u8) -> Resultat<()> {
        if opacite > 100 {
            return Err(Erreur::Saisie("L'opacité va de 0 à 100.".into()));
        }
        self.definir_parametre(&emplacement.cle_opacite(), &opacite.to_string())
    }

    /// Type et contenu d'une image en service. Tout autre nom est refusé : on
    /// ne peut pas lire par ce chemin un fichier quelconque.
    pub fn lire_image(&self, nom: &str) -> Option<(&'static str, Vec<u8>)> {
        let en_service = [Emplacement::Bandeau, Emplacement::Fiche]
            .into_iter()
            .any(|e| {
                self.reglage_image(e)
                    .is_ok_and(|r| r.fichier.as_deref() == Some(nom))
            });
        if !en_service {
            return None;
        }
        let contenu = fs::read(self.data.join(DOSSIER_IMAGES).join(nom)).ok()?;
        Some((type_mime(nom), contenu))
    }
}

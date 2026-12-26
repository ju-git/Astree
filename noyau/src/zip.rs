//! Écriture d'une archive .zip sans compression, ce qui suffit à quelques
//! fichiers de texte. Les noms sont en UTF-8.

use chrono::{Datelike, NaiveDateTime, Timelike};

use crate::{Erreur, Resultat};

const VERSION: u16 = 20;
/// Indique que les noms de fichiers sont en UTF-8.
const NOMS_UTF8: u16 = 0x0800;

pub(crate) struct Archive {
    contenu: Vec<u8>,
    repertoire: Vec<u8>,
    nombre: u16,
    heure: u16,
    date: u16,
}

fn trop_grand<E>(_: E) -> Erreur {
    Erreur::Technique("les données sont trop volumineuses pour une archive .zip".into())
}

fn crc32(donnees: &[u8]) -> u32 {
    !donnees.iter().fold(!0u32, |crc, octet| {
        (0..8).fold(crc ^ u32::from(*octet), |c, _| {
            (c >> 1) ^ (0xEDB8_8320 & (c & 1).wrapping_neg())
        })
    })
}

fn ecrire16(sortie: &mut Vec<u8>, valeurs: &[u16]) {
    sortie.extend(valeurs.iter().flat_map(|v| v.to_le_bytes()));
}

fn ecrire32(sortie: &mut Vec<u8>, valeurs: &[u32]) {
    sortie.extend(valeurs.iter().flat_map(|v| v.to_le_bytes()));
}

impl Archive {
    pub(crate) fn nouvelle(maintenant: NaiveDateTime) -> Archive {
        // Format de date de MS-DOS, qui commence en 1980.
        let annee = (maintenant.year().clamp(1980, 2107) - 1980) as u16;
        Archive {
            contenu: Vec::new(),
            repertoire: Vec::new(),
            nombre: 0,
            heure: (maintenant.hour() << 11 | maintenant.minute() << 5 | (maintenant.second() / 2))
                as u16,
            date: annee << 9 | (maintenant.month() << 5 | maintenant.day()) as u16,
        }
    }

    /// Ajoute un fichier, ou un dossier si le nom finit par « / ».
    pub(crate) fn ajouter(&mut self, nom: &str, donnees: &[u8]) -> Resultat<()> {
        let position = u32::try_from(self.contenu.len()).map_err(trop_grand)?;
        let taille = u32::try_from(donnees.len()).map_err(trop_grand)?;
        let longueur = u16::try_from(nom.len()).map_err(trop_grand)?;
        let crc = crc32(donnees);
        self.nombre = self.nombre.checked_add(1).ok_or_else(|| trop_grand(()))?;

        let (heure, date) = (self.heure, self.date);
        ecrire32(&mut self.contenu, &[0x0403_4B50]);
        ecrire16(&mut self.contenu, &[VERSION, NOMS_UTF8, 0, heure, date]);
        ecrire32(&mut self.contenu, &[crc, taille, taille]);
        ecrire16(&mut self.contenu, &[longueur, 0]);
        self.contenu.extend_from_slice(nom.as_bytes());
        self.contenu.extend_from_slice(donnees);

        let r = &mut self.repertoire;
        ecrire32(r, &[0x0201_4B50]);
        ecrire16(r, &[VERSION, VERSION, NOMS_UTF8, 0, heure, date]);
        ecrire32(r, &[crc, taille, taille]);
        // Longueurs du nom, des extensions et du commentaire, disque, attributs.
        ecrire16(r, &[longueur, 0, 0, 0, 0]);
        ecrire32(r, &[0, position]);
        r.extend_from_slice(nom.as_bytes());
        Ok(())
    }

    pub(crate) fn terminer(mut self) -> Resultat<Vec<u8>> {
        let position = u32::try_from(self.contenu.len()).map_err(trop_grand)?;
        let taille = u32::try_from(self.repertoire.len()).map_err(trop_grand)?;
        self.contenu.append(&mut self.repertoire);
        ecrire32(&mut self.contenu, &[0x0605_4B50]);
        ecrire16(&mut self.contenu, &[0, 0, self.nombre, self.nombre]);
        ecrire32(&mut self.contenu, &[taille, position]);
        ecrire16(&mut self.contenu, &[0]);
        Ok(self.contenu)
    }
}

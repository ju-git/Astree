//! Export de toutes les données dans une archive .zip : les fiches en Markdown,
//! les personnes (texte, vCard, CSV) et le calendrier (texte, iCalendar).

use std::collections::HashSet;

use chrono::{NaiveDate, NaiveDateTime, NaiveTime, TimeDelta};

use crate::zip::Archive;
use crate::{Base, Evenement, Genre, Personne, Resultat};

const SEPARATEUR: &str = "=============";
/// Pour qu'Excel reconnaisse l'UTF-8.
const MARQUE_UTF8: char = '\u{FEFF}';

/// Une valeur tenant sur une ligne.
fn ligne(texte: &str) -> String {
    texte.replace("\r\n", " ").replace(['\r', '\n'], " ")
}

fn nom_complet(prenom: &str, nom: &str) -> String {
    format!("{prenom} {nom}").trim().to_string()
}

/// Nom de fichier accepté par Windows, distinct de ceux déjà pris.
fn nom_de_fichier(nom: &str, pris: &mut HashSet<String>) -> String {
    let propre: String = nom
        .chars()
        .map(|c| {
            if c.is_control() || r#"<>:"/\|?*"#.contains(c) {
                '_'
            } else {
                c
            }
        })
        .collect();
    let mut base = propre.trim().trim_end_matches(['.', ' ']).to_string();
    // « CON », « NUL », « COM1 »… désignent des périphériques.
    let racine = base.split('.').next().unwrap_or("").trim().to_uppercase();
    let numerote = racine.len() == 4
        && (racine.starts_with("COM") || racine.starts_with("LPT"))
        && racine.ends_with(|c: char| c.is_ascii_digit());
    if base.is_empty() || numerote || ["CON", "PRN", "AUX", "NUL"].contains(&racine.as_str()) {
        base = format!("_{base}");
    }
    let mut choisi = base.clone();
    let mut numero = 1;
    while !pris.insert(choisi.to_lowercase()) {
        numero += 1;
        choisi = format!("{base} ({numero})");
    }
    choisi
}

fn personnes_en_texte(personnes: &[Personne]) -> String {
    personnes
        .iter()
        .map(|p| {
            format!(
                "Prénom : {}\r\nNom : {}\r\nÂge : {}\r\nVille : {}\r\nTéléphone : {}\r\n\
                 Couleur icône : {}\r\n",
                ligne(&p.prenom),
                ligne(&p.nom),
                p.age,
                ligne(&p.ville),
                ligne(&p.telephone),
                p.couleur_icone,
            )
        })
        .collect::<Vec<_>>()
        .join(&format!("{SEPARATEUR}\r\n"))
}

/// Séparateur « ; » : celui qu'attend un tableur réglé en français.
fn personnes_en_csv(personnes: &[Personne]) -> String {
    let rangee = |champs: &[&str]| {
        let cites: Vec<String> = champs
            .iter()
            .map(|c| format!("\"{}\"", c.replace('"', "\"\"")))
            .collect();
        format!("{}\r\n", cites.join(";"))
    };
    let mut csv = String::from(MARQUE_UTF8);
    csv += &rangee(&[
        "Prénom",
        "Nom",
        "Âge",
        "Ville",
        "Téléphone",
        "Couleur icône",
    ]);
    for p in personnes {
        csv += &rangee(&[
            &p.prenom,
            &p.nom,
            &p.age.to_string(),
            &p.ville,
            &p.telephone,
            &p.couleur_icone,
        ]);
    }
    csv
}

/// Échappement commun aux formats vCard et iCalendar.
fn echapper(texte: &str) -> String {
    texte
        .replace('\\', "\\\\")
        .replace(';', "\\;")
        .replace(',', "\\,")
        .replace("\r\n", "\\n")
        .replace(['\r', '\n'], "\\n")
}

/// Ces deux formats limitent les lignes à 75 octets : la suite est reportée sur
/// des lignes commençant par une espace, sans couper un caractère.
fn plier(sortie: &mut String, propriete: &str) {
    let mut octets = 0;
    for c in propriete.chars() {
        if octets + c.len_utf8() > 75 {
            sortie.push_str("\r\n ");
            octets = 1;
        }
        sortie.push(c);
        octets += c.len_utf8();
    }
    sortie.push_str("\r\n");
}

fn personnes_en_vcard(personnes: &[Personne]) -> String {
    let mut vcard = String::new();
    for p in personnes {
        plier(&mut vcard, "BEGIN:VCARD");
        plier(&mut vcard, "VERSION:3.0");
        plier(
            &mut vcard,
            &format!("N:{};{};;;", echapper(&p.nom), echapper(&p.prenom)),
        );
        let complet = nom_complet(&p.prenom, &p.nom);
        plier(&mut vcard, &format!("FN:{}", echapper(&complet)));
        if !p.telephone.is_empty() {
            plier(&mut vcard, &format!("TEL:{}", echapper(&p.telephone)));
        }
        plier(&mut vcard, &format!("ADR:;;;{};;;", echapper(&p.ville)));
        let note = format!("Âge : {}\nCouleur icône : {}", p.age, p.couleur_icone);
        plier(&mut vcard, &format!("NOTE:{}", echapper(&note)));
        plier(&mut vcard, "END:VCARD");
    }
    vcard
}

fn debut(e: &Evenement) -> Option<NaiveDateTime> {
    let date = NaiveDate::parse_from_str(&e.date, "%Y-%m-%d").ok()?;
    let heure = NaiveTime::parse_from_str(&e.heure, "%H:%M").ok()?;
    Some(date.and_time(heure))
}

fn calendrier_en_texte(evenements: &[Evenement]) -> String {
    evenements
        .iter()
        .map(|e| {
            let objet = match e.genre {
                Genre::Rdv => format!("Type : Rendez-vous\r\nTitre : {}", ligne(&e.titre)),
                Genre::Seance => format!(
                    "Type : Séance\r\nPersonne : {}\r\nVille : {}",
                    ligne(&nom_complet(&e.prenom, &e.nom)),
                    ligne(&e.ville),
                ),
            };
            let date =
                debut(e).map_or_else(|| e.date.clone(), |d| d.format("%d/%m/%Y").to_string());
            format!(
                "{objet}\r\nDate : {date}\r\nHeure : {}\r\nDurée : {} min\r\n",
                e.heure, e.duree
            )
        })
        .collect::<Vec<_>>()
        .join(&format!("{SEPARATEUR}\r\n"))
}

/// Les heures sont locales, sans fuseau, comme à la saisie.
fn calendrier_en_ics(evenements: &[Evenement], horodatage_utc: NaiveDateTime) -> String {
    const FORMAT: &str = "%Y%m%dT%H%M%S";
    let mut ics = String::new();
    plier(&mut ics, "BEGIN:VCALENDAR");
    plier(&mut ics, "VERSION:2.0");
    plier(&mut ics, "PRODID:-//Astree//Astree//FR");
    for e in evenements {
        let Some(debut) = debut(e) else {
            continue;
        };
        let fin = debut + TimeDelta::minutes(e.duree);
        let titre = match e.genre {
            Genre::Rdv => e.titre.clone(),
            Genre::Seance => format!("Séance : {}", nom_complet(&e.prenom, &e.nom)),
        };
        plier(&mut ics, "BEGIN:VEVENT");
        plier(&mut ics, &format!("UID:evenement-{}@astree", e.id));
        plier(
            &mut ics,
            &format!("DTSTAMP:{}Z", horodatage_utc.format(FORMAT)),
        );
        plier(&mut ics, &format!("DTSTART:{}", debut.format(FORMAT)));
        plier(&mut ics, &format!("DTEND:{}", fin.format(FORMAT)));
        plier(&mut ics, &format!("SUMMARY:{}", echapper(&titre)));
        if !e.ville.is_empty() {
            plier(&mut ics, &format!("LOCATION:{}", echapper(&e.ville)));
        }
        plier(&mut ics, "END:VEVENT");
    }
    plier(&mut ics, "END:VCALENDAR");
    ics
}

impl Base {
    /// Le contenu d'une archive .zip rassemblant toutes les données saisies.
    pub fn exporter(
        &self,
        maintenant: NaiveDateTime,
        horodatage_utc: NaiveDateTime,
    ) -> Resultat<Vec<u8>> {
        let personnes = self.personnes()?;
        let evenements = self.evenements("0000-01-01", "9999-12-31", maintenant)?;
        let mut archive = Archive::nouvelle(maintenant);

        archive.ajouter("Fiches/", &[])?;
        let mut pris = HashSet::new();
        for p in &personnes {
            let (_, fiche) = self.prenom_et_fiche(p.id)?;
            if fiche.trim().is_empty() {
                continue;
            }
            let nom = nom_de_fichier(&nom_complet(&p.prenom, &p.nom), &mut pris);
            archive.ajouter(&format!("Fiches/{nom}.md"), fiche.as_bytes())?;
        }

        archive.ajouter("Personnes/", &[])?;
        archive.ajouter(
            "Personnes/personnes.txt",
            personnes_en_texte(&personnes).as_bytes(),
        )?;
        archive.ajouter(
            "Personnes/personnes.vcf",
            personnes_en_vcard(&personnes).as_bytes(),
        )?;
        archive.ajouter(
            "Personnes/personnes.csv",
            personnes_en_csv(&personnes).as_bytes(),
        )?;

        archive.ajouter("Calendrier/", &[])?;
        archive.ajouter(
            "Calendrier/calendrier.txt",
            calendrier_en_texte(&evenements).as_bytes(),
        )?;
        archive.ajouter(
            "Calendrier/calendrier.ics",
            calendrier_en_ics(&evenements, horodatage_utc).as_bytes(),
        )?;

        archive.terminer()
    }
}

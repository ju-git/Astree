//! La fiche d'une personne : un document Markdown et ses titres automatiques.

use chrono::{Datelike, NaiveDate};
use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};
use rusqlite::params;

use crate::{Base, Resultat};

const MOIS: [&str; 12] = [
    "janvier",
    "février",
    "mars",
    "avril",
    "mai",
    "juin",
    "juillet",
    "août",
    "septembre",
    "octobre",
    "novembre",
    "décembre",
];

/// « Séance du 1er décembre 2026 »
pub fn titre_seance(date: NaiveDate) -> String {
    let jour = match date.day() {
        1 => "1er".to_string(),
        n => n.to_string(),
    };
    format!(
        "Séance du {jour} {} {}",
        MOIS[date.month0() as usize],
        date.year()
    )
}

fn est_titre_seance(texte: &str) -> bool {
    let Some(reste) = texte.strip_prefix("Séance du ") else {
        return false;
    };
    let mots: Vec<&str> = reste.split_whitespace().collect();
    let [jour, mois, annee] = mots[..] else {
        return false;
    };
    let jour = if jour == "1er" { "1" } else { jour };
    jour.parse::<u8>().is_ok_and(|j| (1..=31).contains(&j))
        && MOIS.contains(&mois)
        && annee.parse::<u16>().is_ok()
}

/// Retire ce que l'éditeur ajoute sans que cela se voie.
fn nettoyer(ligne: &str) -> String {
    ligne
        .replace(['\u{200b}', '\u{feff}', '\\'], "")
        .trim()
        .to_string()
}

fn est_separateur(ligne: &str) -> bool {
    let signes: Vec<char> = ligne.chars().filter(|c| !c.is_whitespace()).collect();
    signes.len() >= 3
        && matches!(signes[0], '-' | '*' | '_')
        && signes.iter().all(|c| *c == signes[0])
}

/// Vraie si la fiche ne contient rien d'autre que les titres automatiques
/// et leurs séparateurs.
pub fn est_vide(markdown: &str, prenom: &str) -> bool {
    let titre = nettoyer(prenom);
    markdown.lines().map(nettoyer).all(|ligne| {
        ligne.is_empty()
            || est_separateur(&ligne)
            || ligne.strip_prefix("# ").is_some_and(|t| t.trim() == titre)
            || ligne
                .strip_prefix("## ")
                .is_some_and(|t| est_titre_seance(t.trim()))
    })
}

/// Remplace le titre portant l'ancien prénom.
pub fn renommer(markdown: &str, ancien: &str, nouveau: &str) -> String {
    let ancien = nettoyer(ancien);
    markdown
        .split('\n')
        .map(|ligne| match nettoyer(ligne).strip_prefix("# ") {
            Some(t) if t.trim() == ancien => format!("# {nouveau}"),
            _ => ligne.to_string(),
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Les fiches n'ont pas d'images : une image collée est remplacée par son
/// texte de remplacement.
pub fn sans_images(markdown: &str) -> String {
    let mut remplacements = Vec::new();
    let mut image = None;
    for (evenement, etendue) in Parser::new_ext(markdown, Options::ENABLE_TABLES).into_offset_iter()
    {
        match evenement {
            Event::Start(Tag::Image { .. }) if image.is_none() => {
                image = Some((etendue, String::new()));
            }
            Event::End(TagEnd::Image) => {
                if let Some((e, alt)) = image.take() {
                    remplacements.push((e, alt));
                }
            }
            Event::Text(t) => {
                if let Some((_, alt)) = image.as_mut() {
                    alt.push_str(&t);
                }
            }
            Event::Html(h) | Event::InlineHtml(h) if h.to_ascii_lowercase().contains("<img") => {
                remplacements.push((etendue, sans_balises_img(&h)));
            }
            _ => {}
        }
    }
    let mut resultat = markdown.to_string();
    // De la fin vers le début, pour que les positions restent valables.
    for (etendue, texte) in remplacements.into_iter().rev() {
        resultat.replace_range(etendue, &texte);
    }
    resultat
}

fn sans_balises_img(html: &str) -> String {
    let mut reste = html;
    let mut resultat = String::new();
    while let Some(debut) = reste.to_ascii_lowercase().find("<img") {
        resultat.push_str(&reste[..debut]);
        reste = match reste[debut..].find('>') {
            Some(fin) => &reste[debut + fin + 1..],
            None => "",
        };
    }
    resultat.push_str(reste);
    resultat
}

impl Base {
    /// Rend le texte de la fiche après avoir ajouté, au besoin, les titres
    /// automatiques : le prénom sur une fiche vide, et le titre de séance le
    /// jour d'une séance (une seule fois par jour).
    pub fn ouvrir_fiche(&self, id: i64, aujourdhui: NaiveDate) -> Resultat<String> {
        let (prenom, ancien) = self.prenom_et_fiche(id)?;
        let mut texte = ancien.clone();
        if texte.trim().is_empty() {
            texte = format!("# {prenom}\n");
        }

        let date = aujourdhui.format("%Y-%m-%d").to_string();
        let a_ajouter: bool = self.connexion.query_row(
            "SELECT EXISTS (SELECT 1 FROM Evenements WHERE personne_id = ?1 AND date = ?2)
             AND NOT EXISTS (SELECT 1 FROM TitresAjoutes WHERE personne_id = ?1 AND date = ?2)",
            params![id, date],
            |l| l.get(0),
        )?;

        let transaction = self.connexion.unchecked_transaction()?;
        if a_ajouter {
            let titre = titre_seance(aujourdhui);
            let deja_la = texte
                .lines()
                .any(|l| nettoyer(l).strip_prefix("## ") == Some(titre.as_str()));
            if !deja_la {
                texte = format!("{}\n\n---\n\n## {titre}\n", texte.trim_end());
            }
            transaction.execute(
                "INSERT INTO TitresAjoutes (personne_id, date) VALUES (?1, ?2)",
                params![id, date],
            )?;
        }
        if texte != ancien {
            transaction.execute(
                "UPDATE Personnes SET fiche = ?1 WHERE id = ?2",
                params![texte, id],
            )?;
        }
        transaction.commit()?;
        Ok(texte)
    }

    /// Enregistre la fiche et rend le texte réellement conservé.
    pub fn enregistrer_fiche(&self, id: i64, markdown: &str) -> Resultat<String> {
        self.prenom_et_fiche(id)?;
        let texte = sans_images(markdown);
        self.connexion.execute(
            "UPDATE Personnes SET fiche = ?1 WHERE id = ?2",
            params![texte, id],
        )?;
        Ok(texte)
    }
}

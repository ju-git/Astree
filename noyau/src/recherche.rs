//! Recherche d'une personne parmi tout ce que l'on sait d'elle : identité,
//! âge, ville, téléphone et texte de sa fiche.

use pulldown_cmark::{Event, Options, Parser, TagEnd};
use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

use crate::{Base, Resultat};

/// Minuscules sans accents : « Éléonore » se trouve en tapant « eleonore ».
fn simplifier(texte: &str) -> String {
    let mut simple = String::with_capacity(texte.len());
    for c in texte
        .nfd()
        .filter(|c| !is_combining_mark(*c) && !matches!(c, '\u{200b}' | '\u{feff}'))
        .flat_map(char::to_lowercase)
    {
        match c {
            'œ' => simple.push_str("oe"),
            'æ' => simple.push_str("ae"),
            '’' => simple.push('\''),
            _ => simple.push(c),
        }
    }
    simple
}

/// Le texte tel qu'on le lit, sans les signes de mise en forme : un mot en
/// partie en gras reste un seul mot.
fn texte_visible(markdown: &str) -> String {
    let mut texte = String::new();
    for evenement in Parser::new_ext(markdown, Options::ENABLE_TABLES) {
        match evenement {
            Event::Text(t) | Event::Code(t) => texte.push_str(&t),
            Event::SoftBreak | Event::HardBreak => texte.push(' '),
            Event::End(
                TagEnd::Paragraph
                | TagEnd::Heading(_)
                | TagEnd::Item
                | TagEnd::TableCell
                | TagEnd::CodeBlock,
            ) => texte.push('\n'),
            _ => {}
        }
    }
    texte
}

fn chiffres(texte: &str) -> String {
    texte.chars().filter(char::is_ascii_digit).collect()
}

/// Une saisie faite de chiffres et de ponctuation est un numéro de téléphone,
/// quelle que soit la façon de grouper les chiffres.
fn est_numero(saisie: &str) -> bool {
    chiffres(saisie).len() >= 3
        && saisie
            .chars()
            .all(|c| c.is_ascii_digit() || " .-+()/".contains(c))
}

/// Un nombre doit correspondre en entier : « 8 » ne trouve ni 38 ni 78.
fn contient(texte: &str, mot: &str) -> bool {
    if mot.chars().all(|c| c.is_ascii_digit()) {
        texte
            .split(|c: char| !c.is_ascii_digit())
            .any(|nombre| nombre == mot)
    } else {
        texte.contains(mot)
    }
}

impl Base {
    /// Identifiants des personnes qui correspondent. Tous les mots saisis
    /// doivent se trouver chez la personne, dans n'importe quel ordre.
    pub fn rechercher(&self, saisie: &str) -> Resultat<Vec<i64>> {
        let saisie = simplifier(saisie.trim());
        let numero = est_numero(&saisie).then(|| chiffres(&saisie));

        let mut requete = self.connexion.prepare(
            "SELECT id, prenom, nom, age, ville, telephone, fiche FROM Personnes ORDER BY id",
        )?;
        let mut lignes = requete.query([])?;
        let mut trouvees = Vec::new();
        while let Some(l) = lignes.next()? {
            let telephone: String = l.get(5)?;
            let tout = simplifier(&format!(
                "{} {}\n{} ans\n{}\n{telephone}\n{}",
                l.get::<_, String>(1)?,
                l.get::<_, String>(2)?,
                l.get::<_, i64>(3)?,
                l.get::<_, String>(4)?,
                texte_visible(&l.get::<_, String>(6)?),
            ));
            let correspond = match &numero {
                Some(n) => chiffres(&telephone).contains(n) || tout.contains(&saisie),
                None => saisie.split_whitespace().all(|mot| contient(&tout, mot)),
            };
            if correspond {
                trouvees.push(l.get(0)?);
            }
        }
        Ok(trouvees)
    }
}

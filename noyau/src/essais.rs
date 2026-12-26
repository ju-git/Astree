//! Tests des règles métier sur une vraie base, dans un dossier temporaire.

use chrono::{NaiveDate, NaiveDateTime};
use tempfile::TempDir;

use crate::base::{DOSSIER_SAUVEGARDES, FICHIER_BASE};
use crate::images::DOSSIER_IMAGES;
use crate::{Base, Emplacement, Erreur, Genre, ModeSombre, SaisieEvenement, SaisiePersonne, fiche};

fn le(jour: &str, heure: &str) -> NaiveDateTime {
    NaiveDateTime::parse_from_str(&format!("{jour} {heure}"), "%Y-%m-%d %H:%M").unwrap()
}

fn date(jour: &str) -> NaiveDate {
    NaiveDate::parse_from_str(jour, "%Y-%m-%d").unwrap()
}

fn maintenant() -> NaiveDateTime {
    le("2026-12-07", "12:00")
}

fn base() -> (TempDir, Base) {
    let dossier = tempfile::tempdir().unwrap();
    let base = Base::ouvrir(dossier.path(), maintenant()).unwrap();
    (dossier, base)
}

fn marie() -> SaisiePersonne {
    SaisiePersonne {
        prenom: "Marie".into(),
        nom: String::new(),
        age: Some(34),
        ville: "Lyon".into(),
        couleur_icone: "#3366cc".into(),
        telephone: String::new(),
    }
}

fn seance(personne: i64, jour: &str, heure: &str) -> SaisieEvenement {
    SaisieEvenement {
        genre: Genre::Seance,
        titre: String::new(),
        personne_id: Some(personne),
        ville: "Lyon".into(),
        date: jour.into(),
        heure: heure.into(),
        duree: Some(60),
    }
}

fn rdv(jour: &str) -> SaisieEvenement {
    SaisieEvenement {
        genre: Genre::Rdv,
        titre: "Comptable".into(),
        personne_id: None,
        ville: String::new(),
        date: jour.into(),
        heure: "10:00".into(),
        duree: Some(60),
    }
}

#[test]
fn champs_obligatoires_d_une_personne() {
    let (_d, base) = base();
    for saisie in [
        SaisiePersonne {
            prenom: "  ".into(),
            ..marie()
        },
        SaisiePersonne {
            age: None,
            ..marie()
        },
        SaisiePersonne {
            age: Some(-1),
            ..marie()
        },
        SaisiePersonne {
            ville: "".into(),
            ..marie()
        },
        SaisiePersonne {
            couleur_icone: "rouge".into(),
            ..marie()
        },
    ] {
        assert!(matches!(
            base.ajouter_personne(&saisie),
            Err(Erreur::Saisie(_))
        ));
    }
    base.ajouter_personne(&marie()).unwrap();
    assert_eq!(base.personnes().unwrap().len(), 1);
}

#[test]
fn titre_de_seance_en_francais() {
    assert_eq!(
        fiche::titre_seance(date("2026-12-01")),
        "Séance du 1er décembre 2026"
    );
    assert_eq!(
        fiche::titre_seance(date("2027-08-15")),
        "Séance du 15 août 2027"
    );
}

#[test]
fn fiche_vide_recoit_le_prenom() {
    let (_d, base) = base();
    let id = base.ajouter_personne(&marie()).unwrap();
    assert_eq!(
        base.ouvrir_fiche(id, date("2026-12-07")).unwrap(),
        "# Marie\n"
    );
}

#[test]
fn titre_de_seance_ajoute_une_seule_fois_le_jour_meme() {
    let (_d, base) = base();
    let id = base.ajouter_personne(&marie()).unwrap();
    base.ajouter_evenement(&seance(id, "2026-12-07", "15:00"), false, maintenant())
        .unwrap();

    // La veille : rien.
    assert_eq!(
        base.ouvrir_fiche(id, date("2026-12-06")).unwrap(),
        "# Marie\n"
    );

    let attendu = "# Marie\n\n---\n\n## Séance du 7 décembre 2026\n";
    assert_eq!(base.ouvrir_fiche(id, date("2026-12-07")).unwrap(), attendu);
    assert_eq!(base.ouvrir_fiche(id, date("2026-12-07")).unwrap(), attendu);

    // Effacé volontairement : il ne revient pas.
    base.enregistrer_fiche(id, "# Marie\n\nNotes\n").unwrap();
    assert_eq!(
        base.ouvrir_fiche(id, date("2026-12-07")).unwrap(),
        "# Marie\n\nNotes\n"
    );
}

#[test]
fn fiche_vide_au_sens_de_la_suppression() {
    assert!(fiche::est_vide("", "Marie"));
    assert!(fiche::est_vide(
        "# Marie\n\n---\n\n## Séance du 7 décembre 2026\n\n\u{200b}\n",
        "Marie"
    ));
    assert!(!fiche::est_vide("# Marie\n\nAllergie aux chats\n", "Marie"));
    assert!(!fiche::est_vide("# Marie\n\n## Objectifs\n", "Marie"));
    assert!(!fiche::est_vide("# Marie\n\n## Séance du lundi\n", "Marie"));
}

#[test]
fn suppression_d_une_personne() {
    let (_d, base) = base();

    // Fiche seulement ouverte : supprimable.
    let id = base.ajouter_personne(&marie()).unwrap();
    base.ouvrir_fiche(id, date("2026-12-07")).unwrap();
    base.supprimer_personne(id).unwrap();

    // Fiche renseignée : refusée.
    let id = base.ajouter_personne(&marie()).unwrap();
    base.enregistrer_fiche(id, "# Marie\n\nNotes\n").unwrap();
    assert!(matches!(base.supprimer_personne(id), Err(Erreur::Refus(_))));

    // Séance, même à venir : refusée, puis possible une fois la séance ôtée.
    let id = base.ajouter_personne(&marie()).unwrap();
    let s = base
        .ajouter_evenement(&seance(id, "2027-01-10", "09:00"), false, maintenant())
        .unwrap();
    assert!(matches!(base.supprimer_personne(id), Err(Erreur::Refus(_))));
    base.supprimer_evenement(s, maintenant()).unwrap();
    base.supprimer_personne(id).unwrap();
}

#[test]
fn changer_le_prenom_garde_une_fiche_vide_supprimable() {
    let (_d, base) = base();
    let id = base.ajouter_personne(&marie()).unwrap();
    base.ouvrir_fiche(id, date("2026-12-07")).unwrap();
    let saisie = SaisiePersonne {
        prenom: "Maria".into(),
        ..marie()
    };
    base.modifier_personne(id, &saisie).unwrap();
    assert_eq!(
        base.ouvrir_fiche(id, date("2026-12-07")).unwrap(),
        "# Maria\n"
    );
    base.supprimer_personne(id).unwrap();
}

#[test]
fn seance_passee_intouchable() {
    let (_d, base) = base();
    let id = base.ajouter_personne(&marie()).unwrap();
    let s = base
        .ajouter_evenement(&seance(id, "2026-12-07", "14:00"), false, maintenant())
        .unwrap();

    let apres = le("2026-12-07", "15:00");
    assert!(matches!(
        base.supprimer_evenement(s, apres),
        Err(Erreur::Refus(_))
    ));
    assert!(matches!(
        base.modifier_evenement(s, &seance(id, "2027-01-01", "10:00"), true, apres),
        Err(Erreur::Refus(_))
    ));
    assert!(base.evenements("2026-12-07", "2026-12-07", apres).unwrap()[0].verrouille);

    // Une minute avant la fin, elle est encore modifiable.
    let avant = le("2026-12-07", "14:59");
    base.supprimer_evenement(s, avant).unwrap();
}

#[test]
fn seance_saisie_dans_le_passe_apres_confirmation() {
    let (_d, base) = base();
    let id = base.ajouter_personne(&marie()).unwrap();
    let saisie = seance(id, "2026-11-30", "10:00");
    assert!(matches!(
        base.ajouter_evenement(&saisie, false, maintenant()),
        Err(Erreur::ConfirmationPasse)
    ));
    base.ajouter_evenement(&saisie, true, maintenant()).unwrap();
}

#[test]
fn rendez_vous_passe_librement_supprimable() {
    let (_d, base) = base();
    let e = base
        .ajouter_evenement(&rdv("2026-01-05"), false, maintenant())
        .unwrap();
    base.supprimer_evenement(e, maintenant()).unwrap();
}

#[test]
fn saisie_d_evenement_incomplete() {
    let (_d, base) = base();
    for saisie in [
        SaisieEvenement {
            titre: " ".into(),
            ..rdv("2027-01-01")
        },
        SaisieEvenement {
            date: "".into(),
            ..rdv("2027-01-01")
        },
        SaisieEvenement {
            duree: Some(0),
            ..rdv("2027-01-01")
        },
        SaisieEvenement {
            personne_id: None,
            ..seance(1, "2027-01-01", "10:00")
        },
    ] {
        assert!(matches!(
            base.ajouter_evenement(&saisie, false, maintenant()),
            Err(Erreur::Saisie(_))
        ));
    }
}

#[test]
fn les_images_sont_retirees() {
    assert_eq!(
        fiche::sans_images("a ![un chat](https://x/chat.png) b\n"),
        "a un chat b\n"
    );
    assert_eq!(fiche::sans_images("a <img src=\"x\"> b\n"), "a  b\n");
    assert_eq!(fiche::sans_images("`![code](x)`\n"), "`![code](x)`\n");
}

#[test]
fn une_couleur_de_fond_par_theme() {
    let (_d, base) = base();
    let origine = base.apparence().unwrap();
    assert_eq!(origine.fond_clair, "#f3f4f6");

    base.definir_couleur_fond(Some("#102030"), false).unwrap();
    base.definir_couleur_fond(Some("#405060"), false).unwrap();
    assert_eq!(base.apparence().unwrap().fond_clair, "#405060");
    assert_eq!(base.apparence().unwrap().fond_sombre, origine.fond_sombre);

    base.definir_couleur_fond(Some("#000000"), true).unwrap();
    base.definir_couleur_fond(None, false).unwrap();
    assert_eq!(base.apparence().unwrap().fond_clair, "#f3f4f6");
    assert_eq!(base.apparence().unwrap().fond_sombre, "#000000");

    assert!(base.definir_couleur_fond(Some("bleu"), true).is_err());
}

#[test]
fn le_mode_sombre_suit_le_systeme_par_defaut() {
    let (_d, base) = base();
    assert_eq!(base.mode_sombre().unwrap(), ModeSombre::Systeme);
    for mode in [
        ModeSombre::Active,
        ModeSombre::Desactive,
        ModeSombre::Systeme,
    ] {
        base.definir_mode_sombre(mode).unwrap();
        assert_eq!(base.mode_sombre().unwrap(), mode);
    }
}

#[test]
fn une_sauvegarde_par_lancement_gardee_trente_jours() {
    let dossier = tempfile::tempdir().unwrap();
    let sauvegardes = dossier.path().join(DOSSIER_SAUVEGARDES);
    let compter = || std::fs::read_dir(&sauvegardes).map_or(0, |d| d.count());

    let base = Base::ouvrir(dossier.path(), le("2026-01-01", "08:00")).unwrap();
    base.ajouter_personne(&marie()).unwrap();
    drop(base);
    assert_eq!(compter(), 0, "rien à copier à la création");

    for jour in 1..=35 {
        let moment = le("2026-02-01", "08:00") + chrono::TimeDelta::days(jour);
        Base::ouvrir(dossier.path(), moment).unwrap();
    }
    // Une par jour : celle du jour et celles des 30 jours précédents.
    assert_eq!(compter(), 31);

    // La plus récente est lisible et contient les données.
    let derniere = std::fs::read_dir(&sauvegardes)
        .unwrap()
        .map(|e| e.unwrap().path())
        .max()
        .unwrap();
    let copie = rusqlite::Connection::open(derniere).unwrap();
    let nombre: i64 = copie
        .query_row("SELECT COUNT(*) FROM Personnes", [], |l| l.get(0))
        .unwrap();
    assert_eq!(nombre, 1);
}

#[test]
fn telephone_facultatif_enregistre_et_modifiable() {
    let (_d, base) = base();
    let saisie = SaisiePersonne {
        telephone: "  06 12 34 56 78 ".into(),
        ..marie()
    };
    let id = base.ajouter_personne(&saisie).unwrap();
    assert_eq!(base.personnes().unwrap()[0].telephone, "06 12 34 56 78");
    base.modifier_personne(id, &marie()).unwrap();
    assert_eq!(base.personnes().unwrap()[0].telephone, "");
}

#[test]
fn base_d_une_version_precedente_refusee_et_intacte() {
    let dossier = tempfile::tempdir().unwrap();
    let chemin = dossier.path().join(FICHIER_BASE);
    let ancienne = rusqlite::Connection::open(&chemin).unwrap();
    ancienne
        .execute_batch(
            "CREATE TABLE Personnes (id INTEGER PRIMARY KEY AUTOINCREMENT, prenom TEXT NOT NULL,
                 nom TEXT NOT NULL DEFAULT '', age INTEGER NOT NULL, ville TEXT NOT NULL,
                 couleur TEXT NOT NULL, fiche TEXT NOT NULL DEFAULT '');",
        )
        .unwrap();
    drop(ancienne);
    let avant = std::fs::read(&chemin).unwrap();

    let ouverture = Base::ouvrir(dossier.path(), maintenant());
    assert!(matches!(ouverture, Err(Erreur::Refus(_))));
    assert_eq!(std::fs::read(&chemin).unwrap(), avant);
    assert!(!dossier.path().join(DOSSIER_SAUVEGARDES).exists());
}

#[test]
fn recherche_dans_toutes_les_informations() {
    let (_d, base) = base();
    let marie_id = base
        .ajouter_personne(&SaisiePersonne {
            nom: "Dupont".into(),
            telephone: "06.12.34.56.78".into(),
            ..marie()
        })
        .unwrap();
    let eric = base
        .ajouter_personne(&SaisiePersonne {
            prenom: "Éric".into(),
            age: Some(8),
            ville: "Grenoble".into(),
            ..marie()
        })
        .unwrap();
    base.enregistrer_fiche(
        eric,
        "# Éric\n\nAllergie aux **ar**achides, sœur à l’école.\n",
    )
    .unwrap();

    let trouve = |texte: &str| base.rechercher(texte).unwrap();
    assert_eq!(trouve("eric"), [eric]);
    assert_eq!(trouve("ÉRIC"), [eric]);
    assert_eq!(trouve("dupont lyon"), [marie_id]);
    assert_eq!(trouve("8 ans"), [eric]);
    assert_eq!(trouve("arachides"), [eric], "mot en partie en gras");
    assert_eq!(trouve("soeur l'ecole"), [eric]);
    assert_eq!(trouve("0612345678"), [marie_id]);
    assert_eq!(trouve("34 56"), [marie_id]);
    assert_eq!(trouve(""), [marie_id, eric]);
    assert!(trouve("dupont grenoble").is_empty());
    assert!(
        trouve("**").is_empty(),
        "les signes de mise en forme ne comptent pas"
    );
}

#[test]
fn images_copiees_dans_les_donnees() {
    let (dossier, base) = base();
    let images = dossier.path().join(DOSSIER_IMAGES);
    let source = |nom: &str, contenu: &[u8]| {
        let chemin = dossier.path().join(nom);
        std::fs::write(&chemin, contenu).unwrap();
        chemin
    };
    let png = source("a.png", b"\x89PNG\r\n\x1a\n....");
    let jpg = source("b.JPEG", &[0xFF, 0xD8, 0xFF, 0xE0, 0]);
    let bmp = source("c.bmp", b"BM....");
    let faux = source("d.png", b"ceci n'est pas une image");

    let reglage = base.reglage_image(Emplacement::Bandeau).unwrap();
    assert_eq!((reglage.fichier, reglage.opacite), (None, 60));
    assert!(matches!(
        base.definir_image(Emplacement::Bandeau, &faux, maintenant()),
        Err(Erreur::Saisie(_))
    ));

    base.definir_image(Emplacement::Bandeau, &png, maintenant())
        .unwrap();
    let premier = base
        .reglage_image(Emplacement::Bandeau)
        .unwrap()
        .fichier
        .unwrap();
    assert!(premier.ends_with(".png"));
    assert_eq!(base.lire_image(&premier).unwrap().0, "image/png");

    // Remplacer : l'ancienne copie disparaît, l'original reste.
    base.definir_image(Emplacement::Bandeau, &jpg, le("2026-12-07", "12:01"))
        .unwrap();
    assert!(!images.join(&premier).exists());
    assert!(base.lire_image(&premier).is_none());
    assert!(png.exists() && jpg.exists());

    base.definir_image(Emplacement::Fiche, &bmp, maintenant())
        .unwrap();
    assert_eq!(std::fs::read_dir(&images).unwrap().count(), 2);

    base.retirer_image(Emplacement::Bandeau).unwrap();
    assert!(
        base.reglage_image(Emplacement::Bandeau)
            .unwrap()
            .fichier
            .is_none()
    );
    assert_eq!(std::fs::read_dir(&images).unwrap().count(), 1);

    // Rien d'autre que les images en service ne peut être lu.
    assert!(base.lire_image("../astree.db").is_none());
    assert!(base.lire_image("astree.db").is_none());

    base.definir_opacite(Emplacement::Fiche, 40).unwrap();
    assert_eq!(base.reglage_image(Emplacement::Fiche).unwrap().opacite, 40);
    assert!(base.definir_opacite(Emplacement::Fiche, 101).is_err());
}

#[test]
fn duree_de_l_historique_reglable() {
    let dossier = tempfile::tempdir().unwrap();
    let sauvegardes = dossier.path().join(DOSSIER_SAUVEGARDES);
    let base = Base::ouvrir(dossier.path(), le("2026-01-01", "08:00")).unwrap();
    assert_eq!(base.jours_sauvegarde().unwrap(), 30);
    assert!(base.definir_jours_sauvegarde(0).is_err());
    assert!(base.definir_jours_sauvegarde(3651).is_err());
    base.definir_jours_sauvegarde(5).unwrap();
    drop(base);

    // Un fichier nommé autrement n'est jamais supprimé.
    std::fs::create_dir_all(&sauvegardes).unwrap();
    std::fs::write(sauvegardes.join("astree_a_garder.db"), b"x").unwrap();

    for jour in 0..12 {
        let moment = le("2026-02-01", "08:00") + chrono::TimeDelta::days(jour);
        Base::ouvrir(dossier.path(), moment).unwrap();
    }
    assert_eq!(std::fs::read_dir(&sauvegardes).unwrap().count(), 6 + 1);
    assert!(sauvegardes.join("astree_a_garder.db").exists());
}

#[test]
fn export_de_toutes_les_donnees() {
    let (_dossier, base) = base();
    let mut saisie = marie();
    saisie.nom = "Durand; \"Dupont\"".into();
    saisie.telephone = "06 12 34 56 78".into();
    let id = base.ajouter_personne(&saisie).unwrap();
    base.ajouter_personne(&saisie).unwrap();
    base.enregistrer_fiche(id, "# Marie\n\nNotes de séance")
        .unwrap();
    base.ajouter_evenement(&seance(id, "2026-12-15", "10:00"), false, maintenant())
        .unwrap();
    base.ajouter_evenement(&rdv("2026-12-16"), false, maintenant())
        .unwrap();

    let archive = base.exporter(maintenant(), maintenant()).unwrap();
    assert!(archive.starts_with(b"PK\x03\x04"));
    // Les fichiers ne sont pas compressés : leur contenu se lit tel quel.
    let texte = String::from_utf8_lossy(&archive);
    for attendu in [
        "Fiches/Marie Durand; _Dupont_.md",
        "Notes de séance",
        "Personnes/personnes.txt",
        "Prénom : Marie\r\n",
        "=============\r\n",
        "\"Durand; \"\"Dupont\"\"\"",
        "N:Durand\\; \"Dupont\";Marie;;;",
        "Calendrier/calendrier.txt",
        "Type : Rendez-vous\r\nTitre : Comptable",
        "DTSTART:20261215T100000",
        "DTEND:20261215T110000",
    ] {
        assert!(texte.contains(attendu), "absent : {attendu}");
    }
}

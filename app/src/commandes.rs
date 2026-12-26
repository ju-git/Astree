//! Commandes appelées par l'interface. Les règles sont dans `astree-noyau`.

use std::sync::{Mutex, MutexGuard, PoisonError};

use astree_noyau::{
    Apparence, Base, Emplacement, Erreur, Evenement, ModeSombre, Personne, ReglageImage, Resultat,
    SaisieEvenement, SaisiePersonne,
};
use chrono::{Local, NaiveDateTime, Utc};
use serde::Serialize;
use tauri::http::{Response, StatusCode, header};
use tauri::{AppHandle, State, WebviewWindow};
use tauri_plugin_dialog::DialogExt;

use crate::{pdf, theme};

pub struct Etat(pub Mutex<Base>);

impl Etat {
    fn base(&self) -> MutexGuard<'_, Base> {
        // Une base SQLite reste cohérente même si une commande a échoué.
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

pub fn maintenant() -> NaiveDateTime {
    Local::now().naive_local()
}

#[tauri::command]
pub fn personnes(etat: State<'_, Etat>) -> Resultat<Vec<Personne>> {
    etat.base().personnes()
}

#[tauri::command]
pub fn ajouter_personne(etat: State<'_, Etat>, saisie: SaisiePersonne) -> Resultat<i64> {
    etat.base().ajouter_personne(&saisie)
}

#[tauri::command]
pub fn modifier_personne(etat: State<'_, Etat>, id: i64, saisie: SaisiePersonne) -> Resultat<()> {
    etat.base().modifier_personne(id, &saisie)
}

#[tauri::command]
pub fn supprimer_personne(etat: State<'_, Etat>, id: i64) -> Resultat<()> {
    etat.base().supprimer_personne(id)
}

#[tauri::command]
pub fn rechercher_personnes(etat: State<'_, Etat>, texte: String) -> Resultat<Vec<i64>> {
    etat.base().rechercher(&texte)
}

#[tauri::command]
pub fn ouvrir_fiche(etat: State<'_, Etat>, id: i64) -> Resultat<String> {
    etat.base().ouvrir_fiche(id, maintenant().date())
}

#[tauri::command]
pub fn enregistrer_fiche(etat: State<'_, Etat>, id: i64, markdown: String) -> Resultat<String> {
    etat.base().enregistrer_fiche(id, &markdown)
}

#[tauri::command]
pub fn evenements(etat: State<'_, Etat>, du: String, au: String) -> Resultat<Vec<Evenement>> {
    etat.base().evenements(&du, &au, maintenant())
}

#[tauri::command]
pub fn ajouter_evenement(
    etat: State<'_, Etat>,
    saisie: SaisieEvenement,
    passe_confirme: bool,
) -> Resultat<i64> {
    etat.base()
        .ajouter_evenement(&saisie, passe_confirme, maintenant())
}

#[tauri::command]
pub fn modifier_evenement(
    etat: State<'_, Etat>,
    id: i64,
    saisie: SaisieEvenement,
    passe_confirme: bool,
) -> Resultat<()> {
    etat.base()
        .modifier_evenement(id, &saisie, passe_confirme, maintenant())
}

#[tauri::command]
pub fn supprimer_evenement(etat: State<'_, Etat>, id: i64) -> Resultat<()> {
    etat.base().supprimer_evenement(id, maintenant())
}

#[tauri::command]
pub fn apparence(etat: State<'_, Etat>) -> Resultat<Apparence> {
    etat.base().apparence()
}

#[tauri::command]
pub fn definir_couleur_fond(
    etat: State<'_, Etat>,
    couleur: Option<String>,
    sombre: bool,
) -> Resultat<()> {
    etat.base().definir_couleur_fond(couleur.as_deref(), sombre)
}

#[tauri::command]
pub fn definir_mode_sombre(
    fenetre: WebviewWindow,
    etat: State<'_, Etat>,
    mode: ModeSombre,
) -> Resultat<()> {
    etat.base().definir_mode_sombre(mode)?;
    // La barre de titre et la page suivent.
    fenetre
        .set_theme(theme::de(mode))
        .map_err(|e| Erreur::Technique(e.to_string()))
}

#[tauri::command]
pub fn jours_sauvegarde(etat: State<'_, Etat>) -> Resultat<u32> {
    etat.base().jours_sauvegarde()
}

#[tauri::command]
pub fn definir_jours_sauvegarde(etat: State<'_, Etat>, jours: u32) -> Resultat<()> {
    etat.base().definir_jours_sauvegarde(jours)
}

/// Demande où enregistrer puis écrit l'archive de toutes les données. Rend
/// `None` si l'on annule.
#[tauri::command]
pub async fn exporter_donnees(
    app: AppHandle,
    fenetre: WebviewWindow,
    etat: State<'_, Etat>,
) -> Resultat<Option<String>> {
    let Some(choix) = app
        .dialog()
        .file()
        .set_parent(&fenetre)
        .set_title("Exporter les données")
        .add_filter("Archive ZIP", &["zip"])
        .set_file_name(format!("Astree_{}.zip", maintenant().format("%Y-%m-%d")))
        .blocking_save_file()
    else {
        return Ok(None);
    };
    let chemin = choix
        .into_path()
        .map_err(|e| Erreur::Technique(e.to_string()))?;
    let archive = etat.base().exporter(maintenant(), Utc::now().naive_utc())?;
    std::fs::write(&chemin, archive)?;
    Ok(Some(chemin.display().to_string()))
}

#[derive(Serialize)]
pub struct Images {
    bandeau: ReglageImage,
    fiche: ReglageImage,
}

#[tauri::command]
pub fn images(etat: State<'_, Etat>) -> Resultat<Images> {
    let base = etat.base();
    Ok(Images {
        bandeau: base.reglage_image(Emplacement::Bandeau)?,
        fiche: base.reglage_image(Emplacement::Fiche)?,
    })
}

/// Demande un fichier image et le copie dans les données. Rend `false` si
/// l'on annule.
#[tauri::command]
pub async fn choisir_image(
    app: AppHandle,
    fenetre: WebviewWindow,
    etat: State<'_, Etat>,
    emplacement: Emplacement,
) -> Resultat<bool> {
    let Some(choix) = app
        .dialog()
        .file()
        .set_parent(&fenetre)
        .set_title("Choisir une image")
        .add_filter("Images (JPG, PNG, BMP)", &["jpg", "jpeg", "png", "bmp"])
        .blocking_pick_file()
    else {
        return Ok(false);
    };
    let source = choix
        .into_path()
        .map_err(|e| Erreur::Technique(e.to_string()))?;
    etat.base()
        .definir_image(emplacement, &source, maintenant())?;
    Ok(true)
}

#[tauri::command]
pub fn retirer_image(etat: State<'_, Etat>, emplacement: Emplacement) -> Resultat<()> {
    etat.base().retirer_image(emplacement)
}

#[tauri::command]
pub fn definir_opacite(
    etat: State<'_, Etat>,
    emplacement: Emplacement,
    opacite: u8,
) -> Resultat<()> {
    etat.base().definir_opacite(emplacement, opacite)
}

/// Réponse à `astree-image://…` : l'interface affiche ainsi les images de DATA
/// sans avoir accès au disque.
pub fn servir_image(etat: &Etat, nom: &str) -> Response<Vec<u8>> {
    let image = etat.base().lire_image(nom);
    let reponse = match image {
        Some((mime, contenu)) => Response::builder()
            .header(header::CONTENT_TYPE, mime)
            .body(contenu),
        None => Response::builder()
            .status(StatusCode::NOT_FOUND)
            .body(Vec::new()),
    };
    reponse.expect("réponse bien formée")
}

#[tauri::command]
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

/// Demande où enregistrer puis écrit le PDF. Rend `None` si l'on annule.
///
/// Asynchrone pour ne pas bloquer le fil de la fenêtre, que l'on attend.
#[tauri::command]
pub async fn exporter_pdf(
    app: AppHandle,
    fenetre: WebviewWindow,
    nom: String,
) -> Result<Option<String>, String> {
    let nom = nom.replace(['<', '>', ':', '"', '/', '\\', '|', '?', '*'], "_");
    let Some(choix) = app
        .dialog()
        .file()
        .set_parent(&fenetre)
        .set_title("Enregistrer sous")
        .add_filter("Document PDF", &["pdf"])
        .set_file_name(format!("{nom}.pdf"))
        .blocking_save_file()
    else {
        return Ok(None);
    };
    let chemin = choix.into_path().map_err(|e| e.to_string())?;
    pdf::imprimer(&fenetre, &chemin)?;
    Ok(Some(chemin.display().to_string()))
}

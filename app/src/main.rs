// Pas de console derrière la fenêtre en version publiée.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commandes;
mod fenetre;
mod pdf;
mod theme;

use std::fs::{self, File, OpenOptions};
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use astree_noyau::Base;
use tauri::Manager;
use windows::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};
use windows_core::{HSTRING, w};

/// Code Windows : fichier déjà ouvert en exclusivité par un autre programme.
const ERREUR_PARTAGE: i32 = 32;

/// Le dossier DATA accompagne l'exécutable : l'application est portable.
fn dossier_data() -> Result<PathBuf, String> {
    let executable = std::env::current_exe().map_err(|e| e.to_string())?;
    let dossier = executable.parent().ok_or("exécutable sans dossier")?;
    Ok(dossier.join("DATA"))
}

/// Empêche d'ouvrir deux fois les mêmes données, ce qui ferait perdre des
/// modifications. Le verrou dure tant que le fichier rendu est ouvert.
fn verrouiller(data: &Path) -> Result<File, String> {
    fs::create_dir_all(data)
        .and_then(|()| {
            OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(false)
                .share_mode(0)
                .open(data.join("astree.lock"))
        })
        .map_err(|e| match e.raw_os_error() {
            Some(ERREUR_PARTAGE) => "Astree est déjà ouvert.".to_string(),
            _ => format!(
                "Impossible d'écrire dans le dossier :\n{}\n\n{e}",
                data.display()
            ),
        })
}

fn lancer() -> Result<(), String> {
    let data = dossier_data()?;
    let _verrou = verrouiller(&data)?;
    let base = Base::ouvrir(&data, commandes::maintenant())
        .map_err(|e| format!("Impossible d'ouvrir la base de données.\n\n{e}"))?;
    // Lu avant la fenêtre, pour qu'elle ne s'ouvre pas dans le mauvais thème.
    let mode = base.mode_sombre().map_err(|e| e.to_string())?;

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(commandes::Etat(Mutex::new(base)))
        .register_uri_scheme_protocol("astree-image", |contexte, requete| {
            let etat = contexte.app_handle().state::<commandes::Etat>();
            commandes::servir_image(&etat, requete.uri().path().trim_start_matches('/'))
        })
        .invoke_handler(tauri::generate_handler![
            commandes::personnes,
            commandes::ajouter_personne,
            commandes::modifier_personne,
            commandes::supprimer_personne,
            commandes::rechercher_personnes,
            commandes::images,
            commandes::choisir_image,
            commandes::retirer_image,
            commandes::definir_opacite,
            commandes::ouvrir_fiche,
            commandes::enregistrer_fiche,
            commandes::evenements,
            commandes::ajouter_evenement,
            commandes::modifier_evenement,
            commandes::supprimer_evenement,
            commandes::apparence,
            commandes::definir_couleur_fond,
            commandes::definir_mode_sombre,
            commandes::version,
            commandes::exporter_pdf,
            commandes::exporter_donnees,
            commandes::jours_sauvegarde,
            commandes::definir_jours_sauvegarde,
        ])
        .setup(move |app| {
            fenetre::creer(app, &data, theme::de(mode))?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .map_err(|e| e.to_string())
}

fn main() {
    if let Err(message) = lancer() {
        // SAFETY : les deux chaînes restent valides pendant l'appel.
        unsafe {
            MessageBoxW(
                None,
                &HSTRING::from(message),
                w!("Astree"),
                MB_OK | MB_ICONERROR,
            );
        }
        std::process::exit(1);
    }
}

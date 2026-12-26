//! Export PDF par WebView2 : la page est imprimée avec sa feuille de style
//! d'impression, qui ne montre que la zone `#impression`.

use std::path::Path;
use std::sync::mpsc;
use std::time::Duration;

use tauri::WebviewWindow;
use webview2_com::Microsoft::Web::WebView2::Win32::{ICoreWebView2_7, ICoreWebView2Environment6};
use webview2_com::PrintToPdfCompletedHandler;
use windows_core::{HSTRING, Interface};

const MM_PAR_POUCE: f64 = 25.4;
const LARGEUR_A4_MM: f64 = 210.0;
const HAUTEUR_A4_MM: f64 = 297.0;
const MARGE_MM: f64 = 18.0;

/// Écrit la page courante dans un PDF au format A4.
///
/// Ne doit pas être appelée depuis le fil principal, qu'elle attend.
pub fn imprimer(fenetre: &WebviewWindow, chemin: &Path) -> Result<(), String> {
    let (emetteur, recepteur) = mpsc::channel::<Result<(), String>>();
    let destination = HSTRING::from(chemin.as_os_str());

    fenetre
        .with_webview(move |webview| {
            let fin = emetteur.clone();
            // SAFETY : appels COM effectués sur le fil de la WebView, avec des
            // objets fournis par elle.
            let lancement: windows_core::Result<()> = (|| unsafe {
                let coeur: ICoreWebView2_7 = webview.controller().CoreWebView2()?.cast()?;
                let environnement: ICoreWebView2Environment6 = webview.environment().cast()?;

                let reglages = environnement.CreatePrintSettings()?;
                reglages.SetPageWidth(LARGEUR_A4_MM / MM_PAR_POUCE)?;
                reglages.SetPageHeight(HAUTEUR_A4_MM / MM_PAR_POUCE)?;
                reglages.SetMarginTop(MARGE_MM / MM_PAR_POUCE)?;
                reglages.SetMarginBottom(MARGE_MM / MM_PAR_POUCE)?;
                reglages.SetMarginLeft(MARGE_MM / MM_PAR_POUCE)?;
                reglages.SetMarginRight(MARGE_MM / MM_PAR_POUCE)?;
                reglages.SetShouldPrintHeaderAndFooter(false)?;

                let gestionnaire =
                    PrintToPdfCompletedHandler::create(Box::new(move |code, reussi| {
                        let _ = fin.send(match code {
                            Ok(()) if reussi => Ok(()),
                            Ok(()) => Err("le fichier n'a pas pu être écrit".to_string()),
                            Err(erreur) => Err(erreur.message()),
                        });
                        Ok(())
                    }));
                coeur.PrintToPdf(&destination, &reglages, &gestionnaire)
            })();
            if let Err(erreur) = lancement {
                let _ = emetteur.send(Err(erreur.message()));
            }
        })
        .map_err(|erreur| erreur.to_string())?;

    recepteur
        .recv_timeout(Duration::from_secs(60))
        .map_err(|_| "la génération du PDF n'a pas abouti".to_string())?
}

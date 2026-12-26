//! Création de la fenêtre principale et réglages de sa WebView2.

use std::path::Path;

use tauri::webview::NewWindowResponse;
use tauri::{App, Theme, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use webview2_com::Microsoft::Web::WebView2::Win32::{
    ICoreWebView2Settings3, ICoreWebView2Settings4,
};
use windows_core::Interface;

pub fn creer(app: &App, dossier_data: &Path, theme: Option<Theme>) -> tauri::Result<WebviewWindow> {
    let fenetre = WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
        .title("Astree")
        .inner_size(1200.0, 800.0)
        .min_inner_size(480.0, 520.0)
        .maximized(true)
        .theme(theme)
        // Le profil du moteur d'affichage reste lui aussi dans DATA.
        .data_directory(dossier_data.join("WebView2"))
        // L'application ne quitte jamais sa propre page.
        .on_navigation(|url| url.host_str() == Some("tauri.localhost"))
        .on_new_window(|_, _| NewWindowResponse::Deny)
        .build()?;

    fenetre.with_webview(|webview| {
        // SAFETY : appels COM effectués sur le fil de la WebView.
        let _: windows_core::Result<()> = (|| unsafe {
            let reglages = webview.controller().CoreWebView2()?.Settings()?;
            reglages.SetIsStatusBarEnabled(false)?;

            // Rien de ce qui est saisi ne doit être mémorisé par le navigateur.
            let saisie: ICoreWebView2Settings4 = reglages.cast()?;
            saisie.SetIsGeneralAutofillEnabled(false)?;
            saisie.SetIsPasswordAutosaveEnabled(false)?;

            // Pas de raccourcis de navigateur (F5, Ctrl+P…) hors mise au point.
            let clavier: ICoreWebView2Settings3 = reglages.cast()?;
            clavier.SetAreBrowserAcceleratorKeysEnabled(cfg!(debug_assertions))?;
            Ok(())
        })();
    })?;

    Ok(fenetre)
}

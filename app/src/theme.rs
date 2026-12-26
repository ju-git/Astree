//! Correspondance entre le réglage « Mode sombre » et le thème de la fenêtre.

use astree_noyau::ModeSombre;
use tauri::Theme;

/// `None` laisse la fenêtre suivre Windows. La page voit le même thème que la
/// barre de titre (`prefers-color-scheme`).
pub fn de(mode: ModeSombre) -> Option<Theme> {
    match mode {
        ModeSombre::Active => Some(Theme::Dark),
        ModeSombre::Desactive => Some(Theme::Light),
        ModeSombre::Systeme => None,
    }
}

//! Prépare les ressources Windows de l'exécutable.
//!
//! L'icône est tirée de `ui/icon/oiseau-FOSS.png` à chaque compilation : l'image
//! reste la seule source, aux différentes tailles que Windows utilise. Elle est
//! posée sur un fond clair aux coins arrondis, pour rester visible sur une barre
//! des tâches sombre.

use std::fs::File;
use std::io::BufReader;
use std::path::PathBuf;

use ico::{IconDir, IconDirEntry, IconImage, ResourceType};

const IMAGE: &str = "../ui/icon/oiseau-FOSS.png";
const TAILLES: [u32; 9] = [16, 20, 24, 32, 40, 48, 64, 128, 256];
const FOND: [u8; 3] = [255, 255, 255];
/// Largeur de l'image et rayon des coins, en proportion du côté du fond.
const PART_IMAGE: f32 = 0.84;
const PART_RAYON: f32 = 0.22;

fn main() {
    println!("cargo:rerun-if-changed={IMAGE}");
    let sortie = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR absent"));
    let icone = sortie.join("astree.ico");
    ecrire_icone(&icone);

    let attributs = tauri_build::Attributes::new()
        .windows_attributes(tauri_build::WindowsAttributes::new().window_icon_path(&icone));
    tauri_build::try_build(attributs).expect("préparation de Tauri");
}

fn ecrire_icone(destination: &PathBuf) {
    let fichier = File::open(IMAGE).expect("image de l'icône introuvable");
    let image = IconImage::read_png(BufReader::new(fichier)).expect("image de l'icône illisible");
    assert_eq!(
        image.width(),
        image.height(),
        "l'image de l'icône doit être carrée"
    );

    let (composee, cote) = sur_fond(image.rgba_data(), image.width() as usize);
    let mut icone = IconDir::new(ResourceType::Icon);
    for taille in TAILLES {
        let pixels = reduire(&composee, cote, taille as usize);
        let reduite = IconImage::from_rgba_data(taille, taille, pixels);
        icone.add_entry(IconDirEntry::encode(&reduite).expect("encodage de l'icône"));
    }
    let fichier = File::create(destination).expect("création de l'icône");
    icone.write(fichier).expect("écriture de l'icône");
}

/// Centre l'image sur un carré clair aux coins arrondis, un peu plus grand
/// qu'elle. Rend ce carré et son côté ; la réduction qui suit adoucit les coins.
fn sur_fond(image: &[u8], cote_image: usize) -> (Vec<u8>, usize) {
    let cote = (cote_image as f32 / PART_IMAGE).round() as usize;
    let marge = (cote - cote_image) / 2;
    let rayon = cote as f32 * PART_RAYON;
    // Distance au-delà de la partie droite d'un bord, nulle hors des coins.
    let debord = |i: usize| {
        let centre = i as f32 + 0.5;
        (rayon - centre)
            .max(centre - (cote as f32 - rayon))
            .max(0.0)
    };

    let mut resultat = vec![0; cote * cote * 4];
    for (i, pixel) in resultat.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let (x, y) = (i % cote, i / cote);
        if debord(x).hypot(debord(y)) > rayon {
            continue;
        }
        pixel[..3].copy_from_slice(&FOND);
        pixel[3] = 255;

        let dans_image = |v: usize| v.checked_sub(marge).filter(|v| *v < cote_image);
        if let (Some(colonne), Some(ligne)) = (dans_image(x), dans_image(y)) {
            let dessus = &image[(ligne * cote_image + colonne) * 4..][..4];
            // Un blanc presque pur compte comme du vide : sinon le bord du carré
            // d'une image sur fond blanc se devine.
            let blanc = dessus[..3].iter().all(|v| *v >= 250);
            let opacite = if blanc { 0 } else { u32::from(dessus[3]) };
            for (dessous, valeur) in pixel[..3].iter_mut().zip(dessus) {
                let melange = u32::from(*valeur) * opacite + u32::from(*dessous) * (255 - opacite);
                *dessous = ((melange + 127) / 255) as u8;
            }
        }
    }
    (resultat, cote)
}

/// Réduit une image carrée RVBA en faisant la moyenne des surfaces couvertes.
/// Les couleurs sont pondérées par leur opacité, pour que le fond transparent
/// ne ternisse pas les bords.
fn reduire(source: &[u8], cote_source: usize, cote: usize) -> Vec<u8> {
    let rapport = cote_source as f32 / cote as f32;
    // Les pixels d'origine sous le pixel `i`, avec la part couverte de chacun.
    let couverts = |i: usize| {
        let debut = i as f32 * rapport;
        let fin = debut + rapport;
        (debut as usize..(fin.ceil() as usize).min(cote_source))
            .map(move |p| (p, fin.min(p as f32 + 1.0) - debut.max(p as f32)))
    };

    let mut resultat = Vec::with_capacity(cote * cote * 4);
    for y in 0..cote {
        for x in 0..cote {
            let mut couleur = [0.0_f32; 3];
            let mut opacite = 0.0_f32;
            for (ligne, part_y) in couverts(y) {
                for (colonne, part_x) in couverts(x) {
                    let pixel = &source[(ligne * cote_source + colonne) * 4..][..4];
                    let poids = f32::from(pixel[3]) * part_x * part_y;
                    for (somme, valeur) in couleur.iter_mut().zip(pixel) {
                        *somme += f32::from(*valeur) * poids;
                    }
                    opacite += poids;
                }
            }
            resultat.extend(couleur.map(|s| (s / opacite.max(f32::EPSILON)).round() as u8));
            resultat.push((opacite / (rapport * rapport)).round() as u8);
        }
    }
    resultat
}

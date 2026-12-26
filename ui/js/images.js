// Images du bandeau et du fond de la fiche, avec leurs réglages.

import { adresseImage, api } from "./api.js";
import { $, signaler } from "./outils.js";

const racine = document.documentElement.style;

function montrerOpacite(emplacement, opacite) {
  racine.setProperty(`--opacite-${emplacement}`, String(opacite / 100));
  $(`.reglage-image[data-emplacement="${emplacement}"] output`).textContent = `${opacite} %`;
}

function appliquer(emplacement, { fichier, opacite }) {
  const reglage = $(`.reglage-image[data-emplacement="${emplacement}"]`);
  const curseur = $('input[type="range"]', reglage);
  racine.setProperty(`--image-${emplacement}`, fichier ? `url("${adresseImage(fichier)}")` : "none");
  document.body.classList.toggle(`image-${emplacement}`, Boolean(fichier));
  curseur.value = opacite;
  curseur.disabled = !fichier;
  $('[data-action="retirer"]', reglage).disabled = !fichier;
  montrerOpacite(emplacement, opacite);
}

export async function charger() {
  const reglages = await api.images();
  appliquer("bandeau", reglages.bandeau);
  appliquer("fiche", reglages.fiche);
}

export function initialiser() {
  for (const reglage of document.querySelectorAll(".reglage-image")) {
    const emplacement = reglage.dataset.emplacement;
    const curseur = $('input[type="range"]', reglage);

    const choisir = $('[data-action="choisir"]', reglage);
    choisir.addEventListener("click", async () => {
      choisir.disabled = true;
      try {
        if (await api.choisirImage(emplacement)) await charger();
      } catch (erreur) {
        await signaler(erreur);
      } finally {
        choisir.disabled = false;
      }
    });
    $('[data-action="retirer"]', reglage).addEventListener("click", () => {
      api.retirerImage(emplacement).then(charger).catch(signaler);
    });

    // L'effet se voit pendant qu'on glisse ; on enregistre au relâchement.
    curseur.addEventListener("input", () => montrerOpacite(emplacement, curseur.valueAsNumber));
    curseur.addEventListener("change", () => {
      api.definirOpacite(emplacement, curseur.valueAsNumber).catch(signaler);
    });
  }
}

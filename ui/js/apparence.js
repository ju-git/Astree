// Mode clair ou sombre, et couleur de fond propre à chacun.

import { api } from "./api.js";
import { $, signaler } from "./outils.js";

// Le programme impose à la page le thème choisi : cette requête dit donc lequel
// est affiché, y compris quand Windows en change pendant que l'on travaille.
// Les couleurs elles-mêmes sont dans styles.css.
const sombre = matchMedia("(prefers-color-scheme: dark)");

let apparence = null;

const cleDuFond = () => (sombre.matches ? "fond_sombre" : "fond_clair");
const boutonsMode = () => document.querySelectorAll("#mode-sombre button");

function appliquerFond(couleur) {
  const [r, v, b] = [1, 3, 5].map((i) => parseInt(couleur.slice(i, i + 2), 16));
  const clair = 0.299 * r + 0.587 * v + 0.114 * b > 140;
  document.documentElement.style.setProperty("--fond", couleur);
  document.documentElement.style.setProperty("--texte-fond", clair ? "#1f2937" : "#e5e7eb");
  $("#couleur-fond").value = couleur;
}

function afficher() {
  if (!apparence) return;
  appliquerFond(apparence[cleDuFond()]);
  $("#libelle-fond").textContent = `Couleur de fond en mode ${sombre.matches ? "sombre" : "clair"}`;
  for (const bouton of boutonsMode()) {
    const actif = bouton.dataset.mode === apparence.mode;
    bouton.classList.toggle("actif", actif);
    bouton.setAttribute("aria-pressed", String(actif));
  }
}

export async function charger() {
  apparence = await api.apparence();
  afficher();
}

export function initialiser() {
  sombre.addEventListener("change", afficher);

  for (const bouton of boutonsMode()) {
    bouton.addEventListener("click", () => {
      api.definirModeSombre(bouton.dataset.mode).then(charger).catch(signaler);
    });
  }

  const choix = $("#couleur-fond");
  choix.addEventListener("input", () => {
    apparence[cleDuFond()] = choix.value;
    appliquerFond(choix.value);
  });
  choix.addEventListener("change", () => {
    api.definirCouleurFond(choix.value, sombre.matches).catch(signaler);
  });
  $("#couleur-defaut").addEventListener("click", () => {
    api.definirCouleurFond(null, sombre.matches).then(charger).catch(signaler);
  });
}

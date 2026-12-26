// La fiche : éditeur Markdown WYSIWYG (Vditor) et enregistrement automatique.

import { api, messageDe } from "./api.js";
import { $, annoncer } from "./outils.js";

const DELAI_ENREGISTREMENT = 600;

let editeur = null;
let pret = null;
let personneId = null;
let enregistre = "";
let minuterie;
// Les enregistrements se suivent, ils ne se chevauchent jamais.
let file = Promise.resolve(true);

function creerEditeur() {
  return new Promise((resoudre) => {
    editeur = new Vditor("editeur", {
      // Tout est chargé depuis le programme, rien depuis Internet.
      cdn: "vendor/vditor",
      lang: "fr_FR",
      i18n: window.VditorI18n,
      mode: "wysiwyg",
      height: "100%",
      cache: { enable: false },
      toolbar: ["headings", "bold", "italic", "|", "list", "ordered-list", "|", "table", "link", "line", "|", "undo", "redo"],
      toolbarConfig: { pin: true },
      preview: {
        hljs: { enable: false },
        theme: { current: "light", path: "vendor/vditor/dist/css/content-theme" },
        markdown: { sanitize: true },
      },
      link: { isOpen: false },
      image: { isPreview: false },
      input: planifier,
      blur: () => { vider(); },
      after: resoudre,
    });
  });
}

function planifier() {
  clearTimeout(minuterie);
  minuterie = setTimeout(vider, DELAI_ENREGISTREMENT);
}

/**
 * Enregistre tout de suite ce qui ne l'est pas encore. La promesse rend `false`
 * si le texte affiché n'a pas pu être enregistré.
 */
export function vider() {
  clearTimeout(minuterie);
  // Aucune fiche à l'écran : rien ne peut être perdu.
  if (personneId === null) return file.then(() => true);
  const id = personneId;
  const texte = editeur.getValue();
  if (texte === enregistre) return file;
  enregistre = texte;
  file = file.then(async () => {
    try {
      const conserve = await api.enregistrerFiche(id, texte);
      if (conserve !== texte && id === personneId) {
        editeur.setValue(conserve);
        enregistre = editeur.getValue();
        annoncer("Les images ne sont pas prises en charge : elles ont été retirées.");
      }
      $("#fiche-etat").textContent = "Enregistré";
      return true;
    } catch (erreur) {
      // À retenter au prochain passage.
      if (id === personneId) enregistre = null;
      $("#fiche-etat").textContent = "Non enregistré !";
      annoncer(`La fiche n'a pas pu être enregistrée. ${messageDe(erreur)}`);
      return false;
    }
  });
  return file;
}

export async function ouvrir(id) {
  if (!(await vider())) {
    throw new Error("La fiche affichée n'a pas pu être enregistrée : elle reste ouverte.");
  }
  personneId = null;
  pret ??= creerEditeur();
  await pret;
  // Ne jamais laisser le texte d'une autre personne sous le nouveau nom.
  editeur.setValue("", true);
  const texte = await api.ouvrirFiche(id);
  // `true` efface l'historique : « Annuler » ne doit pas ramener la fiche précédente.
  editeur.setValue(texte, true);
  enregistre = editeur.getValue();
  personneId = id;
  $("#fiche-etat").textContent = "";
}

/** Oublie la fiche affichée sans l'enregistrer (personne supprimée). */
export function oublier() {
  clearTimeout(minuterie);
  personneId = null;
}

export const affichee = () => personneId;

export async function exporterPdf(nom) {
  await vider();
  const zone = $("#impression");
  zone.innerHTML = editeur.getHTML();
  try {
    const chemin = await api.exporterPdf(nom);
    if (chemin) annoncer(`PDF enregistré : ${chemin}`);
  } finally {
    zone.replaceChildren();
  }
}

// Filet de sécurité, au cas où une modification n'aurait pas été signalée.
setInterval(vider, 3000);

// Les images collées ou déposées sont ignorées.
for (const type of ["paste", "drop"]) {
  document.addEventListener(type, (e) => {
    const donnees = e.clipboardData ?? e.dataTransfer;
    const image = [...(donnees?.items ?? [])].some((i) => i.kind === "file");
    if (image && e.target.closest?.("#editeur")) {
      e.preventDefault();
      e.stopImmediatePropagation();
      annoncer("Les images ne sont pas prises en charge.");
    }
  }, true);
}

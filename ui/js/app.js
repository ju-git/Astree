// Assemblage : bandeau d'icônes, vues de la partie principale et réglages.

import { api, messageDe } from "./api.js";
import { $, annoncer, confirmer, signaler } from "./outils.js";
import * as apparence from "./apparence.js";
import * as calendrier from "./calendrier.js";
import * as evenements from "./evenements.js";
import * as fiche from "./fiche.js";
import * as images from "./images.js";
import * as personnes from "./personnes.js";
import * as sauvegardes from "./sauvegardes.js";

const etroit = matchMedia("(max-width: 760px)");

let vue = "accueil";
let personneChoisie = null;

function montrer(nom) {
  vue = nom;
  for (const section of document.querySelectorAll("#principal > .vue")) {
    section.hidden = section.id !== `vue-${nom}`;
  }
  $("#btn-personnes").classList.toggle("actif", nom === "fiche" || nom === "accueil");
  $("#btn-calendrier").classList.toggle("actif", nom === "calendrier");
  $("#btn-reglages").classList.toggle("actif", nom === "reglages");
  // Le PDF n'a de sens que sur une fiche.
  $("#btn-pdf").disabled = nom !== "fiche";
}

const tiroir = (ouvert) => $("#colonne").classList.toggle("ouverte", ouvert);

async function quitterLaFiche(destination) {
  await fiche.vider();
  montrer(destination);
}

function enteteFiche() {
  const p = personnes.trouver(personneChoisie);
  $("#fiche-pastille").style.background = p.couleur_icone;
  $("#fiche-nom").textContent = personnes.nomComplet(p);
  $("#fiche-details").textContent = [personnes.details(p), p.telephone].filter(Boolean).join(" · ");
}

// Les demandes d'ouverture sont traitées dans l'ordre des clics.
let ouvertures = Promise.resolve();

function ouvrirFiche(id) {
  ouvertures = ouvertures.then(async () => {
    if (!(await fiche.vider())) {
      montrer("fiche");
      throw new Error("La fiche affichée n'a pas pu être enregistrée : elle reste ouverte.");
    }
    personneChoisie = id;
    personnes.selectionner(id);
    enteteFiche();
    montrer("fiche");
    tiroir(false);
    await fiche.ouvrir(id);
  }).catch(signaler);
  return ouvertures;
}

function initialiserBandeau() {
  $("#btn-personnes").addEventListener("click", () => {
    if (etroit.matches) {
      $("#colonne").classList.toggle("ouverte");
    }
    if (personneChoisie === null) quitterLaFiche("accueil").catch(signaler);
    else if (vue !== "fiche") ouvrirFiche(personneChoisie).then(() => tiroir(etroit.matches));
  });
  $("#btn-calendrier").addEventListener("click", () => {
    tiroir(false);
    quitterLaFiche("calendrier").then(calendrier.rafraichir).catch(signaler);
  });
  $("#btn-reglages").addEventListener("click", () => {
    tiroir(false);
    quitterLaFiche("reglages").catch(signaler);
  });
  $("#btn-pdf").addEventListener("click", async () => {
    const bouton = $("#btn-pdf");
    bouton.disabled = true;
    try {
      await fiche.exporterPdf(personnes.nomComplet(personnes.trouver(personneChoisie)));
    } catch (erreur) {
      await signaler(`Le PDF n'a pas pu être créé : ${erreur}`);
    } finally {
      bouton.disabled = vue !== "fiche";
    }
  });
  $("#btn-export").addEventListener("click", async () => {
    const bouton = $("#btn-export");
    bouton.disabled = true;
    try {
      // L'export lit la base : la fiche affichée doit d'abord y être.
      if (!(await fiche.vider())) throw new Error("la fiche affichée n'a pas pu être enregistrée.");
      const chemin = await api.exporterDonnees();
      if (chemin) annoncer(`Données exportées : ${chemin}`);
    } catch (erreur) {
      await signaler(`L'export n'a pas pu être créé : ${messageDe(erreur)}`);
    } finally {
      bouton.disabled = false;
    }
  });
  $("#btn-aide").addEventListener("click", () => $("#dlg-aide").showModal());
  $("#btn-credits").addEventListener("click", () => $("#dlg-credits").showModal());
}

async function demarrer() {
  personnes.initialiser({
    ouvrir: ouvrirFiche,
    avantModification: () => fiche.vider(),
    apresChangement: async (id) => {
      await personnes.charger();
      await calendrier.rafraichir();
      // Recharger la fiche affichée : son titre a pu suivre un nouveau prénom.
      if (id === personneChoisie && vue === "fiche") await ouvrirFiche(id);
    },
    apresSuppression: async (id) => {
      if (id === personneChoisie) {
        fiche.oublier();
        personneChoisie = null;
        personnes.selectionner(null);
        if (vue === "fiche") montrer("accueil");
      }
      await personnes.charger();
    },
  });
  evenements.initialiser({
    personnes: personnes.toutes,
    personneAffichee: () => (vue === "fiche" ? personnes.trouver(personneChoisie) : null),
    apresChangement: calendrier.rafraichir,
  });
  calendrier.initialiser({
    ouvrirJour: (date) => evenements.ouvrirJour(date).catch(signaler),
    ajouter: () => evenements.editer(),
  });
  apparence.initialiser();
  images.initialiser();
  sauvegardes.initialiser();
  initialiserBandeau();

  for (const bouton of document.querySelectorAll("dialog [data-fermer]")) {
    bouton.addEventListener("click", () => bouton.closest("dialog").close());
  }
  // Pas de menu « navigateur » hors des zones de texte.
  document.addEventListener("contextmenu", (e) => {
    if (!e.target.closest("input, textarea, [contenteditable='true']")) e.preventDefault();
  });
  // Ne rien perdre à la fermeture de la fenêtre.
  await window.__TAURI__.window.getCurrentWindow().onCloseRequested(async (fermeture) => {
    if (await fiche.vider()) return;
    const quitter = await confirmer(
      "Fiche non enregistrée",
      "Les dernières modifications de la fiche n'ont pas pu être enregistrées. Fermer quand même ?",
      "Fermer sans enregistrer",
      { danger: true },
    );
    if (!quitter) fermeture.preventDefault();
  });

  montrer("accueil");
  await apparence.charger();
  await images.charger();
  await sauvegardes.charger();
  $("#credits-version").textContent = `version ${await api.version()}`;
  await personnes.charger();
  await calendrier.rafraichir();
}

demarrer().catch(signaler);

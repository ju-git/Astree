// Petits outils d'interface : éléments, boîtes de dialogue, messages.

import { messageDe } from "./api.js";

export const $ = (selecteur, racine = document) => racine.querySelector(selecteur);

/** Crée un élément. Le texte passe par textContent : jamais de HTML saisi. */
export function creer(balise, proprietes = {}, ...enfants) {
  const element = Object.assign(document.createElement(balise), proprietes);
  element.append(...enfants);
  return element;
}

let minuterieAnnonce;

export function annoncer(texte) {
  const annonce = $("#annonce");
  annonce.textContent = texte;
  annonce.hidden = false;
  clearTimeout(minuterieAnnonce);
  minuterieAnnonce = setTimeout(() => { annonce.hidden = true; }, 6000);
}

function boiteMessage({ titre, texte, valider, annuler, danger }) {
  const boite = $("#dlg-message");
  if (boite.open) boite.close();
  $("#message-titre").textContent = titre;
  $("#message-texte").textContent = texte;
  const oui = $("#message-valider");
  const non = $("#message-annuler");
  oui.textContent = valider;
  oui.className = danger ? "danger" : "principal";
  non.hidden = !annuler;
  boite.returnValue = "";
  boite.showModal();
  // Sur une action destructrice, la touche Entrée annule.
  (danger ? non : oui).focus();
  return new Promise((resoudre) => {
    oui.onclick = () => boite.close("oui");
    non.onclick = () => boite.close();
    boite.addEventListener("close", () => resoudre(boite.returnValue === "oui"), { once: true });
  });
}

export const informer = (titre, texte) => boiteMessage({ titre, texte, valider: "OK" });

export const confirmer = (titre, texte, valider, { danger = false } = {}) =>
  boiteMessage({ titre, texte, valider, annuler: true, danger });

export const signaler = (erreur) => informer("Astree", messageDe(erreur));

// Liste des personnes, menu du clic droit et formulaire.

import { api, messageDe } from "./api.js";
import { $, confirmer, creer, signaler } from "./outils.js";

const PALETTE = ["#2563eb", "#dc2626", "#059669", "#d97706", "#7c3aed", "#db2777", "#0891b2", "#65a30d"];

let liste = [];
/** Identifiants retenus par la recherche, ou `null` sans filtre. */
let filtre = null;
let numeroRecherche = 0;
let contexte = { ouvrir: () => {}, avantModification: async () => {}, apresChangement: async () => {}, apresSuppression: () => {} };
let selection = null;
let enCours = null;
let cibleMenu = null;

export const toutes = () => liste;
export const trouver = (id) => liste.find((p) => p.id === id) ?? null;
export const nomComplet = (p) => `${p.prenom} ${p.nom}`.trim();
export const details = (p) => `${p.age} an${p.age > 1 ? "s" : ""} · ${p.ville}`;

export async function charger() {
  const ordre = new Intl.Collator("fr", { sensitivity: "base" });
  liste = (await api.personnes()).sort((a, b) => ordre.compare(nomComplet(a), nomComplet(b)));
  await filtrer();
}

/** Applique la saisie de recherche à la liste. */
async function filtrer() {
  const numero = ++numeroRecherche;
  const texte = $("#champ-recherche").value.trim();
  let retenus = null;
  if (texte) {
    // Ce qui vient d'être tapé dans la fiche doit pouvoir être trouvé.
    await contexte.avantModification();
    retenus = new Set(await api.rechercherPersonnes(texte));
  }
  // Une frappe plus récente l'emporte.
  if (numero !== numeroRecherche) return;
  filtre = retenus;
  dessiner();
}

function montrerRecherche(visible) {
  $("#recherche").hidden = !visible;
  $("#ouvrir-recherche").setAttribute("aria-expanded", String(visible));
  if (visible) $("#champ-recherche").focus();
}

function supprimerFiltre() {
  $("#champ-recherche").value = "";
  montrerRecherche(false);
  filtrer().catch(signaler);
}

export function selectionner(id) {
  selection = id;
  dessiner();
}

function dessiner() {
  const visibles = filtre ? liste.filter((p) => filtre.has(p.id)) : liste;
  $("#liste-personnes").replaceChildren(...visibles.map((p) => {
    const pastille = creer("span", { className: "pastille" });
    pastille.style.background = p.couleur_icone;
    const bouton = creer("button", { type: "button", className: p.id === selection ? "actif" : "" },
      pastille,
      creer("span", { className: "identite" },
        creer("span", { textContent: nomComplet(p) }),
        creer("span", { className: "discret", textContent: details(p) }),
      ),
    );
    bouton.addEventListener("click", () => contexte.ouvrir(p.id));
    bouton.addEventListener("contextmenu", (e) => {
      e.preventDefault();
      ouvrirMenu(p, e, bouton);
    });
    return creer("li", {}, bouton);
  }));
  $("#aucune-personne").hidden = liste.length > 0;
  $("#aucun-resultat").hidden = liste.length === 0 || visibles.length > 0;
}

function ouvrirMenu(personne, evenement, bouton) {
  const menu = $("#menu-contextuel");
  cibleMenu = personne;
  menu.hidden = false;
  // Au clavier (touche Menu), il n'y a pas de position de souris.
  const repere = bouton.getBoundingClientRect();
  const x = evenement.clientX || repere.left + 20;
  const y = evenement.clientY || repere.bottom;
  menu.style.left = `${Math.min(x, innerWidth - menu.offsetWidth - 4)}px`;
  menu.style.top = `${Math.min(y, innerHeight - menu.offsetHeight - 4)}px`;
  $("#menu-modifier").focus();
}

const fermerMenu = () => { $("#menu-contextuel").hidden = true; };

export function editer(personne = null) {
  const formulaire = $("#form-personne");
  const champs = formulaire.elements;
  enCours = personne;
  formulaire.reset();
  $(".erreur", formulaire).textContent = "";
  $("#personne-titre").textContent = personne ? "Modifier la personne" : "Nouvelle personne";
  champs.prenom.value = personne?.prenom ?? "";
  champs.nom.value = personne?.nom ?? "";
  champs.age.value = personne?.age ?? "";
  champs.ville.value = personne?.ville ?? "";
  champs.telephone.value = personne?.telephone ?? "";
  champs.couleur_icone.value = personne?.couleur_icone ?? PALETTE[liste.length % PALETTE.length];
  $("#dlg-personne").showModal();
  champs.prenom.focus();
}

async function enregistrer() {
  const formulaire = $("#form-personne");
  const champs = formulaire.elements;
  const saisie = {
    prenom: champs.prenom.value,
    nom: champs.nom.value,
    age: Number.isInteger(champs.age.valueAsNumber) ? champs.age.valueAsNumber : null,
    ville: champs.ville.value,
    telephone: champs.telephone.value,
    couleur_icone: champs.couleur_icone.value,
  };
  let id = enCours?.id;
  try {
    if (enCours) {
      await contexte.avantModification();
      await api.modifierPersonne(id, saisie);
    } else {
      id = await api.ajouterPersonne(saisie);
      // La nouvelle personne doit apparaître dans la liste.
      supprimerFiltre();
    }
  } catch (erreur) {
    $(".erreur", formulaire).textContent = messageDe(erreur);
    return;
  }
  $("#dlg-personne").close();
  await contexte.apresChangement(id);
}

async function supprimer(personne) {
  const texte = `Voulez-vous vraiment supprimer ${nomComplet(personne)} ?`;
  if (!(await confirmer("Supprimer", texte, "Supprimer", { danger: true }))) return;
  // La fiche à l'écran doit être enregistrée avant que son contenu soit examiné.
  await contexte.avantModification();
  try {
    await api.supprimerPersonne(personne.id);
  } catch (erreur) {
    await signaler(erreur);
    return;
  }
  await contexte.apresSuppression(personne.id);
}

export function initialiser(options) {
  contexte = options;
  $("#ajouter-personne").addEventListener("click", () => editer());
  $("#ouvrir-recherche").addEventListener("click", () => montrerRecherche(true));
  $("#effacer-recherche").addEventListener("click", supprimerFiltre);
  $("#champ-recherche").addEventListener("input", () => filtrer().catch(signaler));
  $("#champ-recherche").addEventListener("keydown", (e) => { if (e.key === "Escape") supprimerFiltre(); });
  $("#form-personne").addEventListener("submit", (e) => {
    e.preventDefault();
    enregistrer().catch(signaler);
  });
  $("#menu-modifier").addEventListener("click", () => { fermerMenu(); editer(cibleMenu); });
  $("#menu-supprimer").addEventListener("click", () => { fermerMenu(); supprimer(cibleMenu).catch(signaler); });
  document.addEventListener("pointerdown", (e) => { if (!e.target.closest("#menu-contextuel")) fermerMenu(); });
  document.addEventListener("keydown", (e) => { if (e.key === "Escape") fermerMenu(); });
  window.addEventListener("blur", fermerMenu);
  window.addEventListener("resize", fermerMenu);
}

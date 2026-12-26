// Saisie des rendez-vous et des séances, et liste des événements d'un jour.

import { api, messageDe } from "./api.js";
import { $, confirmer, creer, signaler } from "./outils.js";
import { depuisIso, heureDeFin, iso, jourComplet } from "./dates.js";
import { libelleEvenement } from "./calendrier.js";

let contexte = { personnes: () => [], personneAffichee: () => null, apresChangement: async () => {} };
let jourAffiche = null;
let enCours = null;

const formulaire = () => $("#form-evenement");

function montrerChampsDuGenre() {
  const genre = formulaire().elements.genre.value;
  for (const champ of formulaire().querySelectorAll("[data-genre]")) {
    champ.hidden = champ.dataset.genre !== genre;
  }
}

function villeDeLaPersonne() {
  const { personne_id: choix, ville } = formulaire().elements;
  const personne = contexte.personnes().find((p) => p.id === Number(choix.value));
  ville.value = personne?.ville ?? "";
}

function heureProposee(date) {
  const maintenant = new Date();
  if (date !== iso(maintenant)) return "09:00";
  return `${String(Math.min(maintenant.getHours() + 1, 23)).padStart(2, "0")}:00`;
}

/** Ouvre le formulaire, vide ou rempli avec un événement existant. */
export function editer(evenement = null, date = null) {
  const f = formulaire();
  const champs = f.elements;
  const affichee = contexte.personneAffichee();
  enCours = evenement;
  f.reset();
  $(".erreur", f).textContent = "";
  $("#evenement-titre").textContent = evenement ? "Modifier l'événement" : "Nouvel événement";

  champs.personne_id.replaceChildren(
    creer("option", { value: "", textContent: "— Choisir —" }),
    ...contexte.personnes().map((p) =>
      creer("option", { value: String(p.id), textContent: `${p.prenom} ${p.nom}`.trim() })),
  );

  const jour = evenement?.date ?? date ?? iso(new Date());
  champs.genre.value = evenement?.genre ?? (affichee ? "seance" : "rdv");
  champs.titre.value = evenement?.titre ?? "";
  champs.personne_id.value = String(evenement?.personne_id ?? affichee?.id ?? "");
  if (evenement?.genre === "seance") champs.ville.value = evenement.ville;
  else villeDeLaPersonne();
  champs.date.value = jour;
  champs.heure.value = evenement?.heure ?? heureProposee(jour);
  champs.duree.value = evenement?.duree ?? 60;

  montrerChampsDuGenre();
  $("#dlg-evenement").showModal();
}

async function enregistrer(passeConfirme = false) {
  const champs = formulaire().elements;
  const saisie = {
    genre: champs.genre.value,
    titre: champs.titre.value,
    personne_id: champs.personne_id.value ? Number(champs.personne_id.value) : null,
    ville: champs.ville.value,
    date: champs.date.value,
    heure: champs.heure.value,
    duree: Number.isInteger(champs.duree.valueAsNumber) ? champs.duree.valueAsNumber : null,
  };
  try {
    if (enCours) await api.modifierEvenement(enCours.id, saisie, passeConfirme);
    else await api.ajouterEvenement(saisie, passeConfirme);
  } catch (erreur) {
    if (erreur.code === "confirmation_passe") {
      if (await confirmer("Séance déjà passée", erreur.message, "Enregistrer quand même", { danger: true })) {
        await enregistrer(true);
      }
      return;
    }
    $(".erreur", formulaire()).textContent = messageDe(erreur);
    return;
  }
  $("#dlg-evenement").close();
  // La liste du jour suit l'événement s'il a changé de date.
  if (jourAffiche) jourAffiche = saisie.date;
  await apres();
}

async function apres() {
  await contexte.apresChangement();
  if ($("#dlg-jour").open) await dessinerJour();
}

async function supprimer(evenement) {
  const quoi = evenement.genre === "seance" ? "la séance de" : "le rendez-vous";
  const texte = `Supprimer ${quoi} « ${libelleEvenement(evenement)} » à ${evenement.heure} ?`;
  if (!(await confirmer("Supprimer", texte, "Supprimer", { danger: true }))) return;
  try {
    await api.supprimerEvenement(evenement.id);
  } catch (erreur) {
    await signaler(erreur);
  }
  await apres();
}

function ligne(e) {
  const type = e.genre === "seance" ? `Séance · ${e.ville}` : "Rendez-vous";
  const element = creer("li", {},
    creer("div", { className: "description" },
      creer("span", {}, creer("strong", { textContent: libelleEvenement(e) })),
      creer("span", { className: "discret", textContent: `${e.heure} – ${heureDeFin(e.heure, e.duree)} · ${type}` }),
    ),
  );
  if (e.couleur_icone) element.style.borderLeftColor = e.couleur_icone;

  if (e.verrouille) {
    element.append(creer("span", { className: "discret" },
      creer("span", { className: "icone", textContent: " " }),
      "Séance passée",
    ));
  } else {
    const modifier = creer("button", { type: "button", textContent: "Modifier" });
    modifier.addEventListener("click", () => editer(e));
    const retirer = creer("button", { type: "button", textContent: "Supprimer" });
    retirer.addEventListener("click", () => supprimer(e).catch(signaler));
    element.append(modifier, retirer);
  }
  return element;
}

async function dessinerJour() {
  const liste = await api.evenements(jourAffiche, jourAffiche);
  const titre = jourComplet(depuisIso(jourAffiche));
  $("#jour-titre").textContent = titre.charAt(0).toUpperCase() + titre.slice(1);
  $("#jour-evenements").replaceChildren(...liste.map(ligne));
  $("#jour-vide").hidden = liste.length > 0;
}

export async function ouvrirJour(date) {
  jourAffiche = date;
  await dessinerJour();
  $("#dlg-jour").showModal();
}

export function initialiser(options) {
  contexte = options;
  const f = formulaire();
  f.addEventListener("change", (e) => {
    if (e.target.name === "genre") montrerChampsDuGenre();
    if (e.target.name === "personne_id") villeDeLaPersonne();
  });
  f.addEventListener("submit", (e) => {
    e.preventDefault();
    enregistrer().catch(signaler);
  });
  $("#jour-ajouter").addEventListener("click", () => editer(null, jourAffiche));
  $("#dlg-jour").addEventListener("close", () => { jourAffiche = null; });
}

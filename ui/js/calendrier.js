// Le petit calendrier de la colonne et le grand calendrier (mois, semaine).

import { api } from "./api.js";
import { $, creer, signaler } from "./outils.js";
import * as d from "./dates.js";

export const libelleEvenement = (e) =>
  e.genre === "seance" ? `${e.prenom} ${e.nom}`.trim() : e.titre;

let actions = { ouvrirJour: () => {}, ajouter: () => {} };

const mini = { mois: d.premierDuMois(new Date()) };
const grand = { vue: "mois", date: new Date() };

async function evenementsParJour(du, au) {
  const parJour = new Map();
  for (const e of await api.evenements(d.iso(du), d.iso(au))) {
    if (!parJour.has(e.date)) parJour.set(e.date, []);
    parJour.get(e.date).push(e);
  }
  return parJour;
}

const bouton = (texte, titre, action, classe = "") => {
  const b = creer("button", { type: "button", textContent: texte, title: titre, className: classe });
  b.setAttribute("aria-label", titre);
  b.addEventListener("click", action);
  return b;
};

/** Les 42 jours (6 semaines) qui couvrent le mois affiché. */
function grilleDuMois(mois) {
  const debut = d.lundi(mois);
  return Array.from({ length: 42 }, (_, i) => d.ajouterJours(debut, i));
}

function classesDuJour(jour, mois, evenements) {
  return [
    jour.getMonth() !== mois.getMonth() && "hors-mois",
    evenements && "occupe",
    d.iso(jour) === d.iso(new Date()) && "aujourdhui",
  ].filter(Boolean).join(" ");
}

function boutonJour(jour, evenements, classe) {
  const b = creer("button", { type: "button", className: classe });
  const nombre = evenements?.length ?? 0;
  const detail = nombre ? `, ${nombre} événement${nombre > 1 ? "s" : ""}` : "";
  b.setAttribute("aria-label", d.jourComplet(jour) + detail);
  b.dataset.date = d.iso(jour);
  b.addEventListener("click", () => actions.ouvrirJour(b.dataset.date));
  return b;
}

async function dessinerMini() {
  const mois = mini.mois;
  const jours = grilleDuMois(mois);
  const parJour = await evenementsParJour(jours[0], jours[41]);
  const changer = (decalage) => () => { mini.mois = d.premierDuMois(mini.mois, decalage); dessinerMini().catch(signaler); };

  const navigation = creer("div", { className: "navigation" },
    bouton("", "Mois précédent", changer(-1), "fleche"),
    creer("span", { className: "titre", textContent: d.moisEtAnnee(mois) }),
    bouton("", "Mois suivant", changer(1), "fleche"),
    bouton("", "Ajouter un rendez-vous ou une séance", () => actions.ajouter(), "rond"),
  );

  const grille = creer("div", { className: "mois-mini" },
    creer("span", { className: "nom-jour", textContent: "S.", title: "Semaine" }),
    ...d.INITIALES_JOURS.map((j) => creer("span", { className: "nom-jour", textContent: j })),
  );
  jours.forEach((jour, i) => {
    if (i % 7 === 0) grille.append(creer("span", { className: "semaine", textContent: d.numeroSemaine(jour) }));
    const evenements = parJour.get(d.iso(jour));
    const b = boutonJour(jour, evenements, classesDuJour(jour, mois, evenements));
    b.textContent = jour.getDate();
    grille.append(b);
  });

  $("#mini-calendrier").replaceChildren(navigation, grille);
}

function etiquette(e, avecDetails = false) {
  const texte = avecDetails
    ? `${e.heure} – ${d.heureDeFin(e.heure, e.duree)}\n${libelleEvenement(e)}${e.ville ? ` (${e.ville})` : ""}`
    : `${e.heure} ${libelleEvenement(e)}`;
  const element = creer("span", { className: "etiquette", textContent: texte, title: texte });
  if (avecDetails) element.style.whiteSpace = "pre-line";
  if (e.couleur_icone) element.style.borderLeftColor = e.couleur_icone;
  return element;
}

async function dessinerGrand() {
  const racine = $("#vue-calendrier");
  if (racine.hidden) return;
  const parMois = grand.vue === "mois";
  const mois = d.premierDuMois(grand.date);
  const jours = parMois
    ? grilleDuMois(mois)
    : Array.from({ length: 7 }, (_, i) => d.ajouterJours(d.lundi(grand.date), i));
  const parJour = await evenementsParJour(jours[0], jours[jours.length - 1]);

  const redessiner = () => dessinerGrand().catch(signaler);
  const avancer = (sens) => () => {
    grand.date = parMois ? d.premierDuMois(grand.date, sens) : d.ajouterJours(grand.date, 7 * sens);
    redessiner();
  };
  const choisirVue = (vue) => () => { grand.vue = vue; redessiner(); };

  const titre = parMois
    ? d.moisEtAnnee(mois)
    : `Semaine ${d.numeroSemaine(jours[0])} · ${d.jourCourt(jours[0])} – ${d.jourCourt(jours[6])} ${jours[6].getFullYear()}`;

  const navigation = creer("div", { className: "navigation" },
    bouton("", parMois ? "Mois précédent" : "Semaine précédente", avancer(-1), "fleche"),
    bouton("", parMois ? "Mois suivant" : "Semaine suivante", avancer(1), "fleche"),
    creer("span", { className: "titre", textContent: titre }),
    bouton("Aujourd'hui", "Revenir à aujourd'hui", () => { grand.date = new Date(); redessiner(); }),
    creer("div", { className: "bascule" },
      bouton("Mois", "Vue par mois", choisirVue("mois"), parMois ? "actif" : ""),
      bouton("Semaine", "Vue par semaine", choisirVue("semaine"), parMois ? "" : "actif"),
    ),
    bouton("", "Ajouter un rendez-vous ou une séance", () => actions.ajouter(), "rond"),
  );

  let grille;
  if (parMois) {
    grille = creer("div", { className: "mois" },
      creer("span", { className: "nom-jour", textContent: "S.", title: "Semaine" }),
      ...d.NOMS_JOURS.map((j) => creer("span", { className: "nom-jour", textContent: j })),
    );
    jours.forEach((jour, i) => {
      if (i % 7 === 0) grille.append(creer("span", { className: "semaine", textContent: d.numeroSemaine(jour) }));
      const evenements = parJour.get(d.iso(jour));
      const caseJour = boutonJour(jour, evenements, `case ${classesDuJour(jour, mois, evenements)}`);
      caseJour.append(creer("span", { className: "numero", textContent: jour.getDate() }));
      (evenements ?? []).forEach((e) => caseJour.append(etiquette(e)));
      grille.append(caseJour);
    });
  } else {
    grille = creer("div", { className: "semaine-vue" });
    for (const jour of jours) {
      const evenements = parJour.get(d.iso(jour));
      const classes = `case ${classesDuJour(jour, jour, evenements)}`;
      const caseJour = boutonJour(jour, evenements, classes);
      caseJour.append(creer("span", { className: "numero", textContent: d.jourCourt(jour) }));
      (evenements ?? []).forEach((e) => caseJour.append(etiquette(e, true)));
      grille.append(caseJour);
    }
  }

  racine.replaceChildren(navigation, grille);
}

export function initialiser(gestionnaires) {
  actions = gestionnaires;
}

/** À appeler après toute modification des événements ou des personnes. */
export async function rafraichir() {
  await Promise.all([dessinerMini(), dessinerGrand()]);
}

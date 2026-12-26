// Dates locales, semaine commençant le lundi, numérotation ISO 8601.

export function iso(date) {
  const deux = (n) => String(n).padStart(2, "0");
  return `${date.getFullYear()}-${deux(date.getMonth() + 1)}-${deux(date.getDate())}`;
}

export function depuisIso(texte) {
  const [annee, mois, jour] = texte.split("-").map(Number);
  return new Date(annee, mois - 1, jour);
}

export const ajouterJours = (date, n) =>
  new Date(date.getFullYear(), date.getMonth(), date.getDate() + n);

export const premierDuMois = (date, decalage = 0) =>
  new Date(date.getFullYear(), date.getMonth() + decalage, 1);

export const lundi = (date) => ajouterJours(date, -((date.getDay() + 6) % 7));

/** La semaine 1 est celle qui contient le premier jeudi de l'année. */
export function numeroSemaine(date) {
  const jeudi = ajouterJours(lundi(date), 3);
  const premierJanvier = new Date(jeudi.getFullYear(), 0, 1);
  const jours = Math.round((jeudi - premierJanvier) / 86400000);
  return Math.floor(jours / 7) + 1;
}

const format = (options) => {
  const formateur = new Intl.DateTimeFormat("fr-FR", options);
  return (date) => formateur.format(date);
};

export const moisEtAnnee = format({ month: "long", year: "numeric" });
export const jourComplet = format({ weekday: "long", day: "numeric", month: "long", year: "numeric" });
export const jourCourt = format({ weekday: "short", day: "numeric", month: "short" });

export const NOMS_JOURS = ["lun.", "mar.", "mer.", "jeu.", "ven.", "sam.", "dim."];
export const INITIALES_JOURS = ["L", "M", "M", "J", "V", "S", "D"];

export function heureDeFin(heure, duree) {
  const [h, m] = heure.split(":").map(Number);
  const total = (h * 60 + m + duree) % 1440;
  const deux = (n) => String(n).padStart(2, "0");
  return `${deux(Math.floor(total / 60))}:${deux(total % 60)}`;
}

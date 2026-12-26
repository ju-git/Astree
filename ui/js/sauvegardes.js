// Réglage de la durée de l'historique des sauvegardes.

import { api } from "./api.js";
import { $, signaler } from "./outils.js";

export async function charger() {
  $("#jours-sauvegarde").value = await api.joursSauvegarde();
}

export function initialiser() {
  const champ = $("#jours-sauvegarde");
  champ.addEventListener("change", async () => {
    const jours = champ.valueAsNumber;
    try {
      if (!Number.isInteger(jours) || jours < 1 || jours > 3650) {
        throw new Error("Le nombre de jours va de 1 à 3650.");
      }
      await api.definirJoursSauvegarde(jours);
    } catch (erreur) {
      await signaler(erreur);
      await charger();
    }
  });
}

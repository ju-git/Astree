// Appels au programme Rust. Les erreurs sont de la forme { code, message }.

const { invoke, convertFileSrc } = window.__TAURI__.core;

/** Adresse d'affichage d'une image rangée dans DATA. */
export const adresseImage = (fichier) => convertFileSrc(fichier, "astree-image");

export const api = {
  personnes: () => invoke("personnes"),
  ajouterPersonne: (saisie) => invoke("ajouter_personne", { saisie }),
  modifierPersonne: (id, saisie) => invoke("modifier_personne", { id, saisie }),
  supprimerPersonne: (id) => invoke("supprimer_personne", { id }),
  rechercherPersonnes: (texte) => invoke("rechercher_personnes", { texte }),

  images: () => invoke("images"),
  choisirImage: (emplacement) => invoke("choisir_image", { emplacement }),
  retirerImage: (emplacement) => invoke("retirer_image", { emplacement }),
  definirOpacite: (emplacement, opacite) => invoke("definir_opacite", { emplacement, opacite }),

  ouvrirFiche: (id) => invoke("ouvrir_fiche", { id }),
  enregistrerFiche: (id, markdown) => invoke("enregistrer_fiche", { id, markdown }),

  evenements: (du, au) => invoke("evenements", { du, au }),
  ajouterEvenement: (saisie, passeConfirme) => invoke("ajouter_evenement", { saisie, passeConfirme }),
  modifierEvenement: (id, saisie, passeConfirme) => invoke("modifier_evenement", { id, saisie, passeConfirme }),
  supprimerEvenement: (id) => invoke("supprimer_evenement", { id }),

  apparence: () => invoke("apparence"),
  definirCouleurFond: (couleur, sombre) => invoke("definir_couleur_fond", { couleur, sombre }),
  definirModeSombre: (mode) => invoke("definir_mode_sombre", { mode }),

  version: () => invoke("version"),
  exporterPdf: (nom) => invoke("exporter_pdf", { nom }),
  exporterDonnees: () => invoke("exporter_donnees"),

  joursSauvegarde: () => invoke("jours_sauvegarde"),
  definirJoursSauvegarde: (jours) => invoke("definir_jours_sauvegarde", { jours }),
};

export const messageDe = (erreur) => erreur?.message ?? String(erreur);

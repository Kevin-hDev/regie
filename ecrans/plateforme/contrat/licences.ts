// Fabriqué par `cargo test -p regie-formats` d'après crates/formats/src/licences.rs. Ne se modifie pas à la main.
import type { LicenceConnue } from './LicenceConnue.ts';

export const LICENCES: LicenceConnue[] = [
  {
    "licence": "creee_par_moi",
    "nom": "Créée par moi",
    "citer": "non",
    "commercial": "oui",
    "modifier": "oui",
    "resume": "Tu en es l'auteur.",
    "lien": null,
    "lu_le": null
  },
  {
    "licence": "cc_by",
    "nom": "Creative Commons BY",
    "citer": "oui",
    "commercial": "oui",
    "modifier": "oui",
    "resume": "Créditer l'auteur, donner le lien vers la licence et dire si le morceau a été modifié.",
    "lien": "https://creativecommons.org/licenses/by/4.0/deed.fr",
    "lu_le": "2026-12-25"
  },
  {
    "licence": "cc_by_sa",
    "nom": "Creative Commons BY-SA",
    "citer": "oui",
    "commercial": "oui",
    "modifier": "oui",
    "resume": "Créditer l'auteur, donner le lien vers la licence, dire si le morceau a été modifié, et diffuser la version modifiée sous la même licence.",
    "lien": "https://creativecommons.org/licenses/by-sa/4.0/deed.fr",
    "lu_le": "2026-12-25"
  },
  {
    "licence": "cc_by_nc",
    "nom": "Creative Commons BY-NC",
    "citer": "oui",
    "commercial": "non",
    "modifier": "oui",
    "resume": "Créditer l'auteur, donner le lien vers la licence et dire si le morceau a été modifié.",
    "lien": "https://creativecommons.org/licenses/by-nc/4.0/deed.fr",
    "lu_le": "2026-12-25"
  },
  {
    "licence": "cc_by_nc_sa",
    "nom": "Creative Commons BY-NC-SA",
    "citer": "oui",
    "commercial": "non",
    "modifier": "oui",
    "resume": "Créditer l'auteur, donner le lien vers la licence, dire si le morceau a été modifié, et diffuser la version modifiée sous la même licence.",
    "lien": "https://creativecommons.org/licenses/by-nc-sa/4.0/deed.fr",
    "lu_le": "2026-12-25"
  },
  {
    "licence": "cc_by_nd",
    "nom": "Creative Commons BY-ND",
    "citer": "oui",
    "commercial": "oui",
    "modifier": "non",
    "resume": "Créditer l'auteur et donner le lien vers la licence. Creative Commons compte une musique posée sous une voix comme une version modifiée.",
    "lien": "https://creativecommons.org/licenses/by-nd/4.0/deed.fr",
    "lu_le": "2026-12-25"
  },
  {
    "licence": "cc_by_nc_nd",
    "nom": "Creative Commons BY-NC-ND",
    "citer": "oui",
    "commercial": "non",
    "modifier": "non",
    "resume": "Créditer l'auteur et donner le lien vers la licence. Creative Commons compte une musique posée sous une voix comme une version modifiée.",
    "lien": "https://creativecommons.org/licenses/by-nc-nd/4.0/deed.fr",
    "lu_le": "2026-12-25"
  },
  {
    "licence": "cc0",
    "nom": "Creative Commons Zéro (CC0)",
    "citer": "non",
    "commercial": "oui",
    "modifier": "oui",
    "resume": "Ne pas laisser croire que l'auteur soutient la vidéo. D'autres droits, comme le droit à l'image, peuvent rester.",
    "lien": "https://creativecommons.org/publicdomain/zero/1.0/deed.fr",
    "lu_le": "2026-12-25"
  },
  {
    "licence": "domaine_public",
    "nom": "Domaine public",
    "citer": "non",
    "commercial": "oui",
    "modifier": "oui",
    "resume": "Ne pas laisser croire que l'auteur soutient la vidéo. D'autres droits, comme le droit à l'image, peuvent rester.",
    "lien": "https://creativecommons.org/publicdomain/mark/1.0/deed.fr",
    "lu_le": "2026-12-25"
  },
  {
    "licence": "youtube",
    "nom": "Bibliothèque audio de YouTube",
    "citer": "non",
    "commercial": "a_verifier",
    "modifier": "a_verifier",
    "resume": "La page permet de gagner de l'argent avec la vidéo sur YouTube. Elle n'accorde rien pour les autres réseaux.",
    "lien": "https://support.google.com/youtube/answer/3376882?hl=fr",
    "lu_le": "2026-12-25"
  },
  {
    "licence": "youtube_attribution",
    "nom": "Bibliothèque audio de YouTube, avec attribution",
    "citer": "oui",
    "commercial": "a_verifier",
    "modifier": "a_verifier",
    "resume": "Recopier dans la description le texte d'attribution donné par YouTube. C'est un titre sous licence Creative Commons : ce texte dit laquelle.",
    "lien": "https://support.google.com/youtube/answer/3376882?hl=fr",
    "lu_le": "2026-12-25"
  },
  {
    "licence": "pixabay",
    "nom": "Pixabay",
    "citer": "non",
    "commercial": "oui",
    "modifier": "oui",
    "resume": "Ne pas vendre ni distribuer le morceau seul. En cas de réclamation, arrêter de s'en servir. La page ne parle pas de Content ID.",
    "lien": "https://pixabay.com/service/terms/",
    "lu_le": "2026-12-25"
  },
  {
    "licence": "achat",
    "nom": "Achetée",
    "citer": "a_verifier",
    "commercial": "a_verifier",
    "modifier": "a_verifier",
    "resume": "Ce que tu peux faire est écrit dans ta licence d'achat. Garde-la en preuve.",
    "lien": null,
    "lu_le": null
  },
  {
    "licence": "abonnement",
    "nom": "Abonnement",
    "citer": "a_verifier",
    "commercial": "a_verifier",
    "modifier": "a_verifier",
    "resume": "Ce que tu peux faire, et ce qui reste permis après la fin, est écrit dans ton contrat. Garde-le en preuve.",
    "lien": null,
    "lu_le": null
  },
  {
    "licence": "accord_ecrit",
    "nom": "Accord écrit de l'auteur",
    "citer": "a_verifier",
    "commercial": "a_verifier",
    "modifier": "a_verifier",
    "resume": "Seul ce que l'accord écrit compte. Garde-le en preuve.",
    "lien": null,
    "lu_le": null
  },
  {
    "licence": "autre",
    "nom": "Autre licence",
    "citer": "a_verifier",
    "commercial": "a_verifier",
    "modifier": "a_verifier",
    "resume": "Note son nom, et garde son texte en preuve.",
    "lien": null,
    "lu_le": null
  }
];

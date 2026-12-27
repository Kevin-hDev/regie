// Les comptes où sortent les vidéos, dans Réglages.
import { COMPTES_MAX } from '../plateforme/contrat/bornes.ts';
import type { Limites } from '../plateforme/contrat/Limites.ts';
import type { Compte } from '../plateforme/contrat/Compte.ts';
import type { Modele } from '../plateforme/contrat/Modele.ts';
import { nombre, taille } from './controle.ts';
import { combien } from './francais.ts';
import { duree, jour } from './temps.ts';

export const COMPTES = 'Comptes';
export const AIDE = 'Un compte dit où tes vidéos sortent, et ce que le contrôle attend avant chaque publication.';
export const AUCUN = 'Aucun compte. Ajoutes-en un pour contrôler la taille, la durée et la légende de tes vidéos.';
export const NOM = 'Nom du compte';
export const AJOUTER = 'Ajouter un compte';
export const AJOUTER_CE_COMPTE = 'Ajouter';
export const AU_PLUS = `Régie garde ${COMPTES_MAX} comptes au plus. Retires-en un pour en ajouter un autre.`;
export const NOM_VIDE = 'Donne un nom à ce compte.';
export const NOM_EXEMPLE = 'Le nom que tu lui donnes';
export const GENRE = 'Ce que tu y publies';
export const MODELES: Record<Exclude<Modele, 'vide'>, string> = { video_courte: 'Vidéo courte', video_longue: 'Vidéo longue', podcast: 'Podcast' };
export const RESEAUX_DU_COMPTE = 'Ses réseaux';
export const AUCUN_RESEAU = 'Aucun réseau';
export const SANS_RESEAU = 'Coche les réseaux où ce compte publie.';
export const CHANGES = 'Comptes modifiés';
export const AJOUTE = 'Compte ajouté';
export const RETIRE = 'Compte retiré';
export const retirer = (nom: string): string => `Retirer le compte ${nom}`;
export const REGLER = 'Régler';
export const regler = (quoi: string): string => `Régler ${quoi}`;
export const ENREGISTRER = 'Enregistrer';

/** « 3 s », « 10 min », « 2 min 20 », « 12 h » */
export function dureeRonde(secondes: number): string {
	if (secondes >= 3600 && secondes % 3600 === 0) return `${secondes / 3600}\u00a0h`;
	if (secondes >= 60 && secondes % 60 === 0) return `${secondes / 60}\u00a0min`;
	return duree(secondes, { dixieme: !Number.isInteger(secondes) });
}
const direDuree = ({ duree_min_s: min, duree_max_s: max }: Limites): string | null => {
	if (min !== null && max !== null) return `de ${dureeRonde(min)} à ${dureeRonde(max)}`;
	if (max !== null) return `${dureeRonde(max)} au plus`;
	return min === null ? null : `${dureeRonde(min)} au moins`;
};
export const resume = (limites: Limites): string => [
	limites.taille && taille(limites.taille), direDuree(limites), limites.legende_max !== null && `légende de ${combien(limites.legende_max, 'caractère')} au plus`,
].filter(Boolean).join(', ') || 'Rien à contrôler';

export const VIDE_SANS_CONTROLE = "Un champ vide n'est pas contrôlé.";
export const NOM_AUTRE = 'Nom de ce réseau';
export const LARGEUR = "Largeur de l'image";
export const HAUTEUR = "Hauteur de l'image";
export const DUREE_MIN = 'Durée au moins, en secondes';
export const DUREE_MAX = 'Durée au plus, en secondes';
export const LEGENDE_MAX = 'Légende au plus, en caractères';
export const entre = (min: number, max: number): string => `Écris un nombre entier de ${min} à ${max}, ou laisse vide.`;
export const dureeEntre = (max: number): string => `Écris une durée de 0 à ${max} secondes, ou laisse vide.`;
export const TAILLE_ENTIERE = "Donne la largeur et la hauteur, ou laisse les deux vides.";
export const ORDRE = 'La durée au plus doit dépasser la durée au moins.';
export const source = (le: string): string => `Valeurs proposées par Régie, lues le ${jour(`${le}T00:00`)} sur`;
export const SANS_SOURCE = "Ce réseau n'est pas connu de Régie : c'est toi qui donnes ses valeurs.";

export const SON_ET_IMAGES = 'Son et images arrêtées';
export const resumeSon = ({ son: { lufs, ecart, crete_max_db }, fige_s }: Compte): string =>
	`${nombre(lufs)} LUFS à ${nombre(ecart)} près, ${nombre(crete_max_db)} dBTP au plus, ${fige_s === null ? 'images arrêtées pas signalées' : `images arrêtées dès ${duree(fige_s, { dixieme: true })}`}`;
export const NIVEAU = 'Volume';
export const ECART = 'Écart permis';
export const CRETE = 'Crête';
export const SIGNALER = 'Signaler les images arrêtées';
export const SEUIL = 'À partir de';
export const lufs = (valeur: number): string => `${nombre(valeur)} LUFS`;
export const aPres = (valeur: number): string => `± ${nombre(valeur)}`;
export const dbtp = (valeur: number): string => `${nombre(valeur)} dBTP`;
export const secondes = (valeur: number): string => duree(valeur, { dixieme: true });

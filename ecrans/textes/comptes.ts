// Les comptes où sortent les vidéos, dans Réglages.
import { dit } from '../langue/dire.ts';
import { COMPTES_MAX } from '../plateforme/contrat/bornes.ts';
import type { Limites } from '../plateforme/contrat/Limites.ts';
import type { Compte } from '../plateforme/contrat/Compte.ts';
import type { Modele } from '../plateforme/contrat/Modele.ts';
import { nombre, taille } from './controle.ts';
import { duree, jour } from './temps.ts';

export const COMPTES = dit('Comptes');
export const AIDE = dit('Un compte dit où tes vidéos sortent, et ce que le contrôle attend avant chaque publication.');
export const AUCUN = dit('Aucun compte. Ajoutes-en un pour contrôler la taille, la durée et la légende de tes vidéos.');
export const NOM = dit('Nom du compte');
export const AJOUTER = dit('Ajouter un compte');
export const AJOUTER_CE_COMPTE = dit('Ajouter');
export const AU_PLUS = dit`Régie garde ${COMPTES_MAX} comptes au plus. Retires-en un pour en ajouter un autre.`;
export const NOM_VIDE = dit('Donne un nom à ce compte.');
export const NOM_EXEMPLE = dit('Le nom que tu lui donnes');
export const GENRE = dit('Ce que tu y publies');
export const MODELES: Record<Exclude<Modele, 'vide'>, string> = { video_courte: dit('Vidéo courte'), video_longue: dit('Vidéo longue'), podcast: dit('Podcast') };
export const RESEAUX_DU_COMPTE = dit('Ses réseaux');
export const AUCUN_RESEAU = dit('Aucun réseau');
export const SANS_RESEAU = dit('Coche les réseaux où ce compte publie.');
export const CHANGES = dit('Comptes modifiés');
export const AJOUTE = dit('Compte ajouté');
export const RETIRE = dit('Compte retiré');
export const retirer = (nom: string): string => dit`Retirer le compte ${nom}`;
export const REGLER = dit('Régler');
export const regler = (quoi: string): string => dit`Régler ${quoi}`;
export const ENREGISTRER = dit('Enregistrer');

/** « 3 s », « 10 min », « 2 min 20 », « 12 h » */
export function dureeRonde(secondes: number): string {
	if (secondes >= 3600 && secondes % 3600 === 0) return dit`${secondes / 3600}\u00a0h`;
	if (secondes >= 60 && secondes % 60 === 0) return dit`${secondes / 60}\u00a0min`;
	return duree(secondes, { dixieme: !Number.isInteger(secondes) });
}
const direDuree = ({ duree_min_s: min, duree_max_s: max }: Limites): string | null => {
	if (min !== null && max !== null) return dit`de ${dureeRonde(min)} à ${dureeRonde(max)}`;
	if (max !== null) return dit`${dureeRonde(max)} au plus`;
	return min === null ? null : dit`${dureeRonde(min)} au moins`;
};
export const resume = (limites: Limites): string => [
	limites.taille && taille(limites.taille), direDuree(limites), limites.legende_max !== null && dit`légende de ${limites.legende_max} {0#caractère|caractères} au plus`,
].filter(Boolean).join(dit(', ')) || dit('Rien à contrôler');

export const VIDE_SANS_CONTROLE = dit("Un champ vide n'est pas contrôlé.");
export const NOM_AUTRE = dit('Nom de ce réseau');
export const LARGEUR = dit("Largeur de l'image");
export const HAUTEUR = dit("Hauteur de l'image");
export const DUREE_MIN = dit('Durée au moins, en secondes');
export const DUREE_MAX = dit('Durée au plus, en secondes');
export const LEGENDE_MAX = dit('Légende au plus, en caractères');
export const entre = (min: number, max: number): string => dit`Écris un nombre entier de ${min} à ${max}, ou laisse vide.`;
export const dureeEntre = (max: number): string => dit`Écris une durée de 0 à ${max} secondes, ou laisse vide.`;
export const TAILLE_ENTIERE = dit("Donne la largeur et la hauteur, ou laisse les deux vides.");
export const ORDRE = dit('La durée au plus doit dépasser la durée au moins.');
export const source = (le: string): string => dit`Valeurs proposées par Régie, lues le ${jour(`${le}T00:00`)} sur`;
export const SANS_SOURCE = dit("Ce réseau n'est pas connu de Régie : c'est toi qui donnes ses valeurs.");

export const SON_ET_IMAGES = dit('Son et images arrêtées');
export const resumeSon = ({ son: { lufs, ecart, crete_max_db }, fige_s }: Compte): string =>
	[dit`${nombre(lufs)} LUFS à ${nombre(ecart)} près, ${nombre(crete_max_db)} dBTP au plus`, fige_s === null ? dit('images arrêtées pas signalées') : dit`images arrêtées dès ${duree(fige_s, { dixieme: true })}`].join(dit(', '));
export const NIVEAU = dit('Volume');
export const ECART = dit('Écart permis');
export const CRETE = dit('Crête');
export const SIGNALER = dit('Signaler les images arrêtées');
export const SEUIL = dit('À partir de');
export const lufs = (valeur: number): string => dit`${nombre(valeur)} LUFS`;
export const aPres = (valeur: number): string => dit`± ${nombre(valeur)}`;
export const dbtp = (valeur: number): string => dit`${nombre(valeur)} dBTP`;
export const secondes = (valeur: number): string => duree(valeur, { dixieme: true });

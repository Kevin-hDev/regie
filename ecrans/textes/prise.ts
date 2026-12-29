// Les mots de l'enregistrement de la voix.
import { dit } from '../langue/dire.ts';
import { SUR_MAC } from '../plateforme/surMac.ts';

export const ENREGISTRER = dit('Enregistrer ma voix');
export const REFAIRE_PRISE = dit('Refaire cette prise');
export const DEMANDE = dit('Demande du micro…');
export const MICRO = dit('Micro');
export const MICRO_SANS_NOM = dit('Micro par défaut');
export const NIVEAU = dit('Niveau du micro');
export const COMMENCER = dit('Commencer');
export const ARRETER = dit('Arrêter');
export const ANNULER_PRISE = dit('Annuler');
export const compte = (s: number): string => dit`Ça commence dans ${s} s`;
export const enCours = (duree: string): string => dit`En cours : ${duree}`;
export const ENVOI = dit('Envoi de la prise…');
export const REFUSE = SUR_MAC
	? dit('Le micro est refusé. Autorise-le dans Réglages Système, Confidentialité et sécurité, Microphone, puis réessaie.')
	: dit('Le micro est refusé. Autorise-le dans les Paramètres de Windows, Confidentialité et sécurité, Microphone, puis réessaie.');
export const AUCUN_MICRO = dit('Aucun micro trouvé. Branche un micro, puis réessaie.');
export const RATEE = dit("La prise n'a pas abouti. Réessaie.");
export const MICRO_COUPE = dit("Le micro s'est arrêté : la prise s'arrête là. Vérifie qu'il est bien branché.");
export const REESSAYER_PRISE = dit('Réessayer');
export const FERMER_PRISE = dit('Fermer');
export const PERDUE = dit("La prise n'a pas été gardée.");

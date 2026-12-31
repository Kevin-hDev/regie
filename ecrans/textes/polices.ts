// Les polices d'un texte : leurs familles, leur recherche, et ce que Régie dit en les ajoutant et en les retirant.
import { dit } from '../langue/dire.ts';
import type { Famille } from '../montage/polices.ts';

export const AJOUTEE = dit('Police ajoutée');
export const RETIREE = dit('Police retirée');
export const CHERCHER = dit('Chercher une police');
export const AUCUNE = dit('Aucune police à ce nom.');
export const LES_TIENNES = dit('Tes polices');
/** Dans l'ordre où le choix les montre. */
export const FAMILLES: Record<Famille, string> = {
	impact: dit('Percutantes'),
	modernes: dit('Modernes'),
	rondes: dit('Rondes et amusantes'),
	elegantes: dit('Élégantes'),
	manuscrites: dit('Manuscrites'),
	retro: dit('Rétro et machine'),
};

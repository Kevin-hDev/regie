// Les mots des transitions, du mouvement, des couleurs et de la vitesse d'un plan.
import { dit } from '../langue/dire.ts';
import type { Famille } from '../montage/transitions/table.ts';
import type { SorteTransition } from '../plateforme/contrat/SorteTransition.ts';

export const TRANSITIONS = dit('Transitions');
export const TRANSITION = dit('Transition');
export const SORTE = dit('Sorte');
export const DUREE = dit('Durée');
export const METTRE_PARTOUT = dit('Mettre partout');
export const RETIRER_TRANSITION = dit('Retirer');
export const NOMS_TRANSITIONS: Record<SorteTransition, string> = {
	fondu: dit('Fondu'),
	fondu_noir: dit('Fondu au noir'),
	fondu_blanc: dit('Fondu au blanc'),
	glisser: dit('Glisser'),
	pousser_haut: dit('Pousser vers le haut'),
	pousser_bas: dit('Pousser vers le bas'),
	volet: dit('Volet'),
	zoom: dit('Zoom'),
	flou: dit('Flou'),
	cercle: dit('Cercle'),
	file_gauche: dit('Filé à gauche'),
	file_droite: dit('Filé à droite'),
	file_haut: dit('Filé vers le haut'),
	file_bas: dit('Filé vers le bas'),
	rotation: dit('Toupie'),
	zoom_file: dit('Zoom filé'),
	zoom_arriere: dit('Zoom arrière'),
	tourbillon: dit('Tourbillon'),
	secousse: dit('Secousse'),
	flash: dit('Flash blanc'),
	flash_photo: dit('Flash photo'),
	surexposition: dit('Surexposition'),
	fuite: dit('Fuite de lumière'),
	brulure: dit('Pellicule brûlée'),
	eblouissement: dit('Éblouissement'),
	glitch: dit('Bug d’écran'),
	decalage: dit('Rouge et bleu'),
	pixels: dit('Pixels'),
	mosaique: dit('Mosaïque'),
	neige: dit('Neige de télé'),
	balayage: dit('Balayage'),
	onde: dit('Ondes'),
	coeur: dit('Cœur'),
	etoile: dit('Étoile'),
	triangle: dit('Triangle'),
	losanges: dit('Losanges'),
	points: dit('Pois'),
	hexagones: dit('Alvéoles'),
	damier: dit('Damier'),
	stores: dit('Stores'),
	horloge: dit('Horloge'),
	cube: dit('Cube'),
	carte: dit('Carte retournée'),
	porte: dit('Porte'),
	page: dit('Page tournée'),
	pli: dit('Accordéon'),
	encre: dit('Encre'),
	papier: dit('Papier déchiré'),
	vent: dit('Vent'),
	goutte: dit('Goutte d’eau'),
	dissolution: dit('Effritement'),
};
export const NOMS_FAMILLES: Record<Famille, string> = { essentielles: dit('Essentielles'), camera: dit('Caméra'), lumiere: dit('Lumière'), numerique: dit('Numérique'), formes: dit('Formes'), relief: dit('En relief'), matiere: dit('Matières') };
export const RECHERCHER_UNE = dit('Rechercher une transition');
export const RIEN_DE_CE_NOM = dit('Aucune transition de ce nom.');
export const DEUX_PLANS = dit('Une transition va entre deux plans : ajoute un deuxième plan, ou coupe celui-ci.');
export const transitionA = (nom: string, a: string): string => dit`Transition ${nom} à ${a}`;
export const plusCourte = (dure: string, suivant: boolean): string => (suivant ? dit`Dure ${dure} : le plan suivant est plus court` : dit`Dure ${dure} : ce plan est plus court`);

export const VITESSE_ONGLET = dit('Vitesse');
export const VITESSES = dit('Vitesses courantes');
export const HAUTEUR_VOIX = dit('Garder la hauteur de la voix');
export const PHOTO_SANS_VITESSE = dit("Une photo n'a pas de vitesse.");

export const MOUVEMENT = dit('Mouvement');
export const AUCUN = dit('Aucun');
export const AVANT = dit('Avant');
export const ARRIERE = dit('Arrière');
export const FORCE = dit('Force¦mouvement');
export const COULEURS = dit('Couleurs');
export const LUMIERE = dit('Lumière');
export const CONTRASTE = dit('Contraste');
export const SATURATION = dit('Saturation');
export const REMETTRE = dit('Remettre à zéro');

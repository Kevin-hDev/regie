// Les noms des styles prêts, dans l'ordre de leurs listes (`ecrans/montage/styles/`). Une IA les nomme par leur clé.
import { dit } from '../langue/dire.ts';

export const SOUS_TITRES_PRETS: Record<string, string> = {
	mot_jaune: dit('Mot jaune'), mot_vert: dit('Mot vert'), mot_a_mot: dit('Mot à mot'), mot_geant: dit('Mot géant'), impact: dit('Impact'),
	cadre_rose: dit('Cadre rose'), cadre_bleu: dit('Cadre bleu'), cadre_jaune: dit('Cadre jaune'),
	bande_noire: dit('Bande noire'), bande_blanche: dit('Bande blanche'), ruban_jaune: dit('Ruban jaune'), surligneur: dit('Surligneur'), bulle: dit('Bulle'),
	karaoke: dit('Karaoké'), neon_rose: dit('Néon rose'), neon_bleu: dit('Néon bleu'), degrade: dit('Dégradé'), feu: dit('Feu'),
	bande_dessinee: dit('Bande dessinée'), bonbon: dit('Bonbon'), manuscrit: dit('Manuscrit'), elegant: dit('Élégant'), cinema: dit('Cinéma'),
	ombre_douce: dit('Ombre douce'), espace: dit('Lettres espacées'), machine: dit('Machine à écrire'), jeu_video: dit('Jeu vidéo'),
};

export const TEXTES_PRETS: Record<string, string> = {
	titre: dit('Titre'), phrase: dit('Phrase'), contour: dit('Contour'), affiche: dit('Affiche'), magazine: dit('Magazine'), grave: dit('Gravé'), aurore: dit('Aurore'),
	stop: dit('Stop'), surligne: dit('Surligné'), impact: dit('Impact'), bande_dessinee: dit('Bande dessinée'), feu: dit('Feu'),
	etiquette: dit('Étiquette'), pastille: dit('Pastille'), ruban: dit('Ruban'), bandeau: dit('Bandeau'), tampon: dit('Tampon'),
	citation: dit('Citation'), carte: dit('Carte¦papier'), murmure: dit('Murmure'),
	neon_rose: dit('Néon rose'), neon_bleu: dit('Néon bleu'), enseigne: dit('Enseigne'), lumiere: dit('Lumière dorée'),
	machine: dit('Machine'), terminal: dit('Vieil ordinateur'), jeu_video: dit('Jeu vidéo'), annees_70: dit('Années 70'), journal: dit('Journal'),
	feutre: dit('Feutre'), vitrine: dit('Vitrine'), carnet: dit('Carnet'), plume: dit('Plume¦écriture'),
	chiffre_geant: dit('Chiffre géant'), prix: dit('Prix'), promo: dit('Promo'), compteur: dit('Compteur'),
};

export const FAMILLES = {
	titres: dit('Titres'), accroches: dit('Accroches'), etiquettes: dit('Étiquettes et bandeaux'), citations: dit('Citations'),
	neon: dit('Néon et lumière'), retro: dit('Rétro'), manuscrits: dit('Manuscrits'), chiffres: dit('Chiffres et prix'),
};

/** Écrit dans chaque vignette : un mot court du jardin pour un texte, un nombre pour un chiffre, deux mots pour des sous-titres. */
export const EXEMPLE = dit('Radis');
export const EXEMPLE_CHIFFRE = '27';
export const EXEMPLE_PHRASE = dit('Radis roses');

export const posCe = (style: string): string => dit`Poser un texte : ${style}`;
export const mettreCe = (style: string): string => dit`Style des sous-titres : ${style}`;
export const PHRASES = dit('Phrases');
export const STYLES = dit('Styles');
export const REGLER_LE_STYLE = dit('Régler le style');

// Ce qu'un réglage change à un dessus ou aux sous-titres. Comme `regler.ts`, chacun repart du montage qu'on lui donne.
import type { ContenuDessus } from '../../../plateforme/contrat/ContenuDessus.ts';
import type { Dessus } from '../../../plateforme/contrat/Dessus.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import type { SousTitres } from '../../../plateforme/contrat/SousTitres.ts';
import type { StyleSousTitres } from '../../../plateforme/contrat/StyleSousTitres.ts';
import type { StyleTexte } from '../../../plateforme/contrat/StyleTexte.ts';
import { corrigerPhrase } from '../../../montage/corriger.ts';
import { phrasesVues } from '../../../montage/sousTitres.ts';
import { calee, instantDe } from '../../../montage/temps.ts';
import { nouvelId } from '../../video/pistes/montage.ts';
import type { Calcul } from '../reglages/regler.ts';

/** `essayer` : pendant qu'un curseur bouge. `poser` : d'un clic. */
export type Pour<Objet> = { essayer: (change: Partial<Objet>) => void; poser: (change: Partial<Objet>) => void };
export type PourUnStyle = Pour<StyleTexte> & { style: StyleTexte };

const DUREE_DE_DEPART_S = 3;
export const LARGEUR_DE_DEPART = 0.4;

export const reglerDessus = (id: Id, change: (dessus: Dessus) => Partial<Dessus>): Calcul => ({ dessus }) => {
	const avant = dessus.find((un) => un.id === id);
	if (avant === undefined) return [];
	const apres = { ...avant, ...change(avant) };
	return JSON.stringify(avant) === JSON.stringify(apres) ? [] : [{ quoi: 'poser_dessus', dessus: apres, rang: null }];
};
export const reglerStyle = (id: Id, change: Partial<StyleTexte>): Calcul => reglerDessus(id, ({ contenu }) => (contenu.sorte === 'texte' ? { contenu: { ...contenu, style: { ...contenu.style, ...change } } } : {}));

export const reglerSousTitres = (change: { style?: Partial<StyleSousTitres>; hauteur?: number; mot_par_mot?: boolean }): Calcul => ({ sous_titres }) => {
	const suite: Omit<SousTitres, 'medias'> = {
		style: { ...sous_titres.style, ...change.style },
		hauteur: change.hauteur ?? sous_titres.hauteur,
		mot_par_mot: change.mot_par_mot ?? sous_titres.mot_par_mot,
	};
	return [{ quoi: 'style_sous_titres', ...suite }];
};

/** Ce qu'on voit d'une phrase, récrit : une coupe en cache des mots, qui restent. `morceau` : le combientième, quand elle s'entend en plusieurs fois. Sans plus aucun mot, elle part, comme sur l'écran Paroles. */
export const corriger = (media: Id, id: Id, morceau: number, texte: string): Calcul => (montage) => {
	const phrase = montage.sous_titres.medias.find((un) => un.media === media)?.phrases.find((une) => une.id === id);
	const vue = phrasesVues(montage).filter((une) => une.media === media && une.id === id)[morceau];
	const voulu = texte.trim().replace(/\s+/g, ' ');
	if (phrase === undefined || vue === undefined || voulu === vue.mots.map((mot) => mot.texte).join(' ')) return [];
	const corrigee = corrigerPhrase(phrase, voulu, vue.ecrits);
	return corrigee.mots.length === 0 ? [{ quoi: 'retirer_phrase', media, id }] : [{ quoi: 'poser_phrase', media, phrase: corrigee }];
};

/** Devant (1) ou derrière (-1) le premier qui le croise de ce côté. */
export const passer = (id: Id, sens: 1 | -1): Calcul => ({ dessus }) => {
	const rang = dessus.findIndex((un) => un.id === id);
	const ici = dessus[rang];
	if (ici === undefined) return [];
	for (let autre = rang + sens; autre >= 0 && autre < dessus.length; autre += sens) {
		const { debut_s, duree_s } = dessus[autre];
		if (debut_s < ici.debut_s + ici.duree_s && ici.debut_s < debut_s + duree_s) return [{ quoi: 'poser_dessus', dessus: ici, rang: autre }];
	}
	return [];
};

/** Un dessus neuf, au centre, à l'image la plus proche de `t`. */
export function neuf(contenu: ContenuDessus, t: number, ips: number, dureeS = DUREE_DE_DEPART_S): Dessus {
	const debut_s = instantDe(Math.max(0, Math.round(t * ips)), ips);
	return { id: nouvelId(), debut_s, duree_s: calee(dureeS, ips), x: 0, y: 0, rotation: 0, opacite: 1, arrivee: 'aucune', depart: 'aucune', contenu };
}

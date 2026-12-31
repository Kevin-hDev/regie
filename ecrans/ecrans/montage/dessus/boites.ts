// Où est sur l'image ce qu'on voit par-dessus, en parts du cadre, et ce que lui fait un geste : le tirer, l'agrandir, le tourner.
import { mesurer } from '../../../montage/ecriture.ts';
import { groupeA } from '../../../montage/motsDits.ts';
import { mediaDe } from '../../../montage/temps.ts';
import { phraseA, phrasesVues } from '../../../montage/sousTitres.ts';
import { DECALAGE_PLAN_MAX, LARGEUR_DESSUS_MAX, LARGEUR_DESSUS_MIN, PETIT_COTE, TAILLE_TEXTE_MAX, TAILLE_TEXTE_MIN } from '../../../plateforme/contrat/bornes.ts';
import type { Montage } from '../../../plateforme/contrat/Montage.ts';
import { borner } from '../../video/pistes/volume.ts';
import { idPhrase } from '../pistes/gestesDessus.ts';
import type { Calcul } from '../reglages/regler.ts';
import { reglerDessus, reglerSousTitres, reglerStyle } from './reglerDessus.ts';

export type Boite = {
	id: string; /** Le centre, le cadre allant de 0 à 1. */ cx: number; cy: number; l: number; h: number; rotation: number; texte: boolean;
	deplacer: (dx: number, dy: number) => Calcul; agrandir: (fois: number) => Calcul; tourner: ((degres: number) => Calcul) | null;
};

export const cadreDe = (format: number) => (format >= 1 ? { largeur: PETIT_COTE * format, hauteur: PETIT_COTE } : { largeur: PETIT_COTE, hauteur: PETIT_COTE / format });
const taille = (voulue: number) => borner(Math.round(voulue), TAILLE_TEXTE_MIN, TAILLE_TEXTE_MAX);
const ecart = (voulu: number) => borner(voulu, -DECALAGE_PLAN_MAX, DECALAGE_PLAN_MAX);

/** Ceux qu'on voit à `t`, le dernier devant. `format` : la largeur du cadre pour une hauteur de 1. */
export function boites(montage: Montage, t: number, format: number): Boite[] {
	const cadre = cadreDe(format);
	const dessus = montage.dessus.filter((un) => t >= un.debut_s && t < un.debut_s + un.duree_s).flatMap(({ id, x, y, rotation, contenu }): Boite[] => {
		let l: number, h: number;
		if (contenu.sorte === 'texte') ({ largeur: l, hauteur: h } = mesurer(contenu.texte, contenu.style, cadre));
		else {
			const mesures = mediaDe(montage, contenu.media)?.mesures;
			if (!mesures?.largeur || !mesures.hauteur) return [];
			[l, h] = [contenu.largeur, (contenu.largeur * cadre.largeur * mesures.hauteur) / mesures.largeur / cadre.hauteur];
		}
		return [{
			id, cx: 0.5 + x, cy: 0.5 + y, l, h, rotation, texte: contenu.sorte === 'texte',
			deplacer: (dx, dy) => reglerDessus(id, () => ({ x: ecart(x + dx), y: ecart(y + dy) })),
			agrandir: (fois) => (contenu.sorte === 'texte' ? reglerStyle(id, { taille: taille(contenu.style.taille * fois) }) : reglerDessus(id, () => ({ contenu: { ...contenu, largeur: borner(contenu.largeur * fois, LARGEUR_DESSUS_MIN, LARGEUR_DESSUS_MAX) } }))),
			tourner: (degres) => reglerDessus(id, () => ({ rotation: degres })),
		}];
	});
	const phrase = phraseA(phrasesVues(montage), t);
	if (phrase === undefined || phrase === null) return dessus;
	const { style, hauteur } = montage.sous_titres;
	const { largeur: l, hauteur: h } = mesurer(groupeA(phrase, style.mots_affiches, t).map((mot) => mot.texte).join(' '), style, cadre);
	return [...dessus, {
		id: idPhrase(phrase), cx: 0.5, cy: 1 - hauteur - h / 2, l, h, rotation: 0, texte: true,
		deplacer: (_, dy) => reglerSousTitres({ hauteur: borner(hauteur - dy, 0, 1) }),
		agrandir: (fois) => reglerSousTitres({ style: { taille: taille(style.taille * fois) } }),
		tourner: null,
	}];
}

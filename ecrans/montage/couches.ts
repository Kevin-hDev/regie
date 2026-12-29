// Ce qu'il faut peindre à un instant du montage, sans rien peindre : l'aperçu, l'export et les images pour une IA partent d'ici.
import type { Couleurs } from '../plateforme/contrat/Couleurs.ts';
import type { Dessus } from '../plateforme/contrat/Dessus.ts';
import type { Id } from '../plateforme/contrat/Id.ts';
import type { Montage } from '../plateforme/contrat/Montage.ts';
import type { SorteTransition } from '../plateforme/contrat/SorteTransition.ts';
import { decouvrir, presence, vuA, type Decouverte } from './animations.ts';
import { cadrage, grossir, poser, type Matrice, type Rectangle, type Taille } from './cadrage.ts';
import { compterMots } from './composition.ts';
import type { StyleEcrit } from './ecriture.ts';
import { dure, dureeDuDessus, extraits, type Extrait } from './extraits.ts';
import { motsDits } from './motsDits.ts';
import type { Vu } from './morceaux.ts';
import { phraseA, phrasesVues, type PhraseVue } from './sousTitres.ts';
import { mediaDe, planA } from './temps.ts';

/** `cle` : celle de son `Extrait`. `instantS` : dans le média. `matrice` et `coupe` : voir `cadrage`. `passage` : la couche se mêle à
 * celle du dessous au lieu de la couvrir ; `part` va de 0 à 1. `flou` : voir `Presence`. */
export type CoucheImage = {
	sorte: 'image'; cle: string; media: Id; instantS: number; matrice: Matrice; coupe: Rectangle; opacite: number;
	couleurs: Couleurs | null; passage: { sorte: SorteTransition; part: number } | null; flou?: number;
};
/** `x`, `y` : son centre, en points du cadre, ou le milieu de son bord du bas. */
export type CoucheTexte = Vu & {
	sorte: 'texte'; texte: string; style: StyleEcrit; x: number; y: number; ancre: 'centre' | 'bas'; echelle: number; rotation: number; opacite: number; flou?: number; decouverte?: Decouverte;
};
export type Couche = CoucheImage | CoucheTexte;

/** De la plus basse à la plus haute : les plans, ce qui est posé dessus, les sous-titres. Vide, il ne reste que le fond. */
export const couches = (montage: Montage, t: number, cadre: Taille): Couche[] => [
	...desPlans(montage, t, cadre),
	...montage.dessus.flatMap((un) => (dure(dureeDuDessus(un), t) ? duDessus(montage, un, t, cadre) : [])),
	...sousTitre(montage, t, cadre),
];

function desPlans(montage: Montage, t: number, cadre: Taille): CoucheImage[] {
	const ici = planA(montage, t);
	if (ici === null) return [];
	for (const rang of [ici.rang - 1, ici.rang]) {
		const passage = extraits(montage).passages[rang];
		if (!passage || !dure(passage, t)) continue;
		const part = Math.max(0, Math.min(1, (t - passage.de) / (passage.a - passage.de)));
		return [duPlan(montage, rang, t, cadre), { ...duPlan(montage, rang + 1, t, cadre), passage: { sorte: montage.plans[rang].transition!.sorte, part } }];
	}
	return [duPlan(montage, ici.rang, t, cadre)];
}

const image = ({ cle, media, instant }: Extrait, t: number) => ({ sorte: 'image', cle, media, instantS: instant(t), couleurs: null, passage: null }) as const;
/** Sans mesures, l'image prend les proportions du cadre : déformée, elle se voit et se corrige ; absente, on la croirait noire. */
function sourceDe(montage: Montage, media: Id, cadre: Taille): Taille {
	const { largeur, hauteur } = mediaDe(montage, media)?.mesures ?? { largeur: null, hauteur: null };
	return largeur && hauteur ? { l: largeur, h: hauteur } : cadre;
}

function duPlan(montage: Montage, rang: number, t: number, cadre: Taille): CoucheImage {
	const [plan, extrait] = [montage.plans[rang], extraits(montage).plans[rang]];
	const { matrice, coupe } = cadrage(plan.cadrage, sourceDe(montage, plan.media, cadre), cadre);
	const { de, a } = plan.mouvement ?? { de: 1, a: 1 };
	const part = Math.max(0, Math.min(1, (t - extrait.place) / plan.duree_s));
	return { ...image(extrait, t), matrice: grossir(matrice, de + (a - de) * part, cadre), coupe, opacite: plan.cadrage.opacite, couleurs: plan.couleurs };
}

function duDessus(montage: Montage, un: Dessus, t: number, cadre: Taille): Couche[] {
	const { contenu } = un;
	const { opacite, echelle, baisse, tourne, flou, decouverte } = presence(un, t);
	const [x, y] = [cadre.l * (0.5 + un.x), cadre.h * (0.5 + un.y + baisse)];
	const [rotation, commun] = [un.rotation + tourne, { opacite: un.opacite * opacite, ...(flou > 0 && { flou }) }];
	if (contenu.sorte === 'texte') return compterMots(contenu.texte) === 0 ? [] : [{ sorte: 'texte', texte: contenu.texte, style: contenu.style, ...vuA(contenu.texte, un, t), x, y, ancre: 'centre', echelle, rotation, ...(decouverte && { decouverte }), ...commun }];
	const source = sourceDe(montage, contenu.media, cadre);
	const l = contenu.largeur * cadre.l * echelle;
	const [matrice, coupe] = [poser({ l, h: (l * source.h) / source.l }, rotation, x, y), { x: 0, y: 0, l: 1, h: 1 }];
	return [{ ...image(extraits(montage).dessus.get(un.id)!, t), ...(decouverte ? decouvrir(decouverte, matrice, coupe) : { matrice, coupe }), ...commun }];
}

const phrases = new WeakMap<Montage, PhraseVue[]>();
function sousTitre(montage: Montage, t: number, cadre: Taille): CoucheTexte[] {
	const vues = phrases.get(montage) ?? phrasesVues(montage);
	phrases.set(montage, vues);
	const phrase = phraseA(vues, t);
	if (phrase === null) return [];
	const dits = motsDits(phrase, montage.sous_titres, t);
	const { style, hauteur } = montage.sous_titres;
	return dits === null ? [] : [{ sorte: 'texte', style, x: cadre.l / 2, y: cadre.h * (1 - hauteur), ancre: 'bas', echelle: 1, rotation: 0, ...dits }];
}

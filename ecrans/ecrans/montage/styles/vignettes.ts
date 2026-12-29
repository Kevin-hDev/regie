// La vignette d'un style : un montage d'une phrase, peint par le peintre de la vidéo, dont on ne garde que l'endroit écrit.
import { chargerPolicesDe } from '../../../montage/chargerPolices.ts';
import { poser } from '../../../montage/cadrage.ts';
import { couches, type CoucheImage } from '../../../montage/couches.ts';
import { mesurer } from '../../../montage/ecriture.ts';
import { MONTAGE_NEUTRE, PLAN_NEUTRE } from '../../../montage/neutre.ts';
import { peintre } from '../../../montage/peintre.ts';
import type { Montage } from '../../../plateforme/contrat/Montage.ts';
import type { StyleDeSousTitres } from './stylesDeSousTitres.ts';
import type { StyleDeTexte } from './stylesDeTexte.ts';

/** `repos` : l'instant montré quand rien ne bouge. `duree` : celle du tour au survol. */
export type Vignette = { montage: Montage; repos: number; duree: number; bouge: boolean };
export type PeintreDeVignettes = { peindre: (vignette: Vignette, t: number, vers: HTMLCanvasElement) => void; fermer: () => void };

/** Les points d'une vignette, deux fois ce qu'elle occupe à l'écran. */
export const [LARGEUR, HAUTEUR] = [320, 180];
/** Le cadre de la vidéo que le peintre peint : assez de points pour qu'un petit texte agrandi reste net. */
const CADRE = { l: 720, h: 1280 };
/** Ce qu'on en voit au moins, en part de sa largeur : un petit style se montre plus petit qu'un grand. */
const VUE_MIN = 0.32;
/** Ce que le texte occupe au plus de la vignette. */
const [PLEIN_L, PLEIN_H] = [0.82, 0.62];
/** Ni clair ni sombre : une lettre blanche et une lettre noire s'y lisent. */
const FONDS = ['#74828b', '#3f4a53'];

const MOT_S = 0.6;
const TOUR_S = 2.6;

export function vignetteDeSousTitres({ style, mot_par_mot }: StyleDeSousTitres, phrase: string): Vignette {
	const mots = phrase.split(' ').map((texte, rang) => ({ texte, debut_s: rang * MOT_S, fin_s: (rang + 1) * MOT_S }));
	const fin_s = mots.length * MOT_S;
	const phrases = [{ id: 'p', debut_s: 0, fin_s, mots, corrigee: false }];
	const montage: Montage = { ...unPlan(fin_s), sous_titres: { style, mot_par_mot, hauteur: 0.5, medias: [{ media: 'm', phrases }] } };
	// Au premier mot : il se dit, le suivant attend.
	return { montage, repos: 0.6 * MOT_S, duree: fin_s, bouge: true };
}

export function vignetteDeTexte({ style, arrivee = 'aucune' }: StyleDeTexte, texte: string): Vignette {
	const dessus = { id: 't', debut_s: 0, duree_s: TOUR_S, x: 0, y: 0, rotation: 0, opacite: 1, arrivee, depart: 'aucune' as const, contenu: { sorte: 'texte' as const, texte, style } };
	return { montage: { ...MONTAGE_NEUTRE, video: 'v', dessus: [dessus] }, repos: TOUR_S * 0.9, duree: TOUR_S, bouge: arrivee !== 'aucune' };
}

const unPlan = (duree_s: number): Montage => ({
	...MONTAGE_NEUTRE, video: 'v', plans: [{ ...PLAN_NEUTRE, id: 'p', media: 'm', duree_s }],
	medias: [{ id: 'm', origine: { type: 'fichier' } as never, nom: '', genre: 'video', mesures: { duree_s, largeur: null, hauteur: null, images_par_s: null } as never }],
});

/** L'endroit écrit, en points du cadre : le plus large de ce qui s'écrit pendant le tour, pour qu'il ne bouge pas. */
function endroit({ montage, repos, duree }: Vignette): { x: number; y: number; l: number; h: number } {
	const instants = [repos, ...Array.from({ length: Math.ceil(duree / MOT_S) }, (_, rang) => (rang + 0.6) * MOT_S).filter((t) => t < duree)];
	const boites = instants.flatMap((t) => couches(montage, t, CADRE).flatMap((couche) => {
		if (couche.sorte !== 'texte') return [];
		const { largeur, hauteur } = mesurer(couche.texte, couche.style, { largeur: CADRE.l, hauteur: CADRE.h });
		return [{ y: couche.y, bas: couche.ancre === 'bas', l: largeur * CADRE.l, h: hauteur * CADRE.h }];
	}));
	const [l, h] = [Math.max(...boites.map((une) => une.l)), Math.max(...boites.map((une) => une.h))];
	const large = Math.max(l / PLEIN_L, (h / PLEIN_H) * (LARGEUR / HAUTEUR), VUE_MIN * CADRE.l);
	return { x: CADRE.l / 2, y: boites[0].y - (boites[0].bas ? h / 2 : 0), l: large, h: (large * HAUTEUR) / LARGEUR };
}

/** Un seul pour toute une grille : la page n'a droit qu'à quelques cartes graphiques à la fois. Lève une erreur quand il n'y en a pas. */
export async function peintreDeVignettes(): Promise<PeintreDeVignettes> {
	const toile = new OffscreenCanvas(CADRE.l, CADRE.h);
	const main = peintre(toile);
	const fond = await fondDeVignette();
	const places = new WeakMap<Vignette, ReturnType<typeof endroit>>();
	return {
		peindre: (vignette, t, vers) => {
			const { x, y, l, h } = places.get(vignette) ?? endroit(vignette);
			places.set(vignette, { x, y, l, h });
			const dessous: CoucheImage = { sorte: 'image', cle: 'fond', media: 'fond', instantS: 0, matrice: poser({ l, h }, 0, x, y), coupe: { x: 0, y: 0, l: 1, h: 1 }, opacite: 1, couleurs: null, passage: null };
			main.peindre('noir', [{ couche: dessous, image: fond }, ...couches(vignette.montage, t, CADRE).map((couche) => ({ couche, image: null }))]);
			vers.getContext('2d')!.drawImage(toile, x - l / 2, y - h / 2, l, h, 0, 0, vers.width, vers.height);
		},
		fermer: () => {
			main.fermer();
			fond.close();
			// Rendue tout de suite : sinon, à force d'ouvrir le volet, le navigateur en retire une à l'aperçu.
			toile.getContext('webgl2')?.getExtension('WEBGL_lose_context')?.loseContext();
		},
	};
}

/** Les polices d'abord : sans elles, une vignette montrerait un autre dessin que la vidéo. */
export const preparer = ({ montage }: Vignette): Promise<void> => chargerPolicesDe(montage);

function fondDeVignette(): Promise<ImageBitmap> {
	const toile = new OffscreenCanvas(LARGEUR, HAUTEUR);
	const c = toile.getContext('2d')!;
	const degrade = c.createLinearGradient(0, 0, LARGEUR, HAUTEUR);
	for (const [rang, couleur] of FONDS.entries()) degrade.addColorStop(rang, couleur);
	c.fillStyle = degrade;
	c.fillRect(0, 0, LARGEUR, HAUTEUR);
	return createImageBitmap(toile, { premultiplyAlpha: 'premultiply' });
}

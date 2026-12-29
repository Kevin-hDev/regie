// Réservé aux essais : des montages et des gestes tirés au hasard, à graine fixe. Souvent pauvres : aucun plan, une seule image,
// des sons seuls. C'est là qu'un montage modèle bien rempli ne montre rien.
import type { ChangementMontage } from '../../../plateforme/contrat/ChangementMontage.ts';
import type { Dessus } from '../../../plateforme/contrat/Dessus.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import type { MediaMontage } from '../../../plateforme/contrat/MediaMontage.ts';
import type { Montage } from '../../../plateforme/contrat/Montage.ts';
import type { Partie } from '../../../plateforme/contrat/Partie.ts';
import type { PisteMontage } from '../../../plateforme/contrat/PisteMontage.ts';
import type { Plan } from '../../../plateforme/contrat/Plan.ts';
import { CADENCES, PHOTO_S } from '../../../plateforme/contrat/bornes.ts';
import { calee, coupeProche, dureeDe, dureeMesuree, imageDe, instantDe } from '../../../montage/temps.ts';
import { etendueDe } from '../../video/pistes/montage.ts';
import { tirer } from '../../video/pistes/tirer.ts';
import { neuf } from '../dessus/reglerDessus.ts';
import { aVitesse, reglerFormat, reglerPlan, reglerSon } from '../reglages/regler.ts';
import { cibles, couperIci, couperPartout, dupliquer, enlever, sousLeTrait, supprimer, type Cible } from './gestes.ts';
import { tirer as tirerDessus } from './gestesDessus.ts';
import { tirerPlan } from './glisserPlan.ts';
import { montageJoue, pisteJouee, planJoue, sonJoue } from './montageJoue.ts';
import { ouPoser } from './ouPoser.ts';
import { surLesSons } from './sonsDe.ts';

export type Hasard = { entre: (de: number, a: number) => number; parmi: <T>(choix: readonly T[]) => T; chance: (sur1: number) => boolean; id: (de: string) => Id };
/** mulberry32 : quelques lignes, et la même suite partout. */
export function hasard(graine: number): Hasard {
	let etat = graine >>> 0;
	let numero = 0;
	const suivant = () => {
		etat = (etat + 0x6d2b79f5) >>> 0;
		let t = Math.imul(etat ^ (etat >>> 15), 1 | etat);
		t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
		return ((t ^ (t >>> 14)) >>> 0) / 2 ** 32;
	};
	const parmi = <T>(choix: readonly T[]): T => choix[Math.floor(suivant() * choix.length)];
	return { entre: (de, a) => de + suivant() * (a - de), parmi, chance: (sur1) => suivant() < sur1, id: (de) => `${de}${(numero += 1)}` };
}

const DUREES: Record<string, number> = { m: 20, muet: 7.37, photo: 0, son: 42, air: 180, choc: 0.8 };
const MORCEAUX = { voix: 'son', musique: 'air', bruitage: 'choc' } as const;

function plan({ entre, parmi, chance, id }: Hasard, ips: number): Plan {
	const media = parmi(['m', 'm', 'muet', 'photo', 'photo']);
	const photo = media === 'photo';
	const vitesse = photo || chance(0.7) ? 1 : parmi([0.5, 0.75, 1.5, 2]);
	const debut_s = photo ? 0 : entre(0, DUREES[media] / 2);
	const duree_s = calee(entre(0.1, Math.min(8, photo ? 8 : (DUREES[media] - debut_s) / vitesse)), ips);
	return planJoue(id('plan-'), media, { debut_s, vitesse, duree_s, transition: chance(0.2) ? { sorte: 'fondu', duree_s: 0.5 } : null });
}

/** Bout à bout, avec ou sans trou ; `coupe` : deux moitiés du même son, comme après « Couper ». */
function piste({ entre, chance, id }: Hasard, ips: number, sorte: keyof typeof MORCEAUX): PisteMontage {
	const morceau = MORCEAUX[sorte];
	const parties: Partie[] = [];
	let place = chance(0.5) ? 0 : entre(0, 12);
	for (let reste = 1 + Math.floor(entre(0, 3)); reste > 0; reste -= 1) {
		const depart_s = chance(0.5) ? 0 : entre(0, DUREES[morceau] / 2);
		const entier = DUREES[morceau] - depart_s;
		const duree_s = reste === 1 && chance(0.4) ? null : calee(entre(0.1, Math.min(entier, 20)), ips);
		const son = sonJoue(id(`${sorte}-`), instantDe(imageDe(place, ips), ips), duree_s, { morceau, depart_s });
		const moitie = calee((duree_s ?? entier) / 2, ips);
		if (duree_s !== null && chance(0.3) && duree_s - moitie >= calee(0, ips)) {
			parties.push({ ...son, duree_s: moitie }, { ...son, id: id(`${sorte}-`), debut_s: son.debut_s + moitie, depart_s: depart_s + moitie, duree_s: duree_s - moitie });
		} else parties.push(son);
		place = son.debut_s + (duree_s ?? entier) + (chance(0.4) ? 0 : entre(0.1, 5));
	}
	return { ...pisteJouee(id('piste-'), sorte, ...parties), coupee: chance(0.15) };
}

const texte = (h: Hasard, t: number, ips: number): Dessus => ({ ...neuf({ sorte: 'texte', texte: 'Semis de mars', style: montageJoue().sous_titres.style }, t, ips, h.entre(0.1, 6)), id: h.id('texte-') });

export function montageTire(h: Hasard): Montage {
	const { entre, parmi, chance } = h;
	const format = { ...montageJoue().format, images_par_s: parmi(CADENCES) };
	const ips = format.images_par_s;
	const plans = Array.from({ length: parmi([0, 0, 1, 1, 2, 3, 5]) }, () => plan(h, ips)).map((un, rang, tous) => (rang === tous.length - 1 ? { ...un, transition: null } : un));
	const sortes = [parmi(['voix', null]), parmi(['musique', null]), parmi(['bruitage', null]), parmi(['voix', 'musique', null, null])];
	const pistes = (['voix', 'musique', 'bruitage'] as const).flatMap((une) => sortes.filter((sorte) => sorte === une).map(() => piste(h, ips, une)));
	const medias = [...montageJoue().medias, ...['air', 'choc'].map((id) => ({ ...montageJoue().medias[3], id }))].map((media): MediaMontage => ({ ...media, mesures: { ...media.mesures, duree_s: DUREES[media.id] } }));
	const phrases = [0, 3, 6].map((debut_s) => ({ id: `phrase-${debut_s}`, debut_s, fin_s: debut_s + 2, mots: [{ debut_s, fin_s: debut_s + 2, texte: 'Paille' }], corrigee: false }));
	return montageJoue({
		format, plans, pistes, medias, dessus: Array.from({ length: parmi([0, 0, 1, 3]) }, () => texte(h, entre(0, 15), ips)),
		sous_titres: { ...montageJoue().sous_titres, medias: chance(0.5) ? [{ media: 'son', phrases }] : [] },
	});
}

/** `touches` : ce que le geste désigne ; tout le reste ne doit ni disparaître ni changer. `ajout` : il n'a rien enlevé. */
export type GesteTire = { nom: string; changements: ChangementMontage[]; touches: Set<Id>; ajout?: boolean };

export function gesteTire(h: Hasard, montage: Montage): GesteTire | null {
	const { entre, parmi, id } = h;
	const ips = montage.format.images_par_s;
	const cadre = { dureeDe: dureeMesuree(montage), dureeS: dureeDe(montage, dureeMesuree(montage)) };
	const t = instantDe(imageDe(entre(0, cadre.dureeS + 3), ips), ips);
	const cible = parmi([null, ...cibles(montage)].slice(montage.plans.length === 0 ? 0 : 1)) as Cible | null;
	const rend = (nom: string, changements: ChangementMontage[] | string, touches: (Id | null | undefined)[], ajout = false): GesteTire | null =>
		(typeof changements === 'string' ? null : { nom, changements, touches: new Set(touches.filter((un) => un != null)), ajout });
	const voulu = (nom: string, fait: ReturnType<typeof supprimer>, touches: (Id | null | undefined)[], ajout = false) => (typeof fait === 'string' ? null : rend(nom, fait.changements, [...touches, fait.choisi], ajout));
	const [ajouts, plans, sons, dessus]: (() => GesteTire | null)[][] = [
		[
			() => { const pose = planJoue(id('neuf-'), parmi(['photo', 'm']), { duree_s: 0 }); return rend('ajouter une image', [{ quoi: 'poser_plan', plan: { ...pose, duree_s: calee(pose.media === 'photo' ? PHOTO_S : DUREES.m, ips) }, rang: coupeProche(montage, t).rang }], [pose.id], true); },
			() => {
				const sorte = parmi(['voix', 'musique', 'bruitage'] as const);
				const son = sonJoue(id('neuf-'), 0, null, { morceau: MORCEAUX[sorte] });
				const la = ouPoser(montage, { genre: 'son', sorte, dureeS: DUREES[son.morceau], nom: '', ajout: { sorte: 'fichier', chemin: '' } as never }, t, [], 0);
				const piste = la.son!.piste ?? id('piste-');
				return rend(`ajouter : ${sorte}`, [...(la.son!.piste === null ? [{ quoi: 'poser_piste' as const, id: piste, sorte, coupee: false }] : []), { quoi: 'poser_son', piste, son: { ...son, debut_s: la.instantS } }], [son.id], true);
			},
			() => { const un = texte(h, t, ips); return rend('ajouter un texte', [{ quoi: 'poser_dessus', dessus: un, rang: null }], [un.id], true); },
		],
		cible?.genre !== 'plan' ? [] : [
			...(['corps', 'debut', 'fin'] as const).map((prise) => () => rend(`tirer un plan, ${prise}`, tirerPlan(montage, { id: cible.id, prise, ecartS: entre(-6, 6), aimants: [], seuilS: 0 }), [cible.id])),
			() => (cible.plan.media === 'photo' ? null : rend('vitesse du plan', reglerPlan(cible.id, aVitesse(parmi([0.5, 0.8, 1, 1.25, 2])))(montage), [cible.id])),
		],
		cible?.genre !== 'son' ? [] : [
			...(['corps', 'debut', 'fin'] as const).map((prise) => () => { const fait = surLesSons(montage, cible.sorte, (pistes, limites) => tirer(pistes, cible.id, { prise, deltaS: entre(-6, 6), versPiste: Math.floor(entre(0, pistes.length + 1)), idPiste: id('piste-'), lectureS: t, seuilS: 0 }, limites)); return typeof fait === 'string' ? null : rend(`tirer un son, ${prise}`, fait.changements, [cible.id]); }),
			() => (cible.sorte !== 'musique' ? null : rend('vitesse de la musique', reglerSon(cible.id, 'musique', { vitesse: parmi([0.7, 0.9, 1.2]) })(montage), [cible.id])),
		],
		cible?.genre !== 'texte' ? [] : (['corps', 'debut', 'fin'] as const).map((prise) => () => rend(`tirer un texte, ${prise}`, [{ quoi: 'poser_dessus', dessus: tirerDessus(montage, cible.dessus, prise, entre(-6, 6), [], 0), rang: null }], [cible.id])),
	];
	const outils = [
		() => voulu('couper', couperIci(montage, cible?.id ?? null, t, id('neuf-')), [sousLeTrait(montage, cible?.id ?? null, t)?.id]),
		() => voulu('couper partout', couperPartout(montage, t, () => id('neuf-')), cibles(montage).filter(({ debutS, finS }) => t >= debutS && t < finS).map((une) => une.id)),
		...(['avant', 'apres'] as const).map((cote) => () => { const fait = enlever(montage, cible?.id ?? null, t, cote); return typeof fait === 'string' ? null : rend(`enlever ${cote}`, fait.changements, [sousLeTrait(montage, cible?.id ?? null, t)?.id]); }),
		() => voulu(`dupliquer : ${cible?.genre}`, dupliquer(montage, cible?.id ?? null, t, id('neuf-')), [cible?.genre === 'plan' ? cible.id : null], true),
		() => voulu(`supprimer : ${cible?.genre}`, supprimer(montage, cible?.id ?? null), [cible?.id]),
		() => rend('changer la cadence', reglerFormat({ images_par_s: parmi(CADENCES) })(montage), []),
	];
	return parmi([...ajouts, ...ajouts, ...plans, ...plans, ...sons, ...dessus, ...outils])();
}

/** D'où à où va un son, sans le montage qui arrête une musique. */
export const etendue = (montage: Montage, son: Partie) => etendueDe(son, { dureeDe: dureeMesuree(montage), dureeS: Infinity });

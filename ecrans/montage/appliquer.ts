// Ce qu'un geste change au montage, et les sons qui suivent leur image : la page le montre sans attendre le moteur. La même
// règle que `crates/commandes/src/montages/changer.rs`, essayée sur les mêmes valeurs. Les réglages hors bornes d'un plan ou d'un
// son (volume, fondus, cadrage) restent refusés par le moteur seul.
import { recouper } from '../ecrans/video/pistes/volume.ts';
import { MONTAGE_MAX_S, PISTES_MAX, PLANS_MAX, SONS_MONTAGE_MAX } from '../plateforme/contrat/bornes.ts';
import type { ChangementMontage } from '../plateforme/contrat/ChangementMontage.ts';
import type { FormatMontage } from '../plateforme/contrat/FormatMontage.ts';
import type { Id } from '../plateforme/contrat/Id.ts';
import type { MediaMontage } from '../plateforme/contrat/MediaMontage.ts';
import type { Montage } from '../plateforme/contrat/Montage.ts';
import type { Partie } from '../plateforme/contrat/Partie.ts';
import type { Plan } from '../plateforme/contrat/Plan.ts';
import type { Rayon } from '../plateforme/contrat/Rayon.ts';
import { finDe } from '../son/mixage.ts';
import { bords, calee, dureeDe, dureeMesuree, imageDe, instantDe, mediaDe, plusCourt } from './temps.ts';

export type Empechement = 'introuvable' | 'trop_loin' | 'trop_pres_du_bord' | 'sert_encore' | 'mauvais_genre' | 'reserve_a_la_musique' | 'trop_de_plans' | 'trop_de_sons' | 'trop_long';
type Suite = Montage | Empechement;

/** Dans l'ordre, tous ou aucun. `aimant` : les sons suivent leur image. */
export function appliquer(montage: Montage, aimant: boolean, changements: ChangementMontage[]): Montage | Empechement {
	let apres: Suite = montage;
	for (const changement of changements) {
		apres = changer(apres, aimant, changement);
		if (typeof apres === 'string') return apres;
	}
	const range = ranger(apres);
	return refusDe(range) ?? range;
}

function changer(montage: Montage, aimant: boolean, c: ChangementMontage): Suite {
	const { format, plans, pistes, medias } = montage;
	switch (c.quoi) {
		case 'poser_plan': return poserPlan(montage, aimant, c.plan, c.rang);
		case 'retirer_plan': {
			const rang = plans.findIndex(({ id }) => id === c.id);
			if (rang === -1) return 'introuvable';
			const reste = { ...montage, plans: plans.toSpliced(rang, 1) };
			return aimant ? decaler(reste, bords(plans, format.images_par_s)[rang], -imageDe(plans[rang].duree_s, format.images_par_s)) : reste;
		}
		case 'couper_plan': return couper(montage, c.id, c.a_s, c.neuf);
		case 'poser_piste': {
			const { id, sorte, coupee } = c;
			return { ...montage, pistes: pistes.some((piste) => piste.id === id) ? pistes.map((piste) => (piste.id === id ? { ...piste, sorte, coupee } : piste)) : [...pistes, { id, sorte, coupee, parties: [] }] };
		}
		case 'poser_son': {
			if (mediaDe(montage, c.son.morceau) === undefined || !pistes.some(({ id }) => id === c.piste)) return 'introuvable';
			const reste = sansSon(montage, c.son.id);
			return { ...reste, pistes: reste.pistes.map((piste) => (piste.id === c.piste ? { ...piste, parties: [...piste.parties, calerLeSon(c.son, format)] } : piste)) };
		}
		case 'retirer_son': return pistes.some(({ parties }) => parties.some(({ id }) => id === c.id)) ? sansSon(montage, c.id) : 'introuvable';
		case 'retirer_media':
			if (mediaDe(montage, c.id) === undefined) return 'introuvable';
			return servis(montage).has(c.id) ? 'sert_encore' : { ...montage, medias: medias.filter(({ id }) => id !== c.id) };
		case 'format': return changerLeFormat(montage, c.format);
		case 'plans_muets': return { ...montage, plans_muets: c.muets };
		// Jetable : disparaît quand ces changements auront leur règle ici et dans `changer.rs`.
		case 'poser_dessus': case 'retirer_dessus': case 'style_sous_titres': case 'poser_phrases': case 'poser_phrase': case 'retirer_phrase': return 'introuvable';
	}
}

const calerLeSon = (son: Partie, { images_par_s: ips }: FormatMontage): Partie => ({ ...son, debut_s: instantDe(imageDe(son.debut_s, ips), ips), duree_s: son.duree_s === null ? null : calee(son.duree_s, ips) });
const sansSon = (montage: Montage, id: Id): Montage => ({ ...montage, pistes: montage.pistes.map((piste) => (piste.parties.some((son) => son.id === id) ? { ...piste, parties: piste.parties.filter((son) => son.id !== id) } : piste)) });
const servis = ({ plans, pistes }: Montage): Set<Id> => new Set([...plans.map(({ media }) => media), ...pistes.flatMap(({ parties }) => parties.map(({ morceau }) => morceau))]);

/** `images` ajoutées à l'image `ici`, ou retirées à partir d'elle quand elles sont négatives. Les sons de `partis` n'y passent pas. */
function decaler(montage: Montage, ici: number, images: number, partis: ReadonlySet<Id> = new Set()): Montage {
	const ips = montage.format.images_par_s;
	const suivre = (debut: number, sorte: Rayon) => {
		// Une musique posée depuis le début accompagne tout le film : un plan glissé devant ne la fait pas attendre.
		if (images > 0) return debut < ici || (ici === 0 && debut === 0 && sorte === 'musique') ? debut : debut + images;
		return debut >= ici - images ? debut + images : Math.min(debut, ici);
	};
	return images === 0 ? montage : { ...montage, pistes: montage.pistes.map((piste) => ({ ...piste, parties: piste.parties.map((son) => (partis.has(son.id) ? son : { ...son, debut_s: instantDe(suivre(imageDe(son.debut_s, ips), piste.sorte), ips) })) })) };
}

/** Le plus long qu'un plan puisse durer, en images. Il s'arrête sur une image : sa fin tombe au plus une image après celle du fichier. */
const auPlus = (ips: number, media: MediaMontage, debutS: number): number => (media.genre === 'image' ? Infinity : Math.floor((media.mesures.duree_s - debutS + 1e-9) * ips) + 1);

/** Chaque plan finit à l'image la plus proche de son ancienne fin : arrondir les durées une à une décalerait peu à peu l'image du son. */
function changerLeFormat(montage: Montage, format: FormatMontage): Montage {
	const [avant, ips] = [montage.format.images_par_s, format.images_par_s];
	const fins = bords(montage.plans, avant).slice(1);
	let place = 0;
	const plans = montage.plans.map((plan, rang) => {
		const media = mediaDe(montage, plan.media);
		const voulu = imageDe(instantDe(fins[rang], avant), ips) - place;
		const images = Math.max(Math.min(voulu, media === undefined ? Infinity : auPlus(ips, media, plan.debut_s)), plusCourt(ips));
		place += images;
		return { ...plan, duree_s: instantDe(images, ips) };
	});
	return { ...montage, format, plans, pistes: montage.pistes.map((piste) => ({ ...piste, parties: piste.parties.map((son) => calerLeSon(son, format)) })) };
}

function poserPlan(montage: Montage, aimant: boolean, voulu: Plan, rang: number | null): Suite {
	const { plans, format: { images_par_s: ips } } = montage;
	const plan = { ...voulu, duree_s: calee(voulu.duree_s, ips) };
	const media = mediaDe(montage, plan.media);
	if (media === undefined) return 'introuvable';
	if (imageDe(plan.duree_s, ips) > auPlus(ips, media, plan.debut_s)) return 'trop_loin';
	const ici = plans.findIndex(({ id }) => id === plan.id);
	if (ici === -1) {
		const la = Math.min(rang ?? Infinity, plans.length);
		const pose = { ...montage, plans: plans.toSpliced(la, 0, plan) };
		return aimant ? decaler(pose, bords(plans, ips)[la], imageDe(plan.duree_s, ips)) : pose;
	}
	return deplacer(remplacer(montage, aimant, ici, plan), aimant, ici, Math.min(rang ?? ici, plans.length - 1));
}

/** Un plan raccourci par le début enlève ce début : ce qui se passait ensuite dans l'image garde ses sons en face. */
function remplacer(montage: Montage, aimant: boolean, rang: number, plan: Plan): Montage {
	const { plans, format: { images_par_s: ips } } = montage;
	const [avant, ici] = [plans[rang], bords(plans, ips)[rang]];
	const [finAvant, finApres] = [avant.debut_s + avant.duree_s, plan.debut_s + plan.duree_s];
	const longueur = imageDe(avant.duree_s, ips);
	const total = imageDe(plan.duree_s, ips) - longueur;
	const memePassage = avant.media === plan.media && plan.debut_s < finAvant && avant.debut_s < finApres;
	const fin = memePassage ? imageDe(finApres - finAvant, ips) : total;
	const bout = ici + longueur + total - fin;
	const pose = { ...montage, plans: plans.with(rang, plan) };
	return aimant ? decaler(decaler(pose, ici, total - fin), Math.min(bout, bout + fin), fin) : pose;
}

function deplacer(montage: Montage, aimant: boolean, de: number, vers: number): Montage {
	const { plans, format: { images_par_s: ips } } = montage;
	if (de === vers) return montage;
	const plan = plans[de];
	const [reste, depart, longueur] = [plans.toSpliced(de, 1), bords(plans, ips)[de], imageDe(plan.duree_s, ips)];
	const arrivee = bords(reste, ips)[vers];
	const pose = { ...montage, plans: reste.toSpliced(vers, 0, plan) };
	if (!aimant) return pose;
	const avecLui = dedans(montage, depart, depart + longueur);
	const suivi = decaler(decaler(pose, depart, -longueur, avecLui), arrivee, longueur, avecLui);
	return { ...suivi, pistes: suivi.pistes.map((piste) => ({ ...piste, parties: piste.parties.map((son) => (avecLui.has(son.id) ? { ...son, debut_s: instantDe(imageDe(son.debut_s, ips) - depart + arrivee, ips) } : son)) })) };
}

/** Les sons qui tiennent en entier entre ces deux images. */
function dedans(montage: Montage, de: number, a: number): Set<Id> {
	const ips = montage.format.images_par_s;
	const mesuree = dureeMesuree(montage);
	const finS = dureeDe(montage, mesuree);
	return new Set(montage.pistes.flatMap(({ parties }) => parties).filter((son) => imageDe(son.debut_s, ips) >= de && imageDe(finDe(son, mesuree(son.morceau), finS), ips) <= a).map(({ id }) => id));
}

function couper(montage: Montage, id: Id, aS: number, neuf: Id): Suite {
	const { plans, format: { images_par_s: ips } } = montage;
	const rang = plans.findIndex((plan) => plan.id === id);
	if (rang === -1) return 'introuvable';
	const plan = plans[rang];
	const passe = imageDe(aS, ips) - bords(plans, ips)[rang];
	const longueur = imageDe(plan.duree_s, ips);
	if (passe < plusCourt(ips) || longueur - passe < plusCourt(ips)) return 'trop_pres_du_bord';
	const passeS = instantDe(passe, ips);
	const gauche = { ...plan, duree_s: passeS, volume: recouper(plan.volume, 0, passeS), fondu_fin_s: 0 };
	const droite = { ...plan, id: neuf, debut_s: plan.debut_s + passeS, duree_s: instantDe(longueur - passe, ips), volume: recouper(plan.volume, passeS), fondu_debut_s: 0 };
	return { ...montage, plans: plans.toSpliced(rang, 1, gauche, droite) };
}

const ORDRE: Record<Rayon, number> = { voix: 0, musique: 1, bruitage: 2, image: 2 };

/** Une piste vide s'en va, un son de la bibliothèque aussi quand plus rien ne s'en sert. Un fichier que l'utilisateur a apporté reste. */
function ranger(montage: Montage): Montage {
	const gardes = servis(montage);
	const pistes = montage.pistes.filter(({ parties }) => parties.length > 0).map((piste) => ({ ...piste, parties: piste.parties.toSorted((a, b) => a.debut_s - b.debut_s) }));
	return { ...montage, pistes: pistes.sort((a, b) => ORDRE[a.sorte] - ORDRE[b.sorte]), medias: montage.medias.filter(({ id, origine }) => origine.type !== 'bibliotheque' || gardes.has(id)) };
}

function refusDe(montage: Montage): Empechement | null {
	const { plans, pistes } = montage;
	const sons = pistes.flatMap(({ parties }) => parties);
	const genre = (id: Id) => mediaDe(montage, id)?.genre;
	if (plans.length > PLANS_MAX) return 'trop_de_plans';
	if (pistes.length > PISTES_MAX || sons.length > SONS_MONTAGE_MAX) return 'trop_de_sons';
	if (pistes.some(({ sorte }) => sorte === 'image') || plans.some(({ media }) => genre(media) === 'son') || sons.some(({ morceau }) => genre(morceau) === 'image')) return 'mauvais_genre';
	if (pistes.some(({ sorte, parties }) => sorte !== 'musique' && parties.some(({ vitesse, baisse_db }) => vitesse !== 1 || (baisse_db ?? null) !== null))) return 'reserve_a_la_musique';
	return dureeDe(montage, dureeMesuree(montage)) > MONTAGE_MAX_S ? 'trop_long' : null;
}

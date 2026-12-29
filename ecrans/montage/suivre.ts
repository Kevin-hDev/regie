// Ce qui suit son image quand un plan bouge. Le même calcul que `crates/commandes/src/montages/temps.rs`.
import type { ChangementMontage } from '../plateforme/contrat/ChangementMontage.ts';
import type { Id } from '../plateforme/contrat/Id.ts';
import type { Montage } from '../plateforme/contrat/Montage.ts';
import type { Rayon } from '../plateforme/contrat/Rayon.ts';
import { finDe } from '../son/mixage.ts';
import { PARTIE_MIN_S } from '../plateforme/contrat/bornes.ts';
import { bords, dureeDe, dureeMesuree, finDesPlans, imageDe, instantDe, musiqueSeule, plusCourt } from './temps.ts';

/** `vers` reçoit et rend une image. `sorte` : celle de la piste, null par-dessus les plans. */
export function replacer(montage: Montage, vers: (debut: number, id: Id, sorte: Rayon | null) => number): Montage {
	const ips = montage.format.images_par_s;
	const ici = <T extends { id: Id; debut_s: number }>(un: T, sorte: Rayon | null): T => ({ ...un, debut_s: instantDe(vers(imageDe(un.debut_s, ips), un.id, sorte), ips) });
	return { ...montage, pistes: montage.pistes.map((piste) => ({ ...piste, parties: piste.parties.map((son) => ici(son, piste.sorte)) })), dessus: montage.dessus.map((un) => ici(un, null)) };
}

/**
 * `images` ajoutées à l'image `ici`, ou retirées à partir d'elle quand elles sont négatives. Ceux de `partis` n'y passent pas.
 * `fin` : celle des plans, avant le changement. Ce qui commence après n'est sur aucun plan, et rien ne suit un changement fait au bout.
 */
export function decaler(montage: Montage, ici: number, images: number, fin: number, partis: ReadonlySet<Id> = new Set()): Montage {
	const suivre = (debut: number, id: Id, sorte: Rayon | null) => {
		if (partis.has(id) || debut >= fin || (images < 0 && ici - images >= fin)) return debut;
		// Une musique posée depuis le début accompagne tout le film : un plan glissé devant ne la fait pas attendre.
		if (images > 0) return debut < ici || (ici === 0 && debut === 0 && sorte === 'musique') ? debut : debut + images;
		return debut >= ici - images ? debut + images : Math.min(debut, ici);
	};
	return images === 0 ? montage : replacer(montage, suivre);
}

/**
 * La voix off mène : tant qu'elle parle, changer les images ne déplace rien d'autre, sinon une image glissée devant la ferait attendre.
 * Elle couvre au moins la moitié des plans, et part du début ou passe par-dessus une coupe. Une phrase courte, ou le son détaché
 * d'un plan, suit son image.
 */
export function voixMenante(montage: Montage, changement: ChangementMontage): boolean {
	if (changement.quoi !== 'poser_plan' && changement.quoi !== 'retirer_plan') return false;
	const { plans, format: { images_par_s: ips } } = montage;
	const [places, assez, mesuree] = [bords(plans, ips), plusCourt(ips), dureeMesuree(montage)];
	const id = changement.quoi === 'poser_plan' ? changement.plan.id : changement.id;
	const ici = plans.findIndex((plan) => plan.id === id);
	const vers = changement.quoi === 'poser_plan' ? changement.rang : null;
	const endroit = places[Math.min(ici === -1 ? plans.length : ici, vers ?? plans.length)];
	const voix = montage.pistes.filter(({ sorte }) => sorte === 'voix').flatMap(({ parties }) => parties)
		.filter(({ morceau }) => !plans.some(({ media }) => media === morceau))
		.map((son) => [imageDe(son.debut_s, ips), imageDe(finDe(son, mesuree(son.morceau), Infinity), ips)]);
	return voix.reduce((somme, [debut, fin]) => somme + fin - debut, 0) * 2 >= places.at(-1)!
		&& voix.some(([, fin]) => fin - endroit >= assez)
		&& voix.some(([debut, fin]) => debut === 0 || places.slice(1).some((coupe) => coupe - debut >= assez && fin - coupe >= assez));
}

/** Ce qui tient en entier entre ces deux images. Un son posé pile à la fin des plans n'est pas dans le dernier, même si rien n'en dépasse. */
export function dedans(montage: Montage, de: number, a: number): Set<Id> {
	const ips = montage.format.images_par_s;
	const mesuree = dureeMesuree(montage);
	const finS = finDesPlans(montage);
	const fins = [
		...montage.pistes.flatMap(({ parties }) => parties).map((son) => ({ ...son, fin_s: finDe(son, mesuree(son.morceau), finS) })),
		...montage.dessus.map((un) => ({ ...un, fin_s: un.debut_s + un.duree_s })),
	];
	return new Set(fins.filter(({ debut_s, fin_s }) => imageDe(debut_s, ips) >= de && imageDe(debut_s, ips) < a && imageDe(fin_s, ips) <= a).map(({ id }) => id));
}

/**
 * Une musique posée seule faisait durer le montage. Quand ce qui arrive finit avant elle, elle repart du début : là où elle est, elle
 * ne s'entendrait plus et ne se verrait plus.
 */
export function faireEntendre(montage: Montage): Montage {
	const debuts = montage.pistes.filter(({ sorte }) => sorte === 'musique').flatMap(({ parties }) => parties.map(({ debut_s }) => debut_s));
	const premierS = Math.min(...debuts);
	if (debuts.length === 0 || musiqueSeule(montage) || premierS + PARTIE_MIN_S <= dureeDe(montage, dureeMesuree(montage))) return montage;
	const premier = imageDe(premierS, montage.format.images_par_s);
	return replacer(montage, (debut, _, sorte) => (sorte === 'musique' ? debut - premier : debut));
}

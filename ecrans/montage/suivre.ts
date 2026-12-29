// Ce qui suit son image quand un plan bouge. Le même calcul que `crates/commandes/src/montages/temps.rs`.
import type { Id } from '../plateforme/contrat/Id.ts';
import type { Montage } from '../plateforme/contrat/Montage.ts';
import type { Rayon } from '../plateforme/contrat/Rayon.ts';
import { finDe } from '../son/mixage.ts';
import { bords, dureeMesuree, finDesPlans, imageDe, instantDe, plusCourt } from './temps.ts';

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
 * Une voix qui passe par-dessus une coupe, ou qui continue après le dernier plan, n'est posée sur aucun : c'est elle qui mène, et
 * changer les images ne déplace rien d'autre. Sans cela, une image glissée devant ferait attendre toute la voix off.
 */
export function voixMenante(montage: Montage): boolean {
	const ips = montage.format.images_par_s;
	const mesuree = dureeMesuree(montage);
	const coupes = bords(montage.plans, ips).slice(1);
	const voix = montage.pistes.filter(({ sorte }) => sorte === 'voix').flatMap(({ parties }) => parties);
	return voix.some((son) => {
		const [debut, fin] = [imageDe(son.debut_s, ips), imageDe(finDe(son, mesuree(son.morceau), Infinity), ips)];
		return coupes.some((coupe) => coupe - debut >= plusCourt(ips) && fin - coupe >= plusCourt(ips));
	});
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

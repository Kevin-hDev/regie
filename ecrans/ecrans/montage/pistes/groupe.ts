// Ce qu'on a choisi à plusieurs, trié par sorte, et les pistes où se posent ses sons. Un sous-titre suit la voix : un groupe peut
// le retirer, il ne le déplace pas et ne le copie pas.
import { finDe } from '../../../son/mixage.ts';
import { PISTES_MAX } from '../../../plateforme/contrat/bornes.ts';
import type { ChangementMontage } from '../../../plateforme/contrat/ChangementMontage.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import type { Montage } from '../../../plateforme/contrat/Montage.ts';
import type { Partie } from '../../../plateforme/contrat/Partie.ts';
import type { PisteMontage } from '../../../plateforme/contrat/PisteMontage.ts';
import { dureeMesuree, imageDe, instantDe } from '../../../montage/temps.ts';
import { nouvelId } from '../../video/pistes/montage.ts';
import { planDeTransition } from '../transitions/transitions.ts';
import { cibles } from './gestes.ts';

/** Une transition se choisit toujours seule : elle n'a pas de place à elle, et part avec son plan. */
export function basculer(choisis: readonly Id[], id: Id): readonly Id[] {
	if (choisis.includes(id)) return choisis.filter((un) => un !== id);
	return planDeTransition(id) === null ? [...choisis.filter((un) => planDeTransition(un) === null), id] : [id];
}

export function groupeDe(montage: Montage, choisis: ReadonlySet<Id>) {
	const siens = cibles(montage).filter(({ id }) => choisis.has(id));
	const [sons, dessus] = [siens.filter((un) => un.genre === 'son'), siens.filter((un) => 'dessus' in un)];
	return {
		plans: siens.filter((un) => un.genre === 'plan'), sons, dessus,
		// Un fichier lu deux fois montre deux fois la même phrase.
		phrases: [...new Map(siens.filter((un) => un.genre === 'sous-titre').map((un) => [un.id, un])).values()],
		/** Ce qui a une place à soi. */ libres: [...sons, ...dessus],
	};
}

/** Déplacé d'un nombre d'images : les écarts d'un groupe ne dérivent pas. */
export const decale = <T extends { debut_s: number }>(un: T, images: number, ips: number): T => ({ ...un, debut_s: instantDe(imageDe(un.debut_s, ips) + images, ips) });

type Etendue = { debut: number; fin: number };
/** Un son joué jusqu'au bout de son fichier ne s'arrête pas pile sur une image : il mord un peu sur le suivant. */
export const seCroisent = (ips: number) => (a: Etendue, b: Etendue): boolean => Math.min(a.fin, b.fin) - Math.max(a.debut, b.debut) > 0.5 / ips;
const contient = (a: Etendue, b: Etendue) => a.debut <= b.debut && a.fin >= b.fin;
/** L'un cacherait l'autre. Deux sons tirés l'un sur l'autre font un fondu enchaîné. */
export const seCachent = (a: Etendue, b: Etendue): boolean => contient(a, b) || contient(b, a);

/** Le nom des pistes neuves d'un geste, d'après celle d'où viennent les sons : le même du début à la fin. */
export function nommerPistes(): (source: Id) => Id {
	const noms = new Map<Id, Id>();
	return (source) => { const nom = noms.get(source) ?? nouvelId(); noms.set(source, nom); return nom; };
}

export type SonDeGroupe = { son: Partie; /** Celle d'où il vient ; elle a pu disparaître depuis. */ piste: Pick<PisteMontage, 'id' | 'sorte' | 'coupee'> };

/** Ceux d'une même piste restent ensemble : sur la leur s'ils y tiennent, sinon sur une autre de même sorte, sinon sur une nouvelle. */
export function poserSons(montage: Montage, sons: SonDeGroupe[], gene: (a: Etendue, b: Etendue) => boolean, idPiste: (source: Id) => Id): ChangementMontage[] | 'trop_de_sons' {
	const mesuree = dureeMesuree(montage);
	const etendue = (son: Partie): Etendue => ({ debut: son.debut_s, fin: finDe(son, mesuree(son.morceau), Infinity) });
	const partis = new Set(sons.map(({ son }) => son.id));
	const pistes = montage.pistes.map(({ id, sorte, coupee, parties }) => ({ id, sorte, coupee, prises: parties.filter((son) => !partis.has(son.id)).map(etendue) }));
	const changements: ChangementMontage[] = [];
	for (const source of new Map(sons.map(({ piste }) => [piste.id, piste])).values()) {
		const bloc = sons.filter(({ piste }) => piste.id === source.id).map(({ son }) => son);
		const etendues = bloc.map(etendue);
		const tient = ({ sorte, coupee, prises }: (typeof pistes)[number]) => sorte === source.sorte && coupee === source.coupee && !etendues.some((a) => prises.some((b) => gene(a, b)));
		let cible = pistes.find((piste) => piste.id === source.id && tient(piste)) ?? pistes.find(tient);
		if (cible === undefined) {
			if (pistes.length >= PISTES_MAX) return 'trop_de_sons';
			cible = { id: idPiste(source.id), sorte: source.sorte, coupee: source.coupee, prises: [] };
			pistes.push(cible);
			changements.push({ quoi: 'poser_piste', id: cible.id, sorte: cible.sorte, coupee: cible.coupee });
		}
		const { id: piste } = cible;
		cible.prises.push(...etendues);
		changements.push(...bloc.map((son) => ({ quoi: 'poser_son', piste, son }) as const));
	}
	return changements;
}

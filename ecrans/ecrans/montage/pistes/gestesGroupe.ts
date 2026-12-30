// Les outils quand plusieurs éléments sont choisis : supprimer, copier, coller, dupliquer. Chaque geste est une seule liste de
// changements : un envoi, une annulation. À un seul élément, `gestes.ts` suffit.
import type { ChangementMontage } from '../../../plateforme/contrat/ChangementMontage.ts';
import type { Dessus } from '../../../plateforme/contrat/Dessus.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import type { MediaMontage } from '../../../plateforme/contrat/MediaMontage.ts';
import type { Montage } from '../../../plateforme/contrat/Montage.ts';
import type { Plan } from '../../../plateforme/contrat/Plan.ts';
import { appliquer } from '../../../montage/appliquer.ts';
import { bords, coupeProche, departDuSon, imageDe, mediaDe, planA } from '../../../montage/temps.ts';
import { nouvelId } from '../../video/pistes/montage.ts';
import { poserTransition } from '../transitions/transitions.ts';
import type { Raison, Voulu } from './gestes.ts';
import { retirerDessus } from './gestesDessus.ts';
import { decale, groupeDe, poserSons, seCroisent, type SonDeGroupe } from './groupe.ts';

/** `medias` : des sons de la bibliothèque que le montage n'a plus. Le moteur les y remet de lui-même, la page doit le savoir. */
export type VouluGroupe = Omit<Voulu, 'choisi'> & { choisi: Voulu['choisi'] | readonly Id[]; medias?: MediaMontage[] };
export type RaisonGroupe = Raison | 'apres_la_fin' | 'rien_copie' | 'autre_montage';

export function supprimerGroupe(montage: Montage, choisis: ReadonlySet<Id>): VouluGroupe | RaisonGroupe {
	const { plans, sons, dessus, phrases } = groupeDe(montage, choisis);
	const changements: ChangementMontage[] = [
		...[...phrases, ...dessus].flatMap((un) => retirerDessus(un).changements),
		...sons.map(({ id }) => ({ quoi: 'retirer_son', id }) as const),
		...plans.map(({ id }) => ({ quoi: 'retirer_plan', id }) as const),
	];
	return changements.length === 0 ? 'choisir_dabord' : { geste: 'retirer', changements, choisi: null };
}

/** `departS` : le début du premier plan, ou du premier élément sans plan. Tout le reste se pose par rapport à lui. */
export type Copie = { video: Id; departS: number; plans: Plan[]; sons: SonDeGroupe[]; dessus: { dessus: Dessus; rang: number }[]; medias: MediaMontage[] };

export function copier(montage: Montage, choisis: ReadonlySet<Id>): Copie | RaisonGroupe {
	const { plans, sons, dessus, libres, phrases } = groupeDe(montage, choisis);
	if (plans.length + libres.length === 0) return phrases.length > 0 ? 'suit_la_voix' : 'choisir_dabord';
	return {
		video: montage.video, departS: plans[0]?.debutS ?? Math.min(...libres.map(({ debutS }) => debutS)),
		// Une transition mène au plan d'après : elle ne se copie que s'il vient aussi.
		plans: plans.map(({ plan, rang }, ici) => (plans[ici + 1]?.rang === rang + 1 ? plan : { ...plan, transition: null })),
		sons: sons.map(({ son, piste }) => ({ son, piste: montage.pistes.find(({ id }) => id === piste)! })),
		dessus: dessus.map(({ dessus: un, rang }) => ({ dessus: un, rang })),
		medias: montage.medias.filter(({ id, origine }) => origine.type === 'bibliotheque' && sons.some(({ son }) => son.morceau === id)),
	};
}

type Endroit = { /** Où entrent les plans. */ rang: number; /** De combien bouge le reste, en images. */ images: number; /** Chaque copie juste devant son original, au lieu de tout devant. */ chacunDevant: boolean };

/** Les plans d'abord : ils poussent ce qui les suit. Le reste se pose ensuite, à sa place définitive. */
function poserCopie(montage: Montage, aimant: boolean, geste: Voulu['geste'], copie: Copie, { rang, images, chacunDevant }: Endroit, neuf: () => Id, avant: ChangementMontage[] = []): VouluGroupe | RaisonGroupe {
	const ips = montage.format.images_par_s;
	const medias = copie.medias.filter(({ id }) => mediaDe(montage, id) === undefined);
	const connu = { ...montage, medias: [...montage.medias, ...medias] };
	const plans = copie.plans.map((plan) => ({ ...plan, id: neuf() }));
	const dePlans: ChangementMontage[] = [...avant, ...plans.map((plan, ici) => ({ quoi: 'poser_plan', plan, rang: rang + ici }) as const)];
	const rendre = (changements: ChangementMontage[], choisi: Id[]): VouluGroupe => ({ geste, changements, choisi, medias });
	const pousse = appliquer(connu, aimant, dePlans);
	// Refusé : `faire` le redira, avec ses mots.
	if (typeof pousse === 'string') return rendre(dePlans, []);
	const dessus = copie.dessus.map(({ dessus: un, rang: la }) => ({ dessus: decale({ ...un, id: neuf() }, images, ips), rang: la }));
	const sons = copie.sons.map(({ son, piste }) => ({ son: decale({ ...son, id: neuf() }, images, ips), piste }));
	const deSons = poserSons({ ...pousse, medias: connu.medias }, sons, seCroisent(ips), neuf);
	if (typeof deSons === 'string') return deSons;
	// Le dernier d'abord : chaque copie décalerait le rang de celles d'après.
	const deDessus = (chacunDevant ? dessus.toReversed() : dessus).map((un) => ({ quoi: 'poser_dessus', dessus: un.dessus, rang: chacunDevant ? un.rang + 1 : null }) as const);
	const changements = [...dePlans, ...deDessus, ...deSons];
	const apres = appliquer(connu, aimant, changements);
	if (typeof apres !== 'string' && sons.some(({ son, piste }) => piste.sorte === 'musique' && departDuSon(apres, 'musique', son.debut_s) !== son.debut_s)) return 'apres_la_fin';
	return rendre(changements, [...plans, ...dessus.map((un) => un.dessus), ...sons.map(({ son }) => son)].map(({ id }) => id));
}

/** Les plans vont à la coupe la plus proche du trait, le reste garde ses écarts avec eux. Sans plan, le premier élément va au trait. */
export function coller(montage: Montage, aimant: boolean, copie: Copie, t: number, neuf: () => Id = nouvelId): VouluGroupe | RaisonGroupe {
	if (copie.video !== montage.video) return 'autre_montage';
	const ips = montage.format.images_par_s;
	const la = coupeProche(montage, t);
	const debuts = [...copie.sons.map(({ son }) => son), ...copie.dessus.map(({ dessus }) => dessus)].map(({ debut_s }) => imageDe(debut_s, ips));
	const images = imageDe(copie.plans.length > 0 ? la.place : t, ips) - imageDe(copie.departS, ips);
	return poserCopie(montage, aimant, 'ajouter', copie, { rang: la.rang, images: Math.max(images, -Math.min(...debuts)), chacunDevant: false }, neuf);
}

/** Les copies suivent le groupe, avec les mêmes écarts entre elles. */
export function dupliquerGroupe(montage: Montage, aimant: boolean, choisis: ReadonlySet<Id>, neuf: () => Id = nouvelId): VouluGroupe | RaisonGroupe {
	const copie = copier(montage, choisis);
	if (typeof copie === 'string') return copie;
	const { plans, libres } = groupeDe(montage, choisis);
	const ips = montage.format.images_par_s;
	const depart = imageDe(copie.departS, ips);
	const dernier = plans.at(-1);
	if (dernier === undefined) return poserCopie(montage, aimant, 'dupliquer', copie, { rang: 0, images: imageDe(Math.max(...libres.map(({ finS }) => finS)), ips) - depart, chacunDevant: true }, neuf);
	// Après le dernier plan où commence un élément du groupe : plus tôt, sa copie tomberait sur lui, repoussé par les plans copiés.
	const rang = Math.max(dernier.rang, ...libres.map(({ debutS }) => planA(montage, debutS)?.rang ?? montage.plans.length - 1)) + 1;
	const endroit = { rang, images: bords(montage.plans, ips)[rang] - depart, chacunDevant: true };
	const { transition } = dernier.plan;
	if (transition === null || rang > dernier.rang + 1) return poserCopie(montage, aimant, 'dupliquer', copie, endroit, neuf);
	// Elle va vers le plan suivant : c'est la dernière copie qui le touche désormais.
	return poserCopie(montage, aimant, 'dupliquer', { ...copie, plans: copie.plans.with(-1, { ...copie.plans.at(-1)!, transition }) }, endroit, neuf, [poserTransition(dernier.plan, null)]);
}

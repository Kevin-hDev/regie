// Les outils des pistes : chacun part du montage et du trait de lecture, et rend ce qu'il faut envoyer, ou dit pourquoi il ne peut rien.
import type { ChangementMontage } from '../../../plateforme/contrat/ChangementMontage.ts';
import type { GesteMontage } from '../../../plateforme/contrat/GesteMontage.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import type { Montage } from '../../../plateforme/contrat/Montage.ts';
import type { Partie } from '../../../plateforme/contrat/Partie.ts';
import type { Plan } from '../../../plateforme/contrat/Plan.ts';
import type { Rayon } from '../../../plateforme/contrat/Rayon.ts';
import { bords, dureeDe, dureeMesuree, imageDe, instantDe, planA, plusCourt } from '../../../montage/temps.ts';
import * as M from '../../video/pistes/montage.ts';
import { cibleTransition, planDeTransition, poserTransition, type CibleTransition } from '../transitions/transitions.ts';
import { dureeDuFichier, rogner } from './glisserPlan.ts';
import { surLesSons } from './sonsDe.ts';
import type { VouluGroupe } from './gestesGroupe.ts';
import { ciblesDessus, couperDessus, deplacerDessus, dupliquerDessus, enleverDessus, retirerDessus, type CibleDessus } from './gestesDessus.ts';

export type Raison = 'rien_dessous' | 'aucun_dessous' | 'choisir_dabord' | 'trop_pres_du_bord' | 'dans_un_fondu' | 'trop_de_sons' | 'suit_la_voix' | 'vitesse';
export type Voulu = { geste: GesteMontage; changements: ChangementMontage[]; choisi: Id | null; /** Où va le trait de lecture ; absent, il reste. */ instantS?: number };
export type Cible = { id: Id; debutS: number; finS: number } & ({ genre: 'plan'; plan: Plan; rang: number } | { genre: 'son'; son: Partie; sorte: Rayon; piste: Id }) | CibleDessus | CibleTransition;

const RAISONS = { hors_du_morceau: 'trop_pres_du_bord', dans_un_fondu: 'dans_un_fondu', trop_de_morceaux: 'trop_de_sons', trop_de_pistes: 'trop_de_sons' } as const satisfies Record<string, Raison>;
const deSons = (geste: GesteMontage, fait: ReturnType<typeof surLesSons>): Voulu | Raison => (typeof fait === 'string' ? RAISONS[fait] : { geste, ...fait });

/** Tous les plans, puis tous les sons, dans l'ordre où on les voit. */
export function cibles(montage: Montage): Cible[] {
	const ips = montage.format.images_par_s;
	const suite = bords(montage.plans, ips).map((image) => instantDe(image, ips));
	const cadre = { dureeDe: dureeMesuree(montage), dureeS: dureeDe(montage, dureeMesuree(montage)) };
	return [
		...montage.plans.map((plan, rang) => ({ genre: 'plan' as const, id: plan.id, plan, rang, debutS: suite[rang], finS: suite[rang + 1] })),
		...montage.pistes.flatMap(({ id: piste, sorte, parties }) => parties.map((son) => { const { debut, fin } = M.etendueDe(son, cadre); return { genre: 'son' as const, id: son.id, son, sorte, piste, debutS: debut, finS: fin }; })),
		...ciblesDessus(montage),
	];
}
export const cibleDe = (montage: Montage, id: Id | null): Cible | null => (id === null ? null : planDeTransition(id) !== null ? cibleTransition(montage, id) : cibles(montage).find((cible) => cible.id === id) ?? null);
const dessous = ({ debutS, finS }: Cible, t: number) => t >= debutS && t < finS;

/** Le choisi quand le trait est dessus, sinon le plan sous le trait. */
export function sousLeTrait(montage: Montage, choisi: Id | null, t: number): Cible | null {
	const vise = cibleDe(montage, choisi);
	return vise !== null && dessous(vise, t) ? vise : cibleDe(montage, planA(montage, t)?.plan.id ?? null);
}

const passees = (montage: Montage, cible: Cible, t: number) => { const ips = montage.format.images_par_s; const passe = imageDe(t, ips) - imageDe(cible.debutS, ips); return { passe, reste: imageDe(cible.finS, ips) - imageDe(t, ips), min: plusCourt(ips) }; };

function couper(montage: Montage, cible: Cible, t: number, neuf: Id): Voulu | Raison {
	if (cible.genre === 'transition') return 'rien_dessous';
	if (cible.genre === 'son') return deSons('couper', surLesSons(montage, cible.sorte, (pistes, cadre) => M.couper(pistes, cible.id, t, cadre, neuf)));
	if (cible.genre !== 'plan') return couperDessus(montage, cible, t, neuf);
	const { passe, reste, min } = passees(montage, cible, t);
	return passe < min || reste < min ? 'trop_pres_du_bord' : { geste: 'couper', changements: [{ quoi: 'couper_plan', id: cible.id, a_s: t, neuf }], choisi: neuf };
}
export function couperIci(montage: Montage, choisi: Id | null, t: number, neuf = M.nouvelId()): Voulu | Raison {
	const cible = sousLeTrait(montage, choisi, t);
	return cible === null ? 'rien_dessous' : couper(montage, cible, t, neuf);
}

/** Tout ce qui, dans `sous`, peut se couper là ; le reste ne bouge pas. */
function couperTous(montage: Montage, sous: Cible[], t: number, neuf: () => Id): { changements: ChangementMontage[]; droites: (Id | null)[] } | Raison {
	if (sous.length === 0) return 'rien_dessous';
	const coupes = sous.map((cible) => couper(montage, cible, t, neuf()));
	const faites = coupes.filter((coupe) => typeof coupe !== 'string');
	// Le dernier d'abord : chaque copie s'insère après son original, et décalerait le rang de ceux qui viennent après.
	return faites.length === 0 ? (coupes[0] as Raison) : { changements: [...faites].reverse().flatMap(({ changements }) => changements), droites: faites.map(({ choisi }) => choisi) };
}
export function couperPartout(montage: Montage, t: number, neuf: () => Id = M.nouvelId): Voulu | Raison {
	const fait = couperTous(montage, cibles(montage).filter((cible) => dessous(cible, t)), t, neuf);
	return typeof fait === 'string' ? fait : { geste: 'couper', changements: fait.changements, choisi: fait.droites[0] };
}
/** Ceux du groupe qui sont sous le trait, sinon le plan sous le trait. Les moitiés de droite sont choisies. */
export function couperGroupe(montage: Montage, choisis: ReadonlySet<Id>, t: number, neuf: () => Id = M.nouvelId): VouluGroupe | Raison {
	const sous = cibles(montage).filter((cible) => choisis.has(cible.id) && dessous(cible, t));
	if (sous.length === 0) return couperIci(montage, null, t, neuf());
	const fait = couperTous(montage, sous, t, neuf);
	return typeof fait === 'string' ? fait : { geste: 'couper', changements: fait.changements, choisi: fait.droites.filter((id) => id !== null) };
}

type Cote = 'avant' | 'apres';
/** Sur un plan, le trait suit l'image qu'il montrait. */
function raccourcir(montage: Montage, cible: Cible, t: number, cote: Cote): Voulu | Raison {
	if (cible.genre === 'transition') return 'rien_dessous';
	if (cible.genre !== 'plan' && cible.genre !== 'son') return enleverDessus(montage, cible, t, cote);
	const { passe, reste, min } = passees(montage, cible, t);
	if (cote === 'avant' ? passe === 0 || reste < min : passe < min) return 'trop_pres_du_bord';
	const bord = cote === 'avant' ? 'debut' : 'fin';
	if (cible.genre === 'son') return deSons('raccourcir', surLesSons(montage, cible.sorte, (pistes, cadre) => M.rogner(pistes, cible.id, bord, t, cadre)));
	const ips = montage.format.images_par_s;
	const plan = rogner(cible.plan, bord, instantDe(cote === 'avant' ? passe : -reste, ips), dureeDuFichier(montage, cible.plan.media), ips);
	return { geste: 'raccourcir', changements: [{ quoi: 'poser_plan', plan, rang: null }], choisi: cible.id, ...(cote === 'avant' && { instantS: cible.debutS }) };
}
/** Enlever ce qui est avant le trait, ou après. */
export function enlever(montage: Montage, choisi: Id | null, t: number, cote: Cote): Voulu | Raison {
	const cible = sousLeTrait(montage, choisi, t);
	if (cible === null) return 'rien_dessous';
	const voulu = raccourcir(montage, cible, t, cote);
	return typeof voulu === 'string' || cible.genre !== 'plan' ? voulu : { ...voulu, choisi };
}
/** Ceux du groupe qui sont sous le trait, et eux seuls. Le plan en dernier : avec l'aimant il déplace la suite, qui doit déjà être raccourcie. */
export function enleverGroupe(montage: Montage, choisis: ReadonlySet<Id>, t: number, cote: Cote): VouluGroupe | Raison {
	const sous = cibles(montage).filter((cible) => choisis.has(cible.id) && dessous(cible, t)).reverse();
	if (sous.length === 0) return 'aucun_dessous';
	const voulus = sous.map((cible) => raccourcir(montage, cible, t, cote));
	const faits = voulus.filter((voulu) => typeof voulu !== 'string');
	return faits.length === 0 ? (voulus.at(-1) as Raison) : { ...faits.at(-1)!, changements: faits.flatMap(({ changements }) => changements), choisi: [...choisis] };
}

export function dupliquer(montage: Montage, id: Id | null, t: number, neuf = M.nouvelId()): Voulu | Raison {
	const cible = cibleDe(montage, id);
	if (cible === null || cible.genre === 'transition') return 'choisir_dabord';
	if (cible.genre === 'son') return deSons('dupliquer', surLesSons(montage, cible.sorte, (pistes, cadre) => M.dupliquer(pistes, cible.id, t, cadre, neuf)));
	if (cible.genre !== 'plan') return dupliquerDessus(cible, neuf);
	// La transition va vers le plan suivant : c'est la copie qui le touche désormais.
	const sans = cible.plan.transition === null ? [] : [poserTransition(cible.plan, null)];
	return { geste: 'dupliquer', changements: [...sans, { quoi: 'poser_plan', plan: { ...cible.plan, id: neuf }, rang: cible.rang + 1 }], choisi: neuf };
}

export function supprimer(montage: Montage, id: Id | null): Voulu | Raison {
	const cible = cibleDe(montage, id);
	if (cible === null) return 'choisir_dabord';
	if (cible.genre === 'transition') return { geste: 'retirer', changements: [poserTransition(cible.plan, null)], choisi: cible.plan.id };
	if (cible.genre !== 'plan' && cible.genre !== 'son') return retirerDessus(cible);
	return { geste: 'retirer', changements: [cible.genre === 'plan' ? { quoi: 'retirer_plan', id: cible.id } : { quoi: 'retirer_son', id: cible.id }], choisi: null };
}

/** Celui qui prend le clavier quand `id` s'en va : le suivant de la même piste, sinon le précédent. `partis` : ceux qui s'en vont avec lui. */
export function voisin(montage: Montage, id: Id, partis: ReadonlySet<Id> = new Set()): Id | null {
	const coupe = planDeTransition(id);
	if (coupe !== null) return coupe;
	const suite = [montage.plans, ...montage.pistes.map(({ parties }) => parties), ciblesDessus(montage)].find((piste) => piste.some((un) => un.id === id)) ?? [];
	const rang = suite.findIndex((un) => un.id === id);
	const reste = (un: { id: Id }) => !partis.has(un.id);
	return (suite.slice(rang + 1).find(reste) ?? suite.slice(0, Math.max(0, rang)).findLast(reste) ?? montage.plans.find(reste))?.id ?? null;
}

/**
 * Au clavier : un plan avance ou recule d'un rang ; un son, de `dx` images, ou change de piste.
 * `montre` : le montage tel qu'on le voit, touche encore tenue ; ce qui est rendu part de `montage`, celui d'avant la touche.
 */
export function deplacer(montage: Montage, montre: Montage, id: Id | null, dx: number, dy: number): Voulu | Raison {
	const [cible, ici] = [cibleDe(montage, id), cibleDe(montre, id)];
	if (cible === null || ici === null) return 'choisir_dabord';
	if (cible.genre === 'transition') return { geste: 'deplacer', changements: [], choisi: id };
	if (cible.genre === 'plan') {
		const rang = Math.max(0, Math.min(montage.plans.length - 1, montre.plans.findIndex((plan) => plan.id === id) + Math.sign(dx)));
		return { geste: 'deplacer', changements: rang === cible.rang ? [] : [{ quoi: 'poser_plan', plan: cible.plan, rang }], choisi: id };
	}
	if (cible.genre !== 'son') return deplacerDessus(montage, cible, ici as CibleDessus, dx);
	const piste = M.trouver(montre.pistes.filter(({ sorte }) => sorte === cible.sorte), id)!.piste + dy;
	if (piste < 0) return { geste: 'deplacer', changements: [], choisi: id };
	return deSons('deplacer', surLesSons(montage, cible.sorte, (pistes, cadre) => M.deplacer(pistes, cible.id, ici.debutS + dx / montage.format.images_par_s, piste, cadre)));
}

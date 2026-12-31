// Déplacer un groupe, à la souris ou au clavier. Ses plans passent ensemble à l'endroit visé, dans leur ordre ; le reste bouge d'un
// même écart. Quand les plans changent de place, le reste bouge comme eux, pour rester en face de la même image.
import type { ChangementMontage } from '../../../plateforme/contrat/ChangementMontage.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import type { Montage } from '../../../plateforme/contrat/Montage.ts';
import type { Plan } from '../../../plateforme/contrat/Plan.ts';
import { appliquer } from '../../../montage/appliquer.ts';
import { bords, dureeMesuree, dureeDe, imageDe, limiteDe, plusCourt } from '../../../montage/temps.ts';
import { coller } from '../../video/pistes/tirer.ts';
import { cibles, type Raison, type Voulu } from './gestes.ts';
import { rangVise } from './glisserPlan.ts';
import { decale, groupeDe, poserSons, seCachent } from './groupe.ts';

/** Du plus court : bouger les plans choisis, ou ceux qu'ils croisent. Un montage en porte 500, et chaque passage repousse tout le reste. */
function passer(plans: Plan[], choisis: ReadonlySet<Id>, rang: number): ChangementMontage[] {
	const reste = plans.filter(({ id }) => !choisis.has(id));
	const voulus = reste.toSpliced(rang, 0, ...plans.filter(({ id }) => choisis.has(id)));
	const enBougeant = (siens: boolean): ChangementMontage[] => {
		let ici = plans.map(({ id }) => id);
		return voulus.flatMap((plan, place) => {
			if (choisis.has(plan.id) !== siens) return [];
			const sans = ici.filter((id) => id !== plan.id);
			const la = place === 0 ? 0 : sans.indexOf(voulus[place - 1].id) + 1;
			if (ici[la] === plan.id) return [];
			ici = sans.toSpliced(la, 0, plan.id);
			return [{ quoi: 'poser_plan', plan, rang: la } as const];
		});
	};
	const [les, autres] = [enBougeant(true), enBougeant(false)];
	return autres.length < les.length ? autres : les;
}

/** `rang` : parmi les plans qui ne sont pas du groupe ; null, aucun plan ne bouge. `images` : l'écart du reste, tant qu'aucun plan ne bouge. */
function deplacer(montage: Montage, aimant: boolean, choisis: ReadonlySet<Id>, rang: number | null, images: number, idPiste: (source: Id) => Id): ChangementMontage[] | Raison {
	const ips = montage.format.images_par_s;
	const { sons, dessus, libres } = groupeDe(montage, choisis);
	const dePlans = rang === null ? [] : passer(montage.plans, choisis, rang);
	if (libres.length === 0) return dePlans;
	const pousse = appliquer(montage, aimant, dePlans);
	if (typeof pousse === 'string') return dePlans;
	const premier = ({ plans }: Montage) => bords(plans, ips)[plans.findIndex(({ id }) => choisis.has(id))];
	const voulu = dePlans.length === 0 ? images : premier(pousse) - premier(montage);
	const finMusique = imageDe(limiteDe(pousse, 'musique'), ips) - plusCourt(ips);
	const auPlus = Math.min(...sons.filter(({ sorte }) => sorte === 'musique').map(({ debutS }) => Math.max(0, finMusique - imageDe(debutS, ips))));
	const ecart = Math.max(-Math.min(...libres.map(({ debutS }) => imageDe(debutS, ips))), Math.min(voulu, auPlus));
	if (dePlans.length === 0 && ecart === 0) return [];
	const deSons = poserSons(pousse, sons.map(({ son, piste }) => ({ son: decale(son, ecart, ips), piste: montage.pistes.find(({ id }) => id === piste)! })), seCachent, idPiste);
	if (typeof deSons === 'string') return deSons;
	return [...dePlans, ...dessus.map((un) => ({ quoi: 'poser_dessus', dessus: decale(un.dessus, ecart, ips), rang: null }) as const), ...deSons];
}

export type TirageGroupe = { /** L'élément qu'on tient. */ id: Id; ecartS: number; lectureS: number; /** À cette distance, il se colle. */ seuilS: number; /** Le même nom de piste neuve pendant tout le geste. */ idPiste: (source: Id) => Id };

/** Tenu par un plan, rien ne bouge tant que les plans ne passent pas ailleurs. Tenu par autre chose, le reste suit la main. */
export function tirerGroupe(montage: Montage, aimant: boolean, choisis: ReadonlySet<Id>, { id, ecartS, lectureS, seuilS, idPiste }: TirageGroupe): ChangementMontage[] | Raison {
	const ips = montage.format.images_par_s;
	const toutes = cibles(montage);
	const tenu = toutes.find((cible) => cible.id === id);
	if (tenu === undefined) return [];
	const { plans } = groupeDe(montage, choisis);
	const repere = plans.find((plan) => plan.id === id) ?? plans[0];
	if (repere !== undefined) {
		const reste = montage.plans.filter((plan) => !choisis.has(plan.id)).map(({ duree_s }) => duree_s);
		const devant = plans.filter(({ rang }) => rang < repere.rang).reduce((somme, { plan }) => somme + plan.duree_s, 0);
		const vise = (ecart: number) => rangVise(reste, -1, repere.debutS - devant + ecart);
		// Comparé à là où il est : des plans choisis de loin en loin ne se rassemblent pas au premier frémissement.
		if (vise(ecartS) !== vise(0)) return deplacer(montage, aimant, choisis, vise(ecartS), 0, idPiste);
	}
	if (tenu.genre === 'plan') return [];
	const aimants = [0, lectureS, dureeDe(montage, dureeMesuree(montage)), ...toutes.filter((cible) => !choisis.has(cible.id)).flatMap(({ debutS, finS }) => [debutS, finS])];
	const vise = tenu.debutS + ecartS;
	const place = coller(vise, aimants, seuilS);
	const colle = place === vise ? coller(tenu.finS + ecartS, aimants, seuilS) - tenu.finS : place - tenu.debutS;
	return deplacer(montage, aimant, choisis, null, imageDe(colle, ips), idPiste);
}

/** Au clavier : les plans avancent d'un rang, ensemble ; sans plan, tout avance de `dx` images. `montre` : ce qu'on voit, touche encore tenue. */
export function pasDuGroupe(montage: Montage, montre: Montage, aimant: boolean, choisis: ReadonlySet<Id>, dx: number, idPiste: (source: Id) => Id): Voulu | Raison {
	const ips = montage.format.images_par_s;
	const [avant, ici] = [groupeDe(montage, choisis), groupeDe(montre, choisis)];
	if (avant.plans.length + avant.libres.length === 0) return avant.phrases.length > 0 ? 'suit_la_voix' : 'choisir_dabord';
	const premier = ({ plans }: Montage) => plans.findIndex(({ id }) => choisis.has(id));
	const rang = Math.max(0, Math.min(montage.plans.length - avant.plans.length, premier(montre) + Math.sign(dx)));
	// Le même des deux côtés : passé sur une piste neuve, un son change de rang.
	const depart = avant.libres[0];
	const deja = depart === undefined ? 0 : imageDe(ici.libres.find(({ id }) => id === depart.id)?.debutS ?? depart.debutS, ips) - imageDe(depart.debutS, ips);
	const changements = avant.plans.length === 0 ? deplacer(montage, aimant, choisis, null, deja + dx, idPiste) : rang === premier(montage) ? [] : deplacer(montage, aimant, choisis, rang, 0, idPiste);
	return typeof changements === 'string' ? changements : { geste: 'deplacer', changements, choisi: null };
}

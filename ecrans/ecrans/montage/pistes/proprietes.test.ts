// Ce qu'aucun geste ne doit faire à ce que l'utilisateur n'a pas touché, essayé sur des montages tirés au hasard.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { PARTIE_MIN_S, PISTES_MAX } from '../../../plateforme/contrat/bornes.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import type { Montage } from '../../../plateforme/contrat/Montage.ts';
import { appliquer } from '../../../montage/appliquer.ts';
import { voixMenante } from '../../../montage/suivre.ts';
import { dureeDe, dureeMesuree, finDesPlans, finDuPlan, imageDe, mediaDe, musiqueSeule, places, planA, plusCourt } from '../../../montage/temps.ts';
import { etendue, gesteTire, hasard, montageTire, type GesteTire } from './montageTire.ts';

const GRAINE = 20261229;
const MONTAGES = 2500;
const GESTES = 5;

const duree = (montage: Montage) => dureeDe(montage, dureeMesuree(montage));
const sonsDe = (montage: Montage) => montage.pistes.flatMap((piste) => piste.parties.map((son) => ({ son, piste })));
const sansPlace = <T extends { debut_s: number }>({ debut_s, ...reste }: T) => reste;

/** Ce qui sépare deux sons d'une même piste, en secondes : négatif, ils se jouent en même temps. */
function ecarts(montage: Montage): Map<string, number> {
	return new Map(montage.pistes.flatMap(({ parties }) => parties.flatMap((a, rang) => parties.slice(rang + 1).map((b) => {
		const [la, ici] = [etendue(montage, a), etendue(montage, b)];
		return [[a.id, b.id].sort().join(' '), Math.max(la.debut, ici.debut) - Math.min(la.fin, ici.fin)] as const;
	}))));
}

const placeDe = ({ plans, format }: Montage, id: Id) => places(plans, format.images_par_s)[plans.findIndex((plan) => plan.id === id)];
/** Ce qu'on voit à cet instant : le plan, et où il en est dans son fichier. */
function vuA(montage: Montage, t: number) {
	const la = planA(montage, t);
	return la === null ? null : { plan: la.plan, t: la.plan.debut_s + (t - la.place) * la.plan.vitesse };
}

function defauts(avant: Montage, apres: Montage, { nom, changements, touches, ajout }: GesteTire, aimant: boolean): string[] {
	const [ips, vus] = [apres.format.images_par_s, [] as string[]];
	const faux = (quoi: string) => { vus.push(`${nom} | ${quoi}`); };
	const connus = new Set([...avant.plans, ...avant.dessus, ...sonsDe(avant).map(({ son }) => son)].map(({ id }) => id));
	const surImage = (s: number) => Math.abs(s * ips - Math.round(s * ips)) < 1e-6;
	const cadence = avant.format.images_par_s !== ips;
	if (ajout && !musiqueSeule(avant) && duree(apres) < duree(avant) - 1e-9) faux('un ajout raccourcit le montage');
	if (!Number.isFinite(duree(apres)) || duree(apres) < 0) faux('durée impossible');

	for (const plan of apres.plans) {
		const media = mediaDe(apres, plan.media)!;
		if (!surImage(plan.duree_s) || imageDe(plan.duree_s, ips) < plusCourt(ips) || plan.debut_s < 0) faux('plan hors bornes');
		if (media.genre !== 'image' && finDuPlan(plan) > media.mesures.duree_s + (1 / ips + 1e-6) * plan.vitesse) faux('un plan dépasse son fichier');
	}
	for (const { debut_s, duree_s } of [...sonsDe(apres).map(({ son }) => son), ...apres.dessus]) if (debut_s < 0 || !surImage(debut_s) || (duree_s !== null && (!surImage(duree_s) || duree_s <= 0))) faux('son ou texte hors bornes');

	const [plansApres, sonsApres, dessusApres] = [new Map(apres.plans.map((un) => [un.id, un])), new Map(sonsDe(apres).map((un) => [un.son.id, un])), new Map(apres.dessus.map((un) => [un.id, un]))];
	const dernier = apres.plans.at(-1)?.id;
	for (const plan of avant.plans.filter(({ id }) => !touches.has(id))) {
		const la = plansApres.get(plan.id);
		if (la === undefined) faux('un plan a disparu');
		else if (!cadence) { try { assert.deepEqual({ ...la, transition: null }, { ...plan, transition: null }); if (la.id !== dernier) assert.deepEqual(la.transition, plan.transition); } catch { faux('un plan a changé'); } }
	}
	const suit = aimant && !changements.some((un) => voixMenante(avant, un));
	const surLesPlans = nom.includes('plan') || nom.includes('image') || nom.startsWith('enlever');
	const finAvant = finDesPlans(avant);
	const verifier = (quoi: string, debut: number, fin: number, la: number | undefined, sorte: string) => {
		if (la === undefined) return faux(`${quoi} a disparu`);
		// Seule, puis plus rien d'elle à entendre : elle repart du début.
		if (sorte === 'musique' && musiqueSeule(avant) && debut + PARTIE_MIN_S > duree(apres)) return;
		if (cadence) { if (Math.abs(la - debut) > 0.5 / ips + 1e-9) faux(`${quoi} s'est déplacé`); return; }
		if (!suit || !surLesPlans || debut >= finAvant) { if (Math.abs(la - debut) > 1e-9) faux(`${quoi} a bougé`); return; }
		// En face de la même image du même plan, tant qu'elle est encore à l'écran.
		const voyait = vuA(avant, debut)!;
		const plan = plansApres.get(voyait.plan.id);
		if (plan === undefined || (sorte === 'musique' && debut === 0)) return;
		// Deux règles décidées : ce qui dépasse d'un plan ne part pas avec lui, et une vitesse ne déplace que ce qui suit le plan.
		if (touches.has(plan.id) && (nom === 'vitesse du plan' || (nom.includes('corps') && fin > placeDe(avant, plan.id) + voyait.plan.duree_s + 1e-9))) return;
		const marge = (1.01 / ips) * Math.max(plan.vitesse, voyait.plan.vitesse);
		if (voyait.t < plan.debut_s - 1e-6 || voyait.t >= finDuPlan(plan) - marge) return;
		const voit = vuA(apres, la);
		if (voit === null || voit.plan.id !== plan.id || Math.abs(voit.t - voyait.t) > marge) faux(`${quoi} n'est plus en face de la même image`);
	};
	for (const { son, piste } of sonsDe(avant).filter(({ son: { id } }) => !touches.has(id))) {
		const la = sonsApres.get(son.id);
		verifier(`un son (${piste.sorte})`, son.debut_s, Math.min(etendue(avant, son).fin, finAvant), la?.son.debut_s, piste.sorte);
		if (la === undefined || cadence) continue;
		try { assert.deepEqual(sansPlace(la.son), sansPlace(son)); } catch { faux('un son a changé'); }
		if (la.piste.coupee !== piste.coupee) faux('un son est rendu muet');
	}
	for (const un of avant.dessus.filter(({ id }) => !touches.has(id))) {
		const la = dessusApres.get(un.id);
		verifier('un texte', un.debut_s, un.debut_s + un.duree_s, la?.debut_s, 'texte');
		if (la !== undefined && !cadence) { try { assert.deepEqual(sansPlace(la), sansPlace(un)); } catch { faux('un texte a changé'); } }
	}
	if (ajout) for (const { son } of sonsDe(apres).filter(({ son: { id } }) => touches.has(id))) if (son.debut_s >= duree(apres)) faux('le son ajouté ne s’entend pas');
	// Tirer un bout laisse l'autre où il était.
	const [parLeDebut, parLaFin] = [/, debut$|enlever avant/.test(nom), /, fin$|enlever apres/.test(nom)];
	const bouts = (montage: Montage) => new Map([
		...montage.plans.map((un) => [un.id, [un.debut_s, un.media === 'photo' ? 0 : finDuPlan(un), (1.01 / ips) * un.vitesse]] as const),
		...sonsDe(montage).map(({ son }) => [son.id, [son.debut_s, etendue(montage, son).fin, 0.51 / ips]] as const),
		...montage.dessus.map((un) => [un.id, [un.debut_s, un.debut_s + un.duree_s, 1e-6]] as const),
	]);
	if (parLeDebut || parLaFin) for (const [id, [debut, fin, marge]] of bouts(apres)) {
		const etait = bouts(avant).get(id)!;
		if (touches.has(id) && Math.abs(parLeDebut ? fin - etait[1] : debut - etait[0]) > marge) faux("l'autre bout a bougé");
	}
	// Une autre cadence arrondit chaque bout de son côté : une image de jeu. À court de pistes, deux sons poussés ensemble y restent.
	const [etaient, trace] = [ecarts(avant), (cadence ? 1.01 : 0.6) / Math.min(ips, avant.format.images_par_s)];
	if (apres.pistes.length < PISTES_MAX) for (const [paire, ecart] of ecarts(apres)) {
		const [ids, etait] = [paire.split(' '), etaient.get(paire) ?? Infinity];
		// À l'autre cadence, un son de 0,1 s ne peut pas raccourcir d'une image de plus.
		if (cadence && ids.some((id) => imageDe(sonsApres.get(id)!.son.duree_s ?? Infinity, ips) <= plusCourt(ips))) continue;
		if (ecart < -trace && etait >= -trace && (ajout || !ids.some((id) => touches.has(id) || !connus.has(id)))) faux('deux sons se retrouvent l’un sur l’autre');
		if (cadence && Math.abs(etait) < 1e-6 && Math.abs(ecart) > trace) faux('deux moitiés se décollent');
	}
	return vus;
}

test(`${MONTAGES} montages tirés au hasard : un geste ne touche que ce qu'il désigne`, () => {
	const trouves = new Map<string, { fois: number; exemple: string }>();
	let faits = 0;
	const noter = (quoi: string, exemple: string) => { const deja = trouves.get(quoi); trouves.set(quoi, { fois: (deja?.fois ?? 0) + 1, exemple: deja?.exemple ?? exemple }); };
	for (let numero = 0; numero < MONTAGES; numero += 1) {
		const h = hasard(GRAINE + numero);
		let montage = montageTire(h);
		for (let rang = 0; rang < GESTES; rang += 1) {
			const geste = gesteTire(h, montage);
			if (geste === null) continue;
			const aimant = h.chance(0.75);
			const copie = structuredClone(montage);
			const apres = appliquer(montage, aimant, geste.changements);
			assert.deepEqual(montage, copie, `${numero}/${rang} ${geste.nom} : « Annuler » ne rendrait pas le montage d'avant`);
			faits += 1;
			if (typeof apres === 'string') { if (!apres.startsWith('trop_de')) noter(`${geste.nom} | refusé : ${apres}`, `${numero}/${rang}`); continue; }
			for (const quoi of defauts(montage, apres, geste, aimant)) noter(quoi, `${numero}/${rang}`);
			montage = apres;
		}
	}
	assert.ok(faits > MONTAGES * 4, `${faits} gestes seulement`);
	assert.deepEqual([...trouves].map(([quoi, { fois, exemple }]) => `${quoi} (${fois} fois, d'abord ${exemple})`).sort(), []);
});

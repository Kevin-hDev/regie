// Ce qu'aucun geste de groupe ne doit faire, essayé sur des montages et des choix tirés au hasard.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import type { Montage } from '../../../plateforme/contrat/Montage.ts';
import type { PisteMontage } from '../../../plateforme/contrat/PisteMontage.ts';
import { appliquer } from '../../../montage/appliquer.ts';
import { dureeDe, dureeMesuree, imageDe } from '../../../montage/temps.ts';
import { cibles } from './gestes.ts';
import { coller, copier, dupliquerGroupe, supprimerGroupe, type VouluGroupe } from './gestesGroupe.ts';
import { pasDuGroupe, tirerGroupe } from './glisserGroupe.ts';
import { groupeDe } from './groupe.ts';
import { etendue, hasard, montageTire } from './montageTire.ts';

const MONTAGES = 3000;
const connus = (montage: Montage) => new Set([...montage.plans, ...montage.pistes.flatMap(({ parties }) => parties), ...montage.dessus].map(({ id }) => id));
/** Les places de ce qui en a une à soi, en images. */
const places = (montage: Montage) => new Map([...montage.pistes.flatMap(({ parties }) => parties), ...montage.dessus].map(({ id, debut_s }) => [id, imageDe(debut_s, montage.format.images_par_s)]));
const pisteDe = (montage: Montage, id: Id) => montage.pistes.find(({ parties }) => parties.some((son) => son.id === id));

test(`${MONTAGES} montages tirés au hasard : un groupe garde ses écarts, et rien d'autre ne se perd`, () => {
	const faits = { supprimer: 0, dupliquer: 0, coller: 0, tirer: 0, clavier: 0, passes: 0 };
	for (let numero = 0; numero < MONTAGES; numero += 1) {
		const h = hasard(20261230 + numero);
		const montage = montageTire(h);
		const aimant = h.chance(0.75);
		const choisis = new Set(cibles(montage).filter(() => h.chance(0.5)).map(({ id }) => id));
		const { plans, libres } = groupeDe(montage, choisis);
		if (plans.length + libres.length === 0) continue;
		const ou = `montage ${numero}`;
		const neufs: Id[] = [];
		const neuf = () => { const id = h.id('neuf-'); neufs.push(id); return id; };
		const jouer = (voulu: VouluGroupe): Montage | null => {
			const apres = appliquer(montage, aimant, voulu.changements);
			if (typeof apres !== 'string') return apres;
			assert.match(apres, /^trop_/, `${ou} : ${apres}`);
			return null;
		};
		/** Le même écart pour tous ceux de `paires`, et aucun avant 0. */
		const memeEcart = (apres: Montage, paires: [Id, Id][], quoi: string) => {
			const [avant, ici] = [places(montage), places(apres)];
			const ecarts = new Set(paires.map(([de, a]) => ici.get(a)! - avant.get(de)!));
			assert.ok(ecarts.size <= 1, `${ou}, ${quoi} : des écarts différents, ${[...ecarts]}`);
			for (const [, a] of paires) assert.ok(ici.get(a)! >= 0, `${ou}, ${quoi} : avant 0`);
		};
		const resteEntier = (apres: Montage, quoi: string) => { for (const id of connus(montage)) if (!choisis.has(id)) assert.ok(connus(apres).has(id), `${ou}, ${quoi} : ${id} a disparu`); };

		const retire = supprimerGroupe(montage, choisis);
		assert.ok(typeof retire !== 'string');
		const sans = jouer(retire)!;
		for (const id of choisis) assert.ok(!connus(sans).has(id));
		resteEntier(sans, 'supprimer');
		faits.supprimer += 1;

		const copie = copier(montage, choisis);
		assert.ok(typeof copie !== 'string');
		const t = h.entre(0, dureeDe(montage, dureeMesuree(montage)) + 2);
		for (const [quoi, voulu] of [['dupliquer', dupliquerGroupe(montage, aimant, choisis, neuf)], ['coller', coller(montage, aimant, copie, t, neuf)]] as const) {
			if (typeof voulu === 'string') { assert.match(voulu, /^(trop_de_sons|apres_la_fin)$/, `${ou}, ${quoi} : ${voulu}`); continue; }
			const apres = jouer(voulu);
			if (apres === null) continue;
			const siennes = voulu.choisi as Id[];
			assert.equal(siennes.length, plans.length + libres.length);
			assert.equal(connus(apres).size, connus(montage).size + siennes.length, `${ou}, ${quoi}`);
			const [deDessus, deSons] = [siennes.slice(plans.length, plans.length + copie.dessus.length), siennes.slice(plans.length + copie.dessus.length)];
			memeEcart(apres, [...copie.dessus.map(({ dessus }, rang) => [dessus.id, deDessus[rang]] as [Id, Id]), ...copie.sons.map(({ son }, rang) => [son.id, deSons[rang]] as [Id, Id])], quoi);
			for (const [rang, { piste }] of copie.sons.entries()) {
				const la: PisteMontage = pisteDe(apres, deSons[rang])!;
				assert.deepEqual([la.sorte, la.coupee], [piste.sorte, piste.coupee], `${ou}, ${quoi} : une autre sorte de piste`);
				const lui = etendue(apres, la.parties.find(({ id }) => id === deSons[rang])!);
				for (const autre of la.parties.filter(({ id }) => !deSons.includes(id))) {
					const ici = etendue(apres, autre);
					assert.ok(Math.min(lui.fin, ici.fin) - Math.max(lui.debut, ici.debut) <= 0.6 / montage.format.images_par_s, `${ou}, ${quoi} : une copie recouvre un son`);
				}
			}
			faits[quoi] += 1;
		}

		const tenu = h.parmi([...plans, ...libres]);
		const tirage = { id: tenu.id, ecartS: h.entre(-12, 12), lectureS: t, seuilS: 0.1, idPiste: (source: Id) => `${source}-x` };
		for (const [quoi, voulu] of [['tirer', tirerGroupe(montage, aimant, choisis, tirage)], ['clavier', pasDuGroupe(montage, montage, aimant, choisis, h.parmi([-1, 1]), tirage.idPiste)]] as const) {
			if (voulu === 'trop_de_sons') continue;
			assert.ok(typeof voulu !== 'string', `${ou}, ${quoi} : ${voulu}`);
			const changements = 'changements' in voulu ? voulu.changements : voulu;
			const apres = jouer({ geste: 'deplacer', changements, choisi: null });
			if (apres === null) continue;
			assert.deepEqual([...connus(apres)].sort(), [...connus(montage)].sort(), `${ou}, ${quoi}`);
			memeEcart(apres, libres.map(({ id }) => [id, id]), quoi);
			const siens = (de: Montage, dedans: boolean) => de.plans.filter(({ id }) => choisis.has(id) === dedans).map(({ id }) => id);
			assert.deepEqual([siens(apres, true), siens(apres, false)], [siens(montage, true), siens(montage, false)], `${ou}, ${quoi} : l'ordre des plans`);
			if (apres.plans.some(({ id }, rang) => id !== montage.plans[rang].id)) {
				const rangs = apres.plans.flatMap(({ id }, rang) => (choisis.has(id) ? [rang] : []));
				assert.equal(rangs.at(-1)! - rangs[0], rangs.length - 1, `${ou}, ${quoi} : les plans choisis ne sont pas ensemble`);
				faits.passes += 1;
			}
			faits[quoi] += 1;
		}
	}
	for (const [quoi, fois] of Object.entries(faits)) assert.ok(fois > MONTAGES / 10, `${quoi} : ${fois} fois seulement`);
});

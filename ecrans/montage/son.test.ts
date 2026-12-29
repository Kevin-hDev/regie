import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { ChangementMontage } from '../plateforme/contrat/ChangementMontage.ts';
import type { Montage } from '../plateforme/contrat/Montage.ts';
import type { Partie } from '../plateforme/contrat/Partie.ts';
import type { Plan } from '../plateforme/contrat/Plan.ts';
import { appliquer } from './appliquer.ts';
import { sonsDesPlans } from './son.ts';
import { vecteurs } from './vecteurs.ts';

test('le son des plans est celui que le moteur en tire', () => {
	const { avant, cas } = vecteurs<{ avant: Montage; cas: { nom: string; changements: ChangementMontage[]; sons: Partie[] }[] }>('vecteurs-sons.json');
	assert.ok(cas.length >= 16);
	for (const { nom, changements, sons } of cas) {
		const montage = appliquer(avant, true, changements);
		assert.ok(typeof montage !== 'string', `${nom} : ${String(montage)}`);
		assert.deepEqual(sonsDesPlans(montage), sons, nom);
	}
});

test('deux moitiés d’une même vidéo restent séparées quand la seconde monte, ou que leur volume bouge', () => {
	const { avant } = vecteurs<{ avant: Montage }>('vecteurs-sons.json');
	const [plan] = avant.plans;
	const moities = (gauche: Partial<Plan>, droite: Partial<Plan>) => sonsDesPlans({ ...avant, plans: [{ ...plan, duree_s: 2, ...gauche }, { ...plan, id: 'plan-b', debut_s: plan.debut_s + 2, duree_s: 4, ...droite }] }).length;
	const ligne = [{ t: 0, db: 0 }, { t: 1, db: -6 }];
	assert.equal(moities({}, {}), 1);
	assert.equal(moities({}, { fondu_debut_s: 0.5 }), 2);
	assert.equal(moities({ volume: ligne }, { volume: ligne }), 2);
});

import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { ChangementMontage } from '../plateforme/contrat/ChangementMontage.ts';
import type { Montage } from '../plateforme/contrat/Montage.ts';
import { appliquer } from './appliquer.ts';
import { MONTAGE_NEUTRE } from './neutre.ts';
import { phraseA, phrasesVues, type PhraseVue } from './sousTitres.ts';
import { vecteurs } from './vecteurs.ts';

const { avant, cas } = vecteurs<{ avant: Montage; cas: { nom: string; changements: ChangementMontage[]; attendu: Omit<PhraseVue, 'ecrits'>[] }[] }>('vecteurs-sous-titres.json');
/** Au dix-millionième de seconde : ces instants viennent de quelques additions. Sans `ecrits`, que le moteur n'a pas : il ne corrige rien. */
const arrondir = (vues: PhraseVue[]) => JSON.parse(JSON.stringify(vues.map(({ ecrits: _, ...vue }) => vue)), (_, valeur: unknown) => (typeof valeur === 'number' ? Math.round(valeur * 1e7) / 1e7 : valeur)) as Omit<PhraseVue, 'ecrits'>[];

test('les sous-titres se montrent quand le moteur le dit', () => {
	assert.ok(cas.length >= 10);
	for (const { nom, changements, attendu } of cas) {
		const apres = appliquer(avant, true, changements);
		assert.ok(typeof apres !== 'string', `${nom} : ${String(apres)}`);
		assert.deepEqual(arrondir(phrasesVues(apres)), attendu, nom);
	}
});

test('quand deux phrases se croisent, on lit la dernière commencée', () => {
	const vues = phrasesVues(avant);
	const a = (t: number) => phraseA(vues, t)?.id ?? null;
	assert.deepEqual([0.4, 0.5, 2.5, 4.6, 5.3, 5.6, 6.2].map(a), [null, 'f1', null, 'f3', 'n1', 'n1', null]);
	assert.equal(phraseA([{ ...vues[0], debut_s: 1, fin_s: 9 }, { ...vues[1], debut_s: 2, fin_s: 3 }], 4)?.id, 'f1');
});

test('leur style de départ est celui du moteur', () => assert.deepEqual(MONTAGE_NEUTRE.sous_titres, vecteurs('vecteurs-sous-titres-neutres.json')));

import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { Controle } from '../../../plateforme/contrat/Controle.ts';
import type { EtatAnalyse } from '../../../plateforme/contrat/EtatAnalyse.ts';
import { reponseDe, reponseReseau } from './reponse.ts';

const controle = (analyse: EtatAnalyse, restent: number): Controle => ({ compte: 'c', reseaux: [{ reseau: 'tiktok', restent }], restent, points: [], analyse, figes: [] });
const CAS: [EtatAnalyse, number, string, string][] = [
	['faite', 0, 'Prête', 'prête'],
	['faite', 2, 'Il manque 2 choses', '2 choses'],
	['en_cours', 0, 'Vérification en cours…', 'en cours…'],
	['en_cours', 3, 'Vérification en cours…', 'en cours…'],
	['a_faire', 1, 'Il manque 1 chose', '1 chose'],
	['a_faire', 0, 'Pas encore vérifiée', 'pas vérifiée'],
	['ratee', 0, 'Pas encore vérifiée', 'pas vérifiée'],
	['sans_objet', 0, 'Pas encore vérifiée', 'pas vérifiée'],
];
for (const [analyse, restent, video, reseau] of CAS) {
	test(`${analyse}, il en reste ${restent} : « ${video} »`, () => {
		const lu = controle(analyse, restent);
		assert.equal(reponseDe(lu).texte, video);
		assert.equal(reponseReseau(lu, lu.reseaux[0]).texte, reseau);
	});
}

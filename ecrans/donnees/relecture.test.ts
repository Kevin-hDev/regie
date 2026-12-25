import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { Travail } from '../plateforme/contrat/Travail.ts';
import { ErreurRegie } from '../plateforme/plateforme.ts';
import { cleDe } from './cles.ts';
import { creerClient, reprendre } from './client.ts';
import { relire } from './relecture.ts';

const CLES = [['demarrage'], ['videos'], ['video', 'a'], ['video', 'a', 'texte', 's.md'], ['video', 'b'], ['historique'], ['travaux']];

function rempli() {
	const client = creerClient();
	for (const cle of CLES) client.setQueryData(cle, []);
	return client;
}
const perimees = (client: ReturnType<typeof creerClient>) => CLES.filter((cle) => client.getQueryState(cle)?.isInvalidated).map((cle) => cle.join('/'));

test('une vidéo qui change relit la liste, sa fiche, ses textes et l’historique', () => {
	const client = rempli();
	relire(client, { type: 'videos', videos: ['a'] });
	assert.deepEqual(perimees(client), ['videos', 'video/a', 'video/a/texte/s.md', 'historique']);
	client.clear();
});

test('videos null relit tout', () => {
	const client = rempli();
	relire(client, { type: 'videos', videos: null });
	assert.equal(perimees(client).length, CLES.length);
	client.clear();
});

test('atelier relit le démarrage et les vidéos', () => {
	const client = rempli();
	relire(client, { type: 'atelier' });
	assert.deepEqual(perimees(client), ['demarrage', 'videos', 'video/a', 'video/a/texte/s.md', 'video/b']);
	client.clear();
});

test('un travail met la liste à jour sans rien relire', () => {
	const client = rempli();
	const travail: Travail = { id: 't', genre: 'mesurer', video: null, etat: { type: 'en_cours', part: 0.2 } };
	relire(client, { type: 'travail', travail });
	relire(client, { type: 'travail', travail: { ...travail, etat: { type: 'en_cours', part: 0.5 } } });
	assert.deepEqual(client.getQueryData(['travaux']), [{ ...travail, etat: { type: 'en_cours', part: 0.5 } }]);
	assert.deepEqual(perimees(client), []);
	client.clear();
});

test('reprise : seulement si Régie le permet, deux fois au plus', () => {
	const erreur = (reessayable: boolean) => new ErreurRegie({ code: 'occupe', message: 'x', reessayable });
	assert.equal(reprendre(0, erreur(true)), true);
	assert.equal(reprendre(2, erreur(true)), false);
	assert.equal(reprendre(0, erreur(false)), false);
	assert.equal(reprendre(0, new Error('x')), false);
});

test('une clé par lecture', () => {
	assert.deepEqual(cleDe({ type: 'demarrage' }), ['demarrage']);
	assert.deepEqual(cleDe({ type: 'video', video: 'a' }), ['video', 'a']);
});

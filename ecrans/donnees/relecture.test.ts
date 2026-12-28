import assert from 'node:assert/strict';
import { test } from 'node:test';
import { QueryObserver } from '@tanstack/react-query';
import type { Evenement } from '../plateforme/contrat/Evenement.ts';
import type { Travail } from '../plateforme/contrat/Travail.ts';
import { ErreurRegie } from '../plateforme/plateforme.ts';
import { cleDe } from './cles.ts';
import { creerClient, reprendre } from './client.ts';
import { poserEtape, relire, relireOuvertes } from './relecture.ts';

const CLES = [['demarrage'], ['videos'], ['video', 'a'], ['video', 'a', 'texte', 's.md'], ['video', 'a', 'paroles'], ['video', 'b'], ['historique'], ['rechercher', 'pain'], ['bibliotheque'], ['element', 'e'], ['travaux'], ['lecons'], ['idees'], ['questions'], ['chiffres'], ['outil_ecoute'], ['transformations'], ['menage'], ['envoi']];

function rempli() {
	const client = creerClient();
	for (const cle of CLES) client.setQueryData(cle, []);
	return client;
}
const perimees = (client: ReturnType<typeof creerClient>) => CLES.filter((cle) => client.getQueryState(cle)?.isInvalidated).map((cle) => cle.join('/'));

test('une vidéo qui change relit la liste, sa fiche, ses textes, ses paroles, l’historique, la recherche, où servent les éléments et combien de fois une erreur est revenue', () => {
	const client = rempli();
	relire(client, { type: 'videos', videos: ['a'] });
	assert.deepEqual(perimees(client), ['videos', 'video/a', 'video/a/texte/s.md', 'video/a/paroles', 'historique', 'rechercher/pain', 'bibliotheque', 'element/e', 'lecons', 'idees', 'questions', 'chiffres']);
	client.clear();
});

test('la bibliothèque qui change ne relit qu’elle, l’historique, la recherche et les vidéos', () => {
	const client = rempli();
	relire(client, { type: 'bibliotheque' });
	assert.deepEqual(perimees(client), ['video/a', 'video/a/texte/s.md', 'video/a/paroles', 'video/b', 'historique', 'rechercher/pain', 'bibliotheque', 'element/e']);
	client.clear();
});

test('le modèle qui écoute change : seul son état se relit', () => {
	const client = rempli();
	relire(client, { type: 'outil_ecoute' });
	assert.deepEqual(perimees(client), ['outil_ecoute']);
	client.clear();
});

test('une transformation, une recherche de fichiers en trop et un envoi ne relisent que leur zone', () => {
	const apres = (evenement: Parameters<typeof relire>[1]) => {
		const client = rempli();
		relire(client, evenement);
		const relues = perimees(client);
		client.clear();
		return relues;
	};
	const travail = (genre: 'transformation' | 'menage', etat: { type: 'en_attente' } | { type: 'en_cours'; part: number } | { type: 'fini'; adresse: null } | { type: 'arrete' }) => apres({ type: 'travail', travail: { id: 't', genre, video: null, etat } });
	assert.deepEqual(travail('transformation', { type: 'en_attente' }), ['transformations']);
	assert.deepEqual(travail('transformation', { type: 'en_cours', part: 0.5 }), []);
	assert.deepEqual(travail('transformation', { type: 'arrete' }), ['transformations']);
	assert.deepEqual(travail('transformation', { type: 'fini', adresse: null }), ['video/a', 'video/a/texte/s.md', 'video/a/paroles', 'video/b', 'transformations']);
	assert.deepEqual(travail('menage', { type: 'en_cours', part: 0.5 }), []);
	assert.deepEqual(travail('menage', { type: 'fini', adresse: null }), ['menage']);
	assert.deepEqual(apres({ type: 'envoi' }), ['envoi']);
});

test('une question posée ou répondue ne relit qu’elles et l’historique', () => {
	const client = rempli();
	relire(client, { type: 'questions' });
	assert.deepEqual(perimees(client), ['historique', 'questions']);
	client.clear();
});

test('les idées qui changent ne relisent qu’elles, l’historique et la recherche', () => {
	const client = rempli();
	relire(client, { type: 'idees' });
	assert.deepEqual(perimees(client), ['historique', 'rechercher/pain', 'idees']);
	client.clear();
});

test('une vidéo changée fait relire les idées et les chiffres', () => {
	const client = rempli();
	relire(client, { type: 'videos', videos: ['b'] });
	assert.ok(perimees(client).includes('idees') && perimees(client).includes('chiffres'));
	client.clear();
});

test('videos null relit tout, sauf l’onde et les images d’un fichier qui n’a pas bougé', () => {
	const client = rempli();
	const onde = [...cleDe({ type: 'onde', video: 'a', chemin: 'film.mp4' }), '12 lundi'];
	const planche = [...cleDe({ type: 'planche', video: 'a' }), '12 lundi'];
	client.setQueryData(onde, [1]);
	client.setQueryData(planche, []);
	relire(client, { type: 'videos', videos: null });
	assert.equal(perimees(client).length, CLES.length);
	assert.equal(client.getQueryState(onde)?.isInvalidated, false);
	assert.equal(client.getQueryState(planche)?.isInvalidated, false);
	client.clear();
});

test('atelier relit le démarrage, les vidéos, l’historique, la recherche, la bibliothèque et les erreurs à ne plus refaire', () => {
	const client = rempli();
	relire(client, { type: 'atelier' });
	assert.deepEqual(perimees(client), ['demarrage', 'videos', 'video/a', 'video/a/texte/s.md', 'video/a/paroles', 'video/b', 'historique', 'rechercher/pain', 'bibliotheque', 'element/e', 'lecons', 'idees', 'questions', 'chiffres']);
	client.clear();
});

test('une sauvegarde relit aussi le démarrage, qui dit si celle du jour a échoué', () => {
	const client = rempli();
	relire(client, { type: 'sauvegardes' });
	assert.equal(perimees(client)[0], 'demarrage');
	client.clear();
});

test('revenir dans Régie relit les vidéos déjà ouvertes, leurs textes et leurs paroles, sans relire toute la liste', () => {
	const client = rempli();
	relireOuvertes(client);
	assert.deepEqual(perimees(client), ['video/a', 'video/a/texte/s.md', 'video/a/paroles', 'video/b']);
	client.clear();
});

test('une étape confirmée se pose sur la liste sans attendre sa relecture', () => {
	const client = creerClient();
	client.setQueryData(['videos'], [{ id: 'a', etape: { type: 'a_trier' } }, { id: 'b', etape: { type: 'a_trier' } }]);
	poserEtape(client, ['b'], { type: 'publiee' });
	assert.deepEqual(client.getQueryData(['videos']), [{ id: 'a', etape: { type: 'a_trier' } }, { id: 'b', etape: { type: 'publiee' } }]);
	client.clear();
});

test('une liste à relire que personne ne regarde reste à relire', () => {
	const client = creerClient();
	client.setQueryData(['videos'], [{ id: 'a', etape: { type: 'a_trier' } }]);
	relire(client, { type: 'videos', videos: null });
	poserEtape(client, ['a'], { type: 'publiee' });
	assert.equal(client.getQueryState(['videos'])?.isInvalidated, true);
	client.clear();
});

const ANNONCES: Evenement[] = [{ type: 'atelier' }, { type: 'videos', videos: null }, { type: 'videos', videos: ['a'] }];
for (const evenement of ANNONCES) {
	test(`une annonce (${JSON.stringify(evenement)}) pendant la toute première lecture n’est pas perdue`, async () => {
		const client = creerClient();
		let surDisque = ['avant'];
		const arrivees: (() => void)[] = [];
		const lire = () => { const lu = surDisque; return new Promise<string[]>((arriver) => arrivees.push(() => arriver(lu))); };
		const regard = new QueryObserver(client, { queryKey: ['videos'], queryFn: lire });
		const quitter = regard.subscribe(() => {});
		surDisque = ['avant', 'ajoutée'];
		relire(client, evenement);
		for (let tour = 0; tour < 5; tour += 1) { arrivees.shift()?.(); await new Promise(setImmediate); }
		assert.deepEqual(client.getQueryData(['videos']), ['avant', 'ajoutée']);
		quitter();
		client.clear();
	});
}

test('un travail met la liste à jour sans rien relire', () => {
	const client = rempli();
	const travail: Travail = { id: 't', genre: 'mesurer', video: null, etat: { type: 'en_cours', part: 0.2 } };
	relire(client, { type: 'travail', travail });
	relire(client, { type: 'travail', travail: { ...travail, etat: { type: 'en_cours', part: 0.5 } } });
	assert.deepEqual(client.getQueryData(['travaux']), [{ ...travail, etat: { type: 'en_cours', part: 0.5 } }]);
	assert.deepEqual(perimees(client), []);
	client.clear();
});

test('un travail annoncé pendant une lecture de la liste, la première ou une autre, n’est pas perdu', async () => {
	const travail: Travail = { id: 't', genre: 'mesurer', video: null, etat: { type: 'en_cours', part: 0.2 } };
	const fini: Travail = { ...travail, etat: { type: 'fini', adresse: null } };
	for (const dejaLu of [undefined, [travail]]) {
		const client = creerClient();
		if (dejaLu) client.setQueryData(['travaux'], dejaLu);
		let encours = [travail];
		const arrivees: (() => void)[] = [];
		const lire = () => { const lu = encours; return new Promise<Travail[]>((arriver) => arrivees.push(() => arriver(lu))); };
		const quitter = new QueryObserver(client, { queryKey: ['travaux'], queryFn: lire }).subscribe(() => {});
		if (dejaLu) relire(client, { type: 'videos', videos: null });
		encours = [fini];
		relire(client, { type: 'travail', travail: fini });
		for (let tour = 0; tour < 5; tour += 1) { arrivees.shift()?.(); await new Promise(setImmediate); }
		assert.deepEqual(client.getQueryData(['travaux']), [fini]);
		quitter();
		client.clear();
	}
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
	assert.deepEqual(cleDe({ type: 'element', element: 'e' }), ['element', 'e']);
	assert.deepEqual(cleDe({ type: 'paroles', video: 'a' }), ['video', 'a', 'paroles']);
	assert.deepEqual(cleDe({ type: 'outil_ecoute' }), ['outil_ecoute']);
});

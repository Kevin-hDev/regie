import assert from 'node:assert/strict';
import { test } from 'node:test';
import { aSonTour } from '../../../donnees/envois.ts';
import type { Fait } from '../../../plateforme/contrat/Fait.ts';
import type { Musique } from '../../../plateforme/contrat/Musique.ts';
import { envoyer, voulue, type EnvoiMusique, type Geste } from './envois.ts';

const etat = (nom: string): Musique => ({ choix: 'ici', deja: [], pistes: [{ id: nom, coupee: false, parties: [] }] });
const vu = (video: string) => voulue(video)?.pistes[0].id ?? 'moteur';
const souffler = () => new Promise((resolve) => setTimeout(resolve));

/** Un moteur qu'on fait répondre à la main. */
function moteur(video: string) {
	const partis: string[] = [];
	const reponses: { accepter: () => void; refuser: () => void }[] = [];
	const relues: (() => void)[] = [];
	const agir = (envoi: EnvoiMusique) => new Promise<Fait>((resolve, reject) => {
		partis.push(envoi.type === 'changer_musique' ? envoi.pistes[0].id : envoi.choix);
		reponses.push({ accepter: () => resolve({ action: `fait-${partis.length}` }), refuser: () => reject(new Error('refus')) });
	});
	const relire = () => new Promise<void>((resolve) => { relues.push(resolve); });
	const lire = async () => etat('moteur');
	const geste = (nom: string) => envoyer(video, () => ({ envoi: { type: 'changer_musique', video, pistes: etat(nom).pistes, geste: 'deplacer' }, apres: etat(nom) }), etat('montré'), { agir, lire, relire });
	return { partis, reponses, relues, geste };
}

test('trois gestes pendant que le moteur traîne : un envoi à la fois, dans l’ordre, sans jamais revenir en arrière', async () => {
	const { partis, reponses, relues, geste } = moteur('a');
	const faits = ['un', 'deux', 'trois'].map(geste);
	for (const attendu of [['un'], ['un', 'deux'], ['un', 'deux', 'trois']]) {
		await souffler();
		assert.deepEqual(partis, attendu);
		assert.equal(vu('a'), 'trois');
		reponses.at(-1)!.accepter();
	}
	assert.equal((await Promise.all(faits)).length, 3);
	assert.equal(vu('a'), 'trois', 'tant que l’état du moteur n’est pas relu');
	assert.equal(relues.length, 1, 'une seule relecture, à la fin');
	relues[0]();
	await souffler();
	assert.equal(vu('a'), 'moteur');
});

test('le deuxième est refusé : le troisième, parti de lui, ne part pas, et l’écran rend ce que le moteur a', async () => {
	const { partis, reponses, relues, geste } = moteur('b');
	const [un, deux, trois] = ['un', 'deux', 'trois'].map(geste);
	await souffler();
	reponses[0].accepter();
	await un;
	await souffler();
	reponses[1].refuser();
	await assert.rejects(deux, /refus/);
	assert.equal(vu('b'), 'un');
	assert.equal(await trois, null);
	assert.deepEqual(partis, ['un', 'deux']);
	const quatre = geste('quatre');
	relues[0]();
	await souffler();
	assert.equal(vu('b'), 'quatre', 'la relecture d’avant n’efface pas le geste d’après');
	reponses[2].accepter();
	await quatre;
	relues[1]();
	await souffler();
	assert.equal(vu('b'), 'moteur');
});

test('un geste fait pendant une annulation attend son tour, et garde ce qu’elle a rendu', async () => {
	const pistes = (noms: string): Musique => ({ ...etat(''), pistes: [...noms].flatMap((nom) => etat(nom).pistes) });
	const lues = (musique: Musique | null) => musique?.pistes.map(({ id }) => id).join('');
	let chezLui = pistes('b');
	let rendre = () => {};
	const annulation = aSonTour('d', () => new Promise<void>((resolve) => { rendre = () => { chezLui = pistes('ab'); resolve(); }; }));
	const moteurJoue = {
		agir: async (envoi: EnvoiMusique) => { chezLui = { ...chezLui, pistes: envoi.type === 'changer_musique' ? envoi.pistes : [] }; return { action: 'fait' }; },
		lire: async () => chezLui, relire: () => new Promise<void>(() => {}),
	};
	const enMajuscule: Geste = (base) => { const apres = { ...base, pistes: base.pistes.map((une) => ({ ...une, id: une.id === 'b' ? 'B' : une.id })) }; return { envoi: { type: 'changer_musique', video: 'd', pistes: apres.pistes, geste: 'deplacer' }, apres }; };
	const geste = envoyer('d', enMajuscule, pistes('b'), moteurJoue);
	await souffler();
	assert.equal(lues(voulue('d')), 'B', 'l’écran le montre sans attendre');
	assert.equal(lues(chezLui), 'b', 'rien n’est parti');
	rendre();
	await Promise.all([annulation, geste]);
	assert.equal(lues(chezLui), 'aB');
	assert.equal(lues(voulue('d')), 'aB');
});

test('un geste que l’état du moteur ne permet plus est refusé, et l’écran rend cet état', async () => {
	let relues = 0;
	const geste: Geste = (base) => { if (base.pistes[0].id === 'moteur') throw new Error('plus possible'); return { envoi: { type: 'changer_musique', video: 'e', pistes: [], geste: 'couper' }, apres: base }; };
	const agir = () => assert.fail('rien ne doit partir');
	await assert.rejects(envoyer('e', geste, etat('montré'), { agir, lire: async () => etat('moteur'), relire: async () => { relues += 1; } }), /plus possible/);
	assert.equal(voulue('e'), null);
	assert.equal(relues, 1);
});

test('un premier geste refusé rend tout de suite l’état du moteur', async () => {
	const { reponses, geste } = moteur('c');
	const un = geste('un');
	await souffler();
	reponses[0].refuser();
	await assert.rejects(un);
	assert.equal(vu('c'), 'moteur');
});

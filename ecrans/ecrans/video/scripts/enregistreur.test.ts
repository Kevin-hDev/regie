import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { TexteEcrit } from '../../../plateforme/contrat/TexteEcrit.ts';
import { creerEnregistreur, type Garde } from './enregistreur.ts';

function disque(contenu = 'a') {
	const etat = { contenu, empreinte: contenu, ecritures: [] as string[], garde: null as Garde | null };
	const ecrire = async (nouveau: string, attendue: string): Promise<TexteEcrit> => {
		if (attendue !== etat.empreinte) return { type: 'change_ailleurs', sur_le_disque: etat.contenu, empreinte: etat.empreinte };
		etat.ecritures.push(nouveau);
		etat.contenu = etat.empreinte = nouveau;
		return { type: 'ecrit', empreinte: nouveau };
	};
	const ouvrir = (garde: Garde | null = etat.garde) => creerEnregistreur({ ecrire, lu: { contenu: etat.contenu, empreinte: etat.empreinte }, garde, garder: (suite) => { etat.garde = suite; }, delaiMs: 5, retardMs: 10 });
	return { etat, ouvrir, changer: (autre: string) => { etat.contenu = etat.empreinte = autre; } };
}
const attendre = () => new Promise((suite) => setTimeout(suite, 20));

test('une seule écriture pour une suite de frappes, et rien ne reste à garder', async () => {
	const { etat, ouvrir } = disque();
	const texte = ouvrir();
	texte.taper('ab');
	texte.taper('abc');
	assert.equal(texte.lire().statut, 'attente');
	await attendre();
	assert.deepEqual(etat.ecritures, ['abc']);
	assert.equal(texte.lire().statut, 'enregistre');
	assert.equal(etat.garde, null);
});

test('garder la mienne écrit la mienne par-dessus la version vue', async () => {
	const { etat, ouvrir, changer } = disque();
	const texte = ouvrir();
	texte.taper('mienne');
	changer('autre');
	await texte.vider();
	assert.equal(texte.lire().statut, 'conflit');
	assert.equal(etat.contenu, 'autre');
	texte.garderLaMienne();
	await attendre();
	assert.equal(etat.contenu, 'mienne');
});

test('prendre celle du disque met la mienne de côté, même après réouverture', async () => {
	const { etat, ouvrir, changer } = disque();
	const texte = ouvrir();
	texte.taper('mienne');
	changer('autre');
	await texte.vider();
	texte.prendreCelleDuDisque();
	assert.equal(texte.lire().contenu, 'autre');
	const encore = ouvrir();
	assert.equal(encore.lire().cote, 'mienne');
	encore.reprendreLaMienne();
	await attendre();
	assert.equal(etat.contenu, 'mienne');
});

test("un texte jamais écrit est retrouvé, et ne passe pas par-dessus un changement fait ailleurs", async () => {
	const { etat, ouvrir, changer } = disque();
	ouvrir().taper('brouillon');
	const garde = etat.garde;
	changer('autre');
	const retrouve = ouvrir(garde);
	await attendre();
	assert.equal(retrouve.lire().statut, 'conflit');
	assert.equal(retrouve.lire().contenu, 'brouillon');
	assert.equal(etat.contenu, 'autre');
});

test('une relecture reprend le disque au repos, jamais pendant la frappe ni en retard', async () => {
	const { ouvrir } = disque();
	const texte = ouvrir();
	texte.taper('ab');
	texte.relu('autre', 'autre');
	assert.equal(texte.lire().contenu, 'ab');
	await texte.vider();
	texte.relu('a', 'a');
	assert.equal(texte.lire().contenu, 'ab');
	texte.relu('neuf', 'neuf');
	assert.equal(texte.lire().contenu, 'neuf');
	await attendre();
	assert.equal(texte.lire().contenu, 'neuf');
});

test("une annulation rend le texte d'avant à l'éditeur ouvert", async () => {
	const { ouvrir } = disque();
	const texte = ouvrir();
	texte.taper('ab');
	await texte.vider();
	texte.relu('a', 'a');
	await attendre();
	assert.equal(texte.lire().contenu, 'a');
	assert.equal(texte.lire().statut, 'enregistre');
});

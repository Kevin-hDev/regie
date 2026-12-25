import assert from 'node:assert/strict';
import { test } from 'node:test';
import { COMPTES_TYPES } from '../../plateforme/contrat/reseaux.ts';
import { dureeRonde, resume } from '../../textes/comptes.ts';
import { basculerReseau, changerCompte, lireLimites, nouveauCompte, saisiesDe, typeDe } from './modifierComptes.ts';

const type = (modele: string) => COMPTES_TYPES.find((un) => un.modele === modele)!;
const VIDES = { largeur: '', hauteur: '', min: '', max: '', legende: '' };

test('un compte neuf ne garde que les réseaux cochés, aux valeurs de son modèle', () => {
	const compte = nouveauCompte('c', 'Cuisine', type('podcast'), ['youtube']);
	assert.deepEqual(Object.keys(compte.reseaux), ['youtube']);
	assert.deepEqual(compte.reseaux.youtube?.taille, { largeur: 1920, hauteur: 1080 });
	assert.equal(compte.fige_s, null);
});

test('un réseau coché plus tard prend la taille des autres ; décoché, il s’en va seul', () => {
	const long = nouveauCompte('c', 'Cuisine', type('video_longue'), ['youtube']);
	assert.equal(typeDe(long).modele, 'video_longue');
	const suite = basculerReseau(long, 'tiktok', true);
	assert.deepEqual(suite.reseaux.tiktok?.taille, { largeur: 1920, hauteur: 1080 });
	assert.deepEqual(Object.keys(basculerReseau(suite, 'youtube', false).reseaux), ['tiktok']);
	assert.equal(typeDe({ ...long, reseaux: {} }).modele, 'video_courte');
	// Taille changée à la main : l'image reste couchée.
	const petite = { ...long, reseaux: { youtube: { ...long.reseaux.youtube!, taille: { largeur: 1280, hauteur: 720 } } } };
	assert.deepEqual(basculerReseau(petite, 'tiktok', true).reseaux.tiktok?.taille, { largeur: 1920, hauteur: 1080 });
	// Déjà coché : ses valeurs restent.
	const regle = { ...long, reseaux: { youtube: { taille: null, duree_min_s: 1, duree_max_s: 2, legende_max: 3 } } };
	assert.deepEqual(basculerReseau(regle, 'youtube', true), regle);
});

test('seul le compte visé change', () => {
	const [un, deux] = [nouveauCompte('a', 'A', type('video_courte'), []), nouveauCompte('b', 'B', type('video_courte'), [])];
	assert.deepEqual(changerCompte([un, deux], 'b', (compte) => ({ ...compte, nom: 'Bé' })).map(({ nom }) => nom), ['A', 'Bé']);
});

test('ce qui se tape se lit : vide, virgule, espaces, et l’aller-retour rend les mêmes valeurs', () => {
	assert.deepEqual(lireLimites(VIDES), { limites: { taille: null, duree_min_s: null, duree_max_s: null, legende_max: null } });
	assert.deepEqual(lireLimites({ ...VIDES, min: '0,5', legende: '2 200' }), { limites: { taille: null, duree_min_s: 0.5, duree_max_s: null, legende_max: 2200 } });
	for (const { reseaux } of COMPTES_TYPES) for (const limites of Object.values(reseaux)) assert.deepEqual(lireLimites(saisiesDe(limites!)), { limites });
});

test('chaque valeur hors de ses bornes désigne son champ', () => {
	const champ = (saisies: Partial<typeof VIDES>) => { const lu = lireLimites({ ...VIDES, ...saisies }); return 'champ' in lu ? lu.champ : null; };
	assert.equal(champ({ largeur: '15', hauteur: '100' }), 'largeur');
	assert.equal(champ({ largeur: '1080', hauteur: '9000' }), 'hauteur');
	assert.equal(champ({ largeur: '1080' }), 'hauteur');
	assert.equal(champ({ hauteur: '1080' }), 'largeur');
	assert.equal(champ({ largeur: '10,5', hauteur: '100' }), 'largeur');
	assert.equal(champ({ min: '-3' }), 'min');
	assert.equal(champ({ max: 'dix' }), 'max');
	assert.equal(champ({ max: '43201' }), 'max');
	assert.equal(champ({ min: '10', max: '10' }), 'max');
	assert.equal(champ({ legende: '0' }), 'legende');
	assert.equal(champ({ legende: '5001' }), 'legende');
});

test('les valeurs se résument en une ligne', () => {
	assert.equal(dureeRonde(43200), '12\u00a0h');
	assert.equal(dureeRonde(140), '2\u00a0min\u00a020');
	assert.equal(dureeRonde(0.5), '0,5\u00a0s');
	assert.equal(resume({ taille: null, duree_min_s: null, duree_max_s: null, legende_max: null }), 'Rien à contrôler');
	assert.match(resume(type('video_courte').reseaux.instagram!), /^1080 × 1920, de 3\ss à 15\smin, légende de 2\s200 caractères au plus$/);
});

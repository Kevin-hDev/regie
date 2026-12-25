import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { ElementVu } from '../../plateforme/contrat/ElementVu.ts';
import { aRenouveler, etiquettesDe, filtrer, lireFiltres, parametreEtiquettes, type Filtres } from './filtres.ts';

const element = (id: string, autre: Partial<ElementVu> = {}): ElementVu => ({ id, rayon: 'musique', titre: id, auteur: '', etiquettes: [], licence: 'pixabay', mesures: null, adresse: null, vignette: null, alertes: [], videos: 0, cree_le: '2026-01-01T00:00:00Z', ...autre });
const mesures = (duree_s: number) => ({ duree_s, largeur: null, hauteur: null, images_par_s: null, codec_video: null, codec_son: null });
const TOUS = [
	element('Pluie 10', { auteur: 'Élise Démo', etiquettes: ['calme', 'eau, vent'], mesures: mesures(40), videos: 3, cree_le: '2026-02-01T00:00:00Z' }),
	element('pluie 2', { licence: 'cc_by', etiquettes: ['calme'], mesures: mesures(90), alertes: [{ type: 'content_id' }] }),
	element('Porte', { rayon: 'bruitage', etiquettes: ['bois'] }),
	element('Aube', { licence: null, alertes: [{ type: 'expire_bientot', le: '2027-01-06', jours: 12 }], videos: 1, cree_le: '2026-03-01T00:00:00Z' }),
	element('Soir', { alertes: [{ type: 'expiree', le: '2026-01-06' }] }),
];
const RIEN: Filtres = lireFiltres(new URLSearchParams());
const titres = (filtres: Partial<Filtres>, rayon: ElementVu['rayon'] = 'musique') => filtrer(TOUS, rayon, { ...RIEN, ...filtres }).map(({ titre }) => titre);

test('un rayon ne montre que les siens, par titre, les nombres dans l’ordre', () => {
	assert.deepEqual(titres({}), ['Aube', 'pluie 2', 'Pluie 10', 'Soir']);
	assert.deepEqual(titres({}, 'bruitage'), ['Porte']);
});

test('chercher : titre, auteur, étiquette et nom de la licence, sans accents ni majuscules', () => {
	assert.deepEqual(titres({ mots: 'PLUIE' }), ['pluie 2', 'Pluie 10']);
	assert.deepEqual(titres({ mots: 'elise demo' }), ['Pluie 10']);
	assert.deepEqual(titres({ mots: 'vent' }), ['Pluie 10']);
	assert.deepEqual(titres({ mots: 'creative commons' }), ['pluie 2']);
	assert.deepEqual(titres({ mots: 'pluie pixabay' }), ['Pluie 10']);
});

test('trier : ajout, durée, nombre de vidéos, le plus grand d’abord, puis par titre', () => {
	assert.deepEqual(titres({ tri: 'ajout' }), ['Aube', 'Pluie 10', 'pluie 2', 'Soir']);
	assert.deepEqual(titres({ tri: 'duree' }), ['pluie 2', 'Pluie 10', 'Aube', 'Soir']);
	assert.deepEqual(titres({ tri: 'videos' }), ['Pluie 10', 'Aube', 'pluie 2', 'Soir']);
});

test('filtrer : à régler, licence à renouveler, étiquettes ensemble', () => {
	assert.deepEqual(titres({ aRegler: true }), ['Aube', 'pluie 2', 'Soir']);
	assert.deepEqual(titres({ aRenouveler: true }), ['Aube'], 'expirée mais dans aucune vidéo : rien ne presse');
	assert.deepEqual(titres({ etiquettes: ['calme'] }), ['pluie 2', 'Pluie 10']);
	assert.deepEqual(titres({ etiquettes: ['calme', 'eau, vent'] }), ['Pluie 10']);
	assert.equal(TOUS.filter(aRenouveler).length, 1);
});

test('celui dont la fiche est ouverte reste, dans son rayon seulement', () => {
	const aRegler = { ...RIEN, aRegler: true };
	assert.deepEqual(filtrer(TOUS, 'musique', aRegler, 'Pluie 10').map(({ titre }) => titre), ['Aube', 'pluie 2', 'Pluie 10', 'Soir']);
	assert.deepEqual(filtrer(TOUS, 'musique', aRegler, 'Porte').map(({ titre }) => titre), ['Aube', 'pluie 2', 'Soir']);
});

test('l’adresse garde les réglages, virgules des étiquettes comprises ; une adresse de travers ne casse rien', () => {
	const adresse = new URLSearchParams({ q: 'eau', regler: 'oui', tri: 'videos', etiquettes: parametreEtiquettes(['calme', 'eau, vent']) });
	assert.deepEqual(lireFiltres(new URLSearchParams(adresse.toString())), { mots: 'eau', aRegler: true, aRenouveler: false, etiquettes: ['calme', 'eau, vent'], tri: 'videos' });
	assert.equal(lireFiltres(new URLSearchParams('tri=constructor')).tri, 'titre');
	assert.equal(lireFiltres(new URLSearchParams({ q: 'a'.repeat(5000) })).mots.length, 200);
});

test('le menu propose les étiquettes du rayon, et celles déjà cochées même parties', () => {
	assert.deepEqual(etiquettesDe(TOUS, 'musique', ['disparue']), ['calme', 'disparue', 'eau, vent']);
});

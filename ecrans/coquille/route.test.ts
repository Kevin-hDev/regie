import assert from 'node:assert/strict';
import { test } from 'node:test';
import { idVideo, lien, lienInstant, lienVideo, lireRoute } from './route.ts';

test("l'adresse dit l'écran et ses réglages", () => {
	assert.equal(lireRoute('').chemin, 'accueil');
	assert.equal(lireRoute('#/videos/finir').chemin, 'videos/finir');
	const route = lireRoute('#/recherche?q=a%20b');
	assert.deepEqual([route.chemin, route.parametres.get('q')], ['recherche', 'a b']);
	assert.equal(lien('retours'), '#/retours');
});

test('un lien de vidéo se relit, une adresse abîmée ne casse rien', () => {
	assert.equal(lienVideo('ma-video', 'retours'), '#/video/ma-video?onglet=retours');
	assert.equal(lireRoute(lienVideo('ma-video', 'script', 'à lire/a&b.md')).parametres.get('fichier'), 'à lire/a&b.md');
	assert.equal(lienInstant('ma-video', 12.5), '#/video/ma-video?instant=12.5');
	assert.equal(lienInstant('ma-video', 12.5, 'paroles'), '#/video/ma-video?onglet=paroles&instant=12.5');
	assert.equal(idVideo(lireRoute(lienVideo('ma-video')).chemin), 'ma-video');
	assert.equal(idVideo('video/%E0%A4%A'), '');
});

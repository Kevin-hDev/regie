import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { SortieVue } from '../plateforme/contrat/SortieVue.ts';
import type { VideoVue } from '../plateforme/contrat/VideoVue.ts';
import { estAClasser, estProgrammee, etatDe, noterEnLigne, prevoir, prochaine, sortiesDe } from './sorties.ts';

const MIDI = '2026-12-25T11:00:00Z';
const SOIR = '2026-12-25T17:30:00Z';
const prevue = (reseau: SortieVue['reseau'], le: string): SortieVue => ({ reseau, prevue_le: le, sortie_le: null, lien: '' });
const enLigne = (reseau: SortieVue['reseau'], le: string): SortieVue => ({ reseau, prevue_le: MIDI, sortie_le: le, lien: '' });
const video = (id: string, sorties: SortieVue[], etape: VideoVue['etape'] = { type: 'en_cours', liste: 'l', etape: 'e' }): VideoVue => ({ id, titre: id, source: 's', dossier: '', etape, fichier: 'present', mesures: null, affiche: null, retours_ouverts: 0, sorties, manque: [], montage: false, hors_montages: false, modifiee_le: MIDI });

test('les réseaux d’une vidéo à la même heure tiennent sur une ligne, pas ceux de deux vidéos', () => {
	const lues = sortiesDe([video('b', [prevue('tiktok', SOIR), prevue('youtube', MIDI), prevue('instagram', SOIR)]), video('a', [prevue('tiktok', SOIR)])]);
	assert.deepEqual(lues.map(({ video: { id }, reseaux }) => [id, reseaux]), [['b', ['youtube']], ['b', ['tiktok', 'instagram']], ['a', ['tiktok']]]);
});

test('en ligne et prévue à la même heure restent deux lignes', () => {
	assert.deepEqual(sortiesDe([video('a', [enLigne('tiktok', SOIR), prevue('instagram', SOIR)])]).map(({ enLigne: dite }) => dite), [true, false]);
});

test('une sortie en ligne se place à son heure réelle ; un lien seul n’est pas une sortie', () => {
	assert.equal(sortiesDe([video('a', [enLigne('tiktok', SOIR)])])[0].le, SOIR);
	assert.deepEqual(sortiesDe([video('a', [{ reseau: 'x', prevue_le: null, sortie_le: null, lien: 'https://exemple.test' }])]), []);
});

test('l’heure passée ne dit pas que la vidéo est en ligne', () => {
	const [une] = sortiesDe([video('a', [prevue('tiktok', MIDI)])]);
	assert.equal(etatDe(une, Date.parse(MIDI) - 1), 'prevue');
	assert.equal(etatDe(une, Date.parse(SOIR)), 'a_confirmer');
	assert.equal(estProgrammee(une.video), true);
});

test('« Classer en ligne » attend la dernière sortie prévue', () => {
	assert.equal(estAClasser(video('a', [enLigne('tiktok', SOIR), prevue('instagram', SOIR)])), false);
	assert.equal(estAClasser(video('a', [enLigne('tiktok', SOIR)])), true);
	assert.equal(estAClasser(video('a', [enLigne('tiktok', SOIR)], { type: 'publiee' })), false);
	assert.equal(estAClasser(video('a', [])), false);
});

test('la prochaine sortie passe devant celles qui sont en ligne', () => {
	assert.deepEqual(prochaine(video('a', [enLigne('tiktok', MIDI), prevue('x', SOIR)]))?.reseaux, ['x']);
	assert.equal(prochaine(video('a', [enLigne('tiktok', MIDI)])), undefined);
});

test('prévoir déplace ces réseaux-là et garde les autres ; null les retire', () => {
	const avant = [prevue('tiktok', MIDI), prevue('instagram', MIDI)];
	assert.deepEqual(prevoir(avant, ['instagram', 'x'], SOIR), [prevue('tiktok', MIDI), prevue('instagram', SOIR), prevue('x', SOIR)]);
	assert.deepEqual(prevoir(avant, ['tiktok'], null), [prevue('instagram', MIDI)]);
});

test('noter en ligne garde l’heure prévue ; se dédire la rend', () => {
	const notee = noterEnLigne([prevue('tiktok', MIDI)], SOIR, { tiktok: 'https://exemple.test' });
	assert.deepEqual(notee, [{ reseau: 'tiktok', prevue_le: MIDI, sortie_le: SOIR, lien: 'https://exemple.test' }]);
	assert.deepEqual(noterEnLigne(notee, null, { tiktok: '' }), [prevue('tiktok', MIDI)]);
	assert.deepEqual(noterEnLigne(noterEnLigne([], SOIR, { x: '', tiktok: '' }), null, { x: '', tiktok: '' }), []);
});

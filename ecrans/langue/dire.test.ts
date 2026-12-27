import assert from 'node:assert/strict';
import { afterEach, test } from 'node:test';
import type { LangueAppli } from '../plateforme/contrat/LangueAppli.ts';
import { dit, enSuite, parler } from './dire.ts';

afterEach(() => parler('fr', {}));
const videos = (nombre: number) => dit`${nombre} {0#vidéo|vidéos} dans « ${'Été'} »`;

test('en français, la phrase du code se remplit et s’accorde', () => {
	assert.equal(dit('Annuler'), 'Annuler');
	assert.deepEqual([0, 1, 1.5, 2, 1200].map(videos), ['0 vidéo', '1 vidéo', '1,5 vidéo', '2 vidéos', '1\u202f200 vidéos'].map((debut) => `${debut} dans « Été »`));
});

test('chaque langue a sa phrase, son ordre et ses accords', () => {
	const cle = '{0} {0#vidéo|vidéos} dans « {1} »';
	const dites = (langue: LangueAppli, traduite: string, nombres: number[]) => { parler(langue, { [cle]: traduite }); return nombres.map(videos); };
	assert.deepEqual(dites('en', '“{1}”: {0} {0#video|videos}', [0, 1, 2, 1200]), ['“Été”: 0 videos', '“Été”: 1 video', '“Été”: 2 videos', '“Été”: 1,200 videos']);
	assert.deepEqual(dites('ru', '{0} {0#ролик|ролика|роликов}', [1, 2, 5, 11, 12, 21, 22, 25, 111]).map((un) => un.split(' ')[1]), ['ролик', 'ролика', 'роликов', 'роликов', 'роликов', 'ролик', 'ролика', 'роликов', 'роликов']);
	assert.deepEqual(dites('zh-Hant', '「{1}」裡有 {0} 部影片', [1, 3]), ['「Été」裡有 1 部影片', '「Été」裡有 3 部影片']);
});

test('sans traduction, la phrase reste en français ; ce que l’utilisateur a écrit ne se lit jamais comme un trou', () => {
	parler('en', {});
	assert.equal(dit`Dossier « ${'{0} $& {1#a|b}'} »`, 'Dossier « {0} $& {1#a|b} »');
});

test('ce qui suit la barre sépare deux traductions et ne se lit jamais', () => {
	assert.equal(dit('En ligne¦pages'), 'En ligne');
	parler('es', { 'En ligne': 'Publicado', 'En ligne¦pages': 'Publicados' });
	assert.deepEqual([dit('En ligne'), dit('En ligne¦pages')], ['Publicado', 'Publicados']);
	parler('es', {});
	assert.equal(dit('En ligne¦pages'), 'En ligne');
});

test('les phrases se suivent, sans espace en chinois', () => {
	assert.equal(enSuite('Un.', false, 'Deux.'), 'Un. Deux.');
	parler('zh-Hant', {});
	assert.equal(enSuite('一。', null, '二。'), '一。二。');
});

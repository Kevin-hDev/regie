import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { Exigence } from '../../plateforme/contrat/Exigence.ts';
import type { ListeEtapes } from '../../plateforme/contrat/ListeEtapes.ts';
import type { VideoVue } from '../../plateforme/contrat/VideoVue.ts';
import { aFinir, ceQuiManque, recentes, resumeManques } from './choix.ts';

const manque = (quoi: Exigence, maintenant = true) => ({ quoi, etape: 'x', maintenant });
const video = (id: string, etape: VideoVue['etape'], suite: Partial<VideoVue> = {}): VideoVue => ({ id, titre: id, source: 's', dossier: '', etape, fichier: 'present', mesures: null, affiche: null, retours_ouverts: 0, sorties: [], manque: [], modifiee_le: '2026-06-01T08:00:00Z', ...suite });
const a = (liste: string, etape: string) => ({ type: 'en_cours' as const, liste, etape });
const liste = (id: string, ...etapes: string[]): ListeEtapes => ({ id, nom: id, etapes: etapes.map((une) => ({ id: une, nom: une, exigences: [] })) });

test('à finir : le moins d’étapes restantes d’abord, puis la dernière modifiée, l’étape inconnue à la fin', () => {
	const videos = [
		video('inconnue', a('longue', 'effacee'), { modifiee_le: '2026-06-09T08:00:00Z' }),
		video('troisieme-sur-cinq', a('longue', 'c')),
		video('prete-ancienne', a('longue', 'e')),
		video('prete', a('courte', 'b'), { modifiee_le: '2026-06-02T08:00:00Z' }),
		video('premiere-sur-deux', a('courte', 'a')),
		video('publiee', { type: 'publiee' }),
	];
	const avant = videos.map(({ id }) => id);
	assert.deepEqual(aFinir(videos, [liste('longue', 'a', 'b', 'c', 'd', 'e'), liste('courte', 'a', 'b')]).map(({ id }) => id), ['prete', 'prete-ancienne', 'premiere-sur-deux', 'troisieme-sur-cinq', 'inconnue']);
	assert.deepEqual(videos.map(({ id }) => id), avant);
});

test('récentes : ni abandonnées, ni à trier', () => {
	assert.deepEqual(recentes([video('t', { type: 'a_trier' }), video('x', { type: 'abandonnee' }), video('p', { type: 'publiee' }), video('f', a('l', 'a'))]).map(({ id }) => id), ['p', 'f']);
});

test('ce qui manque : seulement ce que l’étape actuelle réclame, et le souci de fichier d’abord', () => {
	const une = video('1', a('l', 'a'), { fichier: 'introuvable', manque: [manque('couverture'), manque('legende', false)] });
	const deux = video('2', a('l', 'a'), { fichier: 'aucun', manque: [manque('couverture'), manque('video')] });
	assert.deepEqual(ceQuiManque(une), ['Fichier introuvable', 'Sans couverture']);
	assert.deepEqual(ceQuiManque(deux), ['Sans couverture', 'Sans vidéo']);
	assert.equal(resumeManques([une, deux]).replace(/\u00a0|\u202f/g, ' '), '1 sans vidéo, 2 sans couverture');
	assert.equal(resumeManques([]), '');
});

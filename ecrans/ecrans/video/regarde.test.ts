import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { VideoDetail } from '../../plateforme/contrat/VideoDetail.ts';
import { fichierRegarde } from './regarde.ts';

const detail = (chemin: string | null, fichiers: [string, string, string | null][]) => ({
	fiche: { pieces: chemin === null ? {} : { regarder: { chemin, repere: { octets: 1, bouts: 'x' }, choisi: true } } },
	fichiers: fichiers.map(([nom, genre, role]) => ({ chemin: nom, genre, role })),
}) as unknown as VideoDetail;

test('le choix noté, puis le rôle, puis le premier fichier qui se regarde', () => {
	const fichiers: [string, string, string | null][] = [['a.txt', 'texte', null], ['b.mp4', 'video', null], ['c.mp4', 'video', 'finale'], ['d.mp3', 'son', null]];
	assert.equal(fichierRegarde(detail('d.mp3', fichiers))?.chemin, 'd.mp3');
	assert.equal(fichierRegarde(detail('parti.mp4', fichiers))?.chemin, 'c.mp4');
	assert.equal(fichierRegarde(detail(null, fichiers.slice(0, 2)))?.chemin, 'b.mp4');
	assert.equal(fichierRegarde(detail(null, fichiers.slice(0, 1))), null);
});

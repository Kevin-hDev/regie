import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { SourceVue } from '../plateforme/contrat/SourceVue.ts';
import { nomDeDossier } from './coquille.ts';

const source = (nom: string, lieu: string): SourceVue => ({ id: lieu, nom, decoupe: 'dossier', lieu, presente: true, videos: 1, usage: 'videos', sons: 0, nouvelles: { montre: 'Vidéos de Régie', choisi: false } });

test('deux dossiers du même nom se distinguent par celui qui les contient', () => {
	const tous = [source('videos', '/Films/Cuisine/videos'), source('videos', 'D:\\Jardin\\videos'), source('Voyages', '/Films/Voyages')];
	assert.deepEqual(tous.map((une) => nomDeDossier(une, tous)), ['Cuisine / videos', 'Jardin / videos', 'Voyages']);
});

import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { VideoVue } from '../plateforme/contrat/VideoVue.ts';
import { compter } from './comptes.ts';

const video = (etape: VideoVue['etape'], retours_ouverts = 0): VideoVue => ({ id: 'v', titre: 't', source: 's', etape, fichier: 'present', mesures: null, affiche: null, retours_ouverts, sorties: [], manque: [], modifiee_le: '2026-01-01T00:00:00Z' });

test('les comptes de la barre viennent des vidéos', () => {
	const videos = [video({ type: 'a_trier' }), video({ type: 'en_cours', liste: 'l', etape: 'e' }, 2), video({ type: 'publiee' }, 1), video({ type: 'abandonnee' })];
	assert.deepEqual(compter(videos), { aTrier: 1, aFinir: 1, retours: 3, aRetoucher: 2 });
});

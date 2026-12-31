import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { VideoVue } from '../plateforme/contrat/VideoVue.ts';
import { compter } from './comptes.ts';

const video = (etape: VideoVue['etape'], retours_ouverts = 0): VideoVue => ({ id: 'v', titre: 't', source: 's', dossier: '', etape, fichier: 'present', mesures: null, affiche: null, retours_ouverts, sorties: [], manque: [], montage: false, hors_montages: false, modifiee_le: '2026-01-01T00:00:00Z' });

test('les comptes de la barre viennent des vidéos', () => {
	const prevue = { reseau: 'tiktok' as const, prevue_le: '2026-01-02T10:00:00Z', sortie_le: null, lien: '' };
	const videos = [{ ...video({ type: 'a_trier' }), sorties: [prevue, { ...prevue, reseau: 'x' as const }] }, video({ type: 'en_cours', liste: 'l', etape: 'e' }, 2), video({ type: 'publiee' }, 1), video({ type: 'abandonnee' }), { ...video({ type: 'a_trier' }), montage: true }];
	assert.deepEqual(compter([...videos, video({ type: 'en_cours', liste: 'l', etape: 'fin' })], [{ id: 'l', nom: 'L', etapes: ['e', 'fin'].map((id) => ({ id, nom: id, exigences: [] })) }]), { montages: 1, aTrier: 2, aFinir: 1, pretes: 1, programmees: 1, retours: 3, aRetoucher: 2 });
});

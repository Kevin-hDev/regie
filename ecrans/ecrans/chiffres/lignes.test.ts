import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { LigneChiffres } from '../../plateforme/contrat/LigneChiffres.ts';
import type { VideoVue } from '../../plateforme/contrat/VideoVue.ts';
import { depuis, lignesDe } from './lignes.ts';

const videos = [{ id: 'a', titre: 'Le pain' }] as VideoVue[];
const sortie = (video: string, sortie_le: string, dernier: LigneChiffres['dernier'] = null): LigneChiffres => ({ video, reseau: 'tiktok', sortie_le, dernier, releves: dernier ? 1 : 0 });

test('sans relevé, chaque mesure manque ; une vidéo disparue est passée', () => {
	const [seule, ...autres] = lignesDe([sortie('a', '2026-06-01T10:00:00Z'), sortie('partie', '2026-06-02T10:00:00Z')], videos);
	assert.equal(autres.length, 0);
	assert.deepEqual([seule.titre, seule.vues, seule.partis_avant_3_s, seule.releve_le, seule.cle], ['Le pain', null, null, null, 'a/tiktok']);
});

test('depuis : la période, ou la plus ancienne sortie, à un jour au moins', () => {
	const maintenant = Date.parse('2026-06-17T10:00:00Z');
	const lignes = lignesDe([sortie('a', '2026-01-01T10:00:00Z')], videos);
	assert.equal(depuis('30', lignes, maintenant), maintenant - 30 * 86_400_000);
	assert.equal(depuis('tout', lignes, maintenant), Date.parse('2026-01-01T10:00:00Z'));
	assert.equal(depuis('tout', [], maintenant), maintenant - 86_400_000);
});

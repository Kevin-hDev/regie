import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { Chiffres } from '../../plateforme/contrat/Chiffres.ts';
import type { LigneChiffres } from '../../plateforme/contrat/LigneChiffres.ts';
import type { VideoVue } from '../../plateforme/contrat/VideoVue.ts';
import { depuis, lignesDe } from './lignes.ts';

const videos = [{ id: 'a', titre: 'Le pain' }] as VideoVue[];
const RIEN: Chiffres = { vues: null, jaime: null, commentaires: null, partages: null, enregistrements: null, temps_moyen_s: null, partis_avant_3_s: null };
const sortie = (video: string, sortie_le: string, suite: Partial<LigneChiffres> = {}): LigneChiffres => ({ video, reseau: 'tiktok', sortie_le, dernier: null, chiffres: RIEN, releves: 0, ...suite });

test('sans relevé, chaque mesure manque ; une vidéo disparue est passée', () => {
	const [seule, ...autres] = lignesDe([sortie('a', '2026-06-01T10:00:00Z'), sortie('partie', '2026-06-02T10:00:00Z')], videos);
	assert.equal(autres.length, 0);
	assert.deepEqual([seule.titre, seule.vues, seule.partis_avant_3_s, seule.releve_le, seule.cle], ['Le pain', null, null, null, 'a/tiktok']);
});

test('chaque mesure garde sa dernière valeur notée, et dit quand elle vient d’un relevé plus ancien', () => {
	const dernier = { id: 'r2', le: '2026-06-03T10:00:00Z', par: 'utilisateur' as const, chiffres: { ...RIEN, vues: 200 } };
	const [ligne] = lignesDe([sortie('a', '2026-06-01T10:00:00Z', { dernier, chiffres: { ...RIEN, vues: 200, jaime: 12 }, releves: 2 })], videos);
	assert.deepEqual([ligne.vues, ligne.jaime, ligne.releve_le, ligne.anciennes], [200, 12, dernier.le, ['jaime']]);
});

test('depuis : la période, ou la plus ancienne sortie, à un jour au moins', () => {
	const maintenant = Date.parse('2026-06-17T10:00:00Z');
	const lignes = lignesDe([sortie('a', '2026-01-01T10:00:00Z')], videos);
	assert.equal(depuis('30', lignes, maintenant), maintenant - 30 * 86_400_000);
	assert.equal(depuis('tout', lignes, maintenant), Date.parse('2026-01-01T10:00:00Z'));
	assert.equal(depuis('tout', [], maintenant), maintenant - 86_400_000);
});

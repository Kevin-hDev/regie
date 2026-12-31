import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { ListeEtapes } from '../../plateforme/contrat/ListeEtapes.ts';
import type { VideoVue } from '../../plateforme/contrat/VideoVue.ts';
import { finDuChemin, parents, sousDossiers } from './dossiers.ts';
import { cleEtape, etapeDeCle, filtrer, garder, lireFiltres, type Vue } from './filtres.ts';
import { enjambes } from './manques.ts';

const video = (autre: Partial<VideoVue>): VideoVue => ({ id: 'v', titre: 'Été à la mer', source: 's', dossier: '', etape: { type: 'en_cours', liste: 'l', etape: 'a' }, fichier: 'present', mesures: null, affiche: null, retours_ouverts: 0, sorties: [], manque: [], montage: false, hors_montages: false, modifiee_le: '2026-01-01', ...autre });
const LISTES: ListeEtapes[] = [{ id: 'l', nom: 'L', etapes: ['a', 'b', 'c'].map((id) => ({ id, nom: id, exigences: [] })) }];

test('une étape fait l’aller-retour avec sa clé', () => {
	for (const cle of ['publiee', 'abandonnee', 'l:a']) assert.equal(cleEtape(etapeDeCle(cle)), cle);
});

test('à finir, prête ou en ligne : une seule page à la fois, et toute vidéo datée est aussi dans « Programmées »', () => {
	const sorties = [{ reseau: 'tiktok' as const, prevue_le: '2026-01-02T10:00:00Z', sortie_le: null, lien: '' }];
	const etape = (id: string) => ({ type: 'en_cours' as const, liste: 'l', etape: id });
	const parue = [{ ...sorties[0], sortie_le: '2026-01-02T10:00:00Z' }];
	const videos = [video({ id: 'nouvelle', etape: { type: 'a_trier' } }), video({ id: 'montage' }), video({ id: 'montage datee', sorties }), video({ id: 'parue', etape: etape('c'), sorties: parue }), video({ id: 'prete', etape: etape('c') }), video({ id: 'datee', etape: etape('c'), sorties }), video({ id: 'effacee', etape: etape('z') }), video({ id: 'sortie', etape: { type: 'publiee' } })];
	const dans = (vue: Vue) => videos.filter(garder(vue, LISTES)).map(({ id }) => id);
	assert.deepEqual({ aTrier: dans('a-trier'), finir: dans('finir'), pretes: dans('pretes'), programmees: dans('programmees'), publiees: dans('publiees') }, { aTrier: ['nouvelle'], finir: ['montage', 'montage datee', 'effacee'], pretes: ['prete'], programmees: ['montage datee', 'datee'], publiees: ['parue', 'sortie'] });
});

test('la recherche ignore les accents, les vues et les filtres se combinent', () => {
	const videos = [video({}), video({ id: 'w', titre: 'Autre', etape: { type: 'publiee' }, retours_ouverts: 1 })];
	const chercher = (adresse: string) => filtrer(videos, () => true, lireFiltres(new URLSearchParams(adresse))).map(({ id }) => id);
	assert.deepEqual(chercher('q=ete'), ['v']);
	assert.deepEqual(chercher('retours=oui&etape=publiee'), ['w']);
	assert.deepEqual(chercher('tri=titre'), ['w', 'v']);
});

test('on ne signale que ce qui est enjambé', () => {
	const une = video({ manque: [{ quoi: 'script', etape: 'a', maintenant: true }, { quoi: 'couverture', etape: 'b', maintenant: false }] });
	assert.deepEqual(enjambes(une, { type: 'en_cours', liste: 'l', etape: 'b' }, LISTES), ['script']);
	assert.deepEqual(enjambes(une, { type: 'publiee' }, LISTES), ['script', 'couverture']);
	assert.deepEqual(enjambes(une, { type: 'abandonnee' }, LISTES), []);
});

test('les dossiers : ceux d’au moins deux vidéos, sans étage inutile, et un nom voisin ne se confond pas', () => {
	const videos = ['p/cuisine/a', 'p/cuisine/a', 'p/cuisine/b', 'p/voyage/c', 'p/voyage/c', 'seul', 'p2/x', 'p2/x', ''].map((dossier, rang) => video({ id: `${rang}`, titre: `${rang}`, dossier }));
	assert.deepEqual(sousDossiers(videos, 's'), [{ lieu: 's/p', nombre: 5 }, { lieu: 's/p2/x', nombre: 2 }]);
	assert.deepEqual(sousDossiers(videos, 's/p'), [{ lieu: 's/p/cuisine', nombre: 3 }, { lieu: 's/p/voyage/c', nombre: 2 }]);
	// Tout au même endroit : rien à proposer.
	assert.deepEqual(sousDossiers(videos.slice(0, 2), 's'), []);
	assert.deepEqual(parents(videos, 's/p/cuisine/a'), ['s', 's/p', 's/p/cuisine']);
	const dans = (adresse: string) => filtrer(videos, () => true, lireFiltres(new URLSearchParams(adresse))).map(({ id }) => id);
	assert.deepEqual(dans('dossier=s/p&tri=dossier'), ['0', '1', '2', '3', '4']);
	assert.equal(finDuChemin('a/b/c'), '…/b/c');
	assert.equal(finDuChemin('a/b'), 'a/b');
});

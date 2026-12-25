import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { ListeEtapes } from '../../plateforme/contrat/ListeEtapes.ts';
import type { VideoVue } from '../../plateforme/contrat/VideoVue.ts';
import { cleEtape, etapeDeCle, filtrer, lireFiltres } from './filtres.ts';
import { enjambes } from './manques.ts';

const video = (autre: Partial<VideoVue>): VideoVue => ({ id: 'v', titre: 'Été à la mer', source: 's', etape: { type: 'en_cours', liste: 'l', etape: 'a' }, fichier: 'present', mesures: null, affiche: null, retours_ouverts: 0, sorties: [], manque: [], modifiee_le: '2026-01-01', ...autre });
const LISTES: ListeEtapes[] = [{ id: 'l', nom: 'L', etapes: ['a', 'b', 'c'].map((id) => ({ id, nom: id, exigences: [] })) }];

test('une étape fait l’aller-retour avec sa clé', () => {
	for (const cle of ['publiee', 'abandonnee', 'l:a']) assert.equal(cleEtape(etapeDeCle(cle)), cle);
});

test('la recherche ignore les accents, les vues et les filtres se combinent', () => {
	const videos = [video({}), video({ id: 'w', titre: 'Autre', etape: { type: 'publiee' }, retours_ouverts: 1 })];
	const chercher = (adresse: string) => filtrer(videos, ['toutes'], lireFiltres(new URLSearchParams(adresse))).map(({ id }) => id);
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

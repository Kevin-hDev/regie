import assert from 'node:assert/strict';
import { test } from 'node:test';
import { MONTAGE_MAX_S, PISTES_MAX, PLANS_MAX, SONS_MONTAGE_MAX } from '../plateforme/contrat/bornes.ts';
import type { ChangementMontage } from '../plateforme/contrat/ChangementMontage.ts';
import type { Montage } from '../plateforme/contrat/Montage.ts';
import type { Volume } from '../plateforme/contrat/Volume.ts';
import { recouper } from '../ecrans/video/pistes/volume.ts';
import { appliquer, type Empechement } from './appliquer.ts';
import { places } from './temps.ts';
import { vecteurs } from './vecteurs.ts';

type Cas = { nom: string; aimant: boolean; changements: ChangementMontage[]; plans?: { id: string; place_s: number; debut_s: number; duree_s: number }[]; sons?: Record<string, number>; refuse?: true };
const { avant, cas } = vecteurs<{ avant: Montage; cas: Cas[] }>('vecteurs-changer.json');
const [plan] = avant.plans;
const son = avant.pistes[0].parties[0];
const refus = (changements: ChangementMontage[], montage = avant) => appliquer(montage, true, changements);
const proche = (nom: string, valeur: number, attendue: number) => assert.ok(Math.abs(valeur - attendue) < 1e-9, `${nom} : ${valeur} ≠ ${attendue}`);

test('chaque changement donne ce que donne le moteur', () => {
	assert.ok(cas.length >= 26);
	for (const { nom, aimant, changements, plans, sons, refuse } of cas) {
		const copie = structuredClone(avant);
		const rendu = appliquer(avant, aimant, changements);
		assert.deepEqual(avant, copie, `${nom} : le montage de départ a bougé`);
		if (refuse) { assert.equal(typeof rendu, 'string', nom); continue; }
		assert.ok(typeof rendu !== 'string', `${nom} : ${String(rendu)}`);
		const ici = places(rendu.plans, rendu.format.images_par_s);
		assert.deepEqual(rendu.plans.map(({ id }) => id), plans!.map(({ id }) => id), nom);
		for (const [rang, { place_s, debut_s, duree_s }] of plans!.entries()) {
			proche(`${nom}, place ${rang}`, ici[rang], place_s);
			proche(`${nom}, début ${rang}`, rendu.plans[rang].debut_s, debut_s);
			proche(`${nom}, durée ${rang}`, rendu.plans[rang].duree_s, duree_s);
		}
		const parties = rendu.pistes.flatMap((piste) => piste.parties);
		for (const [id, debut] of Object.entries(sons!)) proche(`${nom}, son ${id}`, parties.find((partie) => partie.id === id)!.debut_s, debut);
	}
});

test('une ligne de volume se recoupe comme dans le moteur', () => {
	const { cas: recoupes } = vecteurs<{ cas: { nom: string; volume: Volume; de_s: number; a_s: number | null; attendu: Volume }[] }>('vecteurs-recouper.json');
	assert.ok(recoupes.length >= 9);
	for (const { nom, volume, de_s, a_s, attendu } of recoupes) assert.deepEqual(recouper(volume, de_s, a_s ?? undefined), attendu, nom);
});

test('ce que le moteur refuserait ne se montre pas', () => {
	const sorte = 'bruitage' as const;
	const beaucoup = (combien: number, un: (rang: number) => ChangementMontage[]) => Array.from({ length: combien }, (_, rang) => un(rang)).flat();
	const attendus: [Empechement, ChangementMontage[]][] = [
		['introuvable', [{ quoi: 'retirer_plan', id: 'absent' }]],
		['introuvable', [{ quoi: 'retirer_son', id: 'absent' }]],
		['introuvable', [{ quoi: 'poser_son', piste: 'absente', son }]],
		['introuvable', [{ quoi: 'poser_plan', plan: { ...plan, media: 'absent' }, rang: null }]],
		['trop_loin', [{ quoi: 'poser_plan', plan: { ...plan, debut_s: 58 }, rang: null }]],
		['sert_encore', [{ quoi: 'retirer_media', id: 'film' }]],
		['mauvais_genre', [{ quoi: 'poser_plan', plan: { ...plan, id: 'n', media: 'air' }, rang: null }]],
		['mauvais_genre', [{ quoi: 'poser_son', piste: 'pv', son: { ...son, id: 'n', morceau: 'photo' } }]],
		['reserve_a_la_musique', [{ quoi: 'poser_son', piste: 'pv', son: { ...son, vitesse: 2 } }]],
		['reserve_a_la_musique', [{ quoi: 'poser_son', piste: 'pv', son: { ...son, baisse_db: 6 } }]],
		['trop_de_plans', beaucoup(PLANS_MAX, (rang) => [{ quoi: 'poser_plan', plan: { ...plan, id: `n${rang}`, duree_s: 0.1 }, rang: null }])],
		['trop_de_sons', beaucoup(SONS_MONTAGE_MAX, (rang) => [{ quoi: 'poser_son', piste: 'pb', son: { ...son, id: `n${rang}` } }])],
		['trop_de_sons', beaucoup(PISTES_MAX, (rang) => [{ quoi: 'poser_piste', id: `p${rang}`, sorte, coupee: false }, { quoi: 'poser_son', piste: `p${rang}`, son: { ...son, id: `n${rang}` } }])],
		['trop_long', [{ quoi: 'poser_plan', plan: { ...plan, id: 'n', media: 'photo', duree_s: MONTAGE_MAX_S }, rang: null }]],
	];
	for (const [rang, [attendu, changements]] of attendus.entries()) assert.equal(refus(changements), attendu, `cas ${rang}`);
});

test('ce qui ne sert plus s’en va, sauf un fichier que l’utilisateur a apporté', () => {
	const rendu = appliquer(avant, true, [{ quoi: 'retirer_son', id: 'm' }, { quoi: 'poser_piste', id: 'vide', sorte: 'voix', coupee: false }]);
	assert.ok(typeof rendu !== 'string');
	assert.deepEqual(rendu.pistes.map(({ id }) => id), ['pv', 'pb']);
	assert.deepEqual(rendu.medias.map(({ id }) => id), ['film', 'photo', 'notes', 'pas']);
});

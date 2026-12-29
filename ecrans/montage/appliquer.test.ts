import assert from 'node:assert/strict';
import { test } from 'node:test';
import { IMAGES_DESSUS_MAX, MONTAGE_MAX_S, PISTES_MAX, PLANS_MAX, SONS_MONTAGE_MAX, TEXTES_MAX } from '../plateforme/contrat/bornes.ts';
import type { ChangementMontage } from '../plateforme/contrat/ChangementMontage.ts';
import type { Dessus } from '../plateforme/contrat/Dessus.ts';
import type { Montage } from '../plateforme/contrat/Montage.ts';
import type { Mouvement } from '../plateforme/contrat/Mouvement.ts';
import type { Plan } from '../plateforme/contrat/Plan.ts';
import type { Volume } from '../plateforme/contrat/Volume.ts';
import { recouper } from '../ecrans/video/pistes/volume.ts';
import { appliquer, type Empechement } from './appliquer.ts';
import { dureeDe, dureeMesuree, places } from './temps.ts';
import { vecteurs } from './vecteurs.ts';

type Attendu = { id: string; place_s: number; debut_s: number; duree_s: number; mouvement?: Mouvement; transition_s?: number };
type Cas = {
	nom: string; aimant: boolean; changements: ChangementMontage[]; refuse?: true; plans?: Attendu[]; sons?: Record<string, number>;
	dessus?: Pick<Dessus, 'id' | 'debut_s' | 'duree_s'>[]; phrases?: Record<string, string[]>; hauteur?: number; duree_s?: number;
	pistes?: Record<string, string[]>; durees?: Record<string, number>;
};
const { avant, cas } = vecteurs<{ avant: Montage; cas: Cas[] }>('vecteurs-changer.json');
const [plan] = avant.plans;
const son = avant.pistes[0].parties[0];
const refus = (changements: ChangementMontage[], montage = avant) => appliquer(montage, true, changements);
const proche = (nom: string, valeur: number, attendue: number) => assert.ok(Math.abs(valeur - attendue) < 1e-9, `${nom} : ${valeur} ≠ ${attendue}`);

test('chaque changement donne ce que donne le moteur', () => {
	assert.ok(cas.length >= 77);
	for (const { nom, aimant, changements, refuse, plans, sons, dessus = [], phrases = {}, hauteur = 0.18, duree_s: duree, pistes, durees = {} } of cas) {
		const copie = structuredClone(avant);
		const rendu = appliquer(avant, aimant, changements);
		assert.deepEqual(avant, copie, `${nom} : le montage de départ a bougé`);
		if (refuse) { assert.equal(typeof rendu, 'string', nom); continue; }
		assert.ok(typeof rendu !== 'string', `${nom} : ${String(rendu)}`);
		const ici = places(rendu.plans, rendu.format.images_par_s);
		assert.deepEqual(rendu.plans.map(({ id }) => id), plans!.map(({ id }) => id), nom);
		for (const [rang, { place_s, debut_s, duree_s, mouvement, transition_s = 0 }] of plans!.entries()) {
			const pose: Plan = rendu.plans[rang];
			proche(`${nom}, place ${rang}`, ici[rang], place_s);
			proche(`${nom}, début ${rang}`, pose.debut_s, debut_s);
			proche(`${nom}, durée ${rang}`, pose.duree_s, duree_s);
			proche(`${nom}, transition ${rang}`, pose.transition?.duree_s ?? 0, transition_s);
			assert.equal(pose.mouvement === null, mouvement === undefined, nom);
			proche(`${nom}, mouvement ${rang}`, pose.mouvement?.de ?? 0, mouvement?.de ?? 0);
			proche(`${nom}, mouvement ${rang}`, pose.mouvement?.a ?? 0, mouvement?.a ?? 0);
		}
		const parties = rendu.pistes.flatMap((piste) => piste.parties);
		for (const [id, debut] of Object.entries(sons!)) proche(`${nom}, son ${id}`, parties.find((partie) => partie.id === id)!.debut_s, debut);
		for (const [id, voulue] of Object.entries(durees)) proche(`${nom}, durée du son ${id}`, parties.find((partie) => partie.id === id)!.duree_s!, voulue);
		if (pistes) assert.deepEqual(Object.fromEntries(rendu.pistes.map((piste) => [piste.id, piste.parties.map(({ id }) => id)])), pistes, nom);
		assert.deepEqual(rendu.dessus.map(({ id }) => id), dessus.map(({ id }) => id), nom);
		for (const [rang, { debut_s, duree_s }] of dessus.entries()) {
			proche(`${nom}, début de ${rang}`, rendu.dessus[rang].debut_s, debut_s);
			proche(`${nom}, durée de ${rang}`, rendu.dessus[rang].duree_s, duree_s);
		}
		assert.deepEqual(Object.fromEntries(rendu.sous_titres.medias.map((un) => [un.media, un.phrases.map(({ id }) => id)])), phrases, nom);
		assert.equal(rendu.sous_titres.hauteur, hauteur, nom);
		if (duree !== undefined) proche(`${nom}, durée`, dureeDe(rendu, dureeMesuree(rendu)), duree);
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
	const texte = (rang: number, contenu: Dessus['contenu'] = { sorte: 'texte', texte: 'Semer', style: avant.sous_titres.style }): ChangementMontage[] =>
		[{ quoi: 'poser_dessus', dessus: { id: `d${rang}`, debut_s: 0, duree_s: 1, x: 0, y: 0, rotation: 0, opacite: 1, arrivee: 'aucune', depart: 'aucune', contenu }, rang: null }];
	const image = (rang: number, media = 'photo') => texte(rang, { sorte: 'media', media, depart_s: 0, largeur: 0.5 });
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
		['trop_de_dessus', beaucoup(TEXTES_MAX + 1, texte)],
		['trop_de_dessus', beaucoup(IMAGES_DESSUS_MAX + 1, (rang) => image(rang))],
		['introuvable', image(0, 'absent')],
		['mauvais_genre', image(0, 'air')],
		['sert_encore', [...image(0), { quoi: 'retirer_media', id: 'photo' }]],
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

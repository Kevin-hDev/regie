import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { Alerte } from '../../../plateforme/contrat/Alerte.ts';
import type { ElementVu } from '../../../plateforme/contrat/ElementVu.ts';
import type { Piste } from '../../../plateforme/contrat/Piste.ts';
import * as T from '../../../textes/musique.ts';
import type { Cadre } from '../pistes/montage.ts';
import { aSavoir } from './avant.ts';

const cadre: Cadre = { dureeS: 60, dureeDe: () => 100 };
const piste = (id: string, morceau: string, debut_s = 0, duree_s: number | null = null, coupee = false): Piste =>
	({ id: `p${id}`, coupee, parties: [{ id, morceau, debut_s, depart_s: 0, duree_s, vitesse: 1, garder_hauteur: true, volume: -19, fondu_debut_s: 0, fondu_fin_s: 0 }] });
const element = (id: string, titre: string, ...alertes: Alerte[]) => [id, { id, titre, alertes } as unknown as ElementVu] as const;
const morceaux = new Map([element('clair', 'Matin clair'), element('pluie', 'Pluie fine', { type: 'non_commercial' }, { type: 'sans_preuve' }), element('perdu', 'Vent du soir', { type: 'fichier_absent' })]);
const dit = (pistes: Piste[], suite: { deja?: string[]; retires?: string[] } = {}) => aSavoir({ pistes, deja: [], morceaux, retires: [], ...suite }, cadre);

test('une musique en règle qui couvre la vidéo ne demande rien', () => {
	assert.deepEqual(dit([piste('a', 'clair')]), []);
	assert.deepEqual(dit([]), []);
});

test('un morceau manquant est nommé, passe avant le reste et retient la pose', () => {
	const [premiere, ...suite] = dit([piste('a', 'pluie'), piste('b', 'perdu')]);
	assert.equal(premiere.empeche, T.MORCEAU_MANQUANT);
	assert.equal(premiere.partie, 'b');
	assert.match(premiere.texte, /Vent du soir/);
	assert.deepEqual(suite.map(({ empeche }) => empeche), [undefined, undefined]);
});

test('un morceau retiré de la bibliothèque, ou que rien ne décrit, retient la pose', () => {
	assert.deepEqual(dit([piste('a', 'clair')], { retires: ['clair'] }).map(({ texte, partie }) => [texte, partie]), [[T.RETIRE, 'a']]);
	assert.equal(dit([piste('a', 'inconnu')])[0].empeche, T.MORCEAU_MANQUANT);
});

test('une licence se dit une seule fois par morceau, dans la vidéo comme sur les pistes', () => {
	assert.equal(dit([piste('a', 'pluie', 0, 30), piste('b', 'pluie', 30, 30)]).length, 2);
	assert.equal(dit([], { deja: ['pluie'] }).length, 2);
});

test('une musique trop courte, tardive ou muette se dit ; muette, elle ne se pose pas', () => {
	assert.deepEqual(dit([piste('a', 'clair', 0, 40)]).map(({ texte }) => texte), [T.finitAvant(40)]);
	assert.deepEqual(dit([piste('a', 'clair'), piste('b', 'clair', 60, 10)]).map(({ cle, partie }) => [cle, partie]), [['tardive', 'b']]);
	assert.deepEqual(dit([piste('a', 'clair', 0, null, true)]).map(({ empeche }) => empeche), [T.RIEN_A_ENTENDRE]);
});

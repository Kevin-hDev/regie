import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { Dessus } from '../../../plateforme/contrat/Dessus.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import type { MediaMontage } from '../../../plateforme/contrat/MediaMontage.ts';
import type { Montage } from '../../../plateforme/contrat/Montage.ts';
import { appliquer } from '../../../montage/appliquer.ts';
import { neuf as dessusNeuf } from '../dessus/reglerDessus.ts';
import { couperGroupe, cibles, voisin } from './gestes.ts';
import { coller, copier, dupliquerGroupe, supprimerGroupe, type Copie, type RaisonGroupe, type VouluGroupe } from './gestesGroupe.ts';
import { basculer } from './groupe.ts';
import { montageJoue, pisteJouee, planJoue, sonJoue } from './montageJoue.ts';

const texte = (id: Id, debut_s: number): Dessus => ({ ...dessusNeuf({ sorte: 'texte', texte: 'Semis de mars', style: montageJoue().sous_titres.style }, debut_s, 30, 2), id });
const montage = montageJoue({
	pistes: [pisteJouee('v', 'voix', sonJoue('v1', 1, 2), sonJoue('v2', 5, 3)), pisteJouee('mu', 'musique', sonJoue('mus', 0, 15))],
	dessus: [texte('t1', 1), texte('t2', 6)],
});
const compteur = () => { let rang = 0; return () => `n${rang++}`; };
function fait(voulu: VouluGroupe | RaisonGroupe, de: Montage = montage): Montage {
	assert.ok(typeof voulu !== 'string', `${voulu}`);
	const apres = appliquer({ ...de, medias: [...de.medias, ...(voulu.medias ?? [])] }, true, voulu.changements);
	assert.ok(typeof apres !== 'string', `${apres}`);
	return apres;
}
const copie = (voulu: Copie | RaisonGroupe): Copie => { assert.ok(typeof voulu !== 'string', `${voulu}`); return voulu; };
const choisisDe = (voulu: VouluGroupe | RaisonGroupe) => (typeof voulu === 'string' ? voulu : voulu.choisi);
/** « ce que c'est : son début, sa piste ». */
const ou = (de: Montage, ...ids: Id[]) => ids.map((id) => { const un = cibles(de).find((cible) => cible.id === id); return un === undefined ? null : `${Math.round(un.debutS * 100) / 100}${un.genre === 'son' ? ` ${un.piste}` : ''}`; });

test('ajouter et retirer du choix ; une transition ne va dans aucun groupe', () => {
	assert.deepEqual(basculer(['a', 'v1'], 't1'), ['a', 'v1', 't1']);
	assert.deepEqual(basculer(['a', 'v1'], 'a'), ['v1']);
	assert.deepEqual(basculer(['a', 'v1'], 'transition:a'), ['transition:a']);
	assert.deepEqual(basculer(['transition:a'], 'b'), ['b']);
});

test('supprimer un groupe : plans, sons et textes en une fois, le reste suit son image', () => {
	const apres = fait(supprimerGroupe(montage, new Set(['a', 'v1', 't2'])));
	assert.deepEqual([apres.plans.map(({ id }) => id), ou(apres, 'v1', 'v2', 't1', 't2')], [['b', 'c'], [null, '1 v', '0', null]]);
	assert.equal(supprimerGroupe(montage, new Set(['parti'])), 'choisir_dabord');
});

test('une phrase montrée deux fois ne se retire qu’une fois', () => {
	const phrase = { id: 'p', debut_s: 0, fin_s: 2, mots: [{ debut_s: 0, fin_s: 2, texte: 'Paille' }], corrigee: false };
	const lue = montageJoue({ plans: [planJoue('a', 'm'), planJoue('b', 'm')], sous_titres: { ...montage.sous_titres, medias: [{ media: 'm', phrases: [phrase] }] } });
	assert.equal(cibles(lue).filter(({ id }) => id === 'm/p').length, 2);
	assert.deepEqual(fait(supprimerGroupe(lue, new Set(['a', 'm/p'])), lue).sous_titres.medias, []);
	assert.equal(copier(lue, new Set(['m/p'])), 'suit_la_voix');
});

test('copier puis coller garde les écarts, les plans à la coupe la plus proche', () => {
	const garde = copie(copier(montage, new Set(['b', 'v2', 't2'])));
	const voulu = coller(montage, true, garde, 14, compteur());
	const apres = fait(voulu);
	assert.deepEqual(choisisDe(voulu), ['n0', 'n1', 'n2']);
	assert.deepEqual(apres.plans.map(({ id }) => id), ['a', 'b', 'c', 'n0']);
	// b commence à 4 : v2 une seconde après lui, t2 deux secondes après.
	assert.deepEqual(ou(apres, 'n0', 'n1', 'n2'), ['15', '17', '16 v']);
	assert.deepEqual(ou(apres, 'b', 'v2', 't2'), ou(montage, 'b', 'v2', 't2'));
});

test('coller sans plan : le premier va au trait, sur une autre piste si la place est prise, jamais avant 0', () => {
	const garde = copie(copier(montage, new Set(['v1', 't2'])));
	assert.deepEqual(ou(fait(coller(montage, true, garde, 9, compteur())), 'n1', 'n0'), ['9 v', '14']);
	assert.deepEqual(ou(fait(coller(montage, true, garde, 4, compteur())), 'n1', 'n0'), ['4 n2', '9']);
	// Le son précède le plan de trois secondes : collé tout au début, il s'arrête à 0.
	const devant = copie(copier(montage, new Set(['b', 'v1'])));
	assert.deepEqual(ou(fait(coller(montage, true, devant, 0, compteur())), 'n0', 'n1').map((la) => la?.split(' ')[0]), ['0', '0']);
	assert.equal(coller({ ...montage, video: 'autre' }, true, garde, 0), 'autre_montage');
});

test('un son de la bibliothèque se recolle après avoir été coupé', () => {
	const air: MediaMontage = { ...montage.medias[3], id: 'air', origine: { type: 'bibliotheque' } };
	const avec = montageJoue({ medias: [...montage.medias, air], pistes: [pisteJouee('mu', 'musique', sonJoue('x', 0, 5, { morceau: 'air' }))] });
	const garde = copie(copier(avec, new Set(['x', 'a'])));
	const sans = fait(supprimerGroupe(avec, new Set(['x'])), avec);
	assert.equal(sans.medias.some(({ id }) => id === 'air'), false);
	assert.deepEqual(ou(fait(coller(sans, true, garde, 0, compteur()), sans), 'n1'), ['0 n2']);
});

test('dupliquer un groupe : les copies le suivent, les écarts restent', () => {
	const voulu = dupliquerGroupe(montage, true, new Set(['a', 'b', 'v1', 'v2', 't2']), compteur());
	const apres = fait(voulu);
	assert.deepEqual(apres.plans.map(({ id }) => id), ['a', 'b', 'n0', 'n1', 'c']);
	assert.deepEqual(ou(apres, 'n0', 'n3', 'n4', 'n2'), ['10', '11 v', '15 v', '16']);
	const sansPlan = fait(dupliquerGroupe(montage, true, new Set(['v1', 'v2']), compteur()));
	assert.deepEqual(ou(sansPlan, 'n0', 'n1'), ['8 v', '12 v']);
	assert.equal(dupliquerGroupe(montage, true, new Set(['mus']), compteur()), 'apres_la_fin');
});

test('un son choisi plus loin que les plans : sa copie ne tombe pas sur lui', () => {
	const apres = fait(dupliquerGroupe(montage, true, new Set(['a', 'v2']), compteur()));
	assert.deepEqual([apres.plans.map(({ id }) => id), ou(apres, 'v2', 'n1')], [['a', 'b', 'n0', 'c'], ['5 v', '15 v']]);
});

test('une transition se copie avec son plan suivant ; la dernière passe à la copie', () => {
	const fondu = { sorte: 'fondu', duree_s: 0.4 } as const;
	const enFondu = montageJoue({ plans: [planJoue('a', 'm', { transition: fondu }), planJoue('b', 'm', { transition: fondu }), planJoue('c', 'photo')] });
	const transitions = (de: Montage) => de.plans.map(({ id, transition }) => `${id}${transition === null ? '' : '~'}`).join(' ');
	assert.equal(transitions(fait(dupliquerGroupe(enFondu, true, new Set(['a', 'b']), compteur()), enFondu)), 'a~ b n0~ n1~ c');
	assert.equal(transitions(fait(coller(enFondu, true, copie(copier(enFondu, new Set(['a', 'b']))), 0, compteur()), enFondu)), 'n0~ n1 a~ b~ c');
});

test('couper un groupe : ceux qui sont sous le trait, et leurs moitiés de droite sont choisies', () => {
	const voulu = couperGroupe(montage, new Set(['a', 'b', 'v2', 't2']), 7, compteur());
	assert.deepEqual(choisisDe(voulu), ['n0', 'n1', 'n2']);
	assert.deepEqual(ou(fait(voulu), 'n0', 'n1', 'n2'), ['7', '7 v', '7']);
	assert.deepEqual(choisisDe(couperGroupe(montage, new Set(['a', 'v1']), 7, compteur())), 'n0');
});

test('le clavier va sur ce qui reste, pas sur un autre du groupe retiré', () => {
	assert.equal(voisin(montage, 'a', new Set(['a', 'b'])), 'c');
	assert.equal(voisin(montage, 'c', new Set(['b', 'c'])), 'a');
	assert.equal(voisin(montage, 'v1', new Set(['v1', 'v2', 'a'])), 'b');
});

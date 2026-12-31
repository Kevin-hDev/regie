import assert from 'node:assert/strict';
import { test } from 'node:test';
import { CADENCES } from '../plateforme/contrat/bornes.ts';
import type { Dessus } from '../plateforme/contrat/Dessus.ts';
import type { Montage } from '../plateforme/contrat/Montage.ts';
import { calee, coupeProche, dureeDe, dureeMesuree, dureeTransition, imageVue, instantDuMedia, places, planA, plusCourt } from './temps.ts';
import { vecteurs } from './vecteurs.ts';

// Trois plans de 4, 6 et 5 s, à 30 images par seconde.
const { avant } = vecteurs<{ avant: Montage }>('vecteurs-changer.json');
const [a, b, c] = avant.plans;

test('les places s’additionnent en images, sans dériver', () => {
	assert.deepEqual(places(avant.plans, 30), [0, 4, 10]);
	const courts = Array.from({ length: 300 }, () => ({ ...a, duree_s: 0.1 }));
	assert.equal(places(courts, 30)[299], 29.9);
	assert.equal(calee(0.01, 30), 0.1);
	assert.equal(calee(0.01, 24), 0.125);
	assert.deepEqual(CADENCES.map(plusCourt), [3, 3, 3, 5, 6]);
});

test('une image reste à l’écran jusqu’à la suivante, malgré les traces de calcul', () => {
	assert.equal(imageVue(0.0999999999, 30), 3);
	assert.equal(imageVue(0.1332, 30), 3);
	assert.equal(imageVue(0.1 + 0.2, 30), 9);
});

test('à la place exacte d’une coupe, c’est le plan de droite', () => {
	assert.deepEqual(planA(avant, 4), { plan: b, rang: 1, place: 4 });
	assert.deepEqual(planA(avant, 4 - 1 / 30), { plan: a, rang: 0, place: 0 });
	assert.deepEqual(planA(avant, 14.99), { plan: c, rang: 2, place: 10 });
	assert.equal(planA(avant, 15), null);
	assert.equal(planA({ ...avant, plans: [] }, 0), null);
	assert.equal(planA(avant, -1), null);
});

test('la coupe la plus proche, bouts compris', () => {
	assert.deepEqual(coupeProche(avant, 5), { rang: 1, place: 4 });
	assert.deepEqual(coupeProche(avant, 7), { rang: 1, place: 4 });
	assert.deepEqual(coupeProche(avant, 7.1), { rang: 2, place: 10 });
	assert.deepEqual(coupeProche(avant, 99), { rang: 3, place: 15 });
	assert.deepEqual(coupeProche({ ...avant, plans: [] }, 3), { rang: 0, place: 0 });
});

test('un montage dure jusqu’au dernier plan, voix, bruitage, texte ou image ; la musique ne compte que seule', () => {
	assert.equal(dureeDe(avant, dureeMesuree(avant)), 15);
	const sansPlan = { ...avant, plans: [], pistes: avant.pistes.filter(({ id }) => id === 'pv') };
	assert.equal(dureeDe(sansPlan, dureeMesuree(avant)), 8);
	assert.equal(dureeDe({ ...sansPlan, pistes: [] }, dureeMesuree(avant)), 0);
	const image = { ...a, duree_s: 3, transition: null };
	assert.equal(dureeDe({ ...sansPlan, plans: [image] }, dureeMesuree(avant)), 8, 'une image posée ne raccourcit pas la voix');
	const musique = avant.pistes.filter(({ sorte }) => sorte === 'musique');
	assert.ok(musique.length > 0 && dureeDe({ ...sansPlan, pistes: musique }, dureeMesuree(avant)) > 3);
	assert.equal(dureeDe({ ...sansPlan, plans: [image], pistes: musique }, dureeMesuree(avant)), 3, 'la musique accompagne');
	const texte: Dessus = { id: 't', debut_s: 7, duree_s: 2, x: 0, y: 0, rotation: 0, opacite: 1, arrivee: 'aucune', depart: 'aucune', contenu: { sorte: 'texte', texte: 'Semer', style: avant.sous_titres.style } };
	assert.equal(dureeDe({ ...sansPlan, dessus: [texte] }, dureeMesuree(avant)), 9);
});

test('l’instant dans le média passe la milliseconde d’avance', () => {
	assert.ok(Math.abs(instantDuMedia(b, 4, 5) - 11.001) < 1e-9);
	assert.ok(Math.abs(instantDuMedia({ ...b, vitesse: 2 }, 4, 5) - 12.001) < 1e-9);
});

test('une transition ne dépasse aucun de ses deux plans, et le dernier n’en a pas', () => {
	const fondu = { sorte: 'fondu' as const, duree_s: 2 };
	const court = { ...b, duree_s: 1.5 };
	const suite = (...plans: Montage['plans']) => ({ ...avant, plans });
	assert.equal(dureeTransition(suite({ ...a, transition: fondu }, b), 0), 2);
	assert.equal(dureeTransition(suite({ ...a, transition: fondu }, court), 0), 1.5);
	assert.equal(dureeTransition(suite({ ...court, transition: fondu }, a), 0), 1.5);
	assert.equal(dureeTransition(suite(a, b), 0), 0);
	assert.equal(dureeTransition(suite(a, { ...b, transition: fondu }), 1), 0);
});

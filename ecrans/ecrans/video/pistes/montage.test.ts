import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { Partie } from '../../../plateforme/contrat/Partie.ts';
import type { Piste } from '../../../plateforme/contrat/Piste.ts';
import { gainA } from '../../../son/mixage.ts';
import { ajouter, basculerLeSon, couper, deplacer, dupliquer, etendueDe, modifier, remplacer, rogner, sansVides, supprimer, trouver, type Cadre, type Calcul, type EtatPistes, type Resultat } from './montage.ts';
import { tirer } from './tirer.ts';

const cadre: Cadre = { dureeS: 60, dureeDe: () => 100 };
const partie = (id: string, debut_s: number, duree_s: number | null = 10, reste: Partial<Partie> = {}): Partie =>
	({ id, morceau: 'm', debut_s, depart_s: 0, duree_s, vitesse: 1, garder_hauteur: true, volume: -19, fondu_debut_s: 0, fondu_fin_s: 0, ...reste });
const piste = (id: string, ...parties: Partie[]): Piste => ({ id, coupee: false, parties });
const reussi = (resultat: Resultat): EtatPistes => { assert.notEqual(typeof resultat, 'string', String(resultat)); return resultat as EtatPistes; };
const lue = (montage: EtatPistes, id: string) => trouver(montage.pistes, id)!.partie;
const places = ({ pistes }: { pistes: Piste[] }) => pistes.map(({ parties }) => parties.map(({ id, debut_s }) => `${id}@${debut_s}`).join(' '));
const soixante = (): Piste[] => Array.from({ length: 6 }, (_, p) => piste(`p${p}`, ...Array.from({ length: 10 }, (_, n) => partie(`${p}-${n}`, n * 5, 5))));

test('le premier morceau commence avec la vidéo, les suivants au trait dans leur piste', () => {
	const un = reussi(ajouter([], 'm', 12, cadre));
	const { id, ...reglee } = un.pistes[0].parties[0];
	assert.equal(un.choisi, id);
	assert.deepEqual(reglee, { morceau: 'm', debut_s: 0, depart_s: 0, duree_s: null, vitesse: 1, garder_hauteur: true, volume: -19, fondu_debut_s: 0, fondu_fin_s: 1.5 });
	const deux = reussi(ajouter(un.pistes, 'm', 12.34567, cadre));
	assert.deepEqual(deux.pistes.map(({ parties }) => parties[0].debut_s), [0, 12.346]);
	assert.equal(new Set(deux.pistes.flatMap(({ id: laPiste, parties }) => [laPiste, parties[0].id])).size, 4);
	// Au-delà de la fin, il en reste de quoi l'entendre.
	assert.equal(reussi(ajouter(un.pistes, 'm', 99, cadre)).pistes[1].parties[0].debut_s, 59.9);
});

test('60 morceaux et 8 pistes au plus', () => {
	const presque = supprimer(soixante(), '5-9').pistes;
	const pleine = reussi(ajouter(presque, 'm', 3, cadre)).pistes;
	assert.equal(pleine.flatMap(({ parties }) => parties).length, 60);
	assert.equal(ajouter(pleine, 'm', 3, cadre), 'trop_de_morceaux');
	assert.equal(dupliquer(pleine, '0-0', 3, cadre), 'trop_de_morceaux');
	assert.equal(couper(pleine, '0-0', 2, cadre), 'trop_de_morceaux');
	const sept = Array.from({ length: 7 }, (_, n) => piste(`p${n}`, partie(`a${n}`, 0), partie(`b${n}`, 20)));
	const huit = reussi(ajouter(sept, 'm', 3, cadre)).pistes;
	assert.equal(huit.length, 8);
	assert.equal(ajouter(huit, 'm', 3, cadre), 'trop_de_pistes');
	assert.equal(deplacer(huit, 'a0', 0, 8, cadre), 'trop_de_pistes');
});

test('un morceau change de piste, et la piste vidée part au lâcher', () => {
	const pistes = [piste('p', partie('a', 0)), piste('q', partie('b', 20))];
	const pendant = reussi(deplacer(pistes, 'a', 40, 1, cadre));
	assert.deepEqual(places(pendant), ['', 'b@20 a@40']);
	assert.deepEqual(places(sansVides(pendant)), ['b@20 a@40']);
	assert.equal(pendant.ailleurs, false);
	const sortie = reussi(deplacer([piste('p', partie('a', 0), partie('b', 20))], 'b', 20, 1, cadre, 'neuve'));
	assert.deepEqual(sortie.pistes.map(({ id }) => id), ['p', 'neuve']);
	// Seul dans sa piste, le sortir vers une nouvelle ne changerait rien.
	assert.deepEqual(places(reussi(deplacer(pistes, 'a', 3, 2, cadre))), ['a@3', 'b@20']);
});

test('un morceau n’en contient jamais un autre : il va ailleurs, et le geste le dit', () => {
	const pistes = [piste('p', partie('a', 0, 5), partie('b', 20, 30))];
	const dessus = reussi(deplacer(pistes, 'a', 25, 0, cadre));
	assert.deepEqual([places(dessus), dessus.ailleurs], [['b@20', 'a@25'], true]);
	const chevauche = reussi(deplacer(pistes, 'a', 17, 0, cadre));
	assert.deepEqual([places(chevauche), chevauche.ailleurs], [['a@17 b@20'], false]);
	// Plus lent, il s'allonge jusqu'à recouvrir son voisin.
	const lent = reussi(modifier([piste('p', partie('a', 0, null, { depart_s: 92, morceau: 'm' }), partie('b', 9, 2))], 'a', { vitesse: 0.7 }, cadre));
	assert.deepEqual([places(lent), lent.ailleurs], [['b@9', 'a@0'], true]);
	const volume = reussi(modifier(pistes, 'a', { volume: -5 }, cadre));
	assert.deepEqual([places(volume), volume.ailleurs], [['a@0 b@20'], undefined]);
});

test('un bout se tire dans le son d’origine, et s’arrête avant de recouvrir un voisin', () => {
	const pistes = [piste('p', partie('a', 10, 10, { depart_s: 4, fondu_debut_s: 1 }), partie('b', 30, 10))];
	const debut = lue(rogner(pistes, 'a', 'debut', 0, cadre), 'a');
	assert.deepEqual([debut.debut_s, debut.depart_s, debut.duree_s], [6, 0, 14]);
	assert.equal(lue(rogner(pistes, 'a', 'debut', 50, cadre), 'a').duree_s, 0.1);
	assert.equal(lue(rogner(pistes, 'a', 'fin', 0, cadre), 'a').duree_s, 0.1);
	assert.equal(lue(rogner(pistes, 'a', 'fin', 99, cadre), 'a').duree_s, 29.9);
	assert.equal(lue(rogner(pistes, 'b', 'debut', 0, cadre), 'b').debut_s, 30, 'son départ est déjà au début du son');
	// La vidéo finit à 60 : le début tiré ne raccourcit pas ce qui se cache après elle.
	assert.equal(lue(rogner([piste('p', partie('a', 50, 30))], 'a', 'debut', 55, cadre), 'a').duree_s, 25);
	const b = lue(rogner(pistes, 'b', 'fin', 99, cadre), 'b');
	assert.equal(b.duree_s, null, 'jusqu’au bout de la vidéo');
	const court: Cadre = { dureeS: 60, dureeDe: () => 12 };
	assert.equal(lue(rogner([piste('p', partie('a', 10, 5))], 'a', 'fin', 40, court), 'a').duree_s, null, 'jusqu’au bout du son');
});

test('couper ne change rien au son', () => {
	const entiere = partie('a', 5, 20, { depart_s: 3, vitesse: 1.1, volume: [{ t: 0, db: -30 }, { t: 20, db: -10 }], fondu_debut_s: 2, fondu_fin_s: 2 });
	const coupee = reussi(couper([piste('p', entiere)], 'a', 13.37, cadre));
	const [gauche, droite] = coupee.pistes[0].parties;
	assert.equal(coupee.choisi, droite.id);
	assert.equal(gauche.id, 'a');
	assert.deepEqual([gauche.duree_s, droite.debut_s, droite.duree_s, droite.depart_s], [8.37, 13.37, 11.63, 12.207]);
	const bornee = (une: Partie) => ({ ...une, fin_s: etendueDe(une, cadre).fin });
	for (const t of [6, 10, 13.36, 13.375, 14, 22, 24.5]) {
		const avant = gainA([bornee(entiere)], 0, t);
		const apres = gainA([gauche, droite].map(bornee), 0, t) + gainA([gauche, droite].map(bornee), 1, t);
		assert.ok(Math.abs(avant - apres) < 2e-3 * avant, `à ${t} s : ${avant} puis ${apres}`);
	}
});

test('couper est refusé dans un fondu, un croisement, ou trop près d’un bout', () => {
	const pistes = [piste('p', partie('a', 0, 10, { fondu_debut_s: 2, fondu_fin_s: 1 }), partie('b', 15, 10), partie('c', 24, 10))];
	assert.equal(couper(pistes, 'a', 1.99, cadre), 'dans_un_fondu');
	assert.equal(couper(pistes, 'a', 9.01, cadre), 'dans_un_fondu');
	for (const instant of [2, 2.01, 8.99, 9]) assert.equal(reussi(couper(pistes, 'a', instant, cadre)).pistes[0].parties.length, 4, `à ${instant} s`);
	assert.equal(couper(pistes, 'b', 24.5, cadre), 'dans_un_fondu');
	assert.equal(couper(pistes, 'b', 15.05, cadre), 'hors_du_morceau');
	assert.equal(couper(pistes, 'b', 40, cadre), 'hors_du_morceau');
	assert.equal(couper([piste('p', partie('a', 0, 0.1))], 'a', 0.05, cadre), 'hors_du_morceau');
	assert.equal(reussi(couper([piste('p', partie('a', 0, 0.2))], 'a', 0.1, cadre)).pistes[0].parties.length, 2);
});

test('la copie suit l’original, ou va au trait quand il n’y a plus de place', () => {
	const suite = reussi(dupliquer([piste('p', partie('a', 5))], 'a', 40, cadre));
	assert.deepEqual(suite.pistes[0].parties.map(({ debut_s }) => debut_s), [5, 15]);
	assert.notEqual(suite.choisi, 'a');
	const prise = reussi(dupliquer([piste('p', partie('a', 5), partie('b', 20)), piste('q', partie('c', 0, 5))], 'a', 40, cadre));
	assert.deepEqual(places(prise).map((une) => une.split(' ').length), [2, 2], 'la suite est prise : la copie va sur l’autre piste');
	const ailleurs = reussi(dupliquer([piste('p', partie('a', 5, null))], 'a', 40, cadre));
	assert.deepEqual(ailleurs.pistes.map(({ parties }) => parties[0].debut_s), [5, 40]);
});

test('un geste sur un morceau qui n’est plus là ne change rien', () => {
	const pistes = [piste('p', partie('b', 0))];
	const gestes: Calcul[] = [
		(avant) => deplacer(avant, 'a', 5, 0, cadre), (avant) => rogner(avant, 'a', 'fin', 5, cadre), (avant) => couper(avant, 'a', 5, cadre), (avant) => dupliquer(avant, 'a', 5, cadre),
		(avant) => supprimer(avant, 'a'), (avant) => modifier(avant, 'a', { vitesse: 0.5 }, cadre), (avant) => remplacer(avant, 'a', 'autre', cadre),
		(avant) => tirer(avant, 'a', { prise: 'corps', deltaS: 1, versPiste: 0, idPiste: 'neuve', lectureS: 0, seuilS: 0 }, cadre),
	];
	for (const geste of gestes) assert.deepEqual(geste(pistes), { pistes, choisi: null });
});

test('refait, un geste rend le même morceau neuf', () => {
	const pistes = [piste('p', partie('a', 0))];
	for (const geste of [ajouter(pistes, 'm', 5, cadre, 'neuf'), couper(pistes, 'a', 5, cadre, 'neuf'), dupliquer(pistes, 'a', 5, cadre, 'neuf')]) assert.ok(trouver(reussi(geste).pistes, 'neuf'));
});

test('supprimer, remplacer, couper le son', () => {
	const pistes = [piste('p', partie('a', 5, 10, { depart_s: 7, volume: -3 })), piste('q', partie('b', 0))];
	assert.deepEqual(places(supprimer(pistes, 'a')), ['b@0']);
	const change = lue(reussi(remplacer(pistes, 'a', 'autre', cadre)), 'a');
	assert.deepEqual([change.morceau, change.depart_s, change.debut_s, change.volume], ['autre', 0, 5, -3]);
	assert.deepEqual(basculerLeSon(pistes, 'q').map(({ coupee }) => coupee), [false, true]);
	assert.equal(etendueDe(partie('x', 5, null), { dureeS: 60, dureeDe: () => Infinity }).fin, 60, 'durée du son inconnue');
});

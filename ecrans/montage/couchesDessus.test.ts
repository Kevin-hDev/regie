import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { Dessus } from '../plateforme/contrat/Dessus.ts';
import type { Montage } from '../plateforme/contrat/Montage.ts';
import type { Plan } from '../plateforme/contrat/Plan.ts';
import { film, montageDe } from './atelierImages.ts';
import { couches, type Couche, type CoucheImage, type CoucheTexte } from './couches.ts';
import { MONTAGE_NEUTRE } from './neutre.ts';

const cadre = { l: 1080, h: 1920 };
const { style } = MONTAGE_NEUTRE.sous_titres;
const proche = (vu: number, voulu: number) => assert.ok(Math.abs(vu - voulu) < 1e-6, `${vu} au lieu de ${voulu}`);
const image = (couche: Couche) => couche as CoucheImage;
const avec = (montage: Montage, ...plans: Partial<Plan>[]): Montage => ({ ...montage, plans: montage.plans.map((plan, rang) => ({ ...plan, ...plans[rang] })) });
const pose = (reste: Partial<Dessus> = {}): Dessus => ({ id: 'titre', debut_s: 0.5, duree_s: 1, x: 0, y: 0, rotation: 0, opacite: 1, arrivee: 'aucune', depart: 'aucune', contenu: { sorte: 'texte', texte: 'Semer en mars', style }, ...reste });

test('dans l’ordre : les plans, ce qui est posé dessus, le sous-titre', () => {
	const montage = montageDe('a');
	montage.medias.push({ ...film, id: 'logo', genre: 'image' });
	montage.dessus = [pose(), pose({ id: 'logo', contenu: { sorte: 'media', media: 'logo', depart_s: 0, largeur: 0.5 } }), pose({ id: 'vide', contenu: { sorte: 'texte', texte: ' \n ', style } })];
	montage.sous_titres = { ...montage.sous_titres, mot_par_mot: true, medias: [{ media: 'a', phrases: [{ id: 'p', debut_s: 0.6, fin_s: 1, corrigee: false, mots: [{ texte: 'On', debut_s: 0.6, fin_s: 0.7 }, { texte: 'sème bien', debut_s: 0.8, fin_s: 0.9 }, { texte: 'ici', debut_s: 0.9, fin_s: 1 }] }] }] };
	const vues = couches(montage, 0.85, cadre);
	assert.deepEqual(vues.map((une) => (une.sorte === 'texte' ? une.texte : une.media)), ['a', 'Semer en mars', 'logo', 'On sème bien ici']);
	const sousTitre = vues[3] as CoucheTexte;
	assert.deepEqual([sousTitre.vus, sousTitre.ancre], [3, 'bas']);
	proche(sousTitre.y, 1920 * (1 - montage.sous_titres.hauteur));
	// Un logo aux proportions du film, large de la moitié du cadre.
	const { largeur, hauteur } = film.mesures!;
	const [l, , , h, x, y] = image(vues[2]).matrice;
	for (const [vu, voulu] of [[l, 540], [h, (540 * hauteur!) / largeur!], [x, 540], [y, 960]]) proche(vu, voulu);
});

test('posé dessus, un texte se voit de son début, compris, à sa fin, non comprise', () => {
	const montage = { ...montageDe('a', 'b'), dessus: [pose()] };
	assert.deepEqual([0.49, 0.5, 1.49, 1.5].map((t) => couches(montage, t, cadre).length), [1, 2, 2, 1]);
});

test('arrivée et départ : ralentis, et plus courts que la moitié de ce qui s’anime', () => {
	const a = (t: number, reste: Partial<Dessus>) => couches({ ...montageDe('a', 'b'), dessus: [pose(reste)] }, t, cadre)[1] as CoucheTexte;
	const mi = 1 - 0.5 ** 3;
	proche(a(0.65, { arrivee: 'fondu', opacite: 0.8 }).opacite, 0.8 * mi);
	proche(a(1.35, { depart: 'fondu' }).opacite, mi);
	proche(a(0.65, { depart: 'fondu' }).opacite, 1);
	proche(a(0.5, { arrivee: 'zoom' }).echelle, 0.8);
	proche(a(0.65, { arrivee: 'zoom' }).echelle, 0.8 + 0.2 * mi);
	proche(a(0.5, { arrivee: 'glisser' }).y, 960 + 0.04 * 1920);
	proche(a(0.9, { arrivee: 'glisser', depart: 'glisser' }).y, 960);
	// 0,2 s en tout : 0,1 s pour arriver.
	proche(a(0.55, { duree_s: 0.2, arrivee: 'fondu' }).opacite, mi);
});

test('un mouvement grossit autour du centre, d’un bout à l’autre du plan, et s’arrête pendant qu’il passe au suivant', () => {
	const montage = avec(montageDe('a', 'b'), { mouvement: { de: 1, a: 1.5 }, transition: { sorte: 'fondu', duree_s: 0.5 } }, { mouvement: { de: 2, a: 1 } });
	const large = (t: number, rang = 0) => image(couches(montage, t, cadre)[rang]).matrice[0] / image(couches(avec(montage, { mouvement: null }, { mouvement: null }), t, cadre)[rang]).matrice[0];
	proche(large(0), 1);
	proche(large(0.5), 1.25);
	proche(large(1.2), 1.5);
	proche(large(0.8, 1), 2);
	proche(large(1.5), 1.5);
	const [, , , , x, y] = image(couches(avec(montageDe('a'), { mouvement: { de: 2, a: 2 }, cadrage: { ...montage.plans[0].cadrage, x: 0.1 } }), 0, cadre)[0]).matrice;
	proche(x, 540 + 2 * 108);
	proche(y, 960);
});

test('une transition : le second plan se mêle au premier, à cheval sur la coupe, sans dépasser aucun des deux', () => {
	const montage = avec(montageDe('a', 'b', 'c'), { transition: { sorte: 'volet', duree_s: 0.4 } }, { transition: { sorte: 'cercle', duree_s: 5 } });
	const passages = (t: number) => couches(montage, t, cadre).map((une) => image(une).passage);
	assert.deepEqual([passages(0.79).length, passages(0.81).length, passages(1.21).length], [1, 2, 1]);
	assert.equal(passages(1)[0], null);
	assert.equal(passages(1)[1]!.sorte, 'volet');
	proche(passages(1)[1]!.part, 0.5);
	proche(passages(1.9)[1]!.part, 0.4);
	// Le film avance des deux côtés de la coupe.
	const [sort, entre] = couches(montage, 0.9, cadre).map(image);
	proche(sort.instantS, 0.901);
	proche(entre.instantS, 0.901);
	proche(image(couches(montage, 1.1, cadre)[0]).instantS, 1.101);
});

test('une transition sans images en réserve : la première ou la dernière du média reste', () => {
	const montage = avec(montageDe('a', 'b'), { transition: { sorte: 'fondu', duree_s: 0.4 } }, { debut_s: 0 });
	montage.medias = montage.medias.map((media) => ({ ...media, mesures: { ...media.mesures, duree_s: 1 } }));
	proche(image(couches(montage, 0.9, cadre)[1]).instantS, 0);
	proche(image(couches(montage, 1.1, cadre)[0]).instantS, 0.999);
});

test('à 0,5 et à 2, l’image avance à la vitesse du plan ; une photo reste à son image', () => {
	const vites = (vitesse: number) => image(couches(avec(montageDe('a', 'photo'), { vitesse }), 0.5, cadre)[0]).instantS;
	proche(vites(0.5), 0.251);
	proche(vites(2), 1.001);
	assert.equal(image(couches(montageDe('a', 'photo'), 1.5, cadre)[0]).instantS, 0);
});

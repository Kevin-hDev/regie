import assert from 'node:assert/strict';
import { test } from 'node:test';
import { POLICES } from '../../../montage/polices.ts';
import { FAMILLES, SOUS_TITRES_PRETS, TEXTES_PRETS } from '../../../textes/stylesPrets.ts';
import { mettreLeStyle, styleEnCours, STYLES_DE_SOUS_TITRES } from './stylesDeSousTitres.ts';
import { STYLES_DE_TEXTE } from './stylesDeTexte.ts';

const cles = (liste: { cle: string }[]) => liste.map(({ cle }) => cle);

test('chaque style a son nom, une seule fois, et chaque nom a son style', () => {
	assert.deepEqual(cles(STYLES_DE_SOUS_TITRES), Object.keys(SOUS_TITRES_PRETS));
	assert.deepEqual(cles(STYLES_DE_TEXTE).sort(), Object.keys(TEXTES_PRETS).sort());
	for (const noms of [SOUS_TITRES_PRETS, TEXTES_PRETS]) assert.equal(new Set(Object.values(noms)).size, Object.keys(noms).length);
	assert.deepEqual([...new Set(STYLES_DE_TEXTE.map(({ famille }) => famille))], Object.keys(FAMILLES));
});

test('chaque police citée est livrée', () => {
	const livrees = cles(POLICES);
	for (const { cle, style: { police } } of [...STYLES_DE_SOUS_TITRES, ...STYLES_DE_TEXTE]) assert.ok(livrees.includes(police), `${cle} : ${police}`);
});

test('chaque style de sous-titres a de quoi se détacher de l’image', () => {
	for (const { cle, style: { contour, fond, ombre, lueur } } of STYLES_DE_SOUS_TITRES) assert.ok(contour || fond || ombre || lueur, cle);
});

test('aucun style n’en répète un autre', () => {
	for (const liste of [STYLES_DE_SOUS_TITRES, STYLES_DE_TEXTE]) assert.equal(new Set(liste.map(({ style }) => JSON.stringify({ ...style, taille: 0 }))).size, liste.length);
});

test('le style mis se reconnaît, même relu sans ses effets éteints ; retouché, il n’est plus aucun d’eux', () => {
	for (const un of STYLES_DE_SOUS_TITRES) {
		const relu = JSON.parse(JSON.stringify(un.style), (_, valeur: unknown) => (valeur === null || valeur === false ? undefined : valeur)) as typeof un.style;
		assert.equal(styleEnCours({ style: { ...relu, contour: relu.contour ?? null, fond: relu.fond ?? null }, mot_par_mot: un.mot_par_mot }), un.cle);
	}
	const [premier] = STYLES_DE_SOUS_TITRES;
	assert.equal(styleEnCours({ style: { ...premier.style, taille: 33 }, mot_par_mot: premier.mot_par_mot }), undefined);
	assert.equal(styleEnCours({ style: premier.style, mot_par_mot: !premier.mot_par_mot }), undefined);
});

test('la hauteur choisie à la main reste ; celle qu’un style imposait s’en va avec lui', () => {
	const [libre, geant] = [STYLES_DE_SOUS_TITRES[0], STYLES_DE_SOUS_TITRES.find(({ cle }) => cle === 'mot_geant')!];
	const hauteur = (un: typeof libre, avant: number) => (mettreLeStyle(un, { hauteur: avant }) as { hauteur: number }).hauteur;
	assert.equal(hauteur(libre, 0.33), 0.33);
	assert.equal(hauteur(geant, 0.33), geant.hauteur);
	assert.equal(hauteur(libre, geant.hauteur!), 0.18);
});

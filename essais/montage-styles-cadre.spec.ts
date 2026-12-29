// Chaque style prêt, peint sur un cadre vertical avec une phrase longue, un long titre ou un grand nombre : rien ne sort du cadre.
import type { Montage } from '../ecrans/plateforme/contrat/Montage.ts';
import { STYLES_DE_SOUS_TITRES } from '../ecrans/ecrans/montage/styles/stylesDeSousTitres.ts';
import { STYLES_DE_TEXTE } from '../ecrans/ecrans/montage/styles/stylesDeTexte.ts';
import { MONTAGE_NEUTRE, PLAN_NEUTRE } from '../ecrans/montage/neutre.ts';
import { expect, test } from './page.ts';

const PHRASE = 'Récolte çà et là les courgettes, puis arrose consciencieusement';
const TITRE = 'Récolte les courgettes consciencieusement';
const mots = PHRASE.split(' ').map((texte, rang) => ({ texte, debut_s: rang, fin_s: rang + 1 }));
const VIDE: Montage = { ...MONTAGE_NEUTRE, video: 'v', medias: [{ id: 'm', genre: 'video', mesures: { duree_s: 60 } } as never], plans: [{ ...PLAN_NEUTRE, id: 'p', media: 'm', duree_s: 30 }] };
const CAS = [
	...STYLES_DE_SOUS_TITRES.map(({ cle, style, mot_par_mot, hauteur = 0.18 }) => ({ nom: `sous-titres ${cle}`, montage: { ...VIDE, sous_titres: { style, mot_par_mot, hauteur, medias: [{ media: 'm', phrases: [{ id: 's', debut_s: 0, fin_s: mots.length, mots, corrigee: false }] }] } } })),
	...STYLES_DE_TEXTE.map(({ cle, famille, style }) => ({ nom: `texte ${cle}`, montage: { ...VIDE, dessus: [{ id: 't', debut_s: 0, duree_s: 30, x: 0, y: 0, rotation: 0, opacite: 1, arrivee: 'aucune' as const, depart: 'aucune' as const, contenu: { sorte: 'texte' as const, texte: famille === 'chiffres' ? '12 500 €' : TITRE, style } }] } })),
];

test('aucun style ne sort du cadre, en haut, en bas ni sur les côtés', async ({ page }) => {
	test.setTimeout(120_000);
	await page.route('**/vide.html', (route) => route.fulfill({ contentType: 'text/html', body: '<!DOCTYPE html><title>Essai</title>' }));
	await page.goto('/vide.html');
	const { sortis, vides } = await page.evaluate(async ({ cas, instants }) => {
		const charger = (lieu: string) => import(lieu);
		const { chargerPolicesDe }: typeof import('../ecrans/montage/chargerPolices.ts') = await charger('/montage/chargerPolices.ts');
		const { couches }: typeof import('../ecrans/montage/couches.ts') = await charger('/montage/couches.ts');
		const { peintre }: typeof import('../ecrans/montage/peintre.ts') = await charger('/montage/peintre.ts');
		const cadre = { l: 360, h: 640 };
		const main = peintre(new OffscreenCanvas(cadre.l, cadre.h));
		const points = new Uint8Array(cadre.l * cadre.h * 4);
		/** Une ombre ou une lueur qui s'éteint au bord n'est pas une lettre coupée. */
		const LETTRE = 90;
		const rendus = { sortis: [] as string[], vides: [] as string[] };
		for (const { nom, montage } of cas) {
			await chargerPolicesDe(montage);
			for (const t of instants) {
				let [auBord, vus] = [0, 0];
				for (const fond of ['noir', 'blanc'] as const) {
					main.peindre(fond, couches(montage, t, cadre).filter(({ sorte }) => sorte === 'texte').map((couche) => ({ couche, image: null })));
					main.lire('rgba', points);
					const dessous = fond === 'noir' ? 0 : 255;
					for (let ici = 0; ici < points.length; ici += 4) {
						if (Math.max(...[0, 1, 2].map((voie) => Math.abs(points[ici + voie] - dessous))) < LETTRE) continue;
						const [x, y] = [(ici / 4) % cadre.l, Math.floor(ici / 4 / cadre.l)];
						vus += 1;
						if (x < 3 || x >= cadre.l - 3 || y < 3 || y >= cadre.h - 3) auBord += 1;
					}
				}
				if (auBord > 0) rendus.sortis.push(`${nom} à ${t} : ${auBord}`);
				if (vus === 0) rendus.vides.push(`${nom} à ${t}`);
			}
		}
		main.fermer();
		return rendus;
	}, { cas: CAS, instants: [2.5, 8.5] });
	expect(vides).toEqual([]);
	expect(sortis).toEqual([]);
});

test('un mot plus long que la ligne rapetisse son texte au lieu d’être coupé', async ({ page }) => {
	await page.route('**/vide.html', (route) => route.fulfill({ contentType: 'text/html', body: '<!DOCTYPE html><title>Essai</title>' }));
	await page.goto('/vide.html');
	const style = { ...STYLES_DE_SOUS_TITRES[0].style, police: 'inter', taille: 250, largeur: 0.9 };
	const lire = (mots_affiches: number | null, texte: string) => page.evaluate(async ({ un, texte }) => {
		const { composer, serrer }: typeof import('../ecrans/montage/composition.ts') = await import('/montage/composition.ts' as string);
		const cadre = { largeur: 1080, hauteur: 1920 };
		const serre = serrer(texte, un, cadre);
		return { taille: serre.taille, lignes: composer(texte, serre, cadre).lignes.length };
	}, { un: { ...style, mots_affiches }, texte });
	const long = await lire(1, 'consciencieusement');
	expect(long.lignes).toBe(1);
	expect(long.taille).toBeLessThan(250);
	expect(await lire(1, 'semer')).toEqual({ taille: 250, lignes: 1 });
	expect(await lire(null, 'consciencieusement')).toEqual(long);
	// Une adresse sans espace reste lisible : elle passe à la ligne plutôt que de rapetisser sans fin.
	const adresse = await lire(null, 'exemple'.repeat(12));
	expect(adresse.taille).toBeGreaterThan(80);
	expect(adresse.lignes).toBeGreaterThan(1);
	// Le chinois se coupe à chaque signe : une phrase entière ne rapetisse pas.
	expect((await lire(3, '第二十五天，收成開始了')).taille).toBe(250);
});

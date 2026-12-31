// Un montage enregistré avant les effets et l'accent des mots se peint au point près comme alors, contre l'écriture de ce temps-là.
import path from 'node:path';
import type { StyleTexte } from '../ecrans/plateforme/contrat/StyleTexte.ts';
import { expect, test } from './page.ts';

type Ecriture = Pick<typeof import('../ecrans/montage/ecriture.ts'), 'ecrire' | 'emprise' | 'mesurer'>;
type Polices = typeof import('../ecrans/montage/chargerPolices.ts');

const DE_BASE: StyleTexte = { police: 'inter', gras: true, taille: 64, couleur: '#ffffff', contour: null, fond: null, alignement: 'centre', largeur: 0.8 };
const STYLES: Partial<StyleTexte>[] = [
	{}, { gras: false, alignement: 'gauche' }, { contour: { couleur: '#000000', epaisseur: 0.12 } }, { fond: { couleur: '#000000', opacite: 0.6 }, taille: 56 },
	{ police: 'caveat', taille: 120, contour: { couleur: '#c2185b', epaisseur: 0.3 }, fond: { couleur: '#ffcc00', opacite: 1 }, alignement: 'droite', largeur: 0.6 }, { taille: 130 },
];
// Aucun mot n'y dépasse la ligne : coupé autrefois, il rapetisse maintenant son texte (`montage-styles-cadre`).
const TEXTES = ['Récolte dès que la boule sort un peu de la terre.', 'Semer\nen « mars » !', '第二十五天，收成開始了。', 'Arrosage'];

test('chaque style d’avant s’écrit au point près comme avant, mot par mot compris', async ({ page }) => {
	await page.route('**/vide.html', (route) => route.fulfill({ contentType: 'text/html', body: '<!DOCTYPE html><title>Essai</title>' }));
	await page.goto('/vide.html');
	const ecarts = await page.evaluate(async ({ avant, styles, textes }) => {
		const charger = (lieu: string) => import(lieu);
		const [{ chargerPolice }, neuve, ancienne]: [Polices, Ecriture, Ecriture] = await Promise.all([charger('/montage/chargerPolices.ts'), charger('/montage/ecriture.ts'), charger(avant)]);
		await Promise.all(['inter', 'caveat', 'noto-sans-tc'].map((cle) => chargerPolice(cle)));
		const lire = (image: OffscreenCanvas) => ({ taille: [image.width, image.height], points: new Uint32Array(image.getContext('2d')!.getImageData(0, 0, image.width, image.height).data.buffer) });
		const rendus: string[] = [];
		let [combien, peints] = [0, 0];
		for (const style of styles) for (const texte of textes) for (const cadre of [{ largeur: 270, hauteur: 480 }, { largeur: 720, hauteur: 1280 }]) {
			for (const vus of [undefined, 0, 1, 3]) {
				const [une, autre] = [lire(neuve.ecrire(texte, style, cadre, vus)), lire(ancienne.ecrire(texte, style, cadre, vus))];
				combien += 1;
				if (autre.points.some((point) => point > 0)) peints += 1;
				const mesures = [neuve, ancienne].map(({ emprise, mesurer }) => JSON.stringify([emprise(texte, style, cadre), mesurer(texte, style, cadre)]));
				if (String(une.taille) !== String(autre.taille) || mesures[0] !== mesures[1] || une.points.some((point, rang) => point !== autre.points[rang])) rendus.push(`${texte} ${JSON.stringify(style)} ${cadre.largeur} ${vus}`);
			}
		}
		return { rendus, combien, peints };
	}, { avant: `/@fs${path.resolve('essais/montage/ecritureDAvant.ts')}`, styles: STYLES.map((un) => ({ ...DE_BASE, ...un })), textes: TEXTES });
	expect(ecarts.rendus).toEqual([]);
	expect(ecarts.combien).toBe(STYLES.length * TEXTES.length * 2 * 4);
	expect(ecarts.peints, 'on a bien comparé des lettres').toBeGreaterThan(120);
});

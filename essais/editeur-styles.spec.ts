// Les styles prêts, dans les volets Textes et Sous-titres : des vignettes peintes, qui bougent quand on s'y arrête, et un clic qui s'annule.
import type { Locator } from '@playwright/test';
import type { MontageVu } from '../ecrans/plateforme/contrat/MontageVu.ts';
import { STYLES_DE_SOUS_TITRES } from '../ecrans/ecrans/montage/styles/stylesDeSousTitres.ts';
import { STYLES_DE_TEXTE } from '../ecrans/ecrans/montage/styles/stylesDeTexte.ts';
import { montagePlein, ouvrirPlein } from './montagePlein.ts';
import { expect, test, type Page } from './page.ts';
import { auClavier, capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { bouton } from './videoDonnees.ts';

const THEME = process.env.REGIE_THEME === 'light' ? 'clair' : 'sombre';
function avec(): MontageVu {
	const vu = montagePlein();
	const mots = ['Récolte', 'tes', 'radis'].map((texte, rang) => ({ texte, debut_s: rang, fin_s: rang + 1 }));
	vu.montage.sous_titres = { ...vu.montage.sous_titres, hauteur: 0.25, medias: [{ media: 'v1', phrases: [{ id: 's1', debut_s: 0, fin_s: 3, corrigee: false, mots }] }] };
	return vu;
}
/** Combien d'images différentes montre une vignette en une demi-seconde. */
const images = (style: Locator) => style.locator('canvas').evaluate(async (toile: HTMLCanvasElement) => {
	const vues = new Set<string>();
	for (let rang = 0; rang < 12; rang += 1) {
		vues.add(toile.toDataURL());
		await new Promise((fini) => setTimeout(fini, 50));
	}
	return vues.size;
});
const peinte = (style: Locator) => expect.poll(() => style.locator('canvas').evaluate((toile: HTMLCanvasElement) => new Set(new Uint32Array(toile.getContext('2d')!.getImageData(0, 0, toile.width, toile.height).data.buffer)).size)).toBeGreaterThan(50);
const surStyles = async (page: Page) => {
	await bouton(page, 'Sous-titres').click();
	await page.getByRole('tab', { name: 'Styles' }).click();
};

test('Textes : par familles, chaque vignette est peinte, et celle qui arrive en mouvement bouge au survol et au clavier', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	const vivant = await ouvrirPlein(page, avec());
	await bouton(page, 'Textes').click();
	await expect(page.locator('.style-pret')).toHaveCount(STYLES_DE_TEXTE.length);
	await expect(page.getByRole('region', { name: 'Accroches' })).toBeVisible();
	const [titre, affiche, machine] = ['Titre', 'Affiche', 'Machine'].map((nom) => bouton(page, `Poser un texte : ${nom}`));
	await peinte(titre);
	await sansFauteGrave(page);
	await capture(page, `c2-textes-${THEME}`);
	expect(await images(affiche)).toBe(1);
	await titre.hover();
	expect(await images(titre), 'sans arrivée, elle ne bouge pas').toBe(1);
	await affiche.hover();
	expect(await images(affiche)).toBeGreaterThan(1);
	await auClavier(page, 'Poser un texte : Machine');
	await expect.poll(() => vivant.etat.vu.montage.dessus).toMatchObject([{ arrivee: 'lettres', contenu: { sorte: 'texte', style: { police: STYLES_DE_TEXTE.find(({ cle }) => cle === 'machine')!.style.police } } }]);
	await expect(machine).toBeVisible();
	expect(erreurs).toEqual([]);
});

test('le réglage « moins de mouvement » de l’ordinateur garde les vignettes immobiles', async ({ page }) => {
	await page.emulateMedia({ reducedMotion: 'reduce' });
	await ouvrirPlein(page, avec());
	await surStyles(page);
	const premier = page.locator('.style-pret').first();
	await peinte(premier);
	await premier.hover();
	expect(await images(premier)).toBe(1);
});

test('Sous-titres : un clic habille toutes les phrases, garde la hauteur choisie, et s’annule d’un coup', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	const vivant = await ouvrirPlein(page, avec());
	const ici = () => vivant.etat.vu.montage.sous_titres;
	const depart = structuredClone(ici());
	await surStyles(page);
	await expect(page.locator('.style-pret')).toHaveCount(STYLES_DE_SOUS_TITRES.length);
	await expect(page.locator('.style-pret[aria-pressed="true"]')).toHaveCount(0);
	const cadre = bouton(page, 'Style des sous-titres : Cadre rose');
	await cadre.click();
	const rose = STYLES_DE_SOUS_TITRES.find(({ cle }) => cle === 'cadre_rose')!;
	await expect.poll(() => ici().style).toMatchObject({ police: rose.style.police, accent: { cadre: rose.style.accent!.cadre } });
	expect(ici()).toMatchObject({ hauteur: 0.25, medias: depart.medias });
	await expect(cadre).toHaveAttribute('aria-pressed', 'true');
	await expect(page.locator('.style-pret[aria-pressed="true"]')).toHaveCount(1);
	await peinte(cadre);
	await sansFauteGrave(page);
	await capture(page, `c2-sous-titres-${THEME}`);
	const geant = bouton(page, 'Style des sous-titres : Mot géant');
	await geant.focus();
	await page.keyboard.press('Enter');
	await expect.poll(() => ici()).toMatchObject({ hauteur: 0.42, style: { mots_affiches: 1 } });
	await page.keyboard.press('Meta+z');
	await expect.poll(() => ici()).toMatchObject({ hauteur: 0.25, style: { police: rose.style.police } });
	await page.keyboard.press('Meta+z');
	await expect.poll(() => ici()).toEqual(depart);
	expect(erreurs).toEqual([]);
});

test('sans carte graphique, les styles gardent leur nom et se choisissent quand même', async ({ page }) => {
	await page.addInitScript(() => {
		const { getContext } = OffscreenCanvas.prototype;
		OffscreenCanvas.prototype.getContext = function (this: OffscreenCanvas, sorte: string, ...reste: unknown[]) { return sorte === 'webgl2' ? null : (getContext as (...tout: unknown[]) => unknown).call(this, sorte, ...reste); } as never;
	});
	const vivant = await ouvrirPlein(page, avec());
	await surStyles(page);
	await expect(page.locator('.style-pret canvas').first()).toHaveAttribute('data-sans-image', 'true');
	await bouton(page, 'Style des sous-titres : Karaoké').click();
	await expect.poll(() => vivant.etat.vu.montage.sous_titres.style.accent?.reste).toBe(true);
});

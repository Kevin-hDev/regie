// À 390 px de large : en haut de chaque écran, rien ne se chevauche, rien n'est coupé, et le titre se lit.
import { expect, test, type Page } from './page.ts';
import { capture, sansFauteGrave } from './regard.ts';
import { ouvrir } from './videoDonnees.ts';

/** Ce qui se touche ou sort de l'écran, dans la barre du haut. */
const genes = (page: Page) => page.evaluate(() => {
	const elements = [...document.querySelectorAll<HTMLElement>('.fenetre button, .onglets-fenetre li, .onglets-fenetre > button, .outils h1, .outils > button, .outils .titre button, .outils .voisines button, .outils .recherche, .outils [role="radiogroup"]')];
	const cadres = elements.map((element) => ({ nom: element.getAttribute('aria-label') ?? element.textContent ?? element.className, cadre: element.getBoundingClientRect() }));
	const sortis = cadres.filter(({ cadre }) => cadre.width < 20 || cadre.left < 0 || cadre.right > innerWidth).map(({ nom }) => `${nom} : coupé`);
	const colles = cadres.flatMap((un, rang) => cadres.slice(rang + 1)
		.filter(({ cadre }) => un.cadre.left < cadre.right - 1 && cadre.left < un.cadre.right - 1 && un.cadre.top < cadre.bottom - 1 && cadre.top < un.cadre.bottom - 1)
		.map((autre) => `${un.nom} sur ${autre.nom}`));
	return [...sortis, ...colles];
});

for (const [nom, adresse] of [['accueil', 'accueil'], ['toutes', 'videos/toutes'], ['programmees', 'videos/programmees'], ['calendrier', 'calendrier'], ['retours', 'retours'], ['musiques', 'musiques'], ['reglages', 'reglages'], ['reglages-apparence', 'reglages/apparence'], ['reglages-dossiers', 'reglages/dossiers'], ['reglages-comptes', 'reglages/comptes'], ['reglages-videos', 'reglages/videos'], ['reglages-connexions', 'reglages/connexions'], ['reglages-ia', 'reglages/ia'], ['reglages-version', 'reglages/version'], ['erreurs', 'erreurs'], ['recherche', 'recherche'], ['video', 'video/v1']] as const) {
	test(`${nom} : le haut de l'écran tient dans 390 px`, async ({ page }) => {
		await page.setViewportSize({ width: 390, height: 800 });
		await ouvrir(page, 'vertical');
		await page.goto(`/#/${adresse}`);
		const titre = page.getByRole('heading', { level: 1 });
		await expect(titre).toBeVisible();
		expect(await genes(page)).toEqual([]);
		expect((await titre.boundingBox())!.width).toBeGreaterThan(40);
		await capture(page, `etroit-${nom}`);
		await sansFauteGrave(page);
	});
}

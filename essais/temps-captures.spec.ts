// Les écrans du temps, à la largeur normale et à la plus étroite de l'appli : des images à regarder, et un contrôle d'accessibilité.
import { expect, test } from '@playwright/test';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { MOIS, banc } from './sortiesDonnees.ts';

test.use({ timezoneId: 'Europe/Paris' });

const ECRANS = [
	['calendrier-mois', 'calendrier', 'Juin 2026'], ['calendrier-semaine', 'calendrier', '15–21 juin'], ['sorties-video', 'video/v1?onglet=sorties', 'Le pain sans pétrir'],
	['programmees', 'videos/programmees', 'Programmées'], ['accueil-sorties', 'accueil', 'Accueil'],
] as const;

for (const [nom, adresse, titre] of ECRANS) {
	for (const largeur of [1280, 640]) {
		test(`${nom} à ${largeur} px`, async ({ page }) => {
			const erreurs = suivreErreurs(page);
			await page.setViewportSize({ width: largeur, height: 800 });
			await banc(page, MOIS, { adresse });
			if (nom === 'calendrier-semaine') await page.getByRole('radio', { name: 'Semaine' }).click();
			await expect(page.getByRole('heading', { name: titre, exact: true }).first()).toBeVisible();
			await page.waitForLoadState('networkidle').catch(() => undefined);
			await capture(page, `${nom}-${largeur}`);
			await sansFauteGrave(page);
			expect(erreurs).toEqual([]);
		});
	}
}

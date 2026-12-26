// Le calendrier : glisser, déplacer au clavier, poser une vidéo, et ce qui arrive quand Régie refuse ou tarde.
import { expect, test, type Page } from '@playwright/test';
import { retenir } from './bancJoue.ts';
import { video } from './donneesEcrans.ts';
import { REFUS } from './motsDuMoteur.ts';
import { capture, sansFauteGrave } from './regard.ts';
import { MOIS, banc, enLigne, prevue } from './sortiesDonnees.ts';
import { bouton } from './videoDonnees.ts';

test.use({ timezoneId: 'Europe/Paris' });

const jour = (page: Page, cle: string) => page.locator(`section[data-cible="${cle}"]`);
const carte = (page: Page, cle: string, titre: string) => jour(page, cle).getByRole('link', { name: titre });
const sur = async (page: Page, cle: string) => { const { x, y, width, height } = (await jour(page, cle).boundingBox())!; return [x + width / 2, y + height - 10] as const; };
async function glisser(page: Page, depart: string, titre: string, arrivee: string): Promise<void> {
	await carte(page, depart, titre).hover();
	await page.mouse.down();
	await page.mouse.move(...await sur(page, arrivee), { steps: 4 });
}

test('glisser une sortie prévue sur un autre jour garde son heure, et s’annule', async ({ page }) => {
	const { demandes } = await banc(page, MOIS);
	await glisser(page, '2026-06-17', 'Le pain sans pétrir', '2026-06-18');
	await expect(jour(page, '2026-06-18')).toHaveAttribute('data-vise', 'true');
	await capture(page, 'calendrier-glisser');
	await page.mouse.up();
	await expect(carte(page, '2026-06-18', 'Le pain sans pétrir')).toContainText('17 h 30');
	await expect(carte(page, '2026-06-17', 'Le pain sans pétrir')).toHaveCount(0);
	expect(demandes.filter(({ type }) => type === 'planifier')).toEqual([{ type: 'planifier', video: 'v1', reseaux: ['tiktok', 'instagram', 'youtube'], le: '2026-06-18T15:30:00Z' }]);
	// Lâcher la carte n'ouvre pas la vidéo.
	await expect(page.getByRole('heading', { level: 1 })).toHaveText('Juin 2026');
	await page.getByRole('button', { name: 'Annuler' }).click();
	await expect.poll(() => demandes.filter(({ type }) => type === 'annuler').length).toBe(1);
});

test('le bas vide d’une case répond au clic comme son numéro', async ({ page }) => {
	await banc(page, MOIS);
	await page.mouse.click(...await sur(page, '2026-06-19'));
	await expect(page.getByRole('dialog', { name: 'Quelle vidéo sort ?' })).toBeVisible();
});

test('une sortie en ligne ne se glisse pas, et le clavier dit pourquoi', async ({ page }) => {
	const { demandes } = await banc(page, MOIS);
	await glisser(page, '2026-06-15', 'Ranger son atelier', '2026-06-18');
	await expect(page.locator('.fantome')).toHaveCount(0);
	await page.mouse.up();
	await carte(page, '2026-06-15', 'Ranger son atelier').focus();
	await page.keyboard.press('Alt+ArrowRight');
	await expect(page.getByText('déjà en ligne : sa sortie ne se déplace pas ici').last()).toBeVisible();
	expect(demandes.filter(({ type }) => type === 'planifier')).toEqual([]);
});

test('au clavier : les flèches vont de jour en jour, Tab entre dans le jour, Alt déplace, Entrée ouvre les sorties', async ({ page }) => {
	const { demandes } = await banc(page, MOIS);
	const numero = (cle: string) => jour(page, cle).locator('[data-jour]');
	await expect(numero('2026-06-17')).toHaveAttribute('tabindex', '0');
	await numero('2026-06-17').focus();
	await page.keyboard.press('ArrowDown');
	await page.keyboard.press('ArrowLeft');
	await expect(numero('2026-06-23')).toBeFocused();
	await page.keyboard.press('Tab');
	await expect(carte(page, '2026-06-23', 'Réparer une lampe ancienne')).toBeFocused();
	await page.keyboard.press('Alt+ArrowUp');
	await expect(carte(page, '2026-06-16', 'Réparer une lampe ancienne')).toBeFocused();
	await page.keyboard.press('Alt+ArrowRight');
	await expect(carte(page, '2026-06-17', 'Réparer une lampe ancienne')).toBeFocused();
	expect(demandes.filter(({ type }) => type === 'planifier').map((une) => 'le' in une && une.le)).toEqual(['2026-06-15T22:00:00Z', '2026-06-16T22:00:00Z']);
	await page.keyboard.press('Enter');
	await expect(page).toHaveURL(/video\/v5\?onglet=sorties/);
});

test('sortir du mois au clavier change de mois', async ({ page }) => {
	await banc(page, [video(1, { sorties: [prevue('tiktok', '2026-07-05T10:00:00Z')] })], { adresse: 'calendrier?jour=2026-06-30' });
	await jour(page, '2026-06-30').locator('[data-jour]').focus();
	await page.keyboard.press('PageDown');
	await expect(page.getByRole('heading', { level: 1 })).toHaveText('Juillet 2026');
	await expect(jour(page, '2026-07-30').locator('[data-jour]')).toBeFocused();
	await carte(page, '2026-07-05', 'Le pain').focus();
	await page.keyboard.press('Alt+ArrowUp');
	await expect(carte(page, '2026-06-28', 'Le pain')).toBeFocused();
	await page.keyboard.press('Alt+ArrowUp');
	await expect(page.getByRole('heading', { level: 1 })).toHaveText('Juin 2026');
	await expect(carte(page, '2026-06-21', 'Le pain')).toBeFocused();
});

test('une case trop pleine dit combien il en reste et les montre toutes, entières', async ({ page }) => {
	const { demandes } = await banc(page, MOIS);
	await expect(jour(page, '2026-06-25').getByRole('link')).toHaveCount(4);
	await jour(page, '2026-06-25').getByRole('button', { name: '+ 3 autres' }).click();
	const toutes = page.getByRole('dialog', { name: 'Toutes les sorties, jeudi 25 juin' });
	await expect(toutes.getByRole('link')).toHaveCount(7);
	const cadre = (await toutes.boundingBox())!;
	expect([cadre.x >= 0, cadre.y >= 0, cadre.x + cadre.width <= 1280, cadre.y + cadre.height <= 800]).toEqual([true, true, true, true]);
	await capture(page, 'calendrier-toutes');
	await sansFauteGrave(page);
	// Tirée depuis la liste, une sortie va sur un jour que la liste cachait.
	await toutes.getByRole('link', { name: 'partie 16' }).hover();
	await page.mouse.down();
	await page.mouse.move(700, 300, { steps: 3 });
	await expect(toutes).toBeHidden();
	await page.mouse.move(...await sur(page, '2026-06-26'), { steps: 3 });
	await page.mouse.up();
	await expect(carte(page, '2026-06-26', 'partie 16')).toBeVisible();
	await expect(jour(page, '2026-06-25').getByRole('button', { name: '+ 2 autres' })).toBeVisible();
	expect(demandes.filter(({ type }) => type === 'planifier')).toHaveLength(1);
});

test('le passage à l’heure d’été garde l’heure et compte sept jours', async ({ page }) => {
	const { demandes } = await banc(page, [video(1, { sorties: [prevue('tiktok', '2026-03-27T17:00:00Z')] })], { maintenant: '2026-03-25T11:00:00Z' });
	await page.getByRole('radio', { name: 'Semaine' }).click();
	await expect(page.locator('section[data-cible]')).toHaveCount(7);
	await expect(page.getByRole('heading', { level: 1 })).toHaveText('23–29 mars');
	await expect(carte(page, '2026-03-27', 'Le pain')).toContainText('18 h 00');
	await glisser(page, '2026-03-27', 'Le pain', '2026-03-29');
	await page.mouse.up();
	await expect(carte(page, '2026-03-29', 'Le pain')).toContainText('18 h 00');
	expect(demandes.filter(({ type }) => type === 'planifier')).toMatchObject([{ le: '2026-03-29T16:00:00Z' }]);
	await page.getByRole('button', { name: 'Semaine suivante' }).click();
	await expect(page.locator('section[data-cible]').first()).toHaveAttribute('data-cible', '2026-03-30');
});

test('une sortie à minuit est au jour qui commence', async ({ page }) => {
	await banc(page, [video(1, { sorties: [prevue('tiktok', '2026-06-18T22:00:00Z')] }), video(2, { sorties: [prevue('tiktok', '2026-06-18T21:59:00Z')] })]);
	await expect(carte(page, '2026-06-19', 'Le pain')).toContainText('0 h 00');
	await expect(carte(page, '2026-06-18', 'Trois nœuds')).toContainText('23 h 59');
});

test('Régie refuse : la sortie reste où elle est, et la raison se lit', async ({ page }) => {
	await banc(page, MOIS, { refus: { planifier: REFUS.disquePlein } });
	await glisser(page, '2026-06-17', 'Le pain sans pétrir', '2026-06-18');
	await page.mouse.up();
	await expect(page.getByText(REFUS.disquePlein.message).last()).toBeVisible();
	await expect(carte(page, '2026-06-17', 'Le pain sans pétrir')).toBeVisible();
	await expect(carte(page, '2026-06-18', 'Le pain sans pétrir')).toHaveCount(0);
});

test('Régie tarde : la carte attend à sa place, et un second geste ne part pas', async ({ page }) => {
	const { demandes } = await banc(page, MOIS);
	const lacher = await retenir(page, 'planifier');
	await carte(page, '2026-06-17', 'Le pain sans pétrir').focus();
	await page.keyboard.press('Alt+ArrowRight');
	await expect(carte(page, '2026-06-17', 'Le pain sans pétrir')).toHaveAttribute('aria-busy', 'true');
	await page.keyboard.press('Alt+ArrowRight');
	lacher();
	await expect(carte(page, '2026-06-18', 'Le pain sans pétrir')).toBeFocused();
	expect(demandes.filter(({ type }) => type === 'planifier')).toHaveLength(1);
});

test('la liste des vidéos tarde : le calendrier le dit, puis se montre', async ({ page }) => {
	await banc(page, MOIS, { adresse: 'videos/toutes' });
	await expect(page.getByRole('link', { name: /Programmées/ })).toContainText('11');
	const lacher = await retenir(page, 'videos');
	await page.goto('/#/calendrier');
	await page.reload();
	await expect(page.getByRole('heading', { level: 1 })).toHaveText('Juin 2026');
	await expect(page.locator('main .message')).toBeVisible();
	lacher();
	await expect(carte(page, '2026-06-17', 'Le pain sans pétrir')).toBeVisible();
});

test('poser une vidéo depuis un jour : le jour est déjà écrit, les réseaux du compte sont cochés', async ({ page }) => {
	const { demandes } = await banc(page, MOIS);
	await jour(page, '2026-06-26').locator('[data-jour]').click();
	const choix = page.getByRole('dialog', { name: 'Quelle vidéo sort ?' });
	await choix.getByRole('searchbox').or(choix.getByRole('textbox')).fill('partie 21');
	await expect(choix.getByRole('option')).toHaveCount(1);
	await capture(page, 'calendrier-poser-1');
	await sansFauteGrave(page);
	await choix.getByRole('option').click();
	const feuille = page.getByRole('dialog', { name: 'Planifier la sortie' });
	await expect(feuille.getByRole('textbox', { name: /^Jour/ })).toHaveValue('ven. 26 juin 2026');
	await expect(feuille.getByRole('switch', { name: 'TikTok' })).toBeChecked();
	await expect(feuille.getByRole('switch', { name: 'LinkedIn' })).not.toBeChecked();
	await feuille.getByRole('switch', { name: 'YouTube' }).click();
	await feuille.getByRole('textbox', { name: /^Heure/ }).fill('17h30');
	await capture(page, 'calendrier-poser-2');
	await sansFauteGrave(page);
	await page.keyboard.press('Enter');
	await expect(feuille).toBeHidden();
	await expect(carte(page, '2026-06-26', 'partie 21')).toContainText('17 h 30');
	expect(demandes.filter(({ type }) => type === 'planifier')).toEqual([{ type: 'planifier', video: 'v21', reseaux: ['tiktok', 'instagram'], le: '2026-06-26T15:30:00Z' }]);
});

test('sans aucune sortie, le calendrier dit quoi faire et garde ses jours', async ({ page }) => {
	await banc(page, [video(1)]);
	await expect(page.getByText('Aucune sortie au calendrier.')).toBeVisible();
	await expect(page.locator('section[data-cible]')).toHaveCount(35);
	await capture(page, 'calendrier-vide');
});

test('un mois chargé s’ouvre sur aujourd’hui, et « Aujourd’hui » y ramène', async ({ page }) => {
	const plein = Array.from({ length: 100 }, (_, rang) => video(rang + 1, { sorties: [enLigne('tiktok', `2026-06-${String(1 + (rang % 20)).padStart(2, '0')}T10:${String(rang % 60).padStart(2, '0')}:00Z`)] }));
	await banc(page, plein, { maintenant: '2026-06-28T10:00:00Z' });
	await expect(jour(page, '2026-06-28')).toBeInViewport({ ratio: .95 });
	await capture(page, 'calendrier-plein');
	await page.getByRole('button', { name: 'Mois suivant' }).click();
	await expect(page.getByRole('heading', { level: 1 })).toHaveText('Juillet 2026');
	await page.getByRole('button', { name: "Aujourd'hui" }).click();
	await expect(page.getByRole('heading', { level: 1 })).toHaveText('Juin 2026');
});

test('glisser sur le jour où l’heure d’été saute cette heure : rien ne part, et Régie dit pourquoi', async ({ page }) => {
	const { demandes } = await banc(page, [video(1, { sorties: [prevue('tiktok', '2026-03-27T01:30:00Z')] })], { maintenant: '2026-03-25T11:00:00Z' });
	await page.getByRole('radio', { name: 'Semaine' }).click();
	await glisser(page, '2026-03-27', 'Le pain', '2026-03-29');
	await page.mouse.up();
	await expect(page.locator('.avis')).toContainText("Cette heure n'existe pas ce jour-là");
	await expect(carte(page, '2026-03-27', 'Le pain')).toContainText('2 h 30');
	expect(demandes.filter(({ type }) => type === 'planifier')).toEqual([]);
});

test('une date impossible n’efface pas la fenêtre : l’écran le dit, et le suivant s’ouvre', async ({ page }) => {
	await banc(page, [video(1, { sorties: [prevue('tiktok', 'mardi')] })]);
	await expect(page.getByRole('main')).toContainText("Cet écran n'a pas pu s'afficher");
	// L'explication du calendrier parlerait d'une page qui n'est pas là.
	await expect(page.getByRole('button', { name: 'Expliquer cette page' })).toHaveCount(0);
	await sansFauteGrave(page);
	await capture(page, 'ecran-en-panne');
	await page.getByRole('link', { name: 'Chiffres' }).click();
	await expect(page.getByRole('main')).toContainText('Aucune vidéo en ligne');
	await page.goBack();
	await expect(bouton(page, 'Réessayer')).toBeVisible();
});

test('la semaine, à toutes les largeurs : le nom d’un réseau tient sur une ligne, avec ou sans son logo', async ({ page }) => {
	await banc(page, MOIS, { adresse: 'calendrier' });
	await page.getByRole('radio', { name: 'Semaine' }).click();
	const noms = page.locator('.grille-jours .nom-reseau');
	await expect(noms.first()).toBeVisible();
	for (const largeur of [480, 560, 640, 720, 800, 880, 960, 1040, 1120, 1200, 1280, 1600]) {
		await page.setViewportSize({ width: largeur, height: 800 });
		const hauteurs = await noms.evaluateAll((tous) => tous.map((nom) => nom.getBoundingClientRect().height));
		expect(Math.max(...hauteurs), `à ${largeur} px`).toBeLessThan(24);
	}
});

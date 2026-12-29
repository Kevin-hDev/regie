// Une voix d'abord, des images ensuite : aucun geste sur les images ne coupe, ne pousse ni ne cache la voix et ses sous-titres.
import { tirer } from './montageDonnees.ts';
import { pose } from './montagePlein.ts';
import { expect, test, type Page } from './page.ts';
import { ajouterSon, amener, auTrait, enPx, etape, FLEURS, lacher, outil, partirDeRien, toutAnnuler, vignette, type Parcours } from './debutant.ts';
import { capture } from './regard.ts';
import { bouton } from './videoDonnees.ts';

const sousTitres = (page: Page) => page.locator('.pistes-dessus').getByRole('button', { name: /semis \d/ });
/** Une minute de voix, et ses cinquante phrases. */
async function voixEtSousTitres(page: Page, parcours: Parcours) {
	await etape(page, parcours, () => ajouterSon(page, 'Voix', 'Visite du jardin'), { duree: '1:00' });
	await etape(page, parcours, async () => { await bouton(page, 'Sous-titres').click(); await bouton(page, 'Écrire les sous-titres').click(); }, { duree: '1:00' });
	await expect(sousTitres(page)).toHaveCount(50);
}

test('voix, sous-titres, puis trois images posées une à une, l’une déplacée, l’une retirée', async ({ page }) => {
	const parcours = await partirDeRien(page);
	await voixEtSousTitres(page, parcours);
	await etape(page, parcours, () => amener(page, 'fleur0.jpg', 0), { duree: '1:00' });
	await auTrait(page, 10);
	await etape(page, parcours, async () => { await vignette(page, 'fleur1.jpg').hover(); await bouton(page, 'Poser « fleur1.jpg » au trait de lecture').click(); }, { duree: '1:00' });
	await etape(page, parcours, () => vignette(page, 'fleur2.jpg').dblclick(), { duree: '1:00' });
	expect(parcours.plans()).toEqual(['fleur0 3', 'fleur1 3', 'fleur2 3']);
	const [un, deux, trois] = ['fleur0', 'fleur1', 'fleur2'].map(parcours.planDe);
	await etape(page, parcours, async () => tirer(page, pose(page, trois), await enPx(page, -7)), { duree: '1:00', bougent: { [un]: 3, [deux]: 3 }, touches: [trois] });
	expect(parcours.plans()).toEqual(['fleur2 3', 'fleur0 3', 'fleur1 3']);
	await etape(page, parcours, async () => { await pose(page, un).click(); await outil(page, 'Supprimer').click(); }, { duree: '1:00', bougent: { [deux]: -3 }, touches: [un] });
	expect(parcours.plans()).toEqual(['fleur2 3', 'fleur1 3']);
	await expect(sousTitres(page)).toHaveCount(50);
	await capture(page, 'parcours-voix-puis-images');
	await toutAnnuler(page, parcours);
	expect(parcours.montage().pistes).toEqual([]);
});

test('une image glissée au milieu de la voix, loin du début, se range à la suite des images sans toucher au son', async ({ page }) => {
	const parcours = await partirDeRien(page);
	await voixEtSousTitres(page, parcours);
	await etape(page, parcours, () => amener(page, 'fleur0.jpg', 30), { duree: '1:00' });
	await etape(page, parcours, () => amener(page, 'fleur1.jpg', 40), { duree: '1:00' });
	expect(parcours.plans()).toEqual(['fleur0 3', 'fleur1 3']);
	await expect(sousTitres(page)).toHaveCount(50);
	await toutAnnuler(page, parcours);
});

test('dix images lâchées d’un coup sous une voix d’une minute', async ({ page }) => {
	const parcours = await partirDeRien(page, []);
	await voixEtSousTitres(page, parcours);
	await etape(page, parcours, () => lacher(page, FLEURS.map(({ nom }) => nom)), { duree: '1:00' });
	expect(parcours.plans()).toEqual(FLEURS.map(({ id }) => `${id} 3`));
	await expect(sousTitres(page)).toHaveCount(50);
	const [avant, retiree] = ['fleur0', 'fleur4'].map(parcours.planDe);
	const suivantes = Object.fromEntries(['fleur5', 'fleur6', 'fleur7', 'fleur8', 'fleur9'].map((un) => [parcours.planDe(un), -3]));
	await etape(page, parcours, async () => { await pose(page, retiree).click(); await outil(page, 'Supprimer').click(); }, { duree: '1:00', bougent: suivantes, touches: [retiree] });
	expect(parcours.planDe('fleur0')).toBe(avant);
	await toutAnnuler(page, parcours);
	expect(parcours.plans()).toEqual([]);
});

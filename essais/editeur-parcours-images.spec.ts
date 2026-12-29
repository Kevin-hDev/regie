// Les autres débuts d'un montage : une image puis une longue musique, un texte d'abord, une vidéo coupée, tout effacer, changer de format.
import { pose } from './montagePlein.ts';
import { expect, test } from './page.ts';
import { ajouterSon, amener, auTrait, etape, outil, partirDeRien, toutAnnuler, vignette } from './debutant.ts';
import { bouton } from './videoDonnees.ts';

test('une image puis une musique de trois minutes : la musique suit la durée des images, elle ne la fait pas', async ({ page }) => {
	const parcours = await partirDeRien(page);
	await etape(page, parcours, () => amener(page, 'fleur0.jpg', 0), { duree: '0:03' });
	await etape(page, parcours, () => ajouterSon(page, 'Musiques', 'Matin au jardin'), { duree: '0:03' });
	await bouton(page, 'Médias').click();
	await etape(page, parcours, () => vignette(page, 'fleur1.jpg').dblclick(), { duree: '0:06' });
	await etape(page, parcours, () => ajouterSon(page, 'Voix', 'Visite du jardin'), { duree: '1:00' });
	const [un, deux] = ['fleur0', 'fleur1'].map(parcours.planDe);
	await etape(page, parcours, async () => { await pose(page, un).click(); await outil(page, 'Supprimer').click(); }, { duree: '1:00', bougent: { [deux]: -3 }, touches: [un] });
	await toutAnnuler(page, parcours);
});

test('trois photos posées au trait l’une après l’autre se suivent dans cet ordre, et le trait passe après elles', async ({ page }) => {
	const parcours = await partirDeRien(page);
	for (const rang of [0, 1, 2]) {
		await vignette(page, `fleur${rang}.jpg`).hover();
		await bouton(page, `Poser « fleur${rang}.jpg » au trait de lecture`).click();
	}
	await expect.poll(parcours.plans).toEqual(['fleur0 3', 'fleur1 3', 'fleur2 3']);
	// Le trait est à la fin : une quatrième, bien plus tard, se met encore après.
	await page.waitForTimeout(400);
	await vignette(page, 'fleur3.jpg').hover();
	await bouton(page, 'Poser « fleur3.jpg » au trait de lecture').click();
	await expect.poll(parcours.plans).toEqual(['fleur0 3', 'fleur1 3', 'fleur2 3', 'fleur3 3']);
	// Remis au début, le trait décide de nouveau.
	await auTrait(page, 0);
	await vignette(page, 'fleur4.jpg').hover();
	await bouton(page, 'Poser « fleur4.jpg » au trait de lecture').click();
	await expect.poll(parcours.plans).toEqual(['fleur4 3', 'fleur0 3', 'fleur1 3', 'fleur2 3', 'fleur3 3']);
});

test('un texte d’abord, puis une vidéo : le texte reste où il est', async ({ page }) => {
	const parcours = await partirDeRien(page);
	await bouton(page, 'Textes').click();
	await etape(page, parcours, () => bouton(page, 'Poser un texte : Titre').click(), { duree: '0:03' });
	const texte = parcours.montage().dessus[0].id;
	await expect(pose(page, texte)).toBeVisible();
	await etape(page, parcours, () => amener(page, 'verger.mp4', 0), { duree: '0:12' });
	await etape(page, parcours, () => vignette(page, 'fleur0.jpg').dblclick(), { duree: '0:15' });
	// Un second texte dépasse la dernière image : il fait durer le montage, et ne suit pas celle qu'on ajoute ensuite.
	await auTrait(page, 14);
	await bouton(page, 'Textes').click();
	await etape(page, parcours, () => bouton(page, 'Poser un texte : Titre').click(), { duree: '0:17' });
	await bouton(page, 'Médias').click();
	await etape(page, parcours, () => vignette(page, 'fleur1.jpg').dblclick(), { duree: '0:18' });
	await toutAnnuler(page, parcours);
});

test('une vidéo coupée en trois, le morceau du milieu supprimé, une voix par-dessus', async ({ page }) => {
	const parcours = await partirDeRien(page);
	await etape(page, parcours, () => amener(page, 'verger.mp4', 0), { duree: '0:12' });
	const film = parcours.planDe('verger');
	await auTrait(page, 4);
	await etape(page, parcours, () => outil(page, 'Couper ici').click(), { duree: '0:12', touches: [film] });
	await auTrait(page, 8);
	await etape(page, parcours, () => outil(page, 'Couper ici').click(), { duree: '0:12', touches: [parcours.montage().plans[1].id] });
	expect(parcours.plans()).toEqual(['verger 4', 'verger 4', 'verger 4']);
	const [un, deux, trois] = parcours.montage().plans.map(({ id }) => id);
	await etape(page, parcours, async () => { await pose(page, deux).click(); await outil(page, 'Supprimer').click(); }, { duree: '0:08', bougent: { [trois]: -4 }, touches: [deux] });
	expect(parcours.montage().plans.map(({ debut_s }) => debut_s)).toEqual([0, 8]);
	await auTrait(page, 0);
	await etape(page, parcours, () => ajouterSon(page, 'Voix', 'Visite du jardin'), { duree: '1:00' });
	await etape(page, parcours, async () => { await pose(page, un).click(); await outil(page, 'Supprimer').click(); }, { duree: '1:00', bougent: { [trois]: -4 }, touches: [un] });
	await toutAnnuler(page, parcours);
});

test('tout supprimer puis recommencer', async ({ page }) => {
	const parcours = await partirDeRien(page);
	await etape(page, parcours, () => amener(page, 'fleur0.jpg', 0), { duree: '0:03' });
	await etape(page, parcours, () => ajouterSon(page, 'Voix', 'Visite du jardin'), { duree: '1:00' });
	await etape(page, parcours, () => ajouterSon(page, 'Musiques', 'Matin au jardin'), { duree: '1:00' });
	const [image, voix, musique] = [parcours.planDe('fleur0'), parcours.sonDe('visite'), parcours.sonDe('matin')];
	const retirer = (id: string) => async () => { await pose(page, id).click(); await outil(page, 'Supprimer').click(); };
	await etape(page, parcours, retirer(image), { duree: '1:00', touches: [image] });
	// La voix partie, la musique est seule : c'est elle qui fait durer le montage.
	await etape(page, parcours, retirer(voix), { duree: '3:00', touches: [voix] });
	await etape(page, parcours, retirer(musique), { duree: '0:00', touches: [musique] });
	await expect(page.locator('.pistes-vides')).toBeVisible();
	await etape(page, parcours, () => amener(page, 'fleur1.jpg', 0), { duree: '0:03' });
	await etape(page, parcours, () => ajouterSon(page, 'Voix', 'Visite du jardin'), { duree: '1:00' });
	await toutAnnuler(page, parcours);
});

test('changer le format en cours de route ne déplace et ne raccourcit rien', async ({ page }) => {
	const parcours = await partirDeRien(page);
	await etape(page, parcours, () => amener(page, 'fleur0.jpg', 0), { duree: '0:03' });
	await etape(page, parcours, () => amener(page, 'verger.mp4', 3), { duree: '0:15' });
	await auTrait(page, 5);
	await etape(page, parcours, () => ajouterSon(page, 'Bruitages', 'Coup de sécateur'), { duree: '0:15' });
	await etape(page, parcours, () => ajouterSon(page, 'Musiques', 'Matin au jardin'), { duree: '0:15' });
	await auTrait(page, 0);
	await etape(page, parcours, () => ajouterSon(page, 'Voix', 'Visite du jardin'), { duree: '1:00' });
	await page.keyboard.press('Escape');
	const volet = page.getByRole('region', { name: 'Réglages' });
	await etape(page, parcours, () => volet.getByRole('radio', { name: '1:1' }).click(), { duree: '1:00' });
	for (const cadence of ['25', '60']) {
		await etape(page, parcours, async () => { await volet.getByRole('button', { name: /^Images par seconde/ }).click(); await page.getByRole('menuitemradio', { name: cadence }).click(); }, { duree: '1:00' });
	}
	await toutAnnuler(page, parcours);
});

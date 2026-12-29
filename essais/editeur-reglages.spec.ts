// Le volet de réglages d'un montage : ce qu'il montre selon ce qui est choisi, et ce que chaque réglage envoie.
import type { Montage } from '../ecrans/plateforme/contrat/Montage.ts';
import { auTrait, montagePlein, ouvrirPlein, plan, pose } from './montagePlein.ts';
import { expect, test, type Page } from './page.ts';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';

const volet = (page: Page) => page.getByRole('region', { name: 'Réglages', exact: true });
const curseur = (page: Page, nom: string) => volet(page).getByRole('slider', { name: nom, exact: true });
const planDe = ({ plans }: Montage, id: string) => plans.find((un) => un.id === id)!;
/** Prend le curseur là où il est, et le mène à `part` de sa course. */
async function tirerCurseur(page: Page, nom: string, part: number, tenir = false): Promise<void> {
	const { x, y, width, height } = (await curseur(page, nom).boundingBox())!;
	await page.mouse.move(x + width / 2, y + height / 2);
	await page.mouse.down();
	await page.mouse.move(x + width * part, y + height / 2, { steps: 6 });
	if (!tenir) await page.mouse.up();
}

test('l’image d’un plan : chaque réglage part une fois, et ne touche que lui', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	const { gestes, etat } = await ouvrirPlein(page);
	await pose(page, 'b').click();
	await auTrait(page, 6);
	const depart = etat.vu.montage;
	const attendus = [
		[() => curseur(page, 'Zoom').fill('30'), { zoom: 2 }],
		[() => curseur(page, 'Rotation').fill('-90'), { rotation: -90 }],
		[() => curseur(page, 'Gauche-droite').fill('0.25'), { x: 0.25 }],
		[() => curseur(page, 'Haut-bas').fill('-0.5'), { y: -0.5 }],
		[() => curseur(page, 'Opacité').fill('0.4'), { opacite: 0.4 }],
		[() => volet(page).getByRole('radio', { name: 'Tout montrer' }).click(), { mode: 'tout_montrer' }],
		[() => volet(page).getByRole('button', { name: 'Retourner' }).click(), { miroir: true }],
	] as const;
	let voulu = planDe(depart, 'b').cadrage;
	for (const [rang, [faire, change]] of attendus.entries()) {
		await faire();
		voulu = { ...voulu, ...change };
		await expect.poll(() => planDe(etat.vu.montage, 'b').cadrage).toEqual(voulu);
		expect(gestes).toHaveLength(rang + 1);
		expect(gestes[rang].geste).toBe('cadrer');
	}
	expect(etat.vu.montage.plans.filter(({ id }) => id !== 'b')).toEqual(depart.plans.filter(({ id }) => id !== 'b'));
	await expect(volet(page).getByRole('button', { name: 'Retourner' })).toHaveAttribute('aria-pressed', 'true');
	await sansFauteGrave(page);
	expect(erreurs).toEqual([]);
});

test('un curseur se montre pendant qu’on le tire, part une fois lâché, et Annuler le remet', async ({ page }) => {
	const { gestes, etat } = await ouvrirPlein(page);
	await pose(page, 'b').click();
	await tirerCurseur(page, 'Opacité', 0.2, true);
	await expect(curseur(page, 'Opacité')).not.toHaveAttribute('aria-valuetext', /^100\s%$/);
	expect(gestes, 'rien ne part tant qu’on le tient').toHaveLength(0);
	await capture(page, 'editeur-reglages-geste');
	await page.mouse.up();
	await expect.poll(() => gestes.length).toBe(1);
	expect(planDe(etat.vu.montage, 'b').cadrage.opacite).toBeLessThan(0.5);
	await page.getByRole('toolbar').getByRole('button', { name: 'Annuler', exact: true }).click();
	await expect.poll(() => planDe(etat.vu.montage, 'b').cadrage.opacite).toBe(1);
	await expect(curseur(page, 'Opacité')).toHaveAttribute('aria-valuetext', /^100\s%$/);
});

test('une IA passe pendant qu’on tire un curseur : son changement et le nôtre restent', async ({ page }) => {
	const vivant = await ouvrirPlein(page);
	await pose(page, 'b').click();
	await tirerCurseur(page, 'Opacité', 0.2, true);
	await vivant.ailleurs((montage) => ({ ...montage, plans: montage.plans.filter(({ id }) => id !== 'f').map((un) => (un.id === 'b' ? { ...un, duree_s: 3, cadrage: { ...un.cadrage, zoom: 2 } } : un)) }));
	await expect.poll(() => vivant.etat.lectures).toBeGreaterThan(1);
	await page.mouse.up();
	await expect.poll(() => vivant.gestes.length).toBe(1);
	await expect.poll(() => planDe(vivant.etat.vu.montage, 'b').cadrage.opacite).toBeLessThan(0.5);
	expect(planDe(vivant.etat.vu.montage, 'b')).toMatchObject({ duree_s: 3, cadrage: { zoom: 2 } });
	expect(vivant.etat.vu.montage.plans).toHaveLength(5);
});

test('le son d’un plan : volume, points, fondus, silence et voix', async ({ page }) => {
	const { gestes, etat } = await ouvrirPlein(page);
	await pose(page, 'b').click();
	await auTrait(page, 6);
	await volet(page).getByRole('tab', { name: 'Son' }).click();
	await curseur(page, 'Volume').fill('-12');
	await curseur(page, 'Fondu de début').fill('1.5');
	await curseur(page, 'Fondu de fin').fill('0.7');
	await volet(page).getByRole('switch', { name: 'Couper le son' }).click();
	await volet(page).getByRole('switch', { name: 'Compte comme une voix' }).click();
	await expect.poll(() => gestes.map(({ geste }) => geste)).toEqual(['volume', 'fondu', 'fondu', 'silence', 'baisser_sous_la_voix']);
	await expect.poll(() => planDe(etat.vu.montage, 'b')).toMatchObject({ volume: -12, fondu_debut_s: 1.5, fondu_fin_s: 0.7, muet: true, compte_comme_voix: false });
	await volet(page).getByRole('button', { name: 'Changer le volume à cet instant' }).click();
	await expect.poll(() => Array.isArray(planDe(etat.vu.montage, 'b').volume)).toBe(true);
	await pose(page, 'c').click();
	await expect(volet(page).getByRole('tab', { name: 'Son' }), 'on règle souvent la même chose sur plusieurs plans').toHaveAttribute('aria-selected', 'true');
	await pose(page, 'd').click();
	await expect(volet(page)).toContainText("Ce plan n'a pas de son.");
	await expect(volet(page).getByRole('slider')).toHaveCount(0);
});

test('une musique a sa vitesse et sa baisse sous la voix ; une voix, non', async ({ page }) => {
	const { gestes, etat } = await ouvrirPlein(page);
	const musique = () => etat.vu.montage.pistes.find(({ sorte }) => sorte === 'musique')!.parties[0];
	await pose(page, 'sm').click();
	await curseur(page, 'Volume').fill('-25');
	await curseur(page, 'Vitesse').fill('1.1');
	await volet(page).getByRole('switch', { name: 'Garder la hauteur du son' }).click();
	await expect(curseur(page, 'De combien')).toHaveCount(0);
	await volet(page).getByRole('switch', { name: 'Baisser sous la voix' }).click();
	await expect(curseur(page, 'De combien')).toHaveAttribute('aria-valuetext', /^−10\sdB$/);
	await curseur(page, 'De combien').fill('16');
	await expect.poll(musique).toMatchObject({ volume: -25, vitesse: 1.1, garder_hauteur: false, baisse_db: 16 });
	await volet(page).getByRole('switch', { name: 'Baisser sous la voix' }).click();
	await expect.poll(() => musique().baisse_db ?? null).toBe(null);
	expect(gestes.map(({ geste }) => geste)).toEqual(['volume', 'vitesse', 'hauteur', 'baisser_sous_la_voix', 'baisser_sous_la_voix', 'baisser_sous_la_voix']);
	await sansFauteGrave(page);
	await pose(page, 'sv1').click();
	await expect(curseur(page, 'Volume')).toBeVisible();
	await expect(curseur(page, 'Vitesse')).toHaveCount(0);
	await expect(volet(page).getByRole('switch')).toHaveCount(0);
});

test('rien de choisi : le format, les images par seconde et le fond ; le lecteur prend la forme du montage', async ({ page }) => {
	const { gestes, etat } = await ouvrirPlein(page);
	const forme = async () => { const { width, height } = (await page.locator('.lecteur canvas').boundingBox())!; return Math.round((width / height) * 100) / 100; };
	await expect(volet(page)).toContainText('Rien de choisi');
	expect(await forme()).toBe(0.56);
	await volet(page).getByRole('radio', { name: '1:1' }).click();
	await expect.poll(forme).toBe(1);
	await page.getByRole('button', { name: 'Images par seconde' }).click();
	await page.getByRole('menuitemradio', { name: '25' }).click();
	await page.getByRole('button', { name: 'Fond' }).click();
	await page.getByRole('menuitemradio', { name: 'Blanc' }).click();
	await expect.poll(() => etat.vu.montage.format).toEqual({ proportions: '1:1', images_par_s: 25, fond: 'blanc' });
	await page.getByRole('group', { name: 'Commandes' }).getByRole('button', { name: /^Format/ }).click();
	await page.getByRole('menuitemradio', { name: '16:9' }).click();
	await expect.poll(forme).toBe(1.78);
	await expect(volet(page).getByRole('radio', { name: '16:9' })).toBeChecked();
	expect(gestes.map(({ geste }) => geste)).toEqual(['format', 'format', 'format', 'format']);
});

test('« Zones cachées par les applis » : un réseau à la fois, et seulement là où Régie les connaît', async ({ page }) => {
	const { gestes } = await ouvrirPlein(page);
	const zones = page.locator('.lecteur .zones-cachees');
	const bouton = page.getByRole('button', { name: /^Zones cachées par les applis/ });
	const choisir = async (nom: string) => { await bouton.click(); await page.getByRole('menuitemradio', { name: nom, exact: true }).click(); };
	await expect(zones).toHaveCount(0);
	await choisir('TikTok');
	await expect(zones).toHaveCount(1);
	const tiktok = await zones.locator('i').evaluateAll((liste) => liste.map((un) => un.getAttribute('style')));
	await capture(page, 'editeur-reglages-zones');
	await choisir('Instagram');
	await expect(zones).toHaveCount(1);
	expect(await zones.locator('i').evaluateAll((liste) => liste.map((un) => un.getAttribute('style')))).not.toEqual(tiktok);
	await volet(page).getByRole('radio', { name: '16:9' }).click();
	await expect(zones).toHaveCount(0);
	await expect(bouton).toHaveAttribute('aria-disabled', 'true');
	await expect(bouton).toHaveAccessibleName('Zones cachées par les applis : Régie ne les connaît que pour le format 9:16');
	await volet(page).getByRole('radio', { name: '9:16' }).click();
	await choisir('Aucune');
	await expect(zones).toHaveCount(0);
	expect(gestes.map(({ geste }) => geste), 'regarder les zones ne change pas le montage').toEqual(['format', 'format']);
});

test('un montage d’une Régie plus récente se regarde, réglages éteints', async ({ page }) => {
	const { gestes } = await ouvrirPlein(page, montagePlein({ suite: { lecture_seule: true } }));
	await expect(volet(page).getByRole('radio', { name: '4:5' })).toBeDisabled();
	await pose(page, 'b').click();
	for (const un of await volet(page).getByRole('slider').all()) await expect(un).toBeDisabled();
	await expect(volet(page).getByRole('button', { name: 'Recadrer' })).toBeDisabled();
	await expect(page.locator('.cadre-plan[data-pris]')).toHaveCount(0);
	expect(gestes).toHaveLength(0);
});

test('la piste coupée se dit dans les réglages de ce qu’elle porte', async ({ page }) => {
	const vu = montagePlein({ plans: [plan('a', 'semis', 4), plan('b', 'arrosage', 5)] });
	await ouvrirPlein(page, { ...vu, montage: { ...vu.montage, plans_muets: true, pistes: vu.montage.pistes.map((une) => ({ ...une, coupee: une.sorte === 'musique' })) } });
	await pose(page, 'sm').click();
	await expect(volet(page)).toContainText('Le son de cette piste est coupé.');
	await pose(page, 'b').click();
	await volet(page).getByRole('tab', { name: 'Son' }).click();
	await expect(volet(page)).toContainText('Le son de cette piste est coupé.');
});

for (const langue of ['fr', 'en', 'es', 'it', 'ru', 'zh-Hant']) test(`en ${langue}, large ou étroit, aucun mot du volet n’est coupé`, async ({ page }) => {
	const volets = page.locator('.volet-reglages');
	/** Un mot plus large que sa place : coupé, ou posé sur son voisin. */
	const coupes = () => page.locator(['h2 button', 'label', 'output', '.coupe', '[role=tab]', '.discret', '.interrupteur'].map((un) => `.volet-reglages ${un}`).join() + ', .rail-ajouts button').evaluateAll((liste) => liste.filter((un) => un.clientWidth > 0 && un.scrollWidth > un.clientWidth + 1).map((un) => un.textContent));
	const francais = /Cadrage|Remplir|Gauche|Recadrer|Retourner|Bord |Fondu|Baisser|Images par|Rien de/;
	await ouvrirPlein(page, undefined, { langue });
	await expect(pose(page, 'b')).toBeVisible();
	const regarder = async (ou: string) => {
		expect(await coupes(), ou).toEqual([]);
		if (langue !== 'fr') expect(await volets.innerText(), ou).not.toMatch(francais);
	};
	await regarder('rien de choisi');
	for (const [width, height] of [[1280, 800], [640, 480]]) {
		await page.setViewportSize({ width, height });
		await pose(page, 'b').click();
		await expect(volets).toBeVisible();
		await regarder(`image, à ${width}`);
		await volets.locator('.boutons-ligne .bouton').first().click();
		await expect(page.locator('.recadrer')).toBeVisible();
		await regarder(`bords, à ${width}`);
		await volets.getByRole('tab').nth(1).click();
		await regarder(`son, à ${width}`);
		await volets.getByRole('tab').nth(0).click();
		await pose(page, 'sm').click();
		await regarder(`musique, à ${width}`);
		if (langue === 'ru') await capture(page, `editeur-reglages-ru-${width}`);
	}
});

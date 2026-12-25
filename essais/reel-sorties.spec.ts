// Les sorties et leurs chiffres sur les vraies commandes : programmer, déplacer, dire en ligne, se dédire, noter, et rouvrir.
import { expect, type Page } from '@playwright/test';
import { annuler, avis } from './gestesBibliotheque.ts';
import { ouvrir } from './gestesControle.ts';
import { aParis, direEnLigne, joursAvantMardi, ligne, noterChiffres, pain, parisDe, programmer } from './gestesSorties.ts';
import { suivreErreurs } from './regard.ts';
import { bouton } from './videoDonnees.ts';
import { test, type VraiBanc } from './vraiBanc.ts';

test.use({ timezoneId: 'Europe/Paris' });

const LIEN = 'https://exemple.test/pain';
const DEJA_NOTE = "Des chiffres sont notés pour cette sortie. Retire-les d'abord.";

const sorties = async (reel: VraiBanc) => (await reel.fiche('Pain')).sorties;
const aller = (page: Page, reel: VraiBanc, adresse: string) => page.goto(`${reel.adresse}/#/${adresse}`);
const programmees = (page: Page) => page.getByRole('main').getByRole('option', { name: /^Pain/ });
const carte = (page: Page, le: Date) => page.locator(`section[data-cible="${parisDe(le).cle}"]`).getByRole('link', { name: 'Pain' });
const groupe = (page: Page, name: string) => page.getByRole('main').getByRole('list', { name, exact: true });

test('programmer deux réseaux pour demain : la liste et le calendrier la montrent, « Annuler » la retire, ⇧⌘Z la rend', async ({ page, reel }) => {
	const erreurs = suivreErreurs(page);
	const video = await pain(page, reel);
	const demain = aParis(1, '18:00');
	const calendrier = () => aller(page, reel, `calendrier?jour=${parisDe(demain).cle}`);
	const montree = async () => {
		await aller(page, reel, 'videos/programmees');
		await expect(programmees(page)).toHaveCount(1);
		await calendrier();
		await expect(carte(page, demain)).toContainText('18 h 00');
		await expect(carte(page, demain)).toContainText('TikTok, Instagram');
	};
	await programmer(page, ['TikTok', 'Instagram'], demain);
	for (const reseau of ['TikTok', 'Instagram']) await expect(ligne(page, reseau)).toContainText('Prévue demain à 18 h 00');
	const prevues = await sorties(reel);
	expect(Object.keys(prevues).sort()).toEqual(['instagram', 'tiktok']);
	for (const sortie of Object.values(prevues)) expect(parisDe(sortie!.prevue_le!)).toEqual(parisDe(demain));
	await montree();

	// L'avis suit d'un écran à l'autre.
	await annuler(page);
	await expect(carte(page, demain)).toHaveCount(0);
	await expect(page.getByText('Aucune sortie au calendrier.')).toBeVisible();
	await aller(page, reel, 'videos/programmees');
	await expect(page.getByText('Aucune sortie prévue.')).toBeVisible();
	expect(await sorties(reel)).toEqual({});

	await ouvrir(page, reel, video, 'sorties');
	for (const reseau of ['TikTok', 'Instagram']) await expect(ligne(page, reseau)).not.toContainText('Prévue');
	await page.keyboard.press('ControlOrMeta+Shift+z');
	await expect(ligne(page, 'TikTok')).toContainText('Prévue demain à 18 h 00');
	await page.keyboard.press('ControlOrMeta+z');
	await expect(ligne(page, 'TikTok')).not.toContainText('Prévue');
	await page.keyboard.press('ControlOrMeta+Shift+z');
	await expect(ligne(page, 'Instagram')).toContainText('Prévue demain à 18 h 00');
	expect(await sorties(reel)).toEqual(prevues);
	await montree();
	expect(erreurs).toEqual([]);
});

test('glisser la sortie d’un jour à l’autre garde son heure, et la fiche porte la nouvelle date', async ({ page, reel }) => {
	const erreurs = suivreErreurs(page);
	await pain(page, reel);
	const rang = joursAvantMardi();
	const [mardi, jeudi] = [aParis(rang, '18:00'), aParis(rang + 2, '18:00')];
	await programmer(page, ['TikTok', 'Instagram'], mardi);
	await aller(page, reel, `calendrier?jour=${parisDe(mardi).cle}`);
	await carte(page, mardi).hover();
	await page.mouse.down();
	const { x, y, width, height } = (await page.locator(`section[data-cible="${parisDe(jeudi).cle}"]`).boundingBox())!;
	await page.mouse.move(x + width / 2, y + height - 10, { steps: 4 });
	await page.mouse.up();
	await expect(carte(page, jeudi)).toContainText('18 h 00');
	await expect(carte(page, mardi)).toHaveCount(0);
	await expect.poll(async () => Object.values(await sorties(reel)).map((sortie) => parisDe(sortie!.prevue_le!))).toEqual([parisDe(jeudi), parisDe(jeudi)]);
	expect(erreurs).toEqual([]);
});

test('heure passée : l’accueil demande, un faux lien ne garde rien, le bon la range en ligne', async ({ page, reel }) => {
	const erreurs = suivreErreurs(page);
	const video = await pain(page, reel);
	const hier = aParis(-1, '18:00');
	await programmer(page, ['TikTok'], hier);
	await aller(page, reel, '');
	const question = groupe(page, 'Est-elle en ligne ?');
	await question.getByRole('button', { name: 'Oui, elle est en ligne : Pain' }).click();
	const champ = page.getByRole('dialog').getByRole('textbox', { name: /^Lien sur TikTok/ });
	for (const faux of ['pas un lien', 'exemple.test/pain', 'https://exemple.test/avec espace']) {
		await champ.fill(faux);
		await bouton(page, 'Noter').click();
		await expect(page.getByText('Ce lien ne commence pas par https://')).toBeVisible();
	}
	// Le moteur refuse aussi, sans rien garder, ce que l'écran n'aurait pas arrêté.
	await expect(reel.agir<'constater'>({ type: 'constater', video, reseau: 'tiktok', le: hier.toISOString().replace('.000', ''), lien: 'pas un lien' })).rejects.toThrow();
	expect((await sorties(reel)).tiktok).toMatchObject({ sortie_le: null, lien: '' });
	await champ.fill(LIEN);
	await bouton(page, 'Noter').click();
	await expect(question).toHaveCount(0);
	await expect(groupe(page, 'Dernières sorties').getByRole('listitem')).toContainText(['Pain']);
	const { tiktok } = await sorties(reel);
	expect(tiktok!.lien).toBe(LIEN);
	// L'heure proposée est l'heure prévue.
	expect(parisDe(tiktok!.sortie_le!)).toEqual(parisDe(hier));
	await ouvrir(page, reel, video, 'sorties');
	await expect(ligne(page, 'TikTok')).toContainText('En ligne depuis hier à 18 h 00');
	await expect(ligne(page, 'TikTok')).toContainText(LIEN);
	expect(erreurs).toEqual([]);
});

test('se dédire rend la sortie à son état d’avant', async ({ page, reel }) => {
	const erreurs = suivreErreurs(page);
	await pain(page, reel);
	await programmer(page, ['TikTok'], aParis(-1, '18:00'));
	const avant = await sorties(reel);
	await direEnLigne(page, 'TikTok', { lien: LIEN });
	await expect(ligne(page, 'TikTok')).toContainText('En ligne depuis');
	expect((await sorties(reel)).tiktok!.sortie_le).not.toBeNull();
	await bouton(page, 'Corriger : TikTok').click();
	await bouton(page, "Elle n'est pas en ligne").click();
	await expect(page.getByRole('dialog')).toHaveCount(0);
	await expect(ligne(page, 'TikTok')).toContainText('Est-elle en ligne ?');
	await expect(ligne(page, 'TikTok')).not.toContainText(LIEN);
	expect(await sorties(reel)).toEqual(avant);
	expect(erreurs).toEqual([]);
});

test('les chiffres : pas avant la mise en ligne ; noter, corriger, retirer, annuler ; et plus moyen de se dédire', async ({ page, reel }) => {
	const erreurs = suivreErreurs(page);
	const video = await pain(page, reel);
	await programmer(page, ['TikTok'], aParis(1, '18:00'));
	await expect(bouton(page, 'Noter les chiffres : TikTok')).toHaveCount(0);
	const chiffres = { vues: 1, jaime: null, commentaires: null, partages: null, enregistrements: null, temps_moyen_s: null, partis_avant_3_s: null };
	await expect(reel.agir<'noter_chiffres'>({ type: 'noter_chiffres', video, reseau: 'tiktok', releve: null, le: aParis(-1, '12:00').toISOString().replace('.000', ''), chiffres })).rejects.toThrow("Dis d'abord que la vidéo est en ligne sur ce réseau.");

	await direEnLigne(page, 'TikTok', { lien: LIEN, quand: aParis(-3, '09:00') });
	await noterChiffres(page, 'TikTok', { Vues: '1 200', "J'aime": '40' }, aParis(-2, '12:00'));
	await noterChiffres(page, 'TikTok', { Vues: '3 400' }, aParis(-1, '12:00'));
	const zone = ligne(page, 'TikTok');
	const dernier = zone.locator('.releves > p');
	await expect(dernier).toContainText('3 400 vues');
	await expect(dernier).not.toContainText("J'aime");
	const vues = async () => (await sorties(reel)).tiktok!.releves.map((releve) => releve.chiffres.vues);
	expect(await vues()).toEqual([1200, 3400]);

	await bouton(page, 'Tous les relevés').click();
	const tous = page.getByRole('list', { name: 'Tous les relevés : TikTok' }).getByRole('listitem');
	await tous.nth(1).getByRole('button').click();
	await page.getByRole('dialog').getByRole('textbox', { name: /^Vues/ }).fill('1 500');
	await bouton(page, 'Enregistrer').click();
	await expect(tous.nth(1)).toContainText('1 500 vues');
	await expect(dernier).toContainText('3 400 vues');
	expect(await vues()).toEqual([1500, 3400]);

	await tous.nth(0).getByRole('button').click();
	await bouton(page, 'Retirer ce relevé').click();
	await expect(dernier).toContainText('1 500 vues');
	expect(await vues()).toEqual([1500]);
	await annuler(page);
	await expect(dernier).toContainText('3 400 vues');
	expect(await vues()).toEqual([1500, 3400]);

	const avant = await sorties(reel);
	await bouton(page, 'Corriger : TikTok').click();
	await bouton(page, "Elle n'est pas en ligne").click();
	await expect(avis(page)).toContainText(DEJA_NOTE);
	await expect(page.getByRole('dialog')).toBeVisible();
	await page.keyboard.press('Escape');
	await expect(zone).toContainText('En ligne depuis');
	expect(await sorties(reel)).toEqual(avant);
	// Le refus voulu : le navigateur note la réponse, une fois, et rien d'autre.
	expect(erreurs).toEqual([expect.stringContaining('status of 400')]);
});

test('l’écran Chiffres montre la vidéo et ses valeurs ; un chiffre vide se lit « pas noté », jamais 0', async ({ page, reel }) => {
	const erreurs = suivreErreurs(page);
	await pain(page, reel);
	await direEnLigne(page, 'TikTok', { quand: aParis(-2, '09:00') });
	await noterChiffres(page, 'TikTok', { Vues: '1 200', "J'aime": '40', 'Temps moyen regardé': '13,5' });
	expect((await sorties(reel)).tiktok!.releves[0]!.chiffres).toMatchObject({ vues: 1200, jaime: 40, temps_moyen_s: 13.5, commentaires: null, partages: null });
	await aller(page, reel, 'chiffres');
	const rangee = page.getByRole('region', { name: 'Chiffres' }).locator('tbody tr');
	await expect(rangee).toHaveCount(1);
	await expect(rangee.locator('th')).toHaveText('Pain');
	// Sortie, vues, j'aime, commentaires, partages, enregistrements, temps, avant 3 s, relevé.
	await expect(rangee.locator('td')).toHaveText([/\d/, /^1\s200$/, '40', 'pas noté', 'pas noté', 'pas noté', /^13,5\s*s$/, 'pas noté', /\d/]);
	expect(erreurs).toEqual([]);
});

test('rouvrir Régie rend les sorties, le lien et les relevés à l’identique', async ({ page, reel }) => {
	const erreurs = suivreErreurs(page);
	const video = await pain(page, reel);
	await programmer(page, ['TikTok', 'Instagram'], aParis(1, '18:00'));
	await direEnLigne(page, 'TikTok', { lien: LIEN, quand: aParis(-3, '09:00') });
	await noterChiffres(page, 'TikTok', { Vues: '1 200' }, aParis(-2, '12:00'));
	await noterChiffres(page, 'TikTok', { Vues: '3 400', Partages: '7' }, aParis(-1, '12:00'));
	const avant = await sorties(reel);
	const lignes = page.locator('.volet-sorties li[data-reseau]');
	const dites = await lignes.allInnerTexts();
	// La page d'abord : sinon elle verrait son banc s'arrêter.
	await page.goto('about:blank');
	await reel.lancer('Films');
	await ouvrir(page, reel, video, 'sorties');
	await expect(ligne(page, 'TikTok')).toContainText('3 400 vues');
	await expect.poll(() => lignes.allInnerTexts()).toEqual(dites);
	expect(await sorties(reel)).toEqual(avant);
	expect(avant.tiktok).toMatchObject({ lien: LIEN, releves: [{ chiffres: { vues: 1200 } }, { chiffres: { vues: 3400, partages: 7 } }] });
	expect(erreurs).toEqual([]);
});

test('une annonce suffit : accueil, calendrier et Programmées suivent sans recharger', async ({ page, reel }) => {
	const erreurs = suivreErreurs(page);
	const video = await pain(page, reel);
	const demain = aParis(1, '18:00');
	const iso = (le: Date) => le.toISOString().replace('.000', '');
	const prevoir = (le: Date | null) => reel.agir<'planifier'>({ type: 'planifier', video, reseaux: ['tiktok'], le: le && iso(le) });
	await page.evaluate(() => { Object.assign(window, { sansRechargement: true }); });
	const marque = () => page.evaluate(() => (window as { sansRechargement?: boolean }).sansRechargement);

	// Dans chaque écran ouvert, l'action vient d'ailleurs : seule l'annonce peut le mettre à jour.
	await aller(page, reel, '');
	await expect(page.getByRole('main')).toContainText('Rien à finir pour le moment.');
	await expect(groupe(page, 'Dans les sept jours')).toHaveCount(0);
	await prevoir(demain);
	await expect(groupe(page, 'Dans les sept jours').getByRole('listitem')).toContainText(['Pain']);
	await prevoir(aParis(-1, '18:00'));
	await groupe(page, 'Est-elle en ligne ?').getByRole('button', { name: 'Oui, elle est en ligne : Pain' }).click();
	await bouton(page, 'Noter').click();
	await expect(groupe(page, 'Est-elle en ligne ?')).toHaveCount(0);
	await expect(groupe(page, 'Dernières sorties').getByRole('listitem')).toContainText(['Pain']);
	await reel.agir<'constater'>({ type: 'constater', video, reseau: 'tiktok', le: null, lien: '' });
	await expect(groupe(page, 'Est-elle en ligne ?').getByRole('listitem')).toHaveCount(1);
	await expect(groupe(page, 'Dernières sorties')).toHaveCount(0);

	await aller(page, reel, `calendrier?jour=${parisDe(demain).cle}`);
	await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
	await prevoir(demain);
	await expect(carte(page, demain)).toContainText('18 h 00');
	await prevoir(null);
	await expect(carte(page, demain)).toHaveCount(0);

	await aller(page, reel, 'videos/programmees');
	await expect(page.getByText('Aucune sortie prévue.')).toBeVisible();
	await prevoir(demain);
	await expect(programmees(page)).toHaveCount(1);
	await prevoir(null);
	await expect(programmees(page)).toHaveCount(0);
	expect(await marque()).toBe(true);
	expect(erreurs).toEqual([]);
});

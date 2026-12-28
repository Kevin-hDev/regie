// La porte des IA : la section des réglages, l'avis quand une IA écrit, la marque sur sa réponse. Banc joué.
import { expect, test, type Page } from './page.ts';
import type { ClaudeCode } from '../ecrans/plateforme/contrat/ClaudeCode.ts';
import type { Erreur } from '../ecrans/plateforme/contrat/Erreur.ts';
import type { PorteIaVue } from '../ecrans/plateforme/contrat/PorteIaVue.ts';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { banc, detail, retour } from './videoDonnees.ts';

// Ni espaces ni ponctuation retouchés à la copie : « : » et un long mot sans coupure compris.
const COMMANDE = `claude plugin marketplace add '/donnees/${'un-long-dossier'.repeat(8)} : suite/claude-code'\nclaude plugin install regie@regie --scope user`;
const REGLAGE = '{\n  "mcpServers": {\n    "regie": {\n      "command": "regie",\n      "args": ["--ia", "porte.json"]\n    }\n  }\n}';
const FERMEE: PorteIaVue = { ouverte: false, branchement: null, empechee: null, derniere_le: null };
const OUVERTE: PorteIaVue = { ...FERMEE, ouverte: true, branchement: { commande: COMMANDE, reglage: REGLAGE } };
const PHRASE_REFUS = "Régie n'a pas pu écrire ce réglage. Libère de la place, puis recommence.";
const REFUS: Erreur = { code: 'disque', message: PHRASE_REFUS, reessayable: false };

async function reglages(page: Page, depart: PorteIaVue = FERMEE, refus: { porte_ia?: Erreur; ouvrir_porte_ia?: Erreur; brancher_claude?: Erreur } = {}, claude: ClaudeCode = 'absent') {
	const etat = { vue: depart, claude };
	const joue = await banc(page, {
		porte_ia: () => etat.vue,
		ouvrir_porte_ia: ({ ouverte }: { ouverte: boolean }) => (etat.vue = ouverte ? OUVERTE : FERMEE),
		claude_code: () => etat.claude,
		brancher_claude: ({ branche }: { branche: boolean }) => (etat.claude = branche ? 'branche' : 'a_brancher'),
	}, refus);
	await page.goto('/#/reglages/ia');
	const section = page.getByRole('region', { name: 'Connecter une IA' });
	const interrupteur = section.getByRole('switch', { name: 'Laisser une IA se connecter' });
	return { ...joue, etat, section, interrupteur };
}

test('fermée : on lit ce qu’elle pourra faire avant d’ouvrir, et il n’y a rien à copier', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	const { section, interrupteur } = await reglages(page);
	await expect(interrupteur).toHaveAttribute('aria-checked', 'false');
	const droits = page.getByRole('region', { name: 'Ce que tu permets à ton IA' });
	await expect(droits.getByRole('checkbox')).toHaveCount(12);
	await expect(droits.getByRole('group', { name: 'Toujours permis, porte ouverte' }).getByRole('listitem')).toHaveCount(4);
	await expect(droits).toContainText('tes notes comprises');
	await expect(droits.getByRole('group', { name: 'Toujours à toi' }).getByRole('listitem')).toHaveCount(5);
	await expect(section.locator('pre')).toHaveCount(0);
	await expect(section).not.toContainText('se réveille');
	await section.scrollIntoViewIfNeeded();
	await capture(page, 'porte-ia-fermee');
	await sansFauteGrave(page);
	expect(erreurs).toEqual([]);
});

test('ouvrir montre les deux textes, qui se copient au caractère près, puis la dernière demande', async ({ page, context }) => {
	await context.grantPermissions(['clipboard-read', 'clipboard-write']);
	const { section, interrupteur, demandes, etat, annoncer } = await reglages(page);
	await interrupteur.click();
	await expect.poll(() => demandes.find(({ type }) => type === 'ouvrir_porte_ia')).toEqual({ type: 'ouvrir_porte_ia', ouverte: true });
	await expect(interrupteur).toHaveAttribute('aria-checked', 'true');
	await expect(section.locator('pre')).toHaveText([COMMANDE, REGLAGE], { useInnerText: true });
	const lu = () => page.evaluate(() => navigator.clipboard.readText());
	await section.getByRole('button', { name: 'Copier les lignes pour Claude Code' }).click();
	await expect.poll(lu).toBe(COMMANDE);
	await section.getByRole('button', { name: 'Copier le réglage pour une autre IA' }).click();
	await expect.poll(lu).toBe(REGLAGE);
	await expect(section).toContainText("Aucune demande depuis l'ouverture de Régie. Fermée, Régie se réveille sans fenêtre");
	await section.scrollIntoViewIfNeeded();
	await capture(page, 'porte-ia-ouverte');
	await sansFauteGrave(page);

	const le = new Date();
	le.setHours(18, 40, 0, 0);
	etat.vue = { ...OUVERTE, derniere_le: le.toISOString() };
	await annoncer({ type: 'porte_ia' });
	await expect(section).toContainText(/Dernière demande\s: 18\sh\s40/);
	le.setDate(le.getDate() - 2);
	etat.vue = { ...OUVERTE, derniere_le: le.toISOString() };
	await annoncer({ type: 'porte_ia' });
	await expect(section).toContainText(/Dernière demande\s: \d+\s\S+ à 18\sh\s40/);
});

test('Claude Code trouvé : un clic le branche, un autre le débranche, et rien à copier pour lui', async ({ page }) => {
	const { section, demandes } = await reglages(page, OUVERTE, {}, 'a_brancher');
	const lui = section.getByRole('group', { name: 'Pour Claude Code' });
	await expect(section.locator('pre')).toHaveText([REGLAGE], { useInnerText: true });
	await lui.scrollIntoViewIfNeeded();
	await capture(page, 'porte-ia-a-brancher');
	await lui.getByRole('button', { name: 'Brancher Claude Code', exact: true }).click();
	await expect(lui).toContainText('Branché.');
	expect(demandes.filter(({ type }) => type === 'brancher_claude')).toEqual([{ type: 'brancher_claude', branche: true }]);
	await capture(page, 'porte-ia-branche');
	await sansFauteGrave(page);
	await lui.getByRole('button', { name: 'Débrancher Claude Code' }).click();
	await expect(lui.getByRole('button', { name: 'Brancher Claude Code', exact: true })).toBeEnabled();
});

test('Claude Code refuse : la phrase de Régie, et les lignes à copier apparaissent', async ({ page }) => {
	const phrase = 'Claude Code ne répond pas comme prévu. Copie les lignes dans un terminal.';
	const { section } = await reglages(page, OUVERTE, { brancher_claude: { code: 'interne', message: phrase, reessayable: false } }, 'a_brancher');
	await section.getByRole('button', { name: 'Brancher Claude Code' }).click();
	await expect(page.getByRole('status')).toContainText('ne répond pas');
	await expect(section.locator('pre')).toHaveText([COMMANDE, REGLAGE], { useInnerText: true });
});

test('empêchée : la phrase de Régie, l’interrupteur allumé, rien à copier', async ({ page }) => {
	const phrase = "Range d'abord Régie dans le dossier Applications, puis relance-la.";
	const { section, interrupteur } = await reglages(page, { ...FERMEE, ouverte: true, empechee: phrase });
	await expect(interrupteur).toHaveAttribute('aria-checked', 'true');
	await expect(section.locator('.bandeau')).toContainText(phrase);
	await expect(section.locator('pre')).toHaveCount(0);
	await section.scrollIntoViewIfNeeded();
	await capture(page, 'porte-ia-empechee');
	await sansFauteGrave(page);
});

test('lecture en erreur, puis « Réessayer »', async ({ page }) => {
	const refus: { porte_ia?: Erreur } = { porte_ia: REFUS };
	const { section, interrupteur } = await reglages(page, FERMEE, refus);
	await expect(section).toContainText(PHRASE_REFUS);
	await expect(interrupteur).toHaveCount(0);
	delete refus.porte_ia;
	await section.getByRole('button', { name: 'Réessayer' }).click();
	await expect(interrupteur).toBeVisible();
});

test('ouvrir refusé : l’avis le dit, la porte est relue et l’interrupteur garde sa place', async ({ page }) => {
	const { interrupteur, demandes } = await reglages(page, FERMEE, { ouvrir_porte_ia: REFUS });
	await interrupteur.click();
	await expect(page.locator('.avis[data-erreur]')).toContainText(PHRASE_REFUS);
	await expect.poll(() => demandes.filter(({ type }) => type === 'porte_ia').length).toBe(2);
	await expect(interrupteur).toHaveAttribute('aria-checked', 'false');
});

test('tout au clavier, et rien ne défile de côté en fenêtre étroite', async ({ page, context }) => {
	await context.grantPermissions(['clipboard-read', 'clipboard-write']);
	await page.setViewportSize({ width: 640, height: 800 });
	const { section, interrupteur } = await reglages(page);
	const jusqua = async (voulu: ReturnType<Page['getByRole']>) => {
		for (let essai = 0; essai < 80 && !(await voulu.evaluate((element) => element === document.activeElement)); essai += 1) await page.keyboard.press('Tab');
		await expect(voulu).toBeFocused();
	};
	await jusqua(interrupteur);
	await page.keyboard.press('Space');
	await expect(interrupteur).toHaveAttribute('aria-checked', 'true');
	const copier = section.getByRole('button', { name: 'Copier les lignes pour Claude Code' });
	await jusqua(copier);
	await page.keyboard.press('Enter');
	await expect.poll(() => page.evaluate(() => navigator.clipboard.readText())).toBe(COMMANDE);
	const debordent = await page.locator('main, main .porte-ia, main .porte-ia *').evaluateAll((elements) => elements.filter((element) => element.scrollWidth > element.clientWidth + 1 && !element.matches('.lu-seulement')).map((element) => element.outerHTML.slice(0, 80)));
	expect(debordent).toEqual([]);
	await section.evaluate((element) => element.scrollIntoView());
	await capture(page, 'porte-ia-640');
	await sansFauteGrave(page);
});

test('une IA écrit : l’avis, le dernier remplace le précédent, et « Annuler » vise son action', async ({ page }) => {
	const joue = await banc(page, { porte_ia: FERMEE, annuler: { id: 'a7', quoi: 'Idée notée' } });
	await page.goto('/#/reglages/ia');
	await expect(page.getByRole('region', { name: 'Connecter une IA' })).toBeVisible();
	await joue.annoncer({ type: 'par_ia', quoi: 'Retour modifié', video: 'v1', action: 'a6' });
	const avis = page.locator('.avis');
	await expect(avis).toContainText(/Une IA\s: Retour modifié/);
	await joue.annoncer({ type: 'par_ia', quoi: 'Idée notée', video: null, action: 'a7' });
	await expect(avis).toHaveCount(1);
	await expect(avis).toContainText(/Une IA\s: Idée notée/);
	await capture(page, 'porte-ia-avis');
	await avis.getByRole('button', { name: 'Annuler' }).click();
	await expect.poll(() => joue.demandes.filter(({ type }) => type === 'annuler')).toEqual([{ type: 'annuler', action: 'a7' }]);
});

test('la réponse écrite par une IA porte sa marque, pas celle de l’utilisateur', async ({ page }) => {
	const retours = [retour('r1', 1, 'Couper le début', { etat: 'fait', reponse: "C'est coupé.", reponse_par: 'ia' }), retour('r2', 2, 'Monter le son', { etat: 'fait', reponse: 'Fait à la main.' })];
	await banc(page, { video: detail('vertical', { retours }) });
	await page.goto('/#/video/v1?onglet=retours');
	const reponses = page.locator('.volet-retours .reponse');
	await expect(reponses.nth(0).locator('.par-ia')).toHaveText('Écrit par une IA');
	await expect(reponses.nth(1)).toContainText('Fait à la main.');
	await expect(reponses.nth(1).locator('.par-ia')).toHaveCount(0);
	await capture(page, 'porte-ia-marque');
	await sansFauteGrave(page);
});

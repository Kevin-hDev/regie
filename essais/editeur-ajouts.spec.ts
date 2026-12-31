// Les bruitages fournis, « Dupliquer », la case SRT et les polices ajoutées.
import type { MontageVu } from '../ecrans/plateforme/contrat/MontageVu.ts';
import { montagePlein, ouvrirPlein } from './montagePlein.ts';
import { expect, test, type Page } from './page.ts';
import { capture, sansFauteGrave } from './regard.ts';

const rail = (page: Page, nom: string) => page.locator('.rail-ajouts').getByRole('button', { name: nom });
const sons = async (page: Page) => { await rail(page, 'Sons').click(); };
const LIVRES = [{ cle: 'arrosoir', nom: 'Arrosoir', famille: 'Jardin', duree_s: 2, adresse: 'essai/jardin.wav' }, { cle: 'rateau', nom: 'Râteau', famille: 'Outils', duree_s: 1, adresse: 'essai/jardin.wav' }];

test('bruitages fournis : écouter, poser à la souris et au clavier ; liste vide, pas de partie', async ({ page }) => {
	const poses: unknown[] = [];
	await ouvrirPlein(page, montagePlein(), {
		lire_bruitages_livres: LIVRES,
		ajouter_au_montage: (action: Record<string, unknown>) => { poses.push(action.ajouts); return { id: 't2', genre: 'ajouter_au_montage', video: 'v1', etat: { type: 'en_cours', part: 0 } }; },
	} as never);
	await sons(page);
	await page.getByRole('radio', { name: 'Bruitages' }).click();
	const fournis = page.getByRole('region', { name: 'Fournis par Régie' });
	await fournis.getByRole('button', { name: /Écouter.*Arrosoir/ }).click();
	expect(poses).toEqual([]);
	await expect(fournis.getByRole('heading', { name: 'Jardin (1)' })).toBeVisible();
	await capture(page, 'c2-bruitages');
	await sansFauteGrave(page);
	await fournis.getByRole('button', { name: /Râteau/ }).last().focus();
	await page.keyboard.press('Enter');
	await expect.poll(() => poses).toEqual([[{ type: 'livre', cle: 'rateau' }]]);
});

test('la catégorie choisie ne montre qu’elle, et se combine avec la recherche', async ({ page }) => {
	await ouvrirPlein(page, montagePlein(), { lire_bruitages_livres: LIVRES } as never);
	await page.locator('.rail-ajouts').getByRole('button', { name: 'Sons' }).click();
	await page.getByRole('radio', { name: 'Bruitages' }).click();
	const fournis = page.getByRole('region', { name: 'Fournis par Régie' });
	await fournis.getByRole('button', { name: /Catégorie/ }).focus();
	await page.keyboard.press('Enter');
	await page.getByRole('menuitemradio', { name: 'Outils (1)' }).press('Enter');
	await expect(fournis.locator('li')).toHaveText([/Râteau/]);
	await page.getByRole('searchbox').or(page.getByPlaceholder('Rechercher')).first().fill('arrosoir');
	await expect(fournis.locator('li')).toHaveCount(0);
	await expect(fournis.getByRole('status')).toHaveText('Aucun bruitage de ce nom dans cette catégorie.');
	await fournis.getByRole('button', { name: /Catégorie/ }).click();
	await page.getByRole('menuitemradio', { name: 'Toutes les catégories' }).click();
	await expect(fournis.locator('li')).toHaveText([/Arrosoir/]);
});

test('un bruitage fourni illisible le montre ; la recherche qui n’en trouve que là ne dit pas « rien »', async ({ page }) => {
	await page.route('**/essai/absent.wav', (route) => route.fulfill({ status: 404 }));
	await ouvrirPlein(page, montagePlein(), { lire_bruitages_livres: [{ ...LIVRES[0], adresse: 'essai/absent.wav' }] } as never);
	await sons(page);
	await page.getByRole('radio', { name: 'Bruitages' }).click();
	const fournis = page.getByRole('region', { name: 'Fournis par Régie' });
	await fournis.getByRole('button', { name: /Écouter.*Arrosoir/ }).click();
	await expect(fournis.getByRole('img', { name: /ne se lit pas/ })).toBeVisible();
	await page.getByRole('searchbox').or(page.getByRole('textbox', { name: /Chercher|Rechercher/ })).first().fill('Arrosoir');
	await expect(fournis.getByText('Arrosoir')).toBeVisible();
	await expect(page.getByText('Rien ne correspond.')).toHaveCount(0);
});

test('sans bruitage fourni, la partie n’apparaît pas', async ({ page }) => {
	await ouvrirPlein(page, montagePlein(), { lire_bruitages_livres: [] } as never);
	await sons(page);
	await page.getByRole('radio', { name: 'Bruitages' }).click();
	await expect(page.locator('.son-liste').first()).toBeVisible();
	await expect(page.getByText('Fournis par Régie')).toHaveCount(0);
});

test('« Dupliquer » dans le menu d’une vidéo : la copie s’ouvre et s’annule', async ({ page }) => {
	const demandes: unknown[] = [];
	await ouvrirPlein(page, montagePlein(), { dupliquer_video: (action: unknown) => { demandes.push(action); return { video: 'v2', action: 'a7' }; } } as never);
	await page.goto('/#/videos/toutes');
	await page.getByRole('option', { name: /Recette du pain/ }).click({ button: 'right' });
	await capture(page, 'c2-dupliquer');
	await page.getByRole('menuitem', { name: 'Dupliquer' }).click();
	await expect(page).toHaveURL(/video\/v2/);
	await expect(page.getByText('Vidéo dupliquée').last()).toBeVisible();
	await expect(page.getByRole('button', { name: 'Annuler' }).last()).toBeVisible();
	expect(demandes).toEqual([{ type: 'dupliquer_video', video: 'v1' }]);
});

test('la case SRT ne paraît que s’il y a des sous-titres, et part avec l’export', async ({ page }) => {
	const vu = montagePlein();
	const phrase = { id: 'ph1', debut_s: 0, fin_s: 2, corrigee: false, mots: [{ debut_s: 0, fin_s: 1, texte: 'Arrose' }] };
	const avec: MontageVu = { ...vu, montage: { ...vu.montage, sous_titres: { ...vu.montage.sous_titres, medias: [{ media: 'v1', phrases: [phrase] }] } } };
	const exports: Record<string, unknown>[] = [];
	await ouvrirPlein(page, avec, { exporter_montage: (action: Record<string, unknown>) => { exports.push(action); return { id: 't5', genre: 'export', video: 'v1', etat: { type: 'en_attente' } }; } });
	await page.getByRole('button', { name: 'Exporter' }).first().click();
	const feuille = page.getByRole('dialog');
	await feuille.getByRole('switch', { name: 'Sous-titres à part (.srt)' }).focus();
	await page.keyboard.press('Space');
	await capture(page, 'c2-exporter');
	await sansFauteGrave(page);
	await feuille.getByRole('button', { name: 'Exporter' }).click();
	await expect.poll(() => exports[0]?.srt).toBe(true);
});

test('sans sous-titres, pas de case SRT', async ({ page }) => {
	await ouvrirPlein(page);
	await page.getByRole('button', { name: 'Exporter' }).first().click();
	await expect(page.getByRole('dialog')).toBeVisible();
	await expect(page.getByText('Sous-titres à part (.srt)')).toHaveCount(0);
});

test('une police ajoutée se charge dans le lecteur et part avec l’export', async ({ page }) => {
	await page.addInitScript(() => {
		const dire = Worker.prototype.postMessage;
		Worker.prototype.postMessage = function (this: Worker, message: unknown) {
			const { quoi, polices } = message as { quoi?: string; polices?: unknown };
			// Gardé sans partir : seul ce que la page dit au fil est jugé ici.
			if (quoi === 'commencer') (window as unknown as { __polices: unknown }).__polices = polices;
			else dire.call(this, message as never);
		} as typeof dire;
	});
	const vu = montagePlein();
	const phrase = { id: 'ph1', debut_s: 0, fin_s: 2, corrigee: false, mots: [{ debut_s: 0, fin_s: 1, texte: 'Arrose' }] };
	const ecrit: MontageVu = { ...vu, montage: { ...vu.montage, sous_titres: { ...vu.montage.sous_titres, style: { ...vu.montage.sous_titres.style, police: 'mienne' }, medias: [{ media: 'v1', phrases: [phrase] }] } } };
	await ouvrirPlein(page, ecrit, {
		lire_polices: [{ cle: 'mienne', nom: 'Ma police', adresse: 'polices/unbounded.woff2' }],
		travaux: [{ id: 't1', genre: 'export', video: 'v1', etat: { type: 'en_cours', part: 0.1 } }],
		commencer_export: { montage: ecrit.montage, medias: {}, largeur: 360, hauteur: 640, images_par_s: 30, images: 30, debit: 1_000_000, codec: 'avc1.640028' },
	} as never);
	await expect.poll(() => page.evaluate(() => [...document.fonts].some(({ family, status }) => family.replaceAll('"', '') === 'mienne' && status === 'loaded'))).toBe(true);
	await expect.poll(() => page.evaluate(() => (window as unknown as { __polices?: unknown }).__polices)).toEqual({ mienne: '/polices/unbounded.woff2' });
});

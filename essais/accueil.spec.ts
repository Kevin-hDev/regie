// L'accueil, avec un banc joué.
import { expect, test, type Page } from './page.ts';
import type { Erreur } from '../ecrans/plateforme/contrat/Erreur.ts';
import { ABSENTE, A_FINIR, A_TRIER, FINIES, banc } from './accueilDonnees.ts';
import { EN_COURS, LISTES, atelier, video } from './donneesEcrans.ts';
import { REFUS } from './motsDuMoteur.ts';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';

const contenu = (page: Page) => page.getByRole('main');
const cartes = (page: Page) => contenu(page).getByRole('list', { name: 'À finir' }).getByRole('listitem');
const recentes = (page: Page) => contenu(page).getByRole('list', { name: 'Modifiées récemment' }).getByRole('listitem');
const groupe = (page: Page, nom: string) => contenu(page).getByRole('button', { name: nom });

test('tout ce qui attend, de haut en bas, à 1280 puis à 640', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	await page.clock.setFixedTime(new Date('2026-06-04T10:00:00Z'));
	await banc(page, [...A_FINIR.map((une, rang) => (rang === 1 ? { ...une, retours_ouverts: 3 } : une)), ...FINIES, ...A_TRIER], { complet: atelier({ sources: [...atelier().sources, ABSENTE] }), fiches: { illisibles: ['a.json'], conflits: ['b (conflit).json', 'c (conflit).json'] } });
	await expect(page.getByText('Jeudi 4 juin', { exact: true })).toBeVisible();
	const lignes = contenu(page).locator('.a-regarder').getByRole('link');
	await expect(lignes).toHaveText(['2 vidéos à trier', '3 retours ouverts dans 1 vidéo', 'Le dossier « Vieux disque » est absent de cet ordinateur', '1 fiche illisible, 2 copies en conflit']);
	expect(await lignes.evaluateAll((liens) => liens.map((lien) => lien.getAttribute('href')))).toEqual(['#/videos/a-trier', '#/retours', '#/reglages/dossiers', '#/reglages/dossiers']);
	await expect(contenu(page)).toContainText('24 sans couverture, 24 sans légende');
	await expect(cartes(page).first()).toContainText('Sans couverture');
	await expect(contenu(page)).not.toContainText(/sortie|publiée le/i);
	await capture(page, 'accueil');
	await sansFauteGrave(page);
	await page.getByRole('button', { name: 'Replier la barre' }).click();
	await capture(page, 'accueil-sans-barre');
	await page.setViewportSize({ width: 640, height: 800 });
	await capture(page, 'accueil-640');
	await sansFauteGrave(page);
	expect(await contenu(page).evaluate((zone) => zone.scrollWidth - zone.clientWidth)).toBe(0);
	expect(erreurs).toEqual([]);
});

const SEULES = [
	{ nom: 'à trier', texte: '1 vidéo à trier', videos: [video(1), A_TRIER[0]] },
	{ nom: 'un retour', texte: '1 retour ouvert', videos: [video(1, { retours_ouverts: 1 })] },
	{ nom: 'deux dossiers absents', texte: '2 dossiers de vidéos sont absents de cet ordinateur', videos: [video(1)], options: { complet: atelier({ sources: [ABSENTE, { ...ABSENTE, id: 'u' }] }) } },
	{ nom: 'une copie en conflit', texte: '1 copie en conflit', videos: [video(1)], options: { fiches: { conflits: ['c'] } } },
	{ nom: 'la sauvegarde du jour ratée', texte: "La sauvegarde du jour n'a pas pu se faire", videos: [video(1)], options: { fiches: { sauvegarde_ratee: 'Le disque est plein.' } } },
	{ nom: 'le retour d’une IA', texte: "Le 20 déc. à 14 h 02, une IA a remis Régie à l'état d'une sauvegarde", videos: [video(1)], options: { fiches: { retour_ia: '2026-12-20T13:02:00.000Z' } } },
	{ nom: 'rien', texte: null, videos: [video(1), ...FINIES] },
];
for (const { nom, texte, videos, options } of SEULES) {
	test(`à regarder, seulement ce qui a lieu d'être : ${nom}`, async ({ page }) => {
		await banc(page, videos, options);
		await expect(recentes(page).first()).toBeVisible();
		await expect(contenu(page).locator('.a-regarder a')).toHaveText(texte === null ? [] : [texte]);
	});
}

test('la bande : la plus proche de la publication d’abord, 20 au plus ; les 6 dernières modifiées', async ({ page }) => {
	const courte = { id: 'k', nom: 'Podcast', etapes: [{ id: 'k1', nom: 'Montée', exigences: [] }, { id: 'k2', nom: 'Prête', exigences: [] }] };
	const complet = atelier();
	complet.fiche.listes = [...LISTES, courte];
	const etapes = [
		video(1, { titre: 'Idée récente', etape: EN_COURS('idee') }),
		video(2, { titre: 'Étape effacée', etape: EN_COURS('disparue') }),
		video(3, { titre: 'Finition', fichier: 'introuvable' }),
		video(4, { titre: 'Podcast monté', etape: { type: 'en_cours', liste: 'k', etape: 'k1' } }),
		video(5, { titre: 'Podcast prêt', etape: { type: 'en_cours', liste: 'k', etape: 'k2' } }),
		video(6, { titre: 'Finition ancienne' }),
	];
	await banc(page, [...etapes, ...FINIES, ...A_TRIER], { complet });
	await expect(cartes(page)).toHaveText([/^FinitionFichier introuvable$/, /^Podcast montéMontée$/, /^Finition ancienne/, /^Idée récente/, /^Étape effacée/]);
	await expect(contenu(page).getByRole('list', { name: 'Prêtes' }).getByRole('listitem')).toHaveText([/^Podcast prêtPrête$/]);
	await expect(recentes(page)).toHaveText([/En ligne/, /Idée récente/, /Étape effacée/, /Finition/, /Podcast monté/, /Podcast prêt/]);
	await banc(page, A_FINIR);
	await page.reload();
	await expect(cartes(page)).toHaveCount(20);
	await contenu(page).getByRole('link', { name: 'Tout voir' }).click();
	await expect(page).toHaveURL(/#\/videos\/finir$/);
});

test('au clavier : la bande se parcourt, la carte choisie reste entière, Entrée ouvre', async ({ page }) => {
	await banc(page, A_FINIR);
	await cartes(page).first().getByRole('link').focus();
	for (let pas = 0; pas < 15; pas += 1) await page.keyboard.press('Tab');
	const carte = cartes(page).nth(15).getByRole('link');
	await expect(carte).toBeFocused();
	expect(await carte.evaluate((lien) => getComputedStyle(lien).outlineStyle)).toBe('solid');
	await expect.poll(() => carte.evaluate((lien) => {
		const [une, bande] = [lien, lien.closest('ul')!].map((element) => element.getBoundingClientRect());
		return une.left >= bande.left && une.right <= bande.right;
	})).toBe(true);
	await capture(page, 'accueil-focus');
	await page.keyboard.press('Enter');
	await expect(page).toHaveURL(/#\/video\/v16$/);
});

test('un groupe replié le reste après un rechargement', async ({ page }) => {
	await banc(page, A_FINIR);
	await groupe(page, 'À finir').press('Enter');
	await groupe(page, 'Modifiées récemment').click();
	await expect(cartes(page)).toHaveCount(0);
	await page.reload();
	await expect(groupe(page, 'À finir')).toHaveAttribute('aria-expanded', 'false');
	await expect(groupe(page, 'Modifiées récemment')).toHaveAttribute('aria-expanded', 'false');
	await expect(contenu(page)).toContainText('24 sans couverture');
	await capture(page, 'accueil-repliee');
	await sansFauteGrave(page);
	await groupe(page, 'À finir').click();
	await expect(cartes(page)).toHaveCount(20);
});

test('aucune vidéo : dire à quoi sert l’accueil, et ajouter un dossier sur place', async ({ page }) => {
	const demandes = await banc(page, []);
	await expect(contenu(page)).toContainText("Aucune vidéo pour l'instant");
	await expect(contenu(page).getByRole('link')).toHaveCount(0);
	await capture(page, 'accueil-vide');
	await sansFauteGrave(page);
	await contenu(page).getByRole('button', { name: 'Ajouter un dossier' }).click();
	const feuille = page.getByRole('dialog', { name: 'Ajouter ce dossier' });
	await expect(feuille).toContainText('3 vidéos trouvées');
	await feuille.getByRole('button', { name: 'Ajouter ce dossier' }).click();
	await expect(feuille).toHaveCount(0);
	expect(demandes.filter(({ type }) => type === 'ajouter_source')).toHaveLength(1);
});

test('des vidéos, mais rien à finir : une phrase', async ({ page }) => {
	await banc(page, FINIES);
	await expect(contenu(page)).toContainText('Rien à finir pour le moment.');
	await expect(contenu(page).getByRole('link', { name: 'Tout voir' })).toHaveCount(0);
	await expect(recentes(page)).toHaveCount(1);
	await capture(page, 'accueil-rien-a-finir');
});

test('en panne : la raison, le dossier absent, et « Réessayer » qui ramène les vidéos', async ({ page }) => {
	const refus: { videos?: Erreur } = { videos: REFUS.rate };
	await banc(page, A_FINIR, { complet: atelier({ sources: [ABSENTE] }), refus });
	await expect(contenu(page)).toContainText(REFUS.rate.message);
	await expect(contenu(page)).toContainText('Vieux disque');
	await capture(page, 'accueil-erreur');
	await sansFauteGrave(page);
	delete refus.videos;
	await contenu(page).getByRole('button', { name: 'Réessayer' }).click();
	await expect(cartes(page)).toHaveCount(20);
});

test('la date suit quand on revient à la fenêtre le lendemain', async ({ page }) => {
	await page.clock.setFixedTime(new Date('2026-06-04T10:00:00Z'));
	await banc(page, A_FINIR);
	await expect(page.getByText('Jeudi 4 juin', { exact: true })).toBeVisible();
	await page.clock.setFixedTime(new Date('2026-06-05T10:00:00Z'));
	await page.evaluate(() => { dispatchEvent(new Event('focus')); });
	await expect(page.getByText('Vendredi 5 juin', { exact: true })).toBeVisible();
});

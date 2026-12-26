// Ranger ses vidéos sur les vraies commandes : trier, classer, chercher, revenir en arrière, changer ses étapes.
import { expect, type Page } from '@playwright/test';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { bouton } from './videoDonnees.ts';
import { test, type VraiBanc } from './vraiBanc.ts';

const TITRES = ['Pain', 'Jardin', 'Œufs', 'Atelier'];
const lignes = (page: Page) => page.locator('.ligne-video');
const ligne = (page: Page, titre: string) => page.locator('.ligne-video', { hasText: titre });
const avis = (page: Page) => page.locator('.avis');

async function quatre(reel: VraiBanc) {
	for (const titre of TITRES) {
		reel.film(`Films/${titre}/montage.mp4`);
		reel.texte(`Films/${titre}/script.txt`, `Le texte de ${titre}. ${titre === 'Pain' ? 'Un bon levain naturel, préparé la veille.' : ''}`);
	}
	await reel.preparer('Films', 'dossier');
}

test('classer un lot, trier, filtrer, changer d’étape en colonnes, annuler depuis l’historique', async ({ page, reel }) => {
	const erreurs = suivreErreurs(page);
	await quatre(reel);
	const avant = reel.empreintes('Films');
	await page.goto(`${reel.adresse}/#/videos/a-trier`);
	await expect(lignes(page)).toHaveCount(4);
	await ligne(page, 'Pain').click();
	await ligne(page, 'Jardin').click({ modifiers: ['ControlOrMeta'] });
	await expect(page.getByText('2 vidéos choisies')).toBeVisible();
	await capture(page, 'reel-lot');
	const classer = page.getByRole('toolbar', { name: 'Actions' });
	await classer.getByRole('button', { name: 'En cours' }).click();
	await page.getByRole('menuitem', { name: 'Script', exact: true }).click();
	await expect(avis(page)).toContainText('2 vidéos classées « Script »');
	await expect(lignes(page)).toHaveCount(2);
	await page.getByRole('checkbox', { name: 'Tout choisir' }).click();
	await classer.getByRole('button', { name: 'Déjà en ligne' }).click();
	await expect(page.getByText('Rien à trier')).toBeVisible();

	await page.goto(`${reel.adresse}/#/videos/toutes`);
	await expect(lignes(page)).toHaveCount(4);
	await page.getByRole('button', { name: /^Trier par/ }).click();
	await page.getByRole('menuitemradio', { name: 'Titre' }).click();
	await expect(lignes(page).locator('b')).toHaveText(['Atelier', 'Jardin', 'Œufs', 'Pain']);
	await capture(page, 'reel-toutes');
	await sansFauteGrave(page);
	await page.getByRole('button', { name: 'Filtres' }).click();
	await page.getByRole('menuitemcheckbox', { name: 'En ligne' }).click();
	await page.keyboard.press('Escape');
	await expect(lignes(page).locator('b')).toHaveText(['Atelier', 'Œufs']);

	await page.goto(`${reel.adresse}/#/videos/finir`);
	await page.getByRole('radio', { name: "Grille d'affiches" }).click();
	await expect(page.locator('.carte-video')).toHaveCount(2);
	await capture(page, 'reel-grille');
	await sansFauteGrave(page);
	await page.getByRole('radio', { name: 'Colonnes par étape' }).click();
	await page.locator('.carte-colonne', { hasText: 'Pain' }).click();
	await page.keyboard.press('Alt+ArrowRight');
	await expect.poll(async () => (await reel.fiche('Pain')).etape).toMatchObject({ etape: 'tournage-montage' });
	// L'avis se pose au-dessus des actions sur la sélection, sans en cacher une.
	const bas = async (nom: string) => { const cadre = (await page.locator(nom).boundingBox())!; return cadre.y + cadre.height; };
	await expect(avis(page)).toContainText('Vidéo classée « Tournage et montage »');
	expect(await bas('.avis')).toBeLessThanOrEqual((await page.getByRole('toolbar').boundingBox())!.y);
	await capture(page, 'reel-colonnes');
	await sansFauteGrave(page);

	await page.goto(`${reel.adresse}/#/reglages`);
	const historique = page.getByRole('region', { name: 'Historique' });
	await expect(historique.getByRole('listitem').first()).toBeVisible();
	await historique.scrollIntoViewIfNeeded();
	await capture(page, 'reel-historique');
	await historique.getByRole('button', { name: /^Annuler/ }).first().click();
	await expect.poll(async () => (await reel.fiche('Pain')).etape).toMatchObject({ etape: 'script' });
	await page.goto(`${reel.adresse}/#/accueil`);
	await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
	await capture(page, 'reel-accueil');
	await sansFauteGrave(page);
	expect(reel.empreintes('Films')).toEqual(avant);
	expect(erreurs).toEqual([]);
});

test('chercher un mot dans un script mène à ce script, et suit ce qui change', async ({ page, reel }) => {
	const erreurs = suivreErreurs(page);
	await quatre(reel);
	await page.goto(`${reel.adresse}/#/recherche`);
	const champ = page.getByRole('textbox', { name: 'Rechercher partout' });
	await champ.fill('LEVAIN NATUREL, prepare');
	await expect(page.getByText('1 trouvaille dans 1 vidéo')).toBeVisible();
	await capture(page, 'reel-recherche');
	await sansFauteGrave(page);
	await page.locator('.passage').click();
	await expect(page.getByRole('textbox', { name: 'Contenu de script.txt' })).toHaveValue(/levain naturel/);
	await page.getByRole('textbox', { name: 'Contenu de script.txt' }).fill('Une farine complète.');
	await expect(page.locator('.barre-texte [role="status"]')).toHaveText('Enregistré');
	await page.goBack();
	await expect(page.getByText(/Rien trouvé/)).toBeVisible();
	await page.getByRole('textbox', { name: 'Rechercher partout' }).fill('farine');
	await expect(page.getByText('1 trouvaille dans 1 vidéo')).toBeVisible();
	expect(erreurs).toEqual([]);
});

test('changer ses étapes se voit dans la liste et l’historique, et s’annule', async ({ page, reel }) => {
	const erreurs = suivreErreurs(page);
	await quatre(reel);
	await reel.agir<'classer'>({ type: 'classer', videos: [await reel.id('Pain')], etape: { type: 'en_cours', liste: 'video-courte', etape: 'script' } });
	await page.goto(`${reel.adresse}/#/reglages`);
	const etapes = page.getByRole('region', { name: 'Étapes' });
	const historique = page.getByRole('region', { name: 'Historique' });
	await expect(historique.getByRole('listitem').first()).toBeVisible();
	const nombre = await historique.getByRole('listitem').count();
	const nom = etapes.getByRole('textbox', { name: "Nom de l'étape 2" });
	await expect(nom).toHaveValue('Script');
	await nom.fill('Écriture');
	await nom.press('Enter');
	await expect(avis(page)).toContainText('Étapes modifiées.');
	await expect(historique.getByRole('listitem')).toHaveCount(nombre + 1);
	await capture(page, 'reel-reglages');
	await sansFauteGrave(page);
	await page.goto(`${reel.adresse}/#/videos/finir`);
	await expect(ligne(page, 'Pain')).toContainText('Écriture');

	// Une étape encore occupée ne se retire pas ; une étape vide, si, et l'annulation la rend.
	await page.goto(`${reel.adresse}/#/reglages`);
	const retirer = (etape: string) => bouton(page, `Retirer l'étape ${etape}`);
	await retirer('Écriture').click();
	await expect(etapes.getByRole('alert')).toContainText('1 vidéo est encore à une étape que tu retires');
	await retirer('Finition').click();
	await expect(retirer('Finition')).toHaveCount(0);
	await avis(page).getByRole('button', { name: 'Annuler' }).click();
	await expect(retirer('Finition')).toHaveCount(1);
	// Le refus de tout à l'heure, tel que le navigateur le note ; rien d'autre.
	expect(erreurs).toEqual([expect.stringContaining('status of 400')]);
});

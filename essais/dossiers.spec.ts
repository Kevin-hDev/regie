// Le dossier choisi sous « Accueil » : l'appli ne montre que ses vidéos.
import { expect, test, type Page } from './page.ts';
import type { ActionPassee } from '../ecrans/plateforme/contrat/ActionPassee.ts';
import type { SourceVue } from '../ecrans/plateforme/contrat/SourceVue.ts';
import { bancJoue, demarrage } from './bancJoue.ts';
import { EN_COURS, affiches, atelier, video } from './donneesEcrans.ts';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { detail } from './videoDonnees.ts';

const source = (id: string, nom: string): SourceVue => ({ id, nom, decoupe: 'dossier', lieu: `/Films/${nom}`, presente: true, videos: 3, usage: 'videos', sons: 0, nouvelles: { montre: 'Vidéos de Régie', choisi: false } });
const SOURCES = [source('s', 'Cuisine'), source('t', 'Jardin')];
const PREVUE = [{ reseau: 'tiktok' as const, prevue_le: '2026-01-02T10:00:00Z', sortie_le: null, lien: '' }];
const VIDEOS = [
	video(1), video(2, { etape: EN_COURS('prete') }), video(3, { etape: EN_COURS('prete'), sorties: PREVUE }),
	video(4, { source: 't', etape: { type: 'a_trier' } }), video(5, { source: 't', etape: EN_COURS('prete') }), video(6, { source: 't', etape: EN_COURS('prete') }),
];
const fait = (id: string, quoi: string, une: string): ActionPassee => ({ id, le: new Date().toISOString(), quoi, video: une, par: 'ia', annulable: true, annulee: false });

const banc = (page: Page, sources = SOURCES) => bancJoue(page, {
	demarrage: demarrage(atelier({ sources })), videos: VIDEOS, travaux: [], bibliotheque: [], questions: [],
	video: ({ video: id }: { video: string }) => { const vue = VIDEOS.find((une) => une.id === id)!; const lu = detail('vertical', { id, titre: vue.titre }); return { ...lu, vue: { ...lu.vue, ...vue } }; },
	historique: [fait('a', 'Légende du pain écrite', 'v1'), fait('b', 'Légende de la lampe écrite', 'v5')],
	rechercher: ['v1', 'v5'].map((id) => ({ type: 'video' as const, video: id, titre: VIDEOS.find((une) => une.id === id)!.titre, fichier: null, extrait: '' })),
});
const barre = (page: Page) => page.getByRole('navigation', { name: 'Rubriques' });
const rubrique = (page: Page, nom: string) => barre(page).getByRole('link', { name: nom });
const choix = (page: Page) => barre(page).getByRole('button', { name: /^Dossier : / });
async function choisir(page: Page, nom: string) {
	await choix(page).click();
	await page.getByRole('menuitemradio', { name: nom }).click();
}

test('choisir un dossier ne montre que ses vidéos, partout, et le choix reste', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	await affiches(page);
	await banc(page);
	await page.goto('/');
	await expect(choix(page)).toHaveText('Tous les dossiers');
	await expect(rubrique(page, 'À finir')).toHaveText('À finir1');
	await expect(rubrique(page, 'Prêtes')).toHaveText('Prêtes3');
	await expect(rubrique(page, 'Programmées')).toHaveText('Programmées1');
	await capture(page, 'dossiers-tous');

	await choix(page).click();
	await expect(page.getByRole('menuitemradio')).toHaveText(['Tous les dossiers', 'Cuisine', 'Jardin']);
	await capture(page, 'dossiers-menu');
	await page.getByRole('menuitemradio', { name: 'Jardin' }).click();
	await expect(choix(page)).toHaveText('Jardin');
	await expect(rubrique(page, 'À trier')).toHaveText('À trier1');
	await expect(rubrique(page, 'À finir')).toHaveText('À finir');
	await expect(rubrique(page, 'Prêtes')).toHaveText('Prêtes2');
	const accueil = page.getByRole('main');
	await expect(accueil).toContainText('Légende de la lampe écrite');
	await expect(accueil).not.toContainText('Légende du pain écrite');
	await expect(accueil).not.toContainText('Le pain sans pétrir');
	await capture(page, 'dossiers-accueil');
	await sansFauteGrave(page);

	await rubrique(page, 'Prêtes').click();
	await expect(page.getByRole('heading', { level: 1 })).toHaveText('Prêtes');
	await expect(page.locator('.ligne-video b')).toHaveText(['Réparer une lampe', 'Le potager en hiver']);
	await capture(page, 'dossiers-pretes');
	await page.reload();
	await expect(choix(page)).toHaveText('Jardin');
	await expect(page.locator('.ligne-video')).toHaveCount(2);
	await choisir(page, 'Cuisine');
	await expect(page.locator('.ligne-video b')).toHaveText(['Trois nœuds à connaître']);
	expect(erreurs).toEqual([]);
});

test('un seul dossier : rien à choisir ; un dossier choisi puis retiré : tout revient', async ({ page }) => {
	await affiches(page);
	await banc(page);
	await page.goto('/#/videos/toutes');
	await choisir(page, 'Jardin');
	await expect(page.locator('.ligne-video')).toHaveCount(3);
	await page.unrouteAll();
	await affiches(page);
	await banc(page, [SOURCES[0]]);
	await page.reload();
	await expect(page.locator('.ligne-video')).toHaveCount(6);
	await expect(choix(page)).toHaveCount(0);
});

test('la recherche reste dans le dossier choisi, et sait en sortir', async ({ page }) => {
	await affiches(page);
	await banc(page);
	await page.goto('/#/recherche?q=le');
	const trouvees = page.getByRole('list', { name: 'Trouvailles' }).getByRole('listitem');
	await expect(trouvees).toHaveCount(2);
	await choisir(page, 'Jardin');
	await expect(trouvees).toHaveText(['Réparer une lampe']);
	await capture(page, 'dossiers-recherche');
	await page.getByRole('button', { name: 'Chercher dans tous les dossiers : 1 trouvaille de plus' }).click();
	await expect(trouvees).toHaveCount(2);
	await expect(choix(page)).toHaveText('Tous les dossiers');
});

test('à 640 de large et au clavier, le menu s’ouvre sans fermer la barre', async ({ page }) => {
	await page.setViewportSize({ width: 640, height: 480 });
	await affiches(page);
	await banc(page);
	await page.goto('/');
	await page.getByRole('button', { name: 'Montrer la barre' }).click();
	await choix(page).focus();
	await page.keyboard.press('Enter');
	await expect(page.getByRole('menuitemradio', { name: 'Jardin' })).toBeVisible();
	await page.keyboard.press('Escape');
	await expect(page.getByRole('menuitemradio', { name: 'Jardin' })).toBeHidden();
	await expect(barre(page)).toBeVisible();
	await capture(page, 'dossiers-etroit');
});

test('précédente et suivante restent dans le dossier choisi, et le menu suit une vidéo trouvée ailleurs', async ({ page }) => {
	await affiches(page);
	await banc(page);
	await page.goto('/#/videos/toutes');
	await page.locator('.ligne-video').first().dblclick();
	await expect(page).toHaveURL(/#\/video\//);
	await page.goto('/#/accueil');
	await choisir(page, 'Jardin');
	await rubrique(page, 'Prêtes').click();
	// L'ordre gardé est celui de « Toutes » : v3, d'un autre dossier, y précède v4.
	await page.goto('/#/video/v4');
	const suivante = page.getByRole('button', { name: 'Vidéo suivante' });
	await expect(suivante).toBeEnabled();
	await expect(page.getByRole('button', { name: 'Vidéo précédente' })).toBeDisabled();
	await suivante.click();
	await expect(page).toHaveURL(/video\/v5/);
	await expect(choix(page)).toHaveText('Jardin');
	await page.goto('/#/video/v1');
	await expect(choix(page)).toHaveText('Cuisine');
});

test('un autre dossier : l’aperçu repart de la première, un sous-dossier d’ailleurs s’oublie, un dossier vide dit son nom', async ({ page }) => {
	await affiches(page);
	await banc(page, [...SOURCES, source('u', 'Atelier')]);
	await page.goto('/#/videos/toutes');
	await page.locator('.ligne-video').nth(2).click();
	await choisir(page, 'Jardin');
	const apercu = page.getByRole('complementary', { name: 'Vidéo choisie' });
	await expect(apercu.getByRole('heading')).toHaveText((await page.locator('.ligne-video b').first().textContent())!);
	await page.goto('/#/videos/toutes?dossier=s/cuisine');
	await expect(page.locator('.ligne-video')).toHaveCount(3);
	await choisir(page, 'Atelier');
	await expect(page.getByText('Aucune vidéo dans « Atelier »')).toBeVisible();
	await rubrique(page, 'Accueil').click();
	await expect(page.getByText('Aucune vidéo dans « Atelier »')).toBeVisible();
	await capture(page, 'dossiers-vide');
});

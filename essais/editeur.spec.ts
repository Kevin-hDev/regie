// L'écran d'un montage sur le banc joué : ses quatre états, ce qu'on y ajoute, ce qui vient d'ailleurs.
import type { Action } from '../ecrans/plateforme/contrat/Action.ts';
import { MONTAGE_MAX_S } from '../ecrans/plateforme/contrat/bornes.ts';
import { annonces } from './donneesEcrans.ts';
import { MEDIAS, SONS, media, mediaVu, montageVu, ouvert, ouvrirMontage } from './editeurDonnees.ts';
import { expect, test, type Page } from './page.ts';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { bouton } from './videoDonnees.ts';

const THEME = process.env.REGIE_THEME === 'light' ? 'clair' : 'sombre';
const vide = () => ouvert(montageVu({ medias: [], pose: [] }));
const demandees = (demandes: Action[], type: Action['type']) => demandes.filter((action) => action.type === type);
/** Le message passe aussi par la zone lue à voix haute : le dernier est celui qu'on voit. */
const message = (page: Page, texte: string) => page.getByText(texte, { exact: true }).last();
const vignettes = (page: Page) => page.getByRole('list', { name: 'Fichiers du montage' }).locator('.media');

test('un montage vide dit quoi faire et propose de choisir', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	await ouvrirMontage(page, vide());
	await expect(page.getByText('Glisse ici tes vidéos, tes photos et tes sons.')).toBeVisible();
	await expect(page.getByText('Glisse une vidéo ici pour commencer. Les originaux ne sont jamais modifiés.')).toBeVisible();
	await expect(bouton(page, 'Choisir des fichiers')).toBeVisible();
	await expect(bouton(page, 'Prendre dans Régie')).toBeVisible();
	await sansFauteGrave(page);
	await capture(page, `montage-vide-${THEME}`);
	expect(erreurs).toEqual([]);
});

test('les fichiers montrent leur durée et ce qui sert ; un double clic ajoute à la fin', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	const { demandes } = await ouvrirMontage(page);
	await expect(vignettes(page)).toHaveCount(MEDIAS.length);
	await expect(page.getByRole('img', { name: 'Dans le montage' })).toHaveCount(2);
	await expect(vignettes(page).filter({ hasText: 'arrosage.mp4' })).toContainText('0:12');
	await sansFauteGrave(page);
	await capture(page, `montage-medias-${THEME}`);
	await vignettes(page).filter({ hasText: 'compost.mp4' }).dblclick();
	await expect.poll(() => demandees(demandes, 'ajouter_au_montage')).toHaveLength(1);
	expect(demandees(demandes, 'ajouter_au_montage')[0]).toMatchObject({ a_s: MONTAGE_MAX_S, copier: false, ajouts: [{ type: 'fichier', source: 's', chemin: 'v1/compost.mp4' }] });
	expect(erreurs).toEqual([]);
});

test('« Prendre dans Régie » ajoute le film de la vidéo choisie', async ({ page }) => {
	const { demandes } = await ouvrirMontage(page, vide());
	await bouton(page, 'Prendre dans Régie').click();
	await page.getByRole('dialog').getByRole('option', { name: /Recette du pain/ }).click();
	await expect.poll(() => demandees(demandes, 'ajouter_au_montage')).toHaveLength(1);
	expect(demandees(demandes, 'ajouter_au_montage')[0]).toMatchObject({ a_s: 0, ajouts: [{ type: 'fichier', source: 's', chemin: 'vertical.webm' }] });
});

test('deux films lâchés coup sur coup dans un montage vide : le second attend dans le volet, il ne passe pas devant', async ({ page }) => {
	const { demandes } = await ouvrirMontage(page, vide(), { examiner_depot: [{ type: 'connu', nom: 'semis.mp4', video: null }] });
	await expect(bouton(page, 'Prendre dans Régie').first()).toBeVisible();
	const laches: string[] = [];
	await annonces(page, () => laches.splice(0).map((lieu) => ({ nom: 'depot', donnees: [lieu] })));
	for (const [rang, lieu] of ['/x/semis.mp4', '/x/arrosage.mp4'].entries()) {
		laches.push(lieu);
		await expect.poll(() => demandees(demandes, 'ajouter_au_montage')).toHaveLength(rang + 1);
	}
	expect(demandees(demandes, 'ajouter_au_montage')).toMatchObject([{ a_s: 0 }, { a_s: null }]);
});

test('retirer un fichier part avec la révision reçue ; un refus « changé ailleurs » le dit et relit', async ({ page }) => {
	let lectures = 0;
	const { demandes } = await ouvrirMontage(page, () => { lectures += 1; return ouvert(); }, {}, { changer_montage: { code: 'change_ailleurs', message: 'ailleurs', reessayable: false } as never });
	await vignettes(page).filter({ hasText: 'compost.mp4' }).click({ button: 'right' });
	await page.getByRole('menuitem', { name: 'Retirer du montage' }).click();
	await expect(message(page, "Ce montage vient de changer. Ton dernier geste n'a pas été gardé.")).toBeVisible();
	expect(demandees(demandes, 'changer_montage')[0]).toMatchObject({ revision: 3, geste: 'retirer', changements: [{ quoi: 'retirer_media', id: 'm4' }] });
	await expect.poll(() => lectures).toBeGreaterThan(1);
	await expect(vignettes(page)).toHaveCount(MEDIAS.length);
});

test('un fichier qui sert encore ne se retire pas, et l’écran dit pourquoi', async ({ page }) => {
	const { demandes } = await ouvrirMontage(page);
	await vignettes(page).filter({ hasText: 'semis.mp4' }).click({ button: 'right' });
	await page.getByRole('menuitem', { name: 'Retirer du montage' }).click();
	await expect(message(page, "Ce fichier sert encore dans le montage. Retire d'abord le plan, l'image ou le son.")).toBeVisible();
	expect(demandees(demandes, 'changer_montage')).toHaveLength(0);
});

test('un fichier introuvable propose de le retrouver', async ({ page }) => {
	const medias = [...MEDIAS, media('m5', 'haie.mp4')];
	await ouvrirMontage(page, ouvert(montageVu({ medias, vus: { m5: mediaVu({ fichier: 'introuvable' }) } })));
	await expect(page.getByText('Introuvable')).toBeVisible();
	await sansFauteGrave(page);
	await capture(page, `montage-manquant-${THEME}`);
	await vignettes(page).filter({ hasText: 'haie.mp4' }).click({ button: 'right' });
	await expect(page.getByRole('menuitem', { name: 'Retrouver le fichier' })).toBeVisible();
	await expect(page.getByRole('menuitem', { name: 'Ajouter au montage' })).toHaveCount(0);
});

test('la préparation part une fois et l’écran le dit', async ({ page }) => {
	const { demandes } = await ouvrirMontage(page, ouvert(montageVu({ suite: { a_preparer: 2 } })));
	await expect(page.getByText('Régie prépare cette vidéo.').first()).toBeVisible();
	await expect.poll(() => demandees(demandes, 'preparer_montage')).toHaveLength(1);
	await page.waitForTimeout(400);
	expect(demandees(demandes, 'preparer_montage')).toHaveLength(1);
});

test('les sons : trois rayons, on écoute, on pose au trait de lecture', async ({ page }) => {
	const { demandes } = await ouvrirMontage(page);
	await bouton(page, 'Sons').click();
	const liste = page.getByRole('list', { name: 'Sons de la bibliothèque' });
	await expect(liste.getByRole('listitem')).toHaveCount(SONS.filter(({ rayon }) => rayon === 'musique').length);
	await bouton(page, 'Ajouter « Matin au jardin » au montage').click();
	await expect.poll(() => demandees(demandes, 'ajouter_au_montage')).toHaveLength(1);
	expect(demandees(demandes, 'ajouter_au_montage')[0]).toMatchObject({ a_s: 0, ajouts: [{ type: 'element', element: 'e1' }] });
	await sansFauteGrave(page);
	await capture(page, `montage-sons-${THEME}`);
	await page.getByRole('radio', { name: 'Voix' }).click();
	await expect(page.getByText("Aucun son ici pour l'instant.")).toBeVisible();
});

test('une bibliothèque qui ne se lit pas le dit, avec « Réessayer »', async ({ page }) => {
	await ouvrirMontage(page, ouvert(), {}, { bibliotheque: { code: 'interne', message: 'Les sons ne se lisent pas.', reessayable: false } as never });
	await bouton(page, 'Sons').click();
	await expect(bouton(page, 'Réessayer')).toBeVisible();
});

for (const [type, texte] of [['aucun', "Cette vidéo n'a pas encore de montage."], ['trop_recent', "Ce montage vient d'une Régie plus récente. Mets Régie à jour pour le modifier."]] as const) {
	test(`un montage ${type} le dit`, async ({ page }) => {
		await ouvrirMontage(page, { type });
		await expect(page.getByText(texte)).toBeVisible();
		await sansFauteGrave(page);
	});
}

for (const [sauvegarde, texte, bouton] of [['2026-03-04-102000.json', 'Ce montage ne se lit pas.', /^Reprendre la sauvegarde du /], [null, /^Ce montage ne se lit pas, et aucune sauvegarde /, 'Repartir de la vidéo']] as const) {
	test(`un montage illisible ${sauvegarde === null ? 'sans sauvegarde repart de la vidéo' : 'propose sa sauvegarde'}`, async ({ page }) => {
		const { demandes } = await ouvrirMontage(page, { type: 'illisible', sauvegarde }, { reprendre_montage: { action: null } });
		await expect(page.getByText(texte)).toBeVisible();
		await page.getByRole('button', { name: bouton }).click();
		await expect.poll(() => demandees(demandes, 'reprendre_montage')).toHaveLength(1);
	});
}

test('un montage qui ne se charge pas propose de réessayer', async ({ page }) => {
	await ouvrirMontage(page, ouvert(), {}, { lire_montage: { code: 'interne', message: 'Le montage ne se lit pas maintenant.', reessayable: false } as never });
	await expect(bouton(page, 'Réessayer')).toBeVisible();
});

test('un fichier lâché qui ne se monte pas est nommé ; un fichier d’ailleurs ouvre la feuille avec sa taille', async ({ page }) => {
	const depots = [{ type: 'ailleurs', nom: 'notes.txt', lieu: '/x/notes.txt', dossier: '/x', genre: 'texte', octets: 10 }, { type: 'ailleurs', nom: 'haie.mp4', lieu: '/x/haie.mp4', dossier: '/x', genre: 'video', octets: 12_300_000 }];
	const { demandes } = await ouvrirMontage(page, ouvert(), { examiner_depot: depots });
	await expect(vignettes(page)).toHaveCount(MEDIAS.length);
	let lache = false;
	await annonces(page, () => (lache ? [] : (lache = true, [{ nom: 'depot', donnees: ['/x/notes.txt', '/x/haie.mp4'] }])));
	await expect(message(page, "« notes.txt » : un montage prend des vidéos, des photos et des sons, rien d'autre.")).toBeVisible();
	const feuille = page.getByRole('dialog', { name: "Fichier d'ailleurs" });
	// Le montage seul répond : la feuille des vidéos ne s'ouvre pas derrière.
	await expect(page.getByRole('dialog')).toHaveCount(1);
	await expect(feuille).toContainText("Ce fichier n'est dans aucun dossier de Régie.");
	await expect(feuille.getByRole('button', { name: /Le copier à côté de la vidéo \(12/ })).toBeVisible();
	await sansFauteGrave(page);
	await capture(page, `montage-ailleurs-${THEME}`);
	await feuille.getByRole('button', { name: /Le copier/ }).click();
	await expect.poll(() => demandees(demandes, 'ajouter_au_montage')).toHaveLength(1);
	expect(demandees(demandes, 'ajouter_au_montage')[0]).toMatchObject({ copier: true, a_s: null, ajouts: [{ type: 'lieu', lieu: '/x/haie.mp4' }] });
});

test('la rubrique « Montages » ne montre que les vidéos qui en ont un et mène au montage', async ({ page }) => {
	await ouvrirMontage(page);
	await page.goto('/#/videos/montages');
	await expect(page.getByRole('heading', { name: 'Montages', level: 1 })).toBeVisible();
	await expect(page.getByRole('option', { name: /Recette du pain/ })).toBeVisible();
	await sansFauteGrave(page);
	await capture(page, `montage-rubrique-${THEME}`);
	await page.getByRole('option', { name: /Recette du pain/ }).dblclick();
	await expect(page).toHaveURL(/#\/montage\/v1$/);
});

test('une vidéo montée règle sa musique dans son montage', async ({ page }) => {
	const montee = (await import('./videoDonnees.ts')).detail('vertical');
	montee.vue.montage = true;
	await ouvrirMontage(page, ouvert(), { video: montee });
	await page.goto('/#/video/v1?onglet=musique');
	await expect(page.getByText('La musique de cette vidéo se règle dans son montage.')).toBeVisible();
	await sansFauteGrave(page);
	await capture(page, `montage-musique-${THEME}`);
	await page.getByRole('tabpanel').getByRole('button', { name: 'Ouvrir le montage' }).click();
	await expect(page).toHaveURL(/#\/montage\/v1$/);
});

for (const [largeur, hauteur] of [[640, 480], [900, 700]] as const) {
	test(`à ${largeur}×${hauteur}, rien ne déborde ni ne se recouvre`, async ({ page }) => {
		await page.setViewportSize({ width: largeur, height: hauteur });
		await ouvrirMontage(page);
		await expect(vignettes(page).first()).toBeVisible();
		const boites = await Promise.all(['.rail-ajouts', '.ajouts', '.lecteur'].map((s) => page.locator(s).boundingBox()));
		expect(boites[0]!.x + boites[0]!.width).toBeLessThanOrEqual(boites[1]!.x + 0.5);
		expect(boites[1]!.x + boites[1]!.width).toBeLessThanOrEqual(boites[2]!.x + 0.5);
		expect(boites[2]!.x + boites[2]!.width).toBeLessThanOrEqual(largeur);
		expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
		await capture(page, `montage-${largeur}-${THEME}`);
	});
}

for (const langue of ['en', 'es', 'it', 'ru', 'zh-Hant']) {
	test(`en ${langue}, aucune phrase française à l'écran`, async ({ page }) => {
		await ouvrirMontage(page, vide(), { langue });
		await expect(page.locator('.zone-depot').first()).toBeVisible();
		await expect.poll(() => page.locator('main').innerText()).not.toMatch(/Glisse|Choisir|Prendre dans|Aucune piste|Médias|Sons/);
	});
}

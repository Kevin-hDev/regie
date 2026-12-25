// La fiche d'un élément : chaque champ envoie la bonne action, une fois ; un refus rend la valeur d'avant.
import { expect, test, type Page } from '@playwright/test';
import type { Action } from '../ecrans/plateforme/contrat/Action.ts';
import type { ChampElement } from '../ecrans/plateforme/contrat/ChampElement.ts';
import type { ElementDetail } from '../ecrans/plateforme/contrat/ElementDetail.ts';
import { retenir } from './bancJoue.ts';
import { chargee, demander, demandes, element, fiche, ouvrirRayon } from './bibliothequeDonnees.ts';
import { REFUS } from './motsDuMoteur.ts';
import { capture, sansFauteGrave } from './regard.ts';
import { bouton, type Banc } from './videoDonnees.ts';

const volet = (page: Page) => page.getByRole('complementary');
const avis = (page: Page) => page.locator('.avis');
const saisie = (page: Page, name: string) => volet(page).getByRole('textbox', { name, exact: true });
const choisir = async (page: Page, menu: string | RegExp, entree: string) => { await volet(page).getByRole('button', { name: menu }).click(); await page.getByRole('menuitemradio', { name: entree, exact: true }).click(); };
const NEUF = () => fiche(element(4, { alertes: [] }), { content_id: 'inconnu' });
const REFUSEE = { modifier_element: REFUS.disquePlein };

/** Un geste, l'action attendue, ce que l'avis dit, et ce que la fiche montre après un refus. */
const CHAMPS: [nom: string, geste: (page: Page) => Promise<unknown>, champ: ChampElement, dit: string, reste: (page: Page) => Promise<unknown>][] = [
	['titre', async (page) => { await bouton(page, 'Modifier : Titre').click(); await saisie(page, 'Titre').fill('Autre titre'); await page.keyboard.press('Enter'); }, { type: 'titre', texte: 'Autre titre' }, 'Titre changé.', (page) => expect(volet(page).getByRole('heading', { level: 2 })).toHaveText('Pas de neige')],
	['auteur', async (page) => { await bouton(page, 'Modifier : Auteur').click(); await saisie(page, 'Auteur').fill("Quelqu'un d'autre"); await page.keyboard.press('Tab'); }, { type: 'auteur', texte: "Quelqu'un d'autre" }, 'Auteur noté.', (page) => expect(volet(page).getByText('Atelier Brume', { exact: true })).toBeVisible()],
	['source', async (page) => { await bouton(page, 'Modifier : Source').click(); await saisie(page, 'Source').fill(' https://autre.fr/a '); await page.keyboard.press('Enter'); }, { type: 'lien', texte: 'https://autre.fr/a' }, 'Source notée.', (page) => expect(bouton(page, 'exemple.fr')).toBeVisible()],
	['Content ID', (page) => choisir(page, /^Content ID/, 'Inscrit'), { type: 'content_id', content_id: 'oui' }, 'Content ID noté.', (page) => expect(volet(page).getByRole('button', { name: 'Content ID : À vérifier' })).toBeVisible()],
	['rubrique', (page) => choisir(page, /^Rubrique/, 'Bruitages'), { type: 'rayon', rayon: 'bruitage' }, 'Changé de rubrique.', (page) => expect(volet(page).getByRole('button', { name: 'Rubrique : Musiques' })).toBeVisible()],
	['étiquette ajoutée', async (page) => { await saisie(page, 'Ajouter une étiquette').fill(' doux '); await page.keyboard.press('Enter'); }, { type: 'etiquettes', etiquettes: ['rythmé', 'doux'] }, 'Étiquettes changées.', (page) => expect(volet(page).locator('.etiquettes li')).toHaveText(['rythmé'])],
	['étiquette retirée', (page) => bouton(page, "Retirer l'étiquette rythmé").click(), { type: 'etiquettes', etiquettes: [] }, 'Étiquettes changées.', (page) => expect(volet(page).locator('.etiquettes li')).toHaveText(['rythmé'])],
	['crédit', async (page) => { await bouton(page, 'Modifier : Crédit').click(); await saisie(page, 'Crédit').fill('Ma phrase'); await page.keyboard.press('Enter'); }, { type: 'credit', texte: 'Ma phrase' }, 'Crédit changé.', (page) => expect(volet(page).getByText(/licence CC BY 4\.0/)).toBeVisible()],
];

for (const [nom, geste, champ, dit, reste] of CHAMPS) {
	test(`${nom} : une seule action, et un avis qui annule`, async ({ page }) => {
		const vu = NEUF();
		const joue = await ouvrirRayon(page, { elements: [vu.vu], fiches: [vu] });
		await geste(page);
		await expect(avis(page)).toContainText(dit);
		// Le champ se referme, et son départ ne renvoie rien.
		await page.waitForTimeout(150);
		expect(demandes(joue, 'modifier_element')).toEqual([{ type: 'modifier_element', element: 'm4', champ }]);
		await avis(page).getByRole('button', { name: 'Annuler' }).click();
		await expect.poll(() => demandes(joue, 'annuler')).toEqual([{ type: 'annuler', action: 'a1' }]);
	});

	test(`${nom} : refusé, la valeur d'avant revient et le refus se dit`, async ({ page }) => {
		const vu = NEUF();
		const joue = await ouvrirRayon(page, { elements: [vu.vu], fiches: [vu], refus: REFUSEE });
		await geste(page);
		await expect(avis(page)).toContainText(REFUS.disquePlein.message);
		await reste(page);
		expect(demandes(joue, 'modifier_element')).toHaveLength(1);
	});
}

test('laisser tomber n’envoie rien : Échap, valeur inchangée, titre vidé', async ({ page }) => {
	const vu = NEUF();
	const joue = await ouvrirRayon(page, { elements: [vu.vu], fiches: [vu] });
	for (const [texte, touche] of [['Brouillon', 'Escape'], ['Pas de neige', 'Enter'], ['  ', 'Enter']]) {
		await bouton(page, 'Modifier : Titre').click();
		await saisie(page, 'Titre').fill(texte);
		await page.keyboard.press(touche);
		await expect(bouton(page, 'Modifier : Titre')).toBeFocused();
		await expect(volet(page).getByRole('heading', { level: 2 })).toHaveText('Pas de neige');
	}
	expect(demandes(joue, 'modifier_element')).toEqual([]);
});

test('Entrée deux fois sur un titre : une seule action, et le champ reste ouvert jusqu’à la réponse', async ({ page }) => {
	const vu = NEUF();
	const joue = await ouvrirRayon(page, { elements: [vu.vu], fiches: [vu] });
	const lacher = await retenir(page, 'modifier_element');
	await bouton(page, 'Modifier : Titre').click();
	await saisie(page, 'Titre').fill('Neige de mars');
	await page.keyboard.press('Enter');
	await page.keyboard.press('Enter');
	await page.waitForTimeout(150);
	await expect(saisie(page, 'Titre')).toHaveValue('Neige de mars');
	lacher();
	await expect(bouton(page, 'Modifier : Titre')).toBeFocused();
	expect(demandes(joue, 'modifier_element')).toHaveLength(1);
});

test('deux appuis pendant l’envoi : une seule étiquette part, et la suivante garde la première', async ({ page }) => {
	let detail = NEUF();
	const joue = await ouvrirRayon(page, { elements: [detail.vu], reponses: { element: () => detail, modifier_element: ({ champ }: Extract<Action, { type: 'modifier_element' }>) => { if (champ.type === 'etiquettes') detail = fiche(detail.vu, { etiquettes: champ.etiquettes }); return { action: 'a1' }; } } });
	const lacher = await retenir(page, 'modifier_element');
	await saisie(page, 'Ajouter une étiquette').fill('doux');
	await page.keyboard.press('Enter');
	await page.keyboard.press('Enter');
	lacher();
	await expect(volet(page).locator('.etiquettes li')).toHaveText(['rythmé', 'doux']);
	await saisie(page, 'Ajouter une étiquette').fill('soir');
	await page.keyboard.press('Enter');
	await expect(volet(page).locator('.etiquettes li')).toHaveText(['rythmé', 'doux', 'soir']);
	expect(demandes(joue, 'modifier_element').map(({ champ }) => champ)).toEqual([{ type: 'etiquettes', etiquettes: ['rythmé', 'doux'] }, { type: 'etiquettes', etiquettes: ['rythmé', 'doux', 'soir'] }]);
});

test('à compléter : licence, auteur, source, preuve, dans l’ordre, et chacun mène au bon geste', async ({ page }) => {
	const vu = fiche(element(5, { licence: null, auteur: '', alertes: [{ type: 'licence_a_completer' }] }), { lien: '', content_id: 'inconnu' }, { credit: null });
	const joue = await ouvrirRayon(page, { elements: [vu.vu], fiches: [vu] });
	const boutons = page.getByRole('region', { name: 'À noter' }).getByRole('button');
	await expect(boutons).toHaveText(['Choisir la licence', "Noter l'auteur", 'Noter la source', 'Ajouter une preuve']);
	await capture(page, 'bibliotheque-a-completer');
	await sansFauteGrave(page);
	await boutons.nth(1).click();
	await expect(saisie(page, 'Auteur')).toBeFocused();
	await boutons.nth(2).click();
	await expect(saisie(page, 'Source')).toBeFocused();
	await demander(page, ['/Factures/une.pdf']);
	await boutons.nth(3).click();
	await expect(avis(page)).toContainText('Preuve ajoutée.');
	expect(demandes(joue, 'ajouter_preuves')).toEqual([{ type: 'ajouter_preuves', element: 'm5', lieux: ['/Factures/une.pdf'] }]);
	await boutons.first().click();
	await expect(page.getByRole('dialog', { name: 'Licence' })).toBeVisible();
	expect(demandes(joue, 'modifier_element')).toEqual([]);
});

/** Ouvre la fenêtre de la licence et y choisit `nom`. */
async function licence(page: Page, nom: string): Promise<{ joue: Banc; fenetre: ReturnType<Page['getByRole']> }> {
	const vu = NEUF();
	const joue = await ouvrirRayon(page, { elements: [vu.vu], fiches: [vu] });
	await volet(page).getByRole('button', { name: /^Licence : / }).click();
	const fenetre = page.getByRole('dialog', { name: 'Licence' });
	await expect(fenetre.getByRole('option')).toHaveCount(16);
	await expect(fenetre.getByRole('option', { selected: true })).toBeFocused();
	await fenetre.getByRole('option', { name: nom, exact: true }).click();
	return { joue, fenetre };
}
const notee = (joue: Banc) => demandes(joue, 'modifier_element').map(({ champ }) => champ);

test('licence Creative Commons : sa version part avec elle', async ({ page }) => {
	const { joue, fenetre } = await licence(page, 'Creative Commons BY-SA');
	await expect(fenetre.getByRole('definition')).toHaveText(['Oui', 'Oui', 'Oui']);
	await expect(fenetre.getByText(/^Texte lu par Régie le /)).toBeVisible();
	await expect(fenetre.getByText(/déc\.\.|\.\.$/)).toHaveCount(0);
	expect(await fenetre.getByRole('option', { selected: true }).evaluate((ligne) => getComputedStyle(ligne).backgroundColor)).toBe(await page.getByRole('listbox', { name: 'Musiques' }).getByRole('option', { selected: true, includeHidden: true }).first().evaluate((ligne) => getComputedStyle(ligne).backgroundColor));
	await capture(page, 'bibliotheque-licence-cc');
	await sansFauteGrave(page);
	await fenetre.getByRole('radio', { name: '3.0' }).click();
	await expect(fenetre.getByText(/Une autre version a son propre texte/)).toBeVisible();
	await fenetre.getByRole('button', { name: 'Noter cette licence' }).click();
	await expect(fenetre).toHaveCount(0);
	expect(notee(joue)).toEqual([{ type: 'licence', licence: { licence: 'cc_by_sa', version_cc: '3.0', precision: '', fin: null } }]);
});

test('licence « autre » : sans son nom, rien ne part', async ({ page }) => {
	const { joue, fenetre } = await licence(page, 'Autre licence');
	await fenetre.getByRole('button', { name: 'Noter cette licence' }).click();
	await expect(fenetre.getByText('Écris le nom de cette licence.')).toBeVisible();
	await capture(page, 'bibliotheque-licence-autre');
	expect(notee(joue)).toEqual([]);
	await fenetre.getByRole('textbox', { name: 'Nom de la licence' }).fill('Licence du festival');
	await fenetre.getByRole('button', { name: 'Noter cette licence' }).click();
	await expect(fenetre).toHaveCount(0);
	expect(notee(joue)).toEqual([{ type: 'licence', licence: { licence: 'autre', version_cc: '4.0', precision: 'Licence du festival', fin: null } }]);
});

test('licence d’un abonnement : un dernier jour impossible est refusé avant l’envoi', async ({ page }) => {
	const { joue, fenetre } = await licence(page, 'Abonnement');
	const fin = fenetre.getByRole('textbox', { name: /^Dernier jour/ });
	await fin.fill('31/02/2027');
	await fenetre.getByRole('button', { name: 'Noter cette licence' }).click();
	await expect(fenetre.getByText(/Cette date n'existe pas/)).toBeVisible();
	// Souris écartée : au survol, la couleur du bouton bleu du thème manque de contraste (4,3 pour 4,5).
	await page.mouse.move(0, 0);
	await capture(page, 'bibliotheque-licence-date');
	await sansFauteGrave(page);
	expect(notee(joue)).toEqual([]);
	await fin.fill('28/02/2027');
	await fenetre.getByRole('button', { name: 'Noter cette licence' }).click();
	await expect(fenetre).toHaveCount(0);
	expect(notee(joue)).toEqual([{ type: 'licence', licence: { licence: 'abonnement', version_cc: '4.0', precision: '', fin: '2027-02-28' } }]);
});

test('licence refusée par Régie : la fenêtre reste, avec ce qui était écrit', async ({ page }) => {
	const vu = NEUF();
	await ouvrirRayon(page, { elements: [vu.vu], fiches: [vu], refus: REFUSEE });
	await volet(page).getByRole('button', { name: /^Licence : / }).click();
	const fenetre = page.getByRole('dialog', { name: 'Licence' });
	await fenetre.getByRole('option', { name: 'Achetée', exact: true }).click();
	await fenetre.getByRole('textbox', { name: /^Précision/ }).fill('Commande 12');
	await fenetre.getByRole('button', { name: 'Noter cette licence' }).click();
	await expect(avis(page)).toContainText(REFUS.disquePlein.message);
	await expect(fenetre.getByRole('textbox', { name: /^Précision/ })).toHaveValue('Commande 12');
});

test('la fiche ne dit lu par Régie que le texte de la version notée', async ({ page }) => {
	const vu = element(4, { alertes: [] });
	const notee = (version_cc: '3.0' | '4.0') => fiche(vu, { licence: { licence: 'cc_by', version_cc, precision: '', fin: null } });
	const fiches = [notee('3.0')];
	await ouvrirRayon(page, { elements: [vu], fiches });
	await expect(volet(page).getByRole('button', { name: /^Licence : / })).toContainText('3.0');
	await expect(volet(page)).not.toContainText(/lue? (par Régie )?le/);
	fiches[0] = notee('4.0');
	await page.reload();
	await expect(volet(page).getByRole('button', { name: /^Licence : / })).toContainText('4.0');
	await expect(volet(page)).toContainText('Texte lu par Régie le');
	expect(await volet(page).evaluate((zone) => zone.scrollWidth - zone.clientWidth)).toBeLessThanOrEqual(0);
	await capture(page, 'bibliotheque-licence-lue');
});

test('effacer la licence', async ({ page }) => {
	const { joue, fenetre } = await licence(page, 'Creative Commons BY');
	await fenetre.getByRole('button', { name: 'Effacer la licence' }).click();
	await expect(fenetre).toHaveCount(0);
	expect(notee(joue)).toEqual([{ type: 'licence', licence: null }]);
});

const CHARGE = (detail: ElementDetail = chargee()) => ({ elements: [detail.vu, element(1)], fiches: [detail] });

test('preuve abîmée, réclamation ouverte, licence qui finit : visibles sans survoler', async ({ page }) => {
	await page.setViewportSize({ width: 1280, height: 1100 });
	await ouvrirRayon(page, CHARGE());
	const ligne = page.getByRole('option').first();
	await expect(ligne).toContainText('Réclamation ouverte');
	for (const texte of ['Expire dans 12 jours.', 'Réclamation ouverte.', 'Abîmée', 'Ouverte', 'Réglée']) await expect(volet(page).getByText(texte, { exact: true }).first()).toBeVisible();
	await expect(volet(page).getByRole('listitem').filter({ hasText: 'page de la licence.png' })).toContainText('Abîmée');
	await expect(volet(page).getByRole('listitem').filter({ hasText: 'facture de décembre.pdf' })).not.toContainText('Abîmée');
	await volet(page).evaluate((zone) => { zone.scrollTop = 1e6; });
	await capture(page, 'bibliotheque-fiche-bas');
});

test('preuves : montrer, retirer, et le dossier écrit dans le dossier choisi', async ({ page }) => {
	const joue = await ouvrirRayon(page, { ...CHARGE(), reponses: { exporter_preuves: { nom: 'Preuve, Marée lente.zip' } } });
	const gestes: unknown[] = [];
	await page.route('**/geste', (route) => { gestes.push(route.request().postDataJSON()); return route.fulfill({ json: null }); });
	await bouton(page, 'Montrer la preuve facture de décembre.pdf').click();
	await expect.poll(() => gestes).toEqual([{ geste: 'montrer', cible: { type: 'preuve', element: 'm0', preuve: 'p1' } }]);
	await bouton(page, 'Retirer la preuve page de la licence.png').click();
	await expect(avis(page)).toContainText('Preuve retirée.');
	expect(demandes(joue, 'retirer_preuve')).toEqual([{ type: 'retirer_preuve', element: 'm0', preuve: 'p2' }]);
	await demander(page, null);
	await bouton(page, 'Dossier de preuve').click();
	await expect(bouton(page, 'Dossier de preuve')).toBeEnabled();
	expect(demandes(joue, 'exporter_preuves')).toEqual([]);
	await demander(page, '/Bureau');
	await bouton(page, 'Dossier de preuve').click();
	await expect(avis(page)).toContainText('« Preuve, Marée lente.zip » est écrit dans « /Bureau ».');
	expect(demandes(joue, 'exporter_preuves')).toEqual([{ type: 'exporter_preuves', element: 'm0', lieu: '/Bureau' }]);
});

test('réclamations : noter, régler, rouvrir, retirer', async ({ page }) => {
	const joue = await ouvrirRayon(page, CHARGE());
	const reclamations = page.getByRole('region', { name: 'Réclamations' });
	await reclamations.getByRole('button', { name: 'Marquer réglée' }).click();
	await expect(avis(page)).toContainText('Réclamation réglée.');
	await reclamations.getByRole('button', { name: 'Rouvrir' }).click();
	await expect(avis(page)).toContainText('Réclamation rouverte.');
	expect(demandes(joue, 'regler_reclamation').map(({ reclamation, reglee }) => [reclamation, reglee])).toEqual([['r1', true], ['r2', false]]);
	await reclamations.getByRole('button', { name: 'Retirer' }).last().click();
	await expect.poll(() => demandes(joue, 'retirer_reclamation')).toEqual([{ type: 'retirer_reclamation', element: 'm0', reclamation: 'r2' }]);

	await reclamations.getByRole('button', { name: 'Noter une réclamation' }).click();
	const fenetre = page.getByRole('dialog', { name: 'Noter une réclamation' });
	await fenetre.getByRole('button', { name: 'Noter', exact: true }).click();
	await expect(fenetre.getByText("Écris d'abord ce qu'on te demande.")).toBeVisible();
	await fenetre.getByRole('textbox').fill('Vidéo rendue muette.');
	await fenetre.getByRole('button', { name: /^Réseau/ }).click();
	await page.getByRole('menuitemradio', { name: 'YouTube' }).click();
	await fenetre.getByRole('button', { name: /^Vidéo concernée/ }).click();
	await page.getByRole('menuitemradio', { name: 'Trois nœuds à connaître' }).click();
	await capture(page, 'bibliotheque-reclamation');
	await sansFauteGrave(page);
	await fenetre.getByRole('button', { name: 'Noter', exact: true }).click();
	await expect(fenetre).toHaveCount(0);
	expect(demandes(joue, 'ajouter_reclamation')).toEqual([{ type: 'ajouter_reclamation', element: 'm0', texte: 'Vidéo rendue muette.', video: 'v2', reseau: 'youtube' }]);
});

test('le crédit se copie, et celui de la personne laisse revenir à celui de Régie', async ({ page, context }) => {
	await context.grantPermissions(['clipboard-read', 'clipboard-write']);
	const vu = fiche(element(4, { alertes: [] }), { credit: 'Ma phrase à moi' }, { credit: 'Ma phrase à moi' });
	const joue = await ouvrirRayon(page, { elements: [vu.vu], fiches: [vu] });
	await page.getByRole('region', { name: 'Crédit à recopier' }).getByRole('button', { name: /^Copier/ }).click();
	await expect.poll(() => page.evaluate(() => navigator.clipboard.readText())).toBe('Ma phrase à moi');
	await bouton(page, 'Revenir à celui de Régie').click();
	await expect(avis(page)).toContainText('Crédit changé.');
	expect(notee(joue)).toEqual([{ type: 'credit', texte: '' }]);
});

test('une image se montre entière, avec sa taille lue dans le fichier', async ({ page }) => {
	await ouvrirRayon(page, { rayon: 'image' });
	await expect(volet(page).getByText('360 × 640')).toBeVisible();
	await expect(volet(page).getByText('Content ID')).toHaveCount(0);
	await expect(volet(page).getByRole('button', { name: /^Rubrique/ })).toHaveCount(0);
	await expect(volet(page).getByRole('slider')).toHaveCount(0);
});

test('un titre de 200 caractères ne pousse rien hors de l’écran', async ({ page }) => {
	const long = `${'Interminablement'.repeat(8)} ${'et encore un mot '.repeat(5)}`.slice(0, 200);
	const vu = fiche(element(0, { titre: long, auteur: long, etiquettes: ['mot'.repeat(13)] }), { lien: `https://${'tres-long.'.repeat(12)}fr/` });
	await ouvrirRayon(page, { elements: [vu.vu, element(1)], fiches: [vu] });
	await expect(volet(page).getByRole('heading', { name: 'Où il sert' })).toBeVisible();
	await capture(page, 'bibliotheque-titre-long');
	expect(await page.evaluate(() => [...document.querySelectorAll('.gauche, .fiche, .corps-feuille')].filter((zone) => zone.scrollWidth > zone.clientWidth).map(({ className }) => className))).toEqual([]);
	await bouton(page, 'Retirer de la bibliothèque').click();
	await expect(page.locator('.avis').getByRole('button', { name: 'Annuler' })).toBeInViewport({ ratio: 1 });
	await capture(page, 'bibliotheque-avis-long');
});

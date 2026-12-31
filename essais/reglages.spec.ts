// Les réglages, avec un banc joué.
import { expect, test, type Page } from './page.ts';
import type { ActionPassee } from '../ecrans/plateforme/contrat/ActionPassee.ts';
import type { ListeEtapes } from '../ecrans/plateforme/contrat/ListeEtapes.ts';
import { bancJoue, demarrage } from './bancJoue.ts';
import { annonces, atelier, proposition } from './donneesEcrans.ts';
import { REFUS } from './motsDuMoteur.ts';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';

const BILAN = { ajoutees: 2, retrouvees: 0, introuvables: 1, sources_absentes: 1 };
const SOURCES = [
	{ id: 's', nom: 'Mes vidéos', decoupe: 'dossier' as const, lieu: '/Films/Mes vidéos', presente: true, videos: 16, usage: 'videos' as const, sons: 0, nouvelles: { montre: 'Vidéos de Régie', choisi: false } },
	{ id: 't', nom: 'Vieux disque', decoupe: 'fichier' as const, lieu: null, presente: false, videos: 4, usage: 'videos' as const, sons: 0, nouvelles: { montre: 'Vidéos de Régie', choisi: false } },
];
const PASSEES: ActionPassee[] = Array.from({ length: 120 }, (_, rang) => ({ id: `h${rang}`, le: '2026-05-31T10:00:00Z', quoi: rang === 1 ? 'Dossier de vidéos ajouté' : `Étape changée (${rang + 1})`, video: null, par: rang === 1 ? 'ia' : 'utilisateur', annulable: rang !== 1, annulee: false }));

async function banc(page: Page, { complet = atelier({ sources: SOURCES }), historique = PASSEES, refus = {}, fiches = {} } = {}) {
	const demandes = await bancJoue(page, {
		demarrage: { ...demarrage(complet), ...fiches }, videos: [], travaux: [], historique,
		relire_sources: BILAN, retrouver_source: BILAN, ajouter_source: BILAN, retirer_source: { action: 'r1' }, changer_listes: { action: 'c1' },
		examiner_source: proposition(3), quitter_exemple: demarrage(null), annuler: PASSEES[0],
		deplacer_atelier: atelier({ lieu: '/Films/Autres/Régie' }),
	}, refus);
	await page.route('**/choisir', (route) => route.fulfill({ json: '/Films/Autres' }));
	return demandes;
}
const changees = (demandes: { type: string }[]) => demandes.filter(({ type }) => type === 'changer_listes') as unknown as { listes: ListeEtapes[] }[];
const noms = (listes: ListeEtapes[]) => listes[0].etapes.map(({ nom }) => nom);

test('les dossiers : absent, retrouver, relire, ajouter, retirer et annuler', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	const demandes = await banc(page);
	await page.goto('/#/reglages/dossiers');
	const dossiers = page.getByRole('region', { name: 'Mes dossiers' });
	await expect(dossiers.getByRole('listitem').filter({ hasText: 'Vieux disque' })).toContainText('Absent de cet ordinateur');
	await capture(page, 'reglages-haut');
	await sansFauteGrave(page);
	await dossiers.getByRole('button', { name: 'Le retrouver' }).click();
	await expect.poll(() => demandes.at(-1)).toEqual({ type: 'retrouver_source', source: 't', lieu: '/Films/Autres' });
	await dossiers.getByRole('button', { name: 'Relire maintenant' }).click();
	await expect(page.locator('.avis')).toContainText('2 vidéos ajoutées, 1 fichier introuvable, 1 dossier absent.');
	await dossiers.getByRole('button', { name: 'Retirer Mes vidéos de Régie' }).click();
	await page.locator('.avis').getByRole('button', { name: 'Annuler' }).click();
	await expect.poll(() => demandes.filter(({ type }) => type === 'annuler').at(-1)).toEqual({ type: 'annuler', action: 'r1' });
	await dossiers.getByRole('button', { name: 'Ajouter un dossier' }).click();
	const feuille = page.getByRole('dialog', { name: 'Ajouter ce dossier' });
	await expect(feuille).toContainText('3 vidéos trouvées');
	await capture(page, 'reglages-ajout');
	await sansFauteGrave(page);
	await feuille.getByRole('button', { name: 'Ajouter ce dossier' }).click();
	await expect(feuille).toHaveCount(0);
	expect(erreurs).toEqual([]);
});

test('les étapes : renommer, ajouter, réordonner au clavier et à la souris, exigences, listes', async ({ page }) => {
	const demandes = await banc(page);
	await page.goto('/#/reglages/videos');
	const etapes = page.getByRole('region', { name: 'Étapes' });
	// Un nom de classe partagé avec le lecteur vidéo en avait fait un trait sur toute la hauteur.
	expect((await etapes.locator('.liste-tete').boundingBox())!.height).toBeLessThan(100);
	const nom = etapes.getByRole('textbox', { name: "Nom de l'étape 1" });
	await nom.fill('Envie');
	await nom.press('Enter');
	await expect.poll(() => changees(demandes).length).toBe(1);
	expect(noms(changees(demandes)[0].listes)[0]).toBe('Envie');
	await nom.fill('   ');
	await nom.press('Enter');
	await expect(nom).toHaveValue('Idée');
	await etapes.getByRole('button', { name: 'Descendre Idée' }).focus();
	await page.keyboard.press('Enter');
	await expect.poll(() => changees(demandes).length).toBe(2);
	expect(noms(changees(demandes)[1].listes).slice(0, 2)).toEqual(['Script', 'Idée']);
	const prise = (await etapes.locator('.prise').nth(4).boundingBox())!;
	const cible = (await etapes.getByRole('listitem').first().boundingBox())!;
	await page.mouse.move(prise.x + 4, prise.y + 4);
	await page.mouse.down();
	await page.mouse.move(cible.x + 100, cible.y + 10, { steps: 6 });
	await page.mouse.up();
	await expect.poll(() => changees(demandes).length).toBe(3);
	expect(noms(changees(demandes)[2].listes)[0]).toBe('Prête');
	await etapes.getByRole('button', { name: /^Pour en sortir \(Script\)/ }).click();
	await page.getByRole('menuitemcheckbox', { name: 'La vidéo' }).click();
	await expect.poll(() => changees(demandes).length).toBe(4);
	expect(changees(demandes)[3].listes[0].etapes[1].exigences).toEqual(['script', 'video']);
	await page.keyboard.press('Escape');
	await etapes.getByRole('button', { name: 'Ajouter une étape' }).click();
	await expect.poll(() => changees(demandes).length).toBe(5);
	expect(changees(demandes)[4].listes[0].etapes).toHaveLength(6);
	await etapes.getByRole('button', { name: 'Ajouter une liste' }).click();
	await expect.poll(() => changees(demandes).length).toBe(6);
	expect(changees(demandes)[5].listes[1].etapes.map(({ nom }) => nom)).toEqual(['À finir', 'Prête']);
});

test('au clavier, une étape menée au bord garde le clavier sur la flèche qui reste', async ({ page }) => {
	let complet = atelier();
	let change = false;
	await bancJoue(page, {
		demarrage: () => demarrage(complet), videos: [], travaux: [], historique: [],
		changer_listes: ({ listes }: { listes: ListeEtapes[] }) => { complet = { ...complet, fiche: { ...complet.fiche, listes } }; change = true; return { action: 'c1' }; },
	});
	await annonces(page, () => {
		if (!change) return [];
		change = false;
		return [{ nom: 'message', donnees: { type: 'atelier' } }];
	});
	await page.goto('/#/reglages/videos');
	const etapes = page.getByRole('region', { name: 'Étapes' });
	const bouton = (nom: string) => etapes.getByRole('button', { name: nom });
	await bouton('Monter Script').press('Enter');
	await expect(bouton('Monter Script')).toHaveCount(0);
	await expect(bouton('Descendre Script')).toBeFocused();
	await bouton('Descendre Finition').press('Enter');
	await expect(bouton('Descendre Finition')).toHaveCount(0);
	await expect(bouton('Monter Finition')).toBeFocused();
});

test('retirer une étape occupée : la phrase de Régie s’affiche', async ({ page }) => {
	await banc(page, { refus: { changer_listes: { code: 'demande_invalide', message: 'Impossible : 3 vidéos sont encore à une étape que tu retires. Classe-les à une autre étape, puis recommence.', reessayable: false } } });
	await page.goto('/#/reglages/videos');
	const retirer = page.getByRole('button', { name: "Retirer l'étape Finition" });
	await retirer.press('Enter');
	await expect(page.getByRole('alert')).toContainText('3 vidéos sont encore à une étape');
	await expect(retirer).toBeFocused();
	await capture(page, 'reglages-refus');
	await sansFauteGrave(page);
});

test('historique, dossier de Régie et fiches mises de côté', async ({ page }) => {
	const demandes = await banc(page, { complet: atelier({ sources: SOURCES, exemple: true }), fiches: { illisibles: ['videos/abimee.json'], conflits: ['videos/copie (conflit).json'] } });
	await page.goto('/#/reglages/version');
	const historique = page.getByRole('region', { name: 'Historique' });
	// Le moteur en rend cent de chaque main : l'écran les montre toutes.
	await expect(historique.getByRole('listitem')).toHaveCount(PASSEES.length);
	await expect(historique.getByRole('listitem').filter({ hasText: 'Dossier de vidéos ajouté' }).getByRole('button')).toHaveCount(0);
	await historique.getByRole('button', { name: 'Annuler : Étape changée (1)', exact: true }).click();
	await expect.poll(() => demandes.at(-1)).toEqual({ type: 'annuler', action: 'h0' });
	await expect(page.getByRole('region', { name: 'À propos' })).toContainText('Version 0.1.0');
	await capture(page, 'reglages-version');
	await sansFauteGrave(page);
	await page.goto('/#/reglages/dossiers');
	const regie = page.getByRole('region', { name: 'Le dossier de Régie' });
	// L'exemple ne prend pas de vrai dossier : rien n'invite à en ajouter un.
	await expect(regie).toBeVisible();
	await expect(page.getByRole('button', { name: 'Ajouter un dossier' })).toHaveCount(0);
	await expect(regie).toContainText('videos/abimee.json');
	await regie.scrollIntoViewIfNeeded();
	await capture(page, 'reglages-bas');
	await sansFauteGrave(page);
	await expect(regie.getByRole('button', { name: 'Le déplacer' })).toHaveCount(0);
	await regie.getByRole('button', { name: "Quitter l'exemple" }).click();
	await expect.poll(() => demandes.some(({ type }) => type === 'quitter_exemple')).toBe(true);
});

test('le dossier de Régie se déplace, et l’avis le remet où il était', async ({ page }) => {
	const demandes = await banc(page, { complet: atelier({ sources: SOURCES, lieu: '/Documents/Régie' }) });
	await page.goto('/#/reglages/dossiers');
	const regie = page.getByRole('region', { name: 'Le dossier de Régie' });
	await regie.getByRole('button', { name: 'Le déplacer' }).click();
	await expect.poll(() => demandes.at(-1)).toEqual({ type: 'deplacer_atelier', lieu: '/Films/Autres' });
	await expect(page.getByRole('status')).toContainText('/Films/Autres/Régie');
	await regie.scrollIntoViewIfNeeded();
	await capture(page, 'reglages-deplace');
	await sansFauteGrave(page);
	await page.locator('.avis').getByRole('button', { name: 'Annuler' }).click();
	await expect.poll(() => demandes.at(-1)).toEqual({ type: 'deplacer_atelier', lieu: '/Documents' });
});

test('un endroit refusé se dit à côté du bouton', async ({ page }) => {
	await banc(page, { refus: { deplacer_atelier: REFUS.autreDisque } });
	await page.goto('/#/reglages/dossiers');
	const regie = page.getByRole('region', { name: 'Le dossier de Régie' });
	await regie.getByRole('button', { name: 'Le déplacer' }).click();
	await expect(regie.getByRole('alert')).toContainText('sur un autre disque');
});

test('à 640 de large, états vides, et historique en erreur', async ({ page }) => {
	await page.setViewportSize({ width: 640, height: 700 });
	await banc(page, { complet: atelier({ sources: [] }), historique: [] });
	await page.goto('/#/reglages/dossiers');
	await expect(page.getByText('Aucun dossier.')).toBeVisible();
	await expect(page.getByRole('region', { name: 'Le dossier de Régie' })).not.toContainText('mises de côté');
	await capture(page, 'reglages-640-vide');
	await sansFauteGrave(page);
	await page.goto('/#/reglages/version');
	await expect(page.getByText("Rien pour l'instant.")).toBeVisible();
	await page.unrouteAll();
	await banc(page, { refus: { historique: REFUS.disqueMuet } });
	await page.reload();
	const historique = page.getByRole('region', { name: 'Historique' });
	await expect(historique).toContainText(REFUS.disqueMuet.message, { timeout: 15_000 });
	await historique.scrollIntoViewIfNeeded();
	await capture(page, 'reglages-640-erreur');
	await sansFauteGrave(page);
});

test('entre 2 et 12 étapes : au bord, la commande disparaît', async ({ page }) => {
	const liste = (id: string, nombre: number) => ({ id, nom: id, etapes: Array.from({ length: nombre }, (_, rang) => ({ id: `${id}${rang}`, nom: `${id} ${rang + 1}`, exigences: [] })) });
	const complet = atelier();
	await banc(page, { complet: { ...complet, fiche: { ...complet.fiche, listes: [liste('Courte', 2), liste('Longue', 12)] } } });
	await page.goto('/#/reglages/videos');
	const etapes = page.getByRole('region', { name: 'Étapes' });
	await expect(etapes.getByRole('button', { name: /^Retirer l'étape Longue/ })).toHaveCount(12);
	await expect(etapes.getByRole('button', { name: /^Retirer l'étape Courte/ })).toHaveCount(0);
	await expect(etapes.getByRole('button', { name: 'Ajouter une étape' })).toHaveCount(1);
});

test('« Le contrôle passé » se demande à la sortie d’une étape, au clavier', async ({ page }) => {
	const demandes = await banc(page);
	await page.goto('/#/reglages/videos');
	await page.getByRole('region', { name: 'Étapes' }).getByRole('button', { name: /^Pour en sortir \(Finition\)/ }).press('Enter');
	await page.getByRole('menuitemcheckbox', { name: 'Le contrôle passé' }).press('Enter');
	await expect.poll(() => changees(demandes).length).toBe(1);
	expect(changees(demandes)[0].listes[0].etapes[3]).toMatchObject({ nom: 'Finition', exigences: ['couverture', 'legende', 'controle'] });
});

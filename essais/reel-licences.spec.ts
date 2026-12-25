// Ce que demandent les licences, dit avant de poser la musique, sur les vraies commandes.
import { existsSync, readdirSync, renameSync } from 'node:fs';
import path from 'node:path';
import { expect, type Page } from '@playwright/test';
import { ajouter, choisir, noter, noterLicence } from './gestesBibliotheque.ts';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { bouton, jouer } from './videoDonnees.ts';
import { test, type VraiBanc } from './vraiBanc.ts';

const pied = (page: Page) => page.locator('.pied-musique');
const alertes = (page: Page) => page.locator('.volet .alertes li');
const FINALE = 'Films/Pain/montage-finale.mp4';

/** Le fichier de ce morceau, tel que Régie l'a rangé. */
async function range(reel: VraiBanc, titre: string): Promise<string> {
	const { atelier } = await reel.agir<'demarrage'>({ type: 'demarrage' });
	const { id } = (await reel.agir<'bibliotheque'>({ type: 'bibliotheque' })).find((un) => un.titre === titre)!;
	const nom = readdirSync(atelier!.lieu, { recursive: true, encoding: 'utf8' }).find((lieu) => lieu.includes(id) && lieu.endsWith('.m4a'));
	return path.join(atelier!.lieu, nom!);
}

test('licence expirée, crédit exigé, fichier disparu : dits avant la pose, chacun avec sa phrase', async ({ page, reel }) => {
	const erreurs = suivreErreurs(page);
	reel.film('Films/Pain/montage.mp4');
	for (const nom of ['Air ancien', 'Thème à citer', 'Vent perdu']) reel.film(`Sons/${nom}.m4a`, 'morceau.m4a');
	const avant = reel.empreintes('Films');
	await reel.preparer('Films', 'dossier', 'Sons');
	await ajouter(page, reel, '3 musiques ajoutées.');
	await choisir(page, 'Air ancien');
	await noterLicence(page, 'Achetée', '03/02/2020');
	await choisir(page, 'Thème à citer');
	await noterLicence(page, 'Creative Commons BY');
	await choisir(page, 'Vent perdu');
	await noterLicence(page, 'Créée par moi');
	const perdu = await range(reel, 'Vent perdu');

	const video = `${reel.adresse}/#/video/${await reel.id('Pain')}?onglet=musique`;
	await page.goto(video);
	await jouer(page);
	for (const nom of ['Air ancien', 'Thème à citer', 'Vent perdu']) {
		await bouton(page, `Ajouter « ${nom} » à la vidéo`).click();
		await bouton(page, 'Retour à la liste des musiques').click();
	}
	await expect.poll(async () => (await reel.fiche('Pain')).musique.pistes.flatMap(({ parties }) => parties).length).toBe(3);

	renameSync(perdu, reel.chemin('mis de côté.m4a'));
	await page.reload();
	await jouer(page);
	await expect(bouton(page, 'Poser la musique : un morceau manque')).toHaveAttribute('aria-disabled', 'true');
	await pied(page).locator('.vers-savoir').click();
	await expect(alertes(page).first()).toContainText("« Vent perdu » : le fichier n'est plus dans le dossier de Régie. Remets-le à sa place, ou retire-le de la bibliothèque.");
	await expect(alertes(page).filter({ hasText: '« Air ancien » : dernier jour de la licence : 3 févr. 2020.' })).toHaveCount(1);
	await expect(alertes(page).filter({ hasText: "« Thème à citer » : la licence notée demande de citer l'auteur : il manque son nom ou le lien." })).toHaveCount(1);
	await capture(page, 'reel-licences');
	await sansFauteGrave(page);
	await bouton(page, 'Poser la musique : un morceau manque').click({ force: true });
	expect(existsSync(reel.chemin(FINALE))).toBe(false);

	// Le fichier remis et l'auteur noté, il ne reste que la licence expirée, et la phrase à recopier est prête.
	renameSync(reel.chemin('mis de côté.m4a'), perdu);
	await page.goto(`${reel.adresse}/#/musiques`);
	await choisir(page, 'Thème à citer');
	await noter(page, 'Auteur', 'Alba Fictive');
	await noter(page, 'Source', 'https://exemple.test/theme');
	await page.goto(video);
	await page.reload();
	await jouer(page);
	await expect(pied(page).getByRole('button', { name: 'Poser la musique' })).toBeEnabled();
	await pied(page).locator('.vers-savoir').click();
	await expect(alertes(page).filter({ hasText: /Vent perdu|Thème/ })).toHaveCount(0);
	await expect(page.locator('.credits .texte-libre')).toHaveText('« Thème à citer » de Alba Fictive (https://exemple.test/theme), licence CC BY 4.0 (https://creativecommons.org/licenses/by/4.0/deed.fr), modifié');
	expect(reel.empreintes('Films')).toEqual(avant);
	expect(erreurs).toEqual([]);
});

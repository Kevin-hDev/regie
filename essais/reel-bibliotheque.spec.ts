// La bibliothèque sur les vraies commandes : un son ajouté, décrit, prouvé, retrouvé, retiré, remis.
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { copyFileSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { expect, type Page } from '@playwright/test';
import { ajouter, annuler, avis, choisir, noter, noterLicence } from './gestesBibliotheque.ts';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { bouton } from './videoDonnees.ts';
import { test } from './vraiBanc.ts';

const SON = 'Sons/Vent du soir.m4a';
const FACTURE = 'Facture 12, payée le 3 mars.';
const dansLeZip = (zip: string, fichier: string) => execFileSync('unzip', ['-p', zip, fichier]);
const lignes = (page: Page) => page.getByRole('listbox', { name: 'Musiques' }).getByRole('option');

test('ajouter un fichier et son double, le décrire, joindre une preuve, exporter le dossier, retirer, annuler', async ({ page, reel }) => {
	const erreurs = suivreErreurs(page);
	reel.film(SON, 'morceau.m4a');
	reel.film('Films/Pain/montage.mp4');
	await reel.preparer('Films', 'dossier', 'Sons');
	const { lieu } = (await reel.agir<'demarrage'>({ type: 'demarrage' })).atelier!;
	const empreintes = (relatif: string) => reel.empreintes(path.join(path.relative(reel.racine, lieu), relatif));
	/** Les fichiers, et ce que Régie note à côté. */
	const rangees = () => ({ ...empreintes('Bibliothèque'), ...empreintes('Données de Régie/bibliotheque') });
	await ajouter(page, reel, '1 musique ajoutée.');
	const { id } = (await reel.agir<'bibliotheque'>({ type: 'bibliotheque' }))[0]!;
	const copie = Object.entries(empreintes('Bibliothèque/Musiques')).filter(([nom]) => nom.endsWith('.m4a'));
	expect(copie.map(([, empreinte]) => empreinte)).toEqual([reel.empreintes('Sons')[SON]]);

	// Le même son sous un autre nom : rien n'est recopié.
	copyFileSync(reel.chemin(SON), reel.chemin('Sons/copie du vent.m4a'));
	const avant = rangees();
	await ajouter(page, reel, 'Ces 2 fichiers sont déjà dans ta bibliothèque.');
	await expect(lignes(page)).toHaveCount(1);
	expect(rangees()).toEqual(avant);

	await choisir(page, 'Vent du soir');
	await noter(page, 'Auteur', 'Alba Fictive');
	await noter(page, 'Source', 'https://exemple.test/vent');
	await noterLicence(page, 'Achetée');
	await page.getByRole('textbox', { name: 'Ajouter une étiquette' }).fill('Forêt');
	await page.keyboard.press('Enter');
	await expect(bouton(page, "Retirer l'étiquette Forêt")).toBeVisible();

	// Régie rouverte : ce qui est décrit tient, et le dossier choisi est maintenant celui des papiers.
	reel.texte('Papiers/facture.txt', FACTURE);
	await page.goto('about:blank');
	await reel.lancer('Papiers');
	await page.goto(`${reel.adresse}/#/recherche?q=foret`);
	await page.getByRole('main').getByRole('link', { name: /Vent du soir/ }).click();
	await expect(page).toHaveURL(new RegExp(`#/musiques\\?element=${id}$`));
	await expect(page.getByRole('complementary').getByText("Rien ne montre encore que tu as cette licence.")).toBeVisible();
	await page.getByRole('button', { name: 'Ajouter une preuve' }).first().click();
	await expect(avis(page)).toContainText('Preuve ajoutée.');
	await expect(bouton(page, 'Montrer la preuve facture.txt')).toBeVisible();
	await capture(page, 'reel-bibliotheque');
	await sansFauteGrave(page);

	await bouton(page, 'Dossier de preuve').click();
	await expect(avis(page)).toContainText('« Preuves - Vent du soir.zip » est écrit dans');
	const zip = reel.chemin('Papiers/Preuves - Vent du soir.zip');
	const texte = dansLeZip(zip, 'Dossier de preuve.txt').toString();
	for (const attendu of ['Vent du soir', 'Alba Fictive', 'https://exemple.test/vent', 'Achetée', createHash('sha256').update(readFileSync(reel.chemin(SON))).digest('hex'), 'preuves/facture.txt']) expect(texte).toContain(attendu);
	expect(dansLeZip(zip, 'preuves/facture.txt').toString()).toBe(FACTURE);

	const entiere = rangees();
	expect(erreurs).toEqual([]);
	await bouton(page, 'Retirer de la bibliothèque').click();
	await expect(avis(page)).toContainText('« Vent du soir » est retiré de la bibliothèque.');
	await expect(lignes(page)).toHaveCount(0);
	expect(await reel.agir<'bibliotheque'>({ type: 'bibliotheque' })).toEqual([]);
	await annuler(page);
	await expect(lignes(page)).toHaveCount(1);
	for (const revenu of ['Alba Fictive', 'Achetée', 'Forêt', 'facture.txt']) await expect(page.getByRole('complementary')).toContainText(revenu);
	const revenue = rangees();
	expect(Object.keys(revenue)).toEqual(Object.keys(entiere));
	const fichiers = (empreintes: Record<string, string>) => Object.entries(empreintes).filter(([nom]) => !nom.endsWith('.json'));
	expect(fichiers(revenue)).toEqual(fichiers(entiere));
	expect((await reel.agir<'element'>({ type: 'element', element: id })).element).toMatchObject({ auteur: 'Alba Fictive', lien: 'https://exemple.test/vent', etiquettes: ['Forêt'], licence: { licence: 'achat' }, preuves: [{ nom: 'facture.txt' }] });
	// La fiche encore ouverte se relit une fois l'élément retiré : ce refus-là ne se montre pas.
	expect(erreurs.filter((erreur) => !erreur.includes('status of 400'))).toEqual([]);
});

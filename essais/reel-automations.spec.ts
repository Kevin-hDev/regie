// Les automations sur les vraies commandes : ce que l'IA note arrive à l'écran, se retire et revient.
import { expect } from '@playwright/test';
import { annuler } from './gestesBibliotheque.ts';
import { suivreErreurs } from './regard.ts';
import { bouton } from './videoDonnees.ts';
import { test } from './vraiBanc.ts';

test('une automation notée arrive sans recharger, se retire et revient', async ({ page, reel }) => {
	const erreurs = suivreErreurs(page);
	await reel.preparer('Films', 'dossier');
	await page.goto(`${reel.adresse}/#/automations`);
	await expect(page.getByRole('heading', { name: 'Demander à ton IA' })).toBeVisible();
	const contenu = { nom: 'Le guide du pain', outil: 'ManyChat', etat: 'en_service', declencheurs: [{ genre: 'commentaire', mots: ['pain'] }], envoyes: 12 };
	await reel.agir({ type: 'noter_automation', automation: null, contenu } as never);
	const ligne = page.getByRole('listbox', { name: 'Automations', exact: true }).getByRole('option');
	await expect(ligne).toHaveCount(1);
	await expect(ligne).toContainText('« pain »');
	await bouton(page, 'Retirer de la liste').click();
	await expect(ligne).toHaveCount(0);
	await annuler(page);
	await expect(ligne).toHaveCount(1);
	expect(erreurs).toEqual([]);
});

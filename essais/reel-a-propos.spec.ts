// Les vraies licences, relevées à la construction, et le geste du journal. Le banc le note sans résoudre la cible : essais/versions.rs le fait.
import { expect } from '@playwright/test';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { test } from './vraiBanc.ts';

test('les licences livrées s’ouvrent, et le journal se montre', async ({ page, reel }) => {
	const erreurs = suivreErreurs(page);
	reel.film('Films/Pain/montage.mp4');
	await reel.preparer('Films', 'dossier');
	await page.goto(`${reel.adresse}/#/reglages/version`);
	await page.getByRole('button', { name: 'Montrer le journal', exact: true }).click();
	await expect.poll(() => reel.gestes()).toEqual([{ geste: 'montrer', cible: { type: 'journal' } }]);
	await expect(page.locator('.avis[data-erreur]')).toHaveCount(0);
	await page.getByRole('button', { name: 'Licences des programmes', exact: true }).click();
	const texte = page.getByRole('dialog').getByRole('region', { name: 'Licences des programmes' });
	for (const brique of ['tauri', 'react', 'Inter']) await expect(texte).toContainText(brique);
	await capture(page, 'reel-licences');
	await sansFauteGrave(page);
	expect(erreurs).toEqual([]);
});

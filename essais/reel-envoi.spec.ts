// L'envoi contre le vrai moteur : le code dit l'adresse, et la page du téléphone donne le fichier entier.
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { expect } from '@playwright/test';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { bouton } from './videoDonnees.ts';
import { test } from './vraiBanc.ts';

const empreinte = (contenu: Buffer) => createHash('sha256').update(contenu).digest('hex');

test('la page du téléphone s’ouvre et donne le fichier entier', async ({ page, browser, reel }) => {
	const erreurs = suivreErreurs(page);
	reel.film('Films/Pain/montage.mp4');
	await reel.preparer('Films', 'dossier');
	await page.goto(`${reel.adresse}/#/video/${await reel.id('Pain')}`);
	await bouton(page, 'Envoyer au téléphone').click();
	const feuille = page.getByRole('dialog', { name: 'Envoi au téléphone' });
	const code = feuille.getByRole('img', { name: 'Code à scanner pour ouvrir la page sur ton téléphone' });
	await expect(code).toBeVisible();
	const vu = (await reel.agir<'envoi'>({ type: 'envoi' }))!;
	expect(vu.adresse).toMatch(/^http:\/\/127\.0\.0\.1:\d+\//);
	await expect(feuille).toContainText(vu.adresse);
	await capture(page, 'reel-envoi');
	await sansFauteGrave(page);
	// Chrome relit le code quand il sait le faire ; sinon les carrés sont comparés à ceux du moteur.
	const image = (await code.screenshot()).toString('base64');
	const lu = await page.evaluate(async (png) => {
		const Lecteur = (window as unknown as { BarcodeDetector?: new () => { detect: (quoi: ImageBitmap) => Promise<{ rawValue: string }[]> } }).BarcodeDetector;
		if (!Lecteur) return null;
		try {
			const bitmap = await createImageBitmap(new Blob([Uint8Array.from(atob(png), (lettre) => lettre.charCodeAt(0))], { type: 'image/png' }));
			return (await new Lecteur().detect(bitmap))[0]?.rawValue ?? null;
		} catch {
			return null;
		}
	}, image);
	test.info().annotations.push({ type: 'code', description: lu === null ? 'comparé carré par carré' : 'relu par BarcodeDetector' });
	console.log(lu === null ? 'code comparé carré par carré' : 'code relu par BarcodeDetector');
	if (lu === null) {
		const dessines = await code.evaluate((svg) => [...svg.querySelector('path')!.getAttribute('d')!.matchAll(/M(\d+) (\d+)h1/g)].map(([, x, y]) => `${x},${y}`));
		expect(dessines).toEqual(vu.code.flatMap((rangee, y) => [...rangee].flatMap((carre, x) => (carre === '1' ? [`${x + 4},${y + 4}`] : []))));
	} else expect(lu).toBe(vu.adresse);

	const contexte = await browser.newContext({ viewport: { width: 390, height: 844 }, acceptDownloads: true });
	try {
		const telephone = await contexte.newPage();
		await telephone.goto(vu.adresse);
		const lien = telephone.getByRole('link', { name: 'Télécharger montage.mp4' });
		await expect(lien).toBeVisible();
		await capture(telephone, 'reel-envoi-telephone');
		const [recu] = await Promise.all([telephone.waitForEvent('download'), lien.click()]);
		expect(empreinte(readFileSync(await recu.path()))).toBe(empreinte(readFileSync(reel.chemin('Films/Pain/montage.mp4'))));
	} finally {
		await contexte.close();
	}
	await expect(feuille).toContainText('Ton téléphone a ouvert la page.');
	await feuille.getByRole('button', { name: 'Fermer le lien' }).click();
	await expect(feuille).toContainText('Le lien est fermé.');
	await expect.poll(() => fetch(vu.adresse).then(() => 'ouvert', () => 'fermé')).toBe('fermé');
	expect(erreurs).toEqual([]);
});

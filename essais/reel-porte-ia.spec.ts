// La porte des IA contre le vrai moteur et le vrai programme « --ia », lancé avec la ligne que l'écran montre.
import { execFileSync, spawn } from 'node:child_process';
import { existsSync } from 'node:fs';
import path from 'node:path';
import { createInterface } from 'node:readline';
import { expect } from '@playwright/test';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { test } from './vraiBanc.ts';

const PROGRAMME = path.resolve('target/debug/regie');

/** La ligne relue par un vrai terminal, comme quand on la colle : ce qui suit « -- » est le programme et ses arguments. */
function brancher(commande: string) {
	const mots = execFileSync('/bin/sh', ['-c', `printf '%s\\n' ${commande.replace(/^claude /, '')}`], { encoding: 'utf8' }).trimEnd().split('\n');
	const [programme, ...arguments_] = mots.slice(mots.indexOf('--') + 1);
	const processus = spawn(programme!, arguments_, { stdio: ['pipe', 'pipe', 'inherit'] });
	const lignes = createInterface(processus.stdout)[Symbol.asyncIterator]();
	const dire = async (method: string, params: object) => {
		processus.stdin.write(`${JSON.stringify({ jsonrpc: '2.0', id: 1, method, params })}\n`);
		return JSON.parse((await lignes.next()).value as string).result;
	};
	const outil = async (name: string, args: object) => {
		const rendu = await dire('tools/call', { name, arguments: args });
		return { refuse: rendu.isError as boolean, texte: rendu.content[0].text as string };
	};
	return { dire, outil, fermer: () => processus.stdin.end() };
}

test('une IA se branche, répond à un retour, se voit, s’annule, et ne passe plus la porte refermée', async ({ page, reel }) => {
	test.skip(process.platform === 'win32', 'la ligne se relit ici par /bin/sh');
	expect(existsSync(PROGRAMME), 'lance « cargo build -p regie-appli »').toBe(true);
	const erreurs = suivreErreurs(page);
	reel.options = ['--programme-ia', PROGRAMME];
	reel.film('Films/Pain/montage.mp4');
	await reel.preparer('Films', 'dossier');
	const video = await reel.id('Pain');
	await reel.agir<'ajouter_retour'>({ type: 'ajouter_retour', video, instant_s: 0.5, texte: 'Couper le début', point: null });
	const retourId = (await reel.fiche('Pain')).retours[0]!.id;

	await page.goto(`${reel.adresse}/#/reglages`);
	const section = page.getByRole('region', { name: 'Connecter une IA' });
	const interrupteur = section.getByRole('switch', { name: 'Laisser une IA se connecter' });
	await interrupteur.click();
	await expect(section.locator('pre').first()).toContainText('--ia');
	const ia = brancher((await section.locator('pre').first().textContent())!);
	try {
		await ia.dire('initialize', { protocolVersion: '2025-06-18', capabilities: {}, clientInfo: { name: 'essai', version: '1' } });
		const ecrit = await ia.outil('repondre_retour', { video, retour: retourId, reponse: "Le début est coupé.", fait: true });
		expect(ecrit.refuse, ecrit.texte).toBe(false);
		const avis = page.locator('.avis');
		await expect(avis).toContainText(/Une IA\s: /);
		await expect(section).toContainText('Dernière demande');
		await capture(page, 'reel-porte-ia-avis');
		await sansFauteGrave(page);

		// Par l'adresse, sans recharger : l'avis et son « Annuler » restent.
		await page.evaluate((id) => { location.hash = `#/video/${id}?onglet=retours`; }, video);
		const reponse = page.locator('.volet-retours .reponse');
		await expect(reponse).toContainText('Le début est coupé.');
		await expect(reponse.locator('.par-ia')).toHaveText('Écrit par une IA');
		await capture(page, 'reel-porte-ia-marque');
		await avis.getByRole('button', { name: 'Annuler' }).click();
		await expect(reponse).toHaveCount(0);
		expect((await reel.fiche('Pain')).retours[0]).toMatchObject({ reponse: null, etat: 'ouvert' });

		await page.evaluate(() => { location.hash = '#/reglages'; });
		await interrupteur.click();
		await expect(section.locator('pre')).toHaveCount(0);
		const refuse = await ia.outil('lire_idees', {});
		expect(refuse.refuse, refuse.texte).toBe(true);
	} finally {
		ia.fermer();
	}
	expect(erreurs).toEqual([]);
});

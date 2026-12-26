// Laisser tel quel, reprendre, annuler, rouvrir : l'écran dit la réponse que le moteur garde sur le disque.
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { expect } from '@playwright/test';
import type { Fiche } from '../ecrans/plateforme/contrat/Fiche.ts';
import { pointDe } from './controleDonnees.ts';
import { annuler, avis } from './gestesBibliotheque.ts';
import { creerCompte, dossier, exporter, ilManque, regarder, regler, repond, rouvrir, PRETE } from './gestesControle.ts';
import { capture, suivreErreurs } from './regard.ts';
import { bouton } from './videoDonnees.ts';
import { test } from './vraiBanc.ts';

const TROP_BAS: [string, string] = ['Volume du son', 'LUFS, attendu −14 à 1 près'];
const RAISON = 'La voix chuchote exprès.\nC’est le sujet.';

test.setTimeout(90_000);

test('chaque réponse est celle que le moteur garde sur le disque, et une autre version la redemande', async ({ page, reel }) => {
	const erreurs = suivreErreurs(page);
	dossier(reel, 'Pain', 'basse.mp4');
	await reel.preparer('Films', 'dossier');
	await creerCompte(page, reel);
	const pain = await regler(page, reel);
	const { atelier } = await reel.agir<'demarrage'>({ type: 'demarrage' });
	/** Le volume, tel que le fichier de la vidéo le garde. */
	const surLeDisque = () => (JSON.parse(readFileSync(path.join(atelier!.lieu, 'Données de Régie/fiches', `${pain}.json`), 'utf8')) as Fiche)
		.controle.decisions.filter(({ sujet }) => sujet.type === 'volume').map(({ verdict, raison }) => ({ verdict, raison }));
	const laisser = async (raison: string) => {
		await bouton(page, 'Laisser tel quel : Volume du son').click();
		const feuille = page.getByRole('dialog', { name: 'Laisser tel quel : Volume du son' });
		await feuille.getByRole('textbox').fill(raison);
		await feuille.getByRole('button', { name: 'Laisser tel quel' }).click();
		await expect(feuille).toHaveCount(0);
	};
	await ilManque(page, TROP_BAS);
	expect(surLeDisque()).toEqual([]);

	await laisser(RAISON);
	await repond(page, PRETE);
	await expect(pointDe(page, 'Volume du son')).toContainText('La voix chuchote exprès.');
	expect(surLeDisque()).toEqual([{ verdict: 'ecarte', raison: RAISON }]);
	await capture(page, 'reel-decisions');
	await annuler(page);
	await ilManque(page, TROP_BAS);
	expect(surLeDisque()).toEqual([]);

	await laisser('');
	await repond(page, PRETE);
	await rouvrir(page, reel, pain);
	await repond(page, PRETE);
	await expect(pointDe(page, 'Volume du son')).toHaveAttribute('data-etat', 'ecarte');
	expect(surLeDisque()).toEqual([{ verdict: 'ecarte', raison: null }]);

	await bouton(page, 'Reprendre : Volume du son').click();
	await ilManque(page, TROP_BAS);
	expect(surLeDisque()).toEqual([]);
	await expect(avis(page)).toContainText('Point repris');
	await annuler(page);
	await repond(page, PRETE);
	expect(surLeDisque()).toEqual([{ verdict: 'ecarte', raison: null }]);

	await exporter(page, reel, 'Films/Pain/montage.mp4', 'petite.mp4');
	await regarder(page);
	await ilManque(page, ["Taille de l'image", 'attendu 1080 × 1920']);
	expect(erreurs).toEqual([]);
});

// Le texte caché par les boutons, sur les vraies commandes : la planche montre la vidéo d'aujourd'hui, et la réponse ne vaut que pour elle.
import { writeFileSync } from 'node:fs';
import { expect, type Page } from '@playwright/test';
import { PLANCHE_IMAGES } from '../ecrans/plateforme/contrat/bornes.ts';
import { avis } from './gestesBibliotheque.ts';
import { creerCompte, dossier, exporter, ilManque, regarder, regler, repond, rouvrir, PRETE } from './gestesControle.ts';
import { ressemblance } from './medias.ts';
import { REFUS } from './motsDuMoteur.ts';
import { capture, sansFauteGrave } from './regard.ts';
import { bouton } from './videoDonnees.ts';
import { test, type VraiBanc } from './vraiBanc.ts';

const FILM = 'Films/Pain/montage.mp4';
const CACHE: [string, string] = ['Texte caché par les boutons', "c'est à toi de regarder"];
const vignettes = (page: Page) => page.getByRole('dialog').locator('.vignette img');

/** Chaque vignette est l'image de la vidéo du disque, au milieu de son douzième, et d'aucun autre. */
async function estLaVideo(page: Page, reel: VraiBanc, dureeS: number): Promise<void> {
	for (const rang of [0, 5, 11]) {
		const image = await page.request.get(await vignettes(page).nth(rang).evaluate((vue) => (vue as HTMLImageElement).currentSrc));
		expect(image.ok(), `${image.status()} ${image.url()}`).toBe(true);
		writeFileSync(reel.chemin('vignette.jpg'), await image.body());
		const parts = Array.from({ length: PLANCHE_IMAGES }, (_, i) => ressemblance(reel.chemin('vignette.jpg'), reel.chemin(FILM), (i + 0.5) * dureeS / PLANCHE_IMAGES));
		expect(parts[rang]).toBeGreaterThan(0.93);
		expect(parts.indexOf(Math.max(...parts))).toBe(rang);
	}
}

test.setTimeout(90_000);

test('la planche montre de vraies images ; « Rien n’est caché » tient, et se redemande quand la vidéo change', async ({ page, reel }) => {
	dossier(reel);
	await reel.preparer('Films', 'dossier');
	await creerCompte(page, reel);
	const pain = await regler(page, reel);
	await repond(page, PRETE);
	await rouvrir(page, reel, pain);
	await repond(page, PRETE);

	await exporter(page, reel, FILM, 'figee.mp4');
	await ilManque(page, CACHE);
	await exporter(page, reel, FILM, 'petite.mp4');
	await ilManque(page, ["Taille de l'image", 'attendu 1080 × 1920'], CACHE);
	await bouton(page, 'Regarder').click();
	await expect(vignettes(page)).toHaveCount(PLANCHE_IMAGES);
	await estLaVideo(page, reel, 4);
	await capture(page, 'reel-zones');
	await sansFauteGrave(page);
	await bouton(page, 'Quelque chose est caché').click();
	await ilManque(page, ["Taille de l'image", 'attendu 1080 × 1920'], ['Texte caché par les boutons', 'à corriger']);
	await exporter(page, reel, FILM, 'saine.mp4');
	await ilManque(page, CACHE);
	await regarder(page);
	await repond(page, PRETE);
});

test('la vidéo remplacée pendant qu’on regarde la planche : la réponse est refusée, et la nouvelle se montre', async ({ page, reel }) => {
	dossier(reel);
	await reel.preparer('Films', 'dossier');
	await creerCompte(page, reel);
	await regler(page, reel);
	await exporter(page, reel, FILM, 'figee.mp4');
	await ilManque(page, CACHE);
	await bouton(page, 'Regarder').click();
	await expect(vignettes(page)).toHaveCount(PLANCHE_IMAGES);
	const avant = await vignettes(page).first().getAttribute('src');
	reel.film(FILM, 'breve.mp4');
	await bouton(page, "Rien n'est caché").click();
	await expect(avis(page)).toContainText(REFUS.changeAilleurs.message);
	await expect(page.getByRole('dialog')).toBeVisible();
	await expect(vignettes(page)).toHaveCount(PLANCHE_IMAGES);
	await expect(vignettes(page).first()).not.toHaveAttribute('src', avant!);
	await estLaVideo(page, reel, 2);
	await expect(page.locator('.vers-controle')).not.toHaveText(PRETE);
	await bouton(page, "Rien n'est caché").click();
	await ilManque(page, ['Durée', 'Instagram : dure 2,0 s, attendu 3 s au moins']);
});

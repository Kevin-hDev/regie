// Le contrôle avant publication sur les vraies commandes : une vidéo saine devient « Prête », et chaque défaut est attrapé, lui seul.
import { expect, type Page } from '@playwright/test';
import { ajouter, choisir, noter, noterLicence } from './gestesBibliotheque.ts';
import { controler, creerCompte, dossier, exporter, ilManque, mettreEnCours, ouvrir, regarder, regler, repond, revenir, PRETE } from './gestesControle.ts';
import { credit } from './motsDuMoteur.ts';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { bouton, jouer } from './videoDonnees.ts';
import { test } from './vraiBanc.ts';

const FILM = 'Films/Pain/montage.mp4';
const LEGENDE = 'Films/Pain/legende.txt';
const CACHE: [string, string] = ['Texte caché par les boutons', "c'est à toi de regarder"];
// Une dizaine de mesures à la suite, et d'autres essais en même temps.
test.setTimeout(90_000);

async function auControle(page: Page): Promise<void> {
	await page.getByRole('button', { name: /^Autres volets/ }).click();
	await page.getByRole('menuitemradio', { name: 'Contrôle' }).click();
}

test('du premier lancement à « Prête » : chaque chose qui manque se règle, l’une après l’autre', async ({ page, reel }) => {
	const erreurs = suivreErreurs(page);
	reel.film(FILM, 'saine.mp4');
	await reel.lancer('Films');
	await page.goto(reel.adresse);
	await bouton(page, 'Choisir mon dossier de vidéos').click();
	await bouton(page, 'Continuer').click();
	await bouton(page, 'Commencer').click();
	await expect(page.locator('.ligne-video')).toHaveCount(1);
	await creerCompte(page, reel);
	await controler(page, reel, await reel.id('Pain'));
	await expect(page.getByText('Le contrôle se fait sur une vidéo en cours.')).toBeVisible();
	await mettreEnCours(page);
	await expect(page.locator('.reseaux-vises .etat')).toHaveText(['4 choses', '4 choses'], { timeout: 30_000 });
	await capture(page, 'reel-controle-manque');
	await sansFauteGrave(page);

	await regarder(page);
	await bouton(page, 'Ouvrir la couverture').click();
	await jouer(page);
	await page.getByRole('button', { name: /^L.image à 0:0/ }).click();
	await bouton(page, 'Fabriquer la couverture').click();
	await expect(page.locator('.avis')).toContainText('Couverture fabriquée', { timeout: 15_000 });
	await auControle(page);
	await bouton(page, 'Ouvrir la musique').click();
	await bouton(page, 'Pas de musique').click();
	await auControle(page);
	await ilManque(page, ['Légende', 'TikTok : aucune légende écrite']);
	await bouton(page, 'Ouvrir la légende').click();
	await bouton(page, 'Écrire la légende').click();
	await page.getByRole('textbox', { name: 'Contenu de legende.txt' }).fill('Un pain sans pétrir.');
	await expect(page.locator('.vers-controle')).toHaveText(PRETE);
	await page.locator('.vers-controle').click();
	await repond(page, PRETE);
	await expect(page.locator('.reseaux-vises .etat')).toHaveText(['prête', 'prête']);
	await capture(page, 'reel-controle-prete');
	await sansFauteGrave(page);
	expect(erreurs).toEqual([]);
});

test('un défaut de la vidéo à la fois : attrapé, lui seul ; la bonne version revenue, « Prête » aussi', async ({ page, reel }) => {
	dossier(reel);
	await reel.preparer('Films', 'dossier');
	await creerCompte(page, reel);
	await regler(page, reel);
	await repond(page, PRETE);
	const defauts: [string, string, string][] = [
		['basse.mp4', 'Volume du son', 'LUFS, attendu −14 à 1 près'],
		['petite.mp4', "Taille de l'image", 'TikTok : image de 720 × 1280, attendu 1080 × 1920'],
		['breve.mp4', 'Durée', 'Instagram : dure 2,0 s, attendu 3 s au moins'],
	];
	for (const [recette, nom, phrase] of defauts) {
		await exporter(page, reel, FILM, recette);
		// Une autre version : les boutons des réseaux se regardent à nouveau.
		await ilManque(page, [nom, phrase], CACHE);
		await regarder(page);
		await ilManque(page, [nom, phrase]);
		await exporter(page, reel, FILM, 'saine.mp4');
		await ilManque(page, CACHE);
		await regarder(page);
		await repond(page, PRETE);
	}
});

test('une légende trop longue, puis un crédit absent : chacun attrapé, lui seul, et réglé', async ({ page, reel }) => {
	dossier(reel);
	reel.film('Sons/Vent du soir.m4a', 'morceau.m4a');
	await reel.preparer('Films', 'dossier', 'Sons');
	await creerCompte(page, reel);
	const pain = await regler(page, reel);
	await repond(page, PRETE);

	reel.texte(LEGENDE, 'a'.repeat(2201));
	await revenir(page);
	await ilManque(page, ['Légende', 'TikTok : légende de 2 201 caractères, attendu 2 200 caractères au plus']);
	reel.texte(LEGENDE, 'a'.repeat(2200));
	await revenir(page);
	await repond(page, PRETE);
	reel.texte(LEGENDE, 'Le pain de ce soir.');

	await ajouter(page, reel, '1 musique ajoutée.');
	await choisir(page, 'Vent du soir');
	await noter(page, 'Auteur', 'Alba Fictive');
	await noter(page, 'Source', 'https://exemple.test/vent');
	await noterLicence(page, 'Creative Commons BY');
	await ouvrir(page, reel, pain, 'musique');
	await bouton(page, 'Déjà dans la vidéo').click();
	await bouton(page, '« Vent du soir » est dans la vidéo').click();
	await expect.poll(async () => (await reel.fiche('Pain')).musique).toMatchObject({ choix: 'deja_dedans', deja: [expect.any(String)] });
	await auControle(page);
	const attendu = credit('Vent du soir', 'Alba Fictive', 'https://exemple.test/vent');
	await ilManque(page, ['Crédits', `TikTok : il manque dans la légende « ${attendu} »`]);
	await bouton(page, 'Ouvrir la légende').click();
	await bouton(page, 'Ajouter les crédits').click();
	await auControle(page);
	await repond(page, PRETE);
});

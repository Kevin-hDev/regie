// Rien n'est annoncé bon sans avoir été vérifié : la mesure en route, arrêtée, impossible, ou faite sur une autre version.
import { expect } from '@playwright/test';
import { creerCompte, dossier, exporter, ilManque, noterReponses, regler, repond, revenir, rouvrir, PRETE } from './gestesControle.ts';
import { suivreErreurs } from './regard.ts';
import { bouton } from './videoDonnees.ts';
import { test } from './vraiBanc.ts';

const FILM = 'Films/Pain/montage.mp4';
const EN_COURS = 'Vérification en cours…';
const CACHE: [string, string] = ['Texte caché par les boutons', "c'est à toi de regarder"];
const PAS_MESURE: [string, string] = ['Volume du son', 'Pas encore vérifié'];

test.setTimeout(90_000);

test('pendant la mesure, puis arrêtée, puis Régie rouverte : jamais « Prête »', async ({ page, reel }) => {
	const erreurs = suivreErreurs(page);
	dossier(reel, 'Pain', 'longue.mp4');
	await reel.preparer('Films', 'dossier');
	await creerCompte(page, reel);
	const pain = await regler(page, reel);
	const dites = await noterReponses(page);
	await repond(page, EN_COURS);
	await expect(page.locator('.reseaux-vises .etat')).toHaveText(['en cours…', 'en cours…']);
	await bouton(page, 'Arrêter').click();
	await ilManque(page, PAS_MESURE);
	await bouton(page, 'Vérifier').click();
	await repond(page, EN_COURS);
	await bouton(page, 'Arrêter').click();
	await ilManque(page, PAS_MESURE);
	expect((await dites()).filter((dite) => /prête/i.test(dite))).toEqual([]);
	// Rouverte, Régie reprend d'elle-même ce qui n'a pas été mesuré.
	await rouvrir(page, reel, pain);
	await repond(page, EN_COURS);
	expect(erreurs).toEqual([]);
});

test('un fichier que FFmpeg ne lit pas le dit ; la vidéo déjà regardée remise à sa place, « Prête » revient', async ({ page, reel }) => {
	dossier(reel);
	await reel.preparer('Films', 'dossier');
	await creerCompte(page, reel);
	await regler(page, reel);
	await repond(page, PRETE);
	reel.texte(FILM, "Ceci n'est pas une vidéo.");
	await revenir(page);
	await expect(page.locator('.reponse-controle')).toContainText('Ce fichier ne se lit pas');
	const dites = await noterReponses(page);
	await bouton(page, 'Vérifier').click();
	await expect(page.locator('.reponse-controle')).toContainText('Ce fichier ne se lit pas');
	await expect(page.locator('.vers-controle')).toHaveText(/^Il manque/);
	expect((await dites()).filter((dite) => /prête/i.test(dite))).toEqual([]);
	await exporter(page, reel, FILM, 'saine.mp4');
	await repond(page, PRETE);
});

test('une autre version, exportée pendant que Régie est ouverte : la réponse d’avant ne revient pas, même un instant', async ({ page, reel }) => {
	dossier(reel);
	await reel.preparer('Films', 'dossier');
	await creerCompte(page, reel);
	await regler(page, reel);
	await repond(page, PRETE);
	reel.film(FILM, 'longue.mp4');
	await revenir(page);
	await repond(page, EN_COURS);
	const dites = await noterReponses(page);
	await exporter(page, reel, FILM, 'basse.mp4');
	await ilManque(page, ['Volume du son', 'LUFS, attendu −14 à 1 près'], CACHE);
	expect((await dites()).filter((dite) => /prête/i.test(dite))).toEqual([]);
});

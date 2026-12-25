// Le contrôle au plus serré : volet à 260 px, fenêtre à 640, tout à régler, des phrases longues et un nom de compte de 60 caractères.
import { expect, test, type Page } from '@playwright/test';
import type { Alerte } from '../ecrans/plateforme/contrat/Alerte.ts';
import type { Reseau } from '../ecrans/plateforme/contrat/Reseau.ts';
import { avec, compte, controlee, lecon, point } from './controleDonnees.ts';
import { capture, sansFauteGrave } from './regard.ts';

const TOUS: Reseau[] = ['tiktok', 'instagram', 'youtube', 'facebook', 'linkedin', 'x', 'autre'];
const DIMANCHE = compte('d', 'Les recettes du dimanche matin racontées à toute la famille !', TOUS, { autre: 'Lesitedenotrevillagequiparledecuisineetdejardinagetoutelannee' });
const TITRE = 'Une très longue chanson dont le titre ne tient jamais sur une seule ligne';
const ALERTES: Alerte[] = [{ type: 'fichier_absent' }, { type: 'licence_a_completer' }, { type: 'expiree', le: '2026-01-02' }, { type: 'expire_bientot', le: '2027-01-02', jours: 8 }, { type: 'sans_preuve' }, { type: 'credit_incomplet' }, { type: 'non_commercial' }, { type: 'modification_interdite' }, { type: 'content_id' }, { type: 'reclamation_ouverte' }];
const VOULUE = { largeur: 1080, hauteur: 1920 };
const LECONS = [lecon('p', "Le texte à l'écran passe beaucoup trop vite pour être lu jusqu'au bout, surtout quand deux phrases s'enchaînent sans laisser respirer.", { exemple: { video: 'v1', instant_s: 7 } }), lecon('q', 'Anticonstitutionnellementanticonstitutionnellementanticonstitutionnellement'), lecon('s', "La voix se perd sous la musique dès que le refrain commence, et plus personne ne comprend la recette.", { verification: { type: 'volume' } }), lecon('f', "L'image reste figée pendant que la voix continue.", { verification: { type: 'fige', des_s: 1.5 } })];
const TOUT = avec(
	point('format', 'a_regler', [{ type: 'autre_taille', reseau: 'autre', largeur: 720, hauteur: 1280, voulue: VOULUE }, { type: 'codec_image', reseau: 'autre', codec: 'prores' }, { type: 'codec_son', reseau: 'instagram', codec: 'flac' }]),
	point('duree', 'a_regler', [{ type: 'trop_courte', reseau: 'autre', duree_s: 2.4, min_s: 3 }, { type: 'trop_longue', reseau: 'x', duree_s: 240, max_s: 140 }]),
	point('volume', 'a_regler', [{ type: 'niveau', lufs: -18.2, voulu: -14, ecart: 1 }, { type: 'crete', crete_db: 0.4, max_db: -1 }], { lecons: ['s'] }),
	point('figes', 'a_regler', [{ type: 'fige', debut_s: 3, fin_s: 5.1 }, { type: 'fige', debut_s: 8, fin_s: 9.6 }], { lecons: ['f'] }),
	point('couverture', 'a_regler', [{ type: 'forme_couverture', largeur: 1920, hauteur: 1080, voulue: VOULUE }]),
	point('legende', 'a_regler', [{ type: 'legende_longue', reseau: 'autre', longueur: 2300, max: 2200 }, { type: 'sans_legende', reseau: 'x' }]),
	point('musique', 'a_regler', [{ type: 'musique_a_poser' }, { type: 'morceaux_inconnus' }, { type: 'morceau_retire', element: 'e' }, ...ALERTES.map((alerte) => ({ type: 'morceau' as const, element: 'e', titre: TITRE, alerte }))]),
	point('credits', 'a_regler', [{ type: 'sans_credit', reseau: 'autre', credit: `« ${TITRE} », par une autrice au nom interminable, https://exemple.test/une/adresse/sans/aucun/espace/du/tout/du/tout` }]),
	point('zones', 'pas_verifie', [{ type: 'a_regarder' }]),
	point('retours', 'ecarte', [{ type: 'retours_ouverts', nombre: 3 }], { decision: { sujet: { type: 'retours' }, verdict: 'ecarte', pour: 'x', raison: "Je les garde pour la prochaine vidéo de la série, celle-ci sort demain matin et rien n'est grave.", le: '2026-03-04T10:20:00Z' } }),
	...LECONS.slice(0, 2).map(({ id }) => point({ type: 'lecon', lecon: id }, 'pas_verifie', [{ type: 'a_regarder' }])),
);

/** Ce qui dépasse du volet, ou dont le texte ne tient pas dans sa boîte. */
const depasse = (page: Page) => page.locator('.volet-controle').evaluate((volet) => {
	const droite = volet.getBoundingClientRect().right + 1;
	return [...volet.querySelectorAll<HTMLElement>('*')].filter((un) => un.getClientRects().length > 0 && !un.closest('svg') && (un.getBoundingClientRect().right > droite || (un.scrollWidth > un.clientWidth + 1 && getComputedStyle(un).display !== 'inline')))
		.map((un) => `${un.tagName}.${un.className} : ${un.textContent?.slice(0, 40)}`);
});

for (const [largeur, volet] of [[1280, false], [1280, true], [640, false], [640, true]] as const) {
	const nom = `${largeur}${volet ? '-volet-260' : ''}`;
	test(`tout à régler, ${nom} : rien de coupé, en haut comme en bas`, async ({ page }) => {
		await page.setViewportSize({ width: largeur, height: 800 });
		await controlee(page, { points: TOUT, comptes: [DIMANCHE], lecons: LECONS });
		if (volet) {
			await page.getByRole('separator', { name: 'Largeur du volet de droite' }).focus();
			await page.keyboard.press('Home');
		}
		await expect(page.locator('.reponse-controle')).toContainText('Il manque 11 choses');
		expect(await depasse(page)).toEqual([]);
		await capture(page, `controle-${nom}-haut`);
		await sansFauteGrave(page);
		await page.locator('.points > li').nth(5).evaluate((ligne) => ligne.scrollIntoView());
		await capture(page, `controle-${nom}-milieu`);
		await page.locator('.points > li').last().evaluate((ligne) => ligne.scrollIntoView());
		await capture(page, `controle-${nom}-bas`);
	});
}

for (const [nom, comptes, analyse, reponse] of [
	['sans-compte', [], 'a_faire', 'Il manque 7 choses'],
	['sans-fichier', [DIMANCHE], 'sans_objet', 'Il manque 5 choses'],
	['ratee', [DIMANCHE], 'ratee', 'Vérifier'],
	['en-cours', [DIMANCHE], 'en_cours', 'Vérification en cours…'],
] as const) {
	test(`volet à 260 px, ${nom} : aucun bouton ni phrase coupés`, async ({ page }) => {
		await page.setViewportSize({ width: 640, height: 800 });
		const points = analyse === 'sans_objet' ? TOUT.map((un) => (un.sujet.type === 'fichier' ? point('fichier', 'a_regler', [{ type: 'fichier_absent', etat: 'source_absente' }]) : un)) : TOUT;
		await controlee(page, { points, comptes: [...comptes], controle: { analyse }, lecons: LECONS });
		await page.getByRole('separator', { name: 'Largeur du volet de droite' }).focus();
		await page.keyboard.press('Home');
		await expect(page.locator('.reponse-controle')).toContainText(reponse);
		expect(await depasse(page)).toEqual([]);
		await capture(page, `controle-260-${nom}`);
	});
}

test('volet à 260 px, zones posées sur la vidéo : le bouton pour les enlever se lit en entier', async ({ page }) => {
	await page.setViewportSize({ width: 640, height: 800 });
	await controlee(page, { points: TOUT, comptes: [compte('i', 'Cuisine', ['instagram'])], reponses: { planche: [] } });
	await page.getByRole('separator', { name: 'Largeur du volet de droite' }).focus();
	await page.keyboard.press('Home');
	await page.getByRole('button', { name: 'Regarder' }).click();
	await page.getByRole('dialog').getByRole('button', { name: 'Voir sur la vidéo' }).click();
	await expect(page.getByRole('button', { name: 'Enlever les zones' })).toBeVisible();
	expect(await depasse(page)).toEqual([]);
	await capture(page, 'zones-260-posees');
});

test('à 640 px, la feuille des zones et celle de l’erreur tiennent', async ({ page }) => {
	await page.setViewportSize({ width: 640, height: 800 });
	await controlee(page, { points: TOUT, comptes: [DIMANCHE], lecons: LECONS, reponses: { planche: [] } });
	await page.getByRole('button', { name: 'Regarder' }).click();
	const feuille = page.getByRole('dialog');
	await expect(feuille).toBeVisible();
	expect(await feuille.evaluate((une) => une.scrollWidth - une.clientWidth)).toBeLessThanOrEqual(0);
	await capture(page, 'zones-640');
});

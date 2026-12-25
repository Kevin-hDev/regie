// Le volet Contrôle et la ligne sous le titre, avec un banc joué.
import { expect, test } from '@playwright/test';
import { NOM_CARACTERES } from '../ecrans/plateforme/contrat/bornes.ts';
import type { Controle } from '../ecrans/plateforme/contrat/Controle.ts';
import type { Travail } from '../ecrans/plateforme/contrat/Travail.ts';
import { CUISINE, avec, compte, controlee, lecon, point, pointDe } from './controleDonnees.ts';
import { REFUS } from './motsDuMoteur.ts';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { bouton } from './videoDonnees.ts';

const SON_BAS = point('volume', 'a_regler', [{ type: 'niveau', lufs: -18.2, voulu: -14, ecart: 1 }]);
const mesure = (etat: Travail['etat']): Travail => ({ id: 't', genre: 'analyser', video: 'v1', etat });

test('tout est vérifié : « Prête » sous le titre et en haut du volet, qui s’ouvre d’un clic', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	await controlee(page, { onglet: '' });
	const ligne = page.locator('.vers-controle');
	await expect(ligne).toHaveText('Prête');
	await ligne.focus();
	await page.keyboard.press('Enter');
	await expect(page).toHaveURL(/onglet=controle/);
	await expect(page.getByRole('status').filter({ hasText: 'Prête' })).toBeVisible();
	await expect(page.locator('.reseaux-vises .etat')).toHaveText(['prête', 'prête']);
	await expect(page.locator('.onglets [role="tab"], .onglets [role="radio"]')).toHaveCount(4);
	await capture(page, 'controle-prete');
	await sansFauteGrave(page);
	expect(erreurs).toEqual([]);
});

const A_REGARDER = point('zones', 'pas_verifie', [{ type: 'a_regarder' }]);
const SANS_FICHIER = point('fichier', 'a_regler', [{ type: 'fichier_absent', etat: 'introuvable' }]);
const JAMAIS: [string, Parameters<typeof controlee>[1], string][] = [
	['analyse en cours', { controle: { analyse: 'en_cours' } }, 'Vérification en cours…'],
	['analyse à faire', { controle: { analyse: 'a_faire' } }, 'Il manque 1 chose'],
	['analyse ratée', { controle: { analyse: 'ratee' } }, 'Il manque 1 chose'],
	['il reste deux points', { points: avec(SON_BAS, A_REGARDER) }, 'Il manque 2 choses'],
	['un point pas vérifié', { points: avec(A_REGARDER) }, 'Il manque 1 chose'],
	['le fichier n’est plus là', { points: avec(SANS_FICHIER) }, 'Il manque 1 chose'],
	['aucun compte', { comptes: [] }, 'Il manque 1 chose'],
	['aucun réseau', { regler: (etat) => { etat.fiche.controle.sans = ['tiktok', 'instagram']; } }, 'Il manque 1 chose'],
];
for (const [cas, options, attendu] of JAMAIS) {
	test(`jamais « Prête » : ${cas}`, async ({ page }) => {
		await controlee(page, options);
		await expect(page.locator('.reponse-controle [role="status"]')).toHaveText(attendu);
		await expect(page.locator('.vers-controle')).toHaveText(attendu);
		await expect(page.locator('main')).not.toContainText('Prête');
		await expect(page.locator('.reseaux-vises')).not.toContainText('prête');
	});
}

test('ce que l’étape demande passe devant la réponse du contrôle, et rien ne s’y met sans vidéo en cours', async ({ page }) => {
	const { etat, dire } = await controlee(page, { manque: true, onglet: 'fichiers' });
	const entete = page.locator('main header, .titre-ligne').first().locator('..');
	await expect(entete).toContainText('Il manque : la couverture');
	await expect(page.locator('.vers-controle')).toHaveCount(0);
	etat.vue.manque = [];
	await dire();
	await expect(page.locator('.vers-controle')).toHaveText('Prête');
	etat.controle = null;
	etat.fiche.etape = { type: 'publiee' };
	await dire();
	await expect(page.locator('.vers-controle')).toHaveCount(0);
	await page.goto('/#/video/v1?onglet=controle');
	await expect(page.getByRole('tabpanel')).toContainText('Le contrôle se fait sur une vidéo en cours.');
});

test('un point dit ce qui est trouvé et attendu, mène à son volet, et ceux qui restent passent devant', async ({ page }) => {
	const demandes = await controlee(page, { points: avec(SON_BAS, point('legende', 'a_regler', [{ type: 'sans_legende', reseau: 'tiktok' }]), A_REGARDER) });
	await expect(page.locator('.points > li').first()).toContainText('Volume du son');
	await expect(pointDe(page, 'Volume du son')).toContainText('Son à −18,2 LUFS, attendu −14 à 1 près');
	await expect(pointDe(page, 'Texte caché')).toContainText('Pas encore vérifié');
	const bon = (await pointDe(page, 'Durée').boundingBox())!;
	expect(bon.height).toBeLessThan(40);
	await pointDe(page, 'Volume du son').getByRole('button', { name: /^LUFS/ }).focus();
	await expect(page.getByRole('tooltip')).toContainText('pas une règle des réseaux');
	await capture(page, 'controle-manque');
	await sansFauteGrave(page);
	await bouton(page, 'Refaire la mesure').click();
	await expect.poll(() => demandes.envois('analyser')).toEqual([{ type: 'analyser', video: 'v1' }]);
	await bouton(page, 'Ouvrir la légende').click();
	await expect(page.getByRole('tabpanel', { name: 'Légende' })).toBeVisible();
});

test('laisser un point tel quel avec sa raison, puis le reprendre : le clavier reste sur la ligne', async ({ page }) => {
	const demandes = await controlee(page, { points: avec(SON_BAS) });
	await expect(page.locator('.vers-controle')).toHaveText('Il manque 1 chose');
	await bouton(page, 'Laisser tel quel : Volume du son').focus();
	await page.keyboard.press('Enter');
	const feuille = page.getByRole('dialog', { name: 'Laisser tel quel : Volume du son' });
	await expect(feuille.getByRole('textbox')).toBeFocused();
	await page.keyboard.type('Voix chuchotée exprès');
	await feuille.getByRole('button', { name: 'Laisser tel quel' }).press('Enter');
	await expect(feuille).toHaveCount(0);
	expect(demandes.envois('juger')).toEqual([{ type: 'juger', video: 'v1', sujet: { type: 'volume' }, verdict: 'ecarte', pour: 'x', raison: 'Voix chuchotée exprès' }]);
	await expect(pointDe(page, 'Volume du son')).toContainText('Laissé tel quel : Voix chuchotée exprès');
	await expect(page.locator('.vers-controle')).toHaveText('Prête');
	const reprendre = bouton(page, 'Reprendre : Volume du son');
	await expect(reprendre).toBeFocused();
	await page.keyboard.press('Enter');
	await expect.poll(() => demandes.envois('juger').at(-1)).toMatchObject({ verdict: null });
	await expect(page.locator('.vers-controle')).toHaveText('Il manque 1 chose');
	await expect(reprendre).toHaveCount(0);
	await expect(page.locator('.points > li:focus-within, .points > li:focus')).toHaveCount(1);
});

test('le fichier absent ne se laisse pas tel quel', async ({ page }) => {
	await controlee(page, { points: avec(SANS_FICHIER) });
	await expect(pointDe(page, 'Fichier de la vidéo')).toContainText('Remets-le dans son dossier');
	await expect(pointDe(page, 'Fichier de la vidéo').getByRole('button', { name: /^Laisser/ })).toHaveCount(0);
});

test('laisser tel quel refusé : la feuille garde la raison', async ({ page }) => {
	await controlee(page, { points: avec(SON_BAS), refus: { juger: REFUS.disquePlein } });
	await bouton(page, 'Laisser tel quel : Volume du son').click();
	const feuille = page.getByRole('dialog');
	await expect(feuille.getByRole('textbox')).toHaveAttribute('maxlength', String(NOM_CARACTERES));
	await feuille.getByRole('textbox').fill('Exprès');
	await feuille.getByRole('button', { name: 'Laisser tel quel' }).click();
	await expect(page.locator('.avis')).toContainText(REFUS.disquePlein.message);
	await expect(feuille.getByRole('textbox')).toHaveValue('Exprès');
});

test('une erreur à regarder : « Ce n’est pas le cas » ou « Elle est revenue », et le clavier passe à la suivante', async ({ page }) => {
	const lecons = [lecon('p', 'Le logo est coupé en haut', { exemple: { video: 'v1', instant_s: 7.5 } }), lecon('q', 'Une faute dans le titre')];
	const demandes = await controlee(page, { lecons, points: avec(...lecons.map(({ id }) => point({ type: 'lecon', lecon: id }, 'pas_verifie', [{ type: 'a_regarder' }]))) });
	const [logo, faute] = [pointDe(page, 'Le logo est coupé'), pointDe(page, 'Une faute')];
	await logo.getByRole('button', { name: "Ce n'est pas le cas" }).focus();
	await page.keyboard.press('Enter');
	await expect.poll(() => demandes.envois('juger').at(-1)).toMatchObject({ sujet: { type: 'lecon', lecon: 'p' }, verdict: 'bon', raison: null });
	await expect(logo).toHaveAttribute('data-etat', 'bon');
	await expect(faute.getByRole('button', { name: "Ce n'est pas le cas" })).toBeFocused();
	await page.keyboard.press('Tab');
	await expect(faute.getByRole('button', { name: 'Elle est revenue' })).toBeFocused();
	await page.keyboard.press('Enter');
	await expect(faute).toContainText("Tu l'as vu dans cette vidéo : à corriger.");
	await expect(faute.getByRole('button', { name: 'Elle est revenue' })).toHaveCount(0);
	await expect(page.locator('body')).not.toBeFocused();
	await expect(page.locator('.points > li:focus-within, main:focus')).not.toHaveCount(0);
	await capture(page, 'controle-erreurs');
	await bouton(page, 'Reprendre : Le logo est coupé en haut').click();
	await logo.getByRole('link', { name: "Voir l'exemple" }).click();
	await expect.poll(() => page.evaluate(() => document.querySelector('video')!.currentTime)).toBeCloseTo(7.5, 1);
	await expect(page).not.toHaveURL(/instant/);
});

test('sans compte : une phrase, le chemin des réglages, et les autres points se contrôlent quand même', async ({ page }) => {
	await controlee(page, { comptes: [], points: avec(SON_BAS) });
	await expect(page.getByRole('tabpanel')).toContainText('Aucun compte dans Régie.');
	await expect(pointDe(page, 'Volume du son')).toBeVisible();
	await expect(page.locator('.vers-controle')).toHaveText('Il manque 2 choses');
	await capture(page, 'controle-sans-compte');
	await bouton(page, 'Ajouter un compte').press('Enter');
	await expect(page).toHaveURL(/#\/reglages/);
});

test('pour qui : choisir le compte parmi plusieurs, puis décocher ses réseaux, au clavier', async ({ page }) => {
	const demandes = await controlee(page, { comptes: [CUISINE, compte('d', 'Jardin du matin', ['youtube', 'autre'], { autre: 'Mon blog' })] });
	await expect(page.getByRole('tabpanel')).toContainText('Choisis le compte où elle va sortir.');
	await page.getByRole('button', { name: /^Compte/ }).press('Enter');
	await page.getByRole('menuitemradio', { name: 'Jardin du matin' }).press('Enter');
	await expect.poll(() => demandes.envois('destiner')).toEqual([{ type: 'destiner', videos: ['v1'], compte: 'd', sans: [] }]);
	const blog = page.getByRole('switch', { name: 'Mon blog' });
	// Espace lit la vidéo partout sur cet écran : c'est Entrée qui bascule.
	await blog.press('Enter');
	await expect.poll(() => demandes.envois('destiner').at(-1)).toMatchObject({ compte: 'd', sans: ['autre'] });
	await expect(blog).not.toBeChecked();
	await expect(blog).toBeFocused();
	await page.getByRole('switch', { name: 'YouTube' }).press('Enter');
	await expect.poll(() => demandes.envois('destiner').at(-1)?.sans.toSorted()).toEqual(['autre', 'youtube']);
	await expect(page.getByRole('tabpanel')).toContainText('garde au moins un réseau');
});

test('un réseau décoché après une annulation ne refait pas ce qu’elle a défait', async ({ page }) => {
	const demandes = await controlee(page, { regler: (etat) => { etat.fiche.controle.sans = ['tiktok']; } });
	await expect(page.getByRole('switch', { name: 'TikTok' })).not.toBeChecked();
	// L'annulation est faite dans le moteur, et l'écran ne l'a pas encore relue.
	demandes.etat.fiche.controle.sans = [];
	await page.getByRole('switch', { name: 'Instagram' }).click();
	await expect.poll(() => demandes.envois('destiner')).toMatchObject([{ sans: ['instagram'] }]);
});

test('la mesure : lancée, suivie, arrêtée, ratée avec sa cause, au clavier', async ({ page }) => {
	let arretee = false;
	const joue = await controlee(page, { controle: { analyse: 'a_faire' }, reponses: { analyser: mesure({ type: 'en_attente' }), arreter_travail: () => { arretee = true; return { action: null }; } } });
	const passe = async (analyse: Controle['analyse'], etat: Travail['etat']) => { joue.etat.controle!.analyse = analyse; await joue.annoncer({ type: 'travail', travail: mesure(etat) }); await joue.dire(); };
	await bouton(page, 'Vérifier').focus();
	await page.keyboard.press('Enter');
	await expect.poll(() => joue.envois('analyser').length).toBe(1);
	await passe('en_cours', { type: 'en_cours', part: 0.4 });
	await expect(page.getByRole('tabpanel')).toContainText("Régie mesure l'image et le son : 40 %");
	await expect(bouton(page, 'Arrêter')).toBeFocused();
	await capture(page, 'controle-en-cours');
	await page.keyboard.press('Enter');
	await expect.poll(() => arretee).toBe(true);
	await passe('a_faire', { type: 'arrete' });
	await expect(page.getByRole('tabpanel')).toContainText("n'ont pas encore été vérifiés");
	await expect(bouton(page, 'Vérifier')).toBeVisible();
	await expect(page.locator('.reponse-controle:focus-within, .reponse-controle:focus')).toHaveCount(1);
	await passe('ratee', { type: 'echec', message: REFUS.sonIllisible.message });
	await expect(page.getByRole('tabpanel')).toContainText(`La vérification n'a pas abouti. ${REFUS.sonIllisible.message}`);
	await expect(page.locator('main')).not.toContainText('Prête');
});

test('un point pas encore mesuré ne propose pas de le laisser tel quel', async ({ page }) => {
	const joue = await controlee(page, { controle: { analyse: 'a_faire' } });
	const volume = pointDe(page, 'Volume du son');
	await expect(volume).toContainText('Pas encore vérifié');
	expect(joue.etat.controle!.points.find(({ sujet }) => sujet.type === 'volume')!.pour).toBeNull();
	await expect(volume.getByRole('button', { name: /^Laisser tel quel/ })).toHaveCount(0);
});

test('l’exemple d’une erreur dont la vidéo est partie ne mène nulle part : il le dit', async ({ page }) => {
	const lecons = [lecon('p', 'Le logo est coupé', { exemple: { video: 'partie', instant_s: 7.5 } }), lecon('q', 'Le texte passe trop vite', { exemple: { video: 'v1', instant_s: 2 } })];
	await controlee(page, { lecons, points: avec(...lecons.map(({ id }) => point({ type: 'lecon', lecon: id }, 'pas_verifie', [{ type: 'a_regarder' }]))) });
	await expect(pointDe(page, 'Le logo est coupé')).toContainText("La vidéo de l'exemple n'est plus dans Régie.");
	await expect(pointDe(page, 'Le logo est coupé').getByRole('link')).toHaveCount(0);
	await expect(pointDe(page, 'Le texte passe trop vite').getByRole('link', { name: "Voir l'exemple" })).toBeVisible();
});

test('deux clics coup sur coup sur un réseau gardent le bouton « Annuler » du premier', async ({ page }) => {
	let actions = 0;
	const joue = await controlee(page, { reponses: { destiner: ({ compte: pour, sans }: { compte: string | null; sans: string[] }) => {
		const avant = joue.etat.fiche.controle;
		if (avant.compte === pour && JSON.stringify(avant.sans) === JSON.stringify(sans)) return { action: null };
		joue.etat.fiche.controle = { ...avant, compte: pour, sans: sans as never };
		void joue.dire();
		return { action: `a${++actions}` };
	} } });
	await page.getByRole('switch', { name: 'TikTok' }).dblclick();
	await expect.poll(() => joue.envois('destiner').length).toBe(2);
	await expect(page.getByRole('switch', { name: 'TikTok' })).not.toBeChecked();
	await expect(page.locator('.avis')).toContainText('Destination changée');
	await expect(page.locator('.avis').getByRole('button', { name: 'Annuler' })).toBeVisible();
});

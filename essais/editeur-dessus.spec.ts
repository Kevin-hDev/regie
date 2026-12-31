// Les textes et les images posés sur la vidéo : les poser, les régler, les prendre sur l'image et sur les pistes, à la souris et au clavier.
import type { Dessus } from '../ecrans/plateforme/contrat/Dessus.ts';
import type { MontageVu } from '../ecrans/plateforme/contrat/MontageVu.ts';
import { montagePlein, ouvrirPlein, pose, pxParS, auTrait } from './montagePlein.ts';
import { expect, test, type Page } from './page.ts';
import { auClavier, capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { bouton } from './videoDonnees.ts';

const THEME = process.env.REGIE_THEME === 'light' ? 'clair' : 'sombre';
const STYLE = { police: 'inter', gras: true, taille: 96, couleur: '#ffffff', contour: null, fond: null, alignement: 'centre' as const, largeur: 0.86 };
const texte = (id: string, mot: string, debut_s: number, duree_s: number, y = 0): Dessus =>
	({ id, debut_s, duree_s, x: 0, y, rotation: 0, opacite: 1, arrivee: 'aucune', depart: 'aucune', contenu: { sorte: 'texte', texte: mot, style: STYLE } });
const image = (id: string, debut_s: number, duree_s: number): Dessus =>
	({ id, debut_s, duree_s, x: 0.2, y: -0.25, rotation: 0, opacite: 1, arrivee: 'aucune', depart: 'aucune', contenu: { sorte: 'media', media: 'recolte', depart_s: 0, largeur: 0.4 } });
function avec(...dessus: Dessus[]): MontageVu {
	const vu = montagePlein();
	vu.montage.dessus = dessus;
	return vu;
}
const dessusDe = ({ etat }: { etat: { vu: MontageVu } }) => etat.vu.montage.dessus;
const styleDe = (vivant: Parameters<typeof dessusDe>[0], id = 't') => {
	const contenu = dessusDe(vivant).find((un) => un.id === id)!.contenu;
	return contenu.sorte === 'texte' ? contenu.style : null;
};
const boite = (page: Page, id: string) => page.locator(`[data-boite="${id}"]`);
const saisie = (page: Page) => page.getByRole('textbox', { name: 'Texte', exact: true });
const tirer = async (page: Page, deX: number, deY: number, dx: number, dy: number) => {
	await page.mouse.move(deX, deY);
	await page.mouse.down();
	await page.mouse.move(deX + dx / 2, deY + dy / 2);
	await page.mouse.move(deX + dx, deY + dy);
	await page.mouse.up();
};
const centreDe = async (locator: ReturnType<typeof boite>) => {
	const { x, y, width, height } = (await locator.boundingBox())!;
	return [x + width / 2, y + height / 2] as const;
};

test('un style de départ pose un texte au trait, choisi, prêt à écrire ; ce qu’on tape part une fois', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	const vivant = await ouvrirPlein(page);
	await auTrait(page, 2);
	await bouton(page, 'Textes').click();
	for (const nom of ['Titre', 'Phrase', 'Étiquette', 'Contour', 'Surligné', 'Machine']) await expect(bouton(page, `Poser un texte : ${nom}`)).toBeVisible();
	await sansFauteGrave(page);
	await capture(page, `c1-textes-${THEME}`);
	await bouton(page, 'Poser un texte : Titre').click();
	await expect.poll(() => dessusDe(vivant)).toHaveLength(1);
	expect(dessusDe(vivant)[0]).toMatchObject({ debut_s: 2, duree_s: 3, x: 0, y: 0, contenu: { sorte: 'texte', texte: 'Texte', style: { taille: 96, police: 'inter' } } });
	await expect(saisie(page)).toBeFocused();
	const avant = vivant.gestes.length;
	await page.keyboard.type('Semis de printemps');
	await expect(boite(page, dessusDe(vivant)[0].id)).toBeVisible();
	expect(vivant.gestes).toHaveLength(avant);
	await page.keyboard.press('Tab');
	await expect.poll(() => (dessusDe(vivant)[0].contenu as { texte: string }).texte).toBe('Semis de printemps');
	expect(vivant.gestes).toHaveLength(avant + 1);
	await sansFauteGrave(page);
	await capture(page, `c1-texte-choisi-${THEME}`);
	expect(erreurs).toEqual([]);
});

test('au clavier, un style se pose et Échap rend le texte d’avant', async ({ page }) => {
	const vivant = await ouvrirPlein(page);
	await auClavier(page, 'Textes');
	await auClavier(page, 'Poser un texte : Phrase');
	await expect(saisie(page)).toBeFocused();
	await page.keyboard.type('Rien de tout cela');
	await page.keyboard.press('Escape');
	await expect(saisie(page)).toHaveValue('Texte');
	await page.keyboard.press('Tab');
	expect((dessusDe(vivant)[0].contenu as { texte: string }).texte).toBe('Texte');
});

test('les réglages d’un texte : couleur, code, police, contour, fond, arrivée et place', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	const vivant = await ouvrirPlein(page, avec(texte('t', 'Arroser le soir', 0, 4)));
	await pose(page, 't').click();
	await bouton(page, 'Couleur : Jaune').click();
	await expect.poll(() => styleDe(vivant)?.couleur).toBe('#f2b632');
	const code = page.getByRole('textbox', { name: 'Code de la couleur' }).first();
	await code.fill('#12ab34');
	await code.press('Enter');
	await expect.poll(() => styleDe(vivant)?.couleur).toBe('#12ab34');
	await code.fill('rouge');
	await code.press('Tab');
	await expect(code).toHaveValue('#12ab34');
	await page.getByRole('button', { name: /^Police/ }).click();
	await page.getByRole('menuitemradio', { name: /Oswald/ }).click();
	await expect.poll(() => styleDe(vivant)?.police).toBe('oswald');
	await page.getByRole('switch', { name: 'Contour du texte' }).click();
	await page.getByRole('switch', { name: 'Fond', exact: true }).click();
	await expect.poll(() => styleDe(vivant)).toMatchObject({ contour: { couleur: '#000000', epaisseur: 0.12 }, fond: { couleur: '#000000', opacite: 0.6 } });
	await page.getByRole('button', { name: /^Arrivée/ }).click();
	await page.getByRole('menuitemradio', { name: 'Fondu' }).click();
	await expect.poll(() => dessusDe(vivant)[0].arrivee).toBe('fondu');
	const largeur = page.getByRole('slider', { name: 'Gauche-droite' });
	await largeur.focus();
	await page.keyboard.press('ArrowRight');
	await expect.poll(() => dessusDe(vivant)[0].x).toBeCloseTo(0.01);
	await sansFauteGrave(page);
	await capture(page, `c1-reglages-texte-${THEME}`);
	expect(erreurs).toEqual([]);
});

test('un code de couleur tapé reste au texte pour qui il a été tapé, quand on en choisit un autre', async ({ page }) => {
	const vivant = await ouvrirPlein(page, avec(texte('ta', 'Menthe', 0, 4, -0.2), texte('tb', 'Persil', 0, 4, 0.2)));
	await boite(page, 'ta').click();
	await page.getByRole('textbox', { name: 'Code de la couleur' }).first().fill('#ff0000');
	await boite(page, 'tb').click();
	await expect.poll(() => styleDe(vivant, 'ta')?.couleur).toBe('#ff0000');
	expect(styleDe(vivant, 'tb')?.couleur).toBe('#ffffff');
	await expect(page.getByRole('textbox', { name: 'Code de la couleur' }).first()).toHaveValue('#ffffff');
});

test('sur l’image : cliquer choisit, tirer déplace, un coin agrandit, la poignée tourne, un double clic écrit', async ({ page }) => {
	const vivant = await ouvrirPlein(page, avec(texte('t', 'Radis', 0, 4)));
	await boite(page, 't').click();
	await expect(boite(page, 't')).toHaveAttribute('data-choisi', 'true');
	await tirer(page, ...(await centreDe(boite(page, 't'))), 30, 40);
	await expect.poll(() => dessusDe(vivant)[0].y).toBeGreaterThan(0.02);
	expect(dessusDe(vivant)[0].x).toBeGreaterThan(0.02);
	const coin = boite(page, 't').locator('.coin').nth(2);
	await tirer(page, ...(await centreDe(coin)), 30, 20);
	await expect.poll(() => styleDe(vivant)!.taille).toBeGreaterThan(96);
	await tirer(page, ...(await centreDe(boite(page, 't').locator('.tour'))), 40, 10);
	await expect.poll(() => dessusDe(vivant)[0].rotation).toBeGreaterThan(5);
	await boite(page, 't').dblclick();
	await expect(saisie(page)).toBeFocused();
});

test('une image se pose par-dessus depuis les fichiers et depuis un plan, et passe devant ou derrière', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	const vivant = await ouvrirPlein(page);
	await page.getByRole('list', { name: 'Fichiers du montage' }).locator('.media').filter({ hasText: 'recolte.jpg' }).click({ button: 'right' });
	await page.getByRole('menuitem', { name: 'Poser par-dessus' }).click();
	await expect.poll(() => dessusDe(vivant)).toHaveLength(1);
	expect(dessusDe(vivant)[0]).toMatchObject({ duree_s: 3, contenu: { sorte: 'media', media: 'recolte', largeur: 0.4 } });
	await pose(page, 'b').click({ button: 'right' });
	await page.getByRole('menuitem', { name: 'Mettre par-dessus' }).click();
	await expect.poll(() => dessusDe(vivant)).toHaveLength(2);
	expect(dessusDe(vivant)[1]).toMatchObject({ duree_s: 10, contenu: { media: 'arrosage', depart_s: 2 } });
	const neuf = dessusDe(vivant)[1].id;
	await bouton(page, 'Passer derrière').click();
	await expect.poll(() => dessusDe(vivant)[0].id).toBe(neuf);
	await bouton(page, 'Passer devant').click();
	await expect.poll(() => dessusDe(vivant)[1].id).toBe(neuf);
	await sansFauteGrave(page);
	await capture(page, `c1-image-dessus-${THEME}`);
	expect(erreurs).toEqual([]);
});

test('ajouter une police la donne au texte ; la retirer le remet dans celle de départ', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	const siennes: { cle: string; nom: string; adresse: string }[] = [];
	const vivant = await ouvrirPlein(page, avec(texte('t', 'Arroser le soir', 0, 4)), {
		lire_polices: () => [...siennes],
		ajouter_police: () => { siennes.push({ cle: 'mienne', nom: 'Ma police', adresse: 'polices/unbounded.woff2' }); return siennes[0]; },
		retirer_police: () => { siennes.pop(); return { numero: 9, titre: 'Police retirée' }; },
	} as never);
	await page.route('**/choisir-fichiers', (route) => route.fulfill({ json: ['/Polices/Ma police.woff2'] }));
	await pose(page, 't').click();
	const police = page.getByRole('button', { name: /^Police/ });
	const largeur = async () => Math.round((await boite(page, 't').boundingBox())!.width);
	const chargee = () => page.evaluate(() => [...document.fonts].some(({ family }) => family.replaceAll('"', '') === 'mienne'));
	await expect.poll(() => page.evaluate(() => [...document.fonts].some(({ family, status }) => family.replaceAll('"', '') === 'inter' && status === 'loaded'))).toBe(true);
	const enInter = await largeur();
	await police.click();
	await expect(page.getByRole('menuitem', { name: 'Retirer cette police' })).toHaveCount(0);
	await page.getByRole('menuitem', { name: 'Ajouter une police…' }).click();
	await expect.poll(() => styleDe(vivant)?.police).toBe('mienne');
	await expect(police).toContainText('Ma police');
	await expect.poll(largeur).not.toBe(enInter);
	await police.click();
	await capture(page, `polices-${THEME}`);
	await page.getByRole('menuitem', { name: 'Retirer cette police' }).click();
	await expect(police).toContainText('Inter');
	// Retirée, elle ne se dessine plus ; rendue (ce que fait « Annuler »), elle revient.
	await expect.poll(chargee).toBe(false);
	await expect.poll(largeur).toBe(enInter);
	await police.click();
	await page.getByRole('menuitem', { name: 'Ajouter une police…' }).click();
	await expect.poll(chargee).toBe(true);
	await expect.poll(largeur).not.toBe(enInter);
	expect(erreurs).toEqual([]);
});

test('le choix de police : familles, recherche, clavier, et seules les polices vues se chargent', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	const vivant = await ouvrirPlein(page, avec(texte('t', 'Arroser le soir', 0, 4)));
	const lues = new Set<string>();
	page.on('request', (demande) => { const nom = /\/polices\/([\w-]+)\.woff2/.exec(demande.url())?.[1]; if (nom) lues.add(nom); });
	await pose(page, 't').click();
	const police = page.getByRole('button', { name: /^Police/ });
	await police.click();
	const recherche = page.getByRole('textbox', { name: 'Chercher une police' });
	await expect(recherche).toBeFocused();
	await expect(page.getByRole('group', { name: 'Percutantes' })).toBeAttached();
	await expect.poll(() => lues.has('anton')).toBe(true);
	expect(lues.has('monoton')).toBe(false);
	expect(lues.size).toBeLessThan(30);
	await sansFauteGrave(page);
	await capture(page, `choix-police-${THEME}`);
	await page.keyboard.press('ArrowDown');
	await page.keyboard.press('End');
	await expect(page.getByRole('menuitemradio', { name: 'JetBrains Mono' })).toBeFocused();
	await expect.poll(() => lues.has('monoton')).toBe(true);
	await capture(page, `choix-police-fin-${THEME}`);
	// Une lettre tapée sur un choix repart dans la recherche.
	await page.keyboard.press('p');
	await expect(recherche).toBeFocused();
	await expect(recherche).toHaveValue('p');
	await recherche.fill('zzz');
	await expect(page.getByText('Aucune police à ce nom.')).toBeVisible();
	await capture(page, `choix-police-rien-${THEME}`);
	await recherche.fill('elegantes');
	await expect(page.getByRole('menuitemradio', { name: 'Cinzel' })).toBeVisible();
	await recherche.fill('pacif');
	await page.keyboard.press('ArrowDown');
	await expect(page.getByRole('menuitemradio', { name: 'Pacifico' })).toBeFocused();
	await page.keyboard.press('Enter');
	await expect.poll(() => styleDe(vivant)?.police).toBe('pacifico');
	await police.click();
	await expect(recherche).toHaveValue('');
	expect(erreurs).toEqual([]);
});

test('des polices illisibles : le menu le dit et permet de relire, sans nommer celle de départ', async ({ page }) => {
	await ouvrirPlein(page, avec({ ...texte('t', 'Arroser le soir', 0, 4), contenu: { sorte: 'texte', texte: 'Arroser le soir', style: { ...STYLE, police: 'mienne' } } }));
	let panne = true;
	await page.route('**/agir', (route) => (panne && (route.request().postDataJSON() as { type: string }).type === 'lire_polices' ? route.fulfill({ status: 400, json: { code: 'disque', message: 'Les polices ne se lisent pas.', reessayable: true } }) : route.fallback()));
	await page.reload();
	await pose(page, 't').click();
	await expect(page.getByText('Les polices ne se lisent pas.')).toBeVisible();
	await expect(page.getByRole('button', { name: /^Police/ })).not.toContainText('Inter');
	panne = false;
	await bouton(page, 'Réessayer').click();
	await expect(page.getByRole('button', { name: /^Police/ })).toContainText('Inter');
});

test('sur les pistes : deux qui se chevauchent ont deux rangées ; tirer, raccourcir, couper, et le clavier fait pareil', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	const vivant = await ouvrirPlein(page, avec(texte('t', 'Premier', 2, 6), image('i', 5, 6)));
	await expect(page.locator('.pistes-montage .dessus-piste')).toHaveCount(2);
	expect((await pose(page, 'i').boundingBox())!.y).toBeLessThan((await pose(page, 't').boundingBox())!.y);
	await capture(page, `c1-pistes-${THEME}`);
	const s = await pxParS(page);
	await tirer(page, ...(await centreDe(pose(page, 't'))), s, 0);
	await expect.poll(() => dessusDe(vivant)[0].debut_s).toBeGreaterThan(2.5);
	const debut = dessusDe(vivant)[0].debut_s;
	const fin = page.locator('.morceau', { has: pose(page, 't') }).locator('[data-bout="fin"]');
	await tirer(page, ...(await centreDe(fin)), -2 * s, 0);
	await expect.poll(() => dessusDe(vivant)[0].duree_s).toBeLessThan(5);
	await auTrait(page, debut + 1);
	await pose(page, 't').focus();
	await page.keyboard.press('Enter');
	await page.keyboard.press('ControlOrMeta+b');
	await expect.poll(() => dessusDe(vivant)).toHaveLength(3);
	await pose(page, 'i').focus();
	await page.keyboard.press('Enter');
	const avant = dessusDe(vivant).find((un) => un.id === 'i')!.debut_s;
	await page.keyboard.press('Alt+ArrowRight');
	await expect.poll(() => dessusDe(vivant).find((un) => un.id === 'i')!.debut_s).toBeCloseTo(avant + 1 / 30);
	await page.keyboard.press('ControlOrMeta+d');
	await expect.poll(() => dessusDe(vivant)).toHaveLength(4);
	await page.keyboard.press('Delete');
	await expect.poll(() => dessusDe(vivant)).toHaveLength(3);
	expect(erreurs).toEqual([]);
});

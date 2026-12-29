// Les sous-titres d'un montage : les demander, les lire, les corriger, les retirer, les refaire, régler leur style.
import type { Action } from '../ecrans/plateforme/contrat/Action.ts';
import type { MontageVu } from '../ecrans/plateforme/contrat/MontageVu.ts';
import { montagePlein, ouvrirPlein, partie, piste, pose } from './montagePlein.ts';
import { expect, test, type Page } from './page.ts';
import { auClavier, capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { bouton, detail } from './videoDonnees.ts';

const THEME = process.env.REGIE_THEME === 'light' ? 'clair' : 'sombre';
const phrase = (id: string, mots: string, debut_s: number, fin_s: number, corrigee = false) => {
	const dits = mots.split(' ');
	const pas = (fin_s - debut_s) / dits.length;
	return { id, debut_s, fin_s, corrigee, mots: dits.map((texte, rang) => ({ texte, debut_s: debut_s + rang * pas, fin_s: debut_s + (rang + 1) * pas })) };
};
function avec(corrigee = false): MontageVu {
	const vu = montagePlein();
	vu.montage.sous_titres = { ...vu.montage.sous_titres, medias: [{ media: 'v1', phrases: [phrase('s1', 'Au printemps on sème', 0, 2, corrigee), phrase('s2', 'puis on arrose le soir', 2.2, 4.8)] }] };
	return vu;
}
const phrasesDe = ({ etat }: { etat: { vu: MontageVu } }) => etat.vu.montage.sous_titres.medias[0].phrases.map((une) => une.mots.map((mot) => mot.texte).join(' '));
const liste = (page: Page) => page.getByRole('list', { name: 'Sous-titres du montage' });
const travail = (etat: object) => ({ id: 't9', genre: 'sous_titres', video: 'v1', etat });
const demandes = (toutes: Action[]) => toutes.filter(({ type }) => type === 'ecrire_sous_titres');

test('vide, il explique et propose ; puis il montre l’avancement', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	let lances = 0;
	const vivant = await ouvrirPlein(page, montagePlein(), { ecrire_sous_titres: () => { lances += 1; return travail({ type: 'en_cours', part: 0.3 }); }, travaux: () => (lances > 0 ? [travail({ type: 'en_cours', part: 0.3 })] : []) } as never);
	await bouton(page, 'Sous-titres').click();
	await expect(page.getByText('Régie écoute la voix de ce montage et écrit ce qui est dit, avec le moment de chaque mot.')).toBeVisible();
	await sansFauteGrave(page);
	await capture(page, `c1-sous-titres-vide-${THEME}`);
	await bouton(page, 'Écrire les sous-titres').click();
	await expect(page.getByRole('progressbar', { name: 'Écriture des sous-titres' })).toBeVisible();
	expect(demandes(vivant.demandes)).toMatchObject([{ video: 'v1', garder_corrigees: false }]);
	expect(erreurs).toEqual([]);
});

test('en erreur, il dit la raison et propose de recommencer', async ({ page }) => {
	await ouvrirPlein(page, montagePlein(), { travaux: [travail({ type: 'echec', message: 'La voix ne s’entend pas assez.' })] } as never);
	await bouton(page, 'Sous-titres').click();
	await expect(page.getByText('La voix ne s’entend pas assez.')).toBeVisible();
	await expect(bouton(page, 'Écrire les sous-titres')).toBeVisible();
});

test('rempli : un clic place la lecture, la phrase se corrige sur place et se retire ; le style vaut pour tous', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	const vivant = await ouvrirPlein(page, avec());
	await auClavier(page, 'Sous-titres');
	await expect(liste(page).getByRole('listitem')).toHaveCount(2);
	await liste(page).getByRole('button', { name: /puis on arrose le soir/ }).first().click();
	await expect(liste(page).locator('[aria-current]')).toContainText('arrose');
	await expect(page.locator('.cadre-dessus .boite[data-choisi]')).toBeVisible();
	await sansFauteGrave(page);
	await capture(page, `c1-sous-titres-${THEME}`);
	await auClavier(page, 'Corriger la phrase « puis on arrose le soir »');
	const champ = page.getByRole('textbox', { name: 'La phrase' }).first();
	await expect(champ).toBeFocused();
	await champ.fill('puis on arrose le matin');
	await champ.press('Enter');
	await expect.poll(() => phrasesDe(vivant)).toEqual(['Au printemps on sème', 'puis on arrose le matin']);
	// Au focus puis Entrée : repartir de la phrase voisine ferait le tour de toute la page à la tabulation.
	await bouton(page, 'Corriger la phrase « Au printemps on sème »').press('Enter');
	await champ.fill('autre chose');
	await champ.press('Escape');
	await expect(liste(page)).toContainText('Au printemps on sème');
	await bouton(page, 'Retirer la phrase « Au printemps on sème »').press('Enter');
	await expect.poll(() => phrasesDe(vivant)).toEqual(['puis on arrose le matin']);
	await page.getByRole('tab', { name: 'Styles' }).click();
	await bouton(page, 'Régler le style').click();
	await expect(page.getByText('Le style vaut pour tous les sous-titres.')).toBeVisible();
	await page.getByRole('switch', { name: 'Mot par mot' }).click();
	await expect.poll(() => vivant.etat.vu.montage.sous_titres.mot_par_mot).toBe(true);
	const hauteur = page.getByRole('slider', { name: 'Hauteur', exact: true });
	await hauteur.focus();
	await page.keyboard.press('ArrowRight');
	await expect.poll(() => vivant.etat.vu.montage.sous_titres.hauteur).toBeCloseTo(0.19);
	await sansFauteGrave(page);
	await capture(page, `c1-reglages-sous-titre-${THEME}`);
	expect(erreurs).toEqual([]);
});

test('une phrase coupée : le crayon n’envoie que ce qu’on tape, et les mots cachés restent, au volet comme aux réglages', async ({ page }) => {
	// La voix s'arrête à 3 s de la phrase, puis reprend plus loin : deux lignes pour la même phrase.
	const vu = montagePlein({ pistes: [piste('pv', 'voix', partie('g', 'v1', 0, 3), partie('d', 'v1', 8, 3, { depart_s: 3 }))] });
	vu.montage.sous_titres = { ...vu.montage.sous_titres, medias: [{ media: 'v1', phrases: [phrase('s1', 'on sème les radis au printemps', 0, 6)] }] };
	const vivant = await ouvrirPlein(page, vu);
	const champ = page.getByRole('textbox', { name: 'La phrase' });
	await bouton(page, 'Sous-titres').click();
	await bouton(page, 'Corriger la phrase « on sème les »').click();
	await expect(champ).toBeFocused();
	await expect(champ).toHaveCount(1);
	// Une IA la récrit pendant qu'on la regarde : partir sans rien taper garde ce qu'elle a écrit.
	const { sous_titres } = vivant.etat.vu.montage;
	const recrite = { ...vivant.etat.vu.montage, revision: vivant.etat.vu.montage.revision + 1, sous_titres: { ...sous_titres, medias: [{ media: 'v1', phrases: [phrase('s1', 'on plante les radis au printemps', 0, 6)] }] } };
	vivant.etat.vu = { ...vivant.etat.vu, montage: recrite };
	await vivant.relire();
	await expect(champ).toHaveValue('on plante les');
	await champ.press('Enter');
	await expect(liste(page).locator('.phrase-montage').first()).toBeFocused();
	expect(vivant.gestes).toEqual([]);
	await bouton(page, 'Corriger la phrase « radis au printemps »').click();
	await champ.fill('navets en automne');
	await champ.press('Enter');
	await expect.poll(() => phrasesDe(vivant)).toEqual(['on plante les navets en automne']);
	await expect(liste(page).locator('.phrase-montage').last()).toBeFocused();
	await liste(page).locator('.phrase-montage').first().click();
	const reglage = page.locator('.volet-reglages').getByRole('textbox', { name: 'La phrase' });
	await reglage.fill('on a déjà semé des');
	await reglage.blur();
	await expect.poll(() => phrasesDe(vivant)).toEqual(['on a déjà semé des navets en automne']);
	await expect(liste(page).locator('.phrase-montage')).toContainText(['on a déjà semé des', 'navets en automne']);
});

test('retirer au clavier : la phrase suivante le prend, puis la dernière, puis « Écrire les sous-titres »', async ({ page }) => {
	await ouvrirPlein(page, avec());
	await bouton(page, 'Sous-titres').click();
	await bouton(page, 'Retirer la phrase « Au printemps on sème »').press('Enter');
	await expect(liste(page).getByRole('button', { name: /puis on arrose le soir/ }).first()).toBeFocused();
	await bouton(page, 'Retirer la phrase « puis on arrose le soir »').press('Enter');
	await expect(bouton(page, 'Écrire les sous-titres')).toBeFocused();
});

test('refaire avec des phrases corrigées demande quoi en faire ; la piste des sous-titres ne se déplace pas', async ({ page }) => {
	const vivant = await ouvrirPlein(page, avec(true), { ecrire_sous_titres: travail({ type: 'en_attente' }) } as never);
	await expect(page.locator('.pistes-montage .dessus-piste.sous-titres .morceau')).toHaveCount(2);
	await pose(page, 'v1/s1').click();
	await page.keyboard.press('Alt+ArrowRight');
	await expect(page.getByText('un sous-titre suit la voix, il ne se règle pas ici').first()).toBeAttached();
	await bouton(page, 'Sous-titres').click();
	await bouton(page, 'Refaire d’après la voix').or(bouton(page, "Refaire d'après la voix")).click();
	await expect(page.getByRole('dialog')).toContainText('Tu as corrigé des phrases.');
	await bouton(page, 'Garder mes corrections').click();
	await expect.poll(() => demandes(vivant.demandes)).toMatchObject([{ garder_corrigees: true }]);
});

test('l’écran Paroles montre les sous-titres du montage et y renvoie', async ({ page }) => {
	const fiche = detail('vertical');
	await ouvrirPlein(page, avec(), { video: { ...fiche, vue: { ...fiche.vue, montage: true } }, paroles: { ecoute: null, empeche: null, du_montage: [phrase('s1', 'Au printemps on sème', 0, 2)] } } as never);
	await page.goto('/#/video/v1?onglet=paroles');
	const bloc = page.getByRole('region', { name: 'Ces paroles viennent des sous-titres du montage.' });
	await expect(bloc).toContainText('Au printemps on sème');
	await capture(page, `c1-paroles-${THEME}`);
	await bloc.getByRole('button', { name: 'Les corriger dans le montage' }).click();
	await expect(page).toHaveURL(/montage\/v1/);
});

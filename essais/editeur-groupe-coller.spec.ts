// Couper, coller et retirer ce qui porte des sous-titres : une phrase écrite ou corrigée ne se perd pas en chemin. Et enlever à plusieurs.
import type { PhrasesMedia } from '../ecrans/plateforme/contrat/PhrasesMedia.ts';
import { au, cerner, choisisIci, montageGarni, phrase } from './groupeJoue.ts';
import { auTrait, ouvrirPlein, pose, suite } from './montagePlein.ts';
import type { Vivant } from './moteurMontage.ts';
import { expect, test, type Page } from './page.ts';

const DEPART = ['a 4', 'b 5', 'c 6', 'd 3', 'e 4', 'f 2'];
const COMMANDE = 'ControlOrMeta';
/** « le média : ses phrases », celles qu'on a corrigées marquées d'une étoile. */
const sousTitres = ({ etat }: Vivant) => etat.vu.montage.sous_titres.medias.map(({ media, phrases }) => `${media} : ${phrases.map(({ id, corrigee }) => `${id}${corrigee ? '*' : ''}`).join(' ')}`);
const corrigee = (une: ReturnType<typeof phrase>) => ({ ...une, corrigee: true });
const VOIX: PhrasesMedia = { media: 'v1', phrases: [phrase('s1', 'Au printemps on sème', 0, 2), corrigee(phrase('s2', 'puis on arrose', 2.2, 4.8))] };
/** Ce que dit la vidéo « semis », montrée par les plans « a » et « f ». */
const SEMIS: PhrasesMedia = { media: 'semis', phrases: [phrase('h1', 'La terre est prête', 0, 1.8), corrigee(phrase('h2', 'on sème en ligne', 2, 3.8))] };
const ouvrir = (page: Page, ...medias: PhrasesMedia[]) => {
	const vu = montageGarni();
	vu.montage.sous_titres = { ...vu.montage.sous_titres, medias };
	vu.montage.dessus = vu.montage.dessus.slice(0, 1);
	return ouvrirPlein(page, vu);
};
const choisir = async (page: Page, ...ids: string[]) => {
	for (const [rang, id] of ids.entries()) await pose(page, id).click({ modifiers: rang === 0 ? [] : ['Shift'] });
	await expect.poll(() => choisisIci(page)).toBe(ids.toSorted().join(' '));
};

test('couper puis coller une voix rend ses sous-titres, corrections comprises, en un seul envoi', async ({ page }) => {
	const vivant = await ouvrir(page, VOIX);
	await choisir(page, 'sv1');
	await page.keyboard.press(`${COMMANDE}+x`);
	await expect.poll(() => sousTitres(vivant)).toEqual([]);
	await auTrait(page, 10);
	await page.keyboard.press(`${COMMANDE}+v`);
	await expect.poll(() => sousTitres(vivant)).toEqual(['v1 : s1 s2*']);
	await expect(pose(page, 'v1/s2')).toBeVisible();
	expect(vivant.gestes).toHaveLength(2);
	await page.keyboard.press(`${COMMANDE}+z`);
	await expect.poll(() => sousTitres(vivant)).toEqual([]);
});

test('un groupe entouré avec ses sous-titres, coupé puis collé, les retrouve ; un fichier apporté aussi', async ({ page }) => {
	const vivant = await ouvrir(page, SEMIS, VOIX);
	await cerner(page, await au(page, 'pb', 8), await au(page, 'dessus 0', 4.5));
	await expect.poll(() => choisisIci(page)).toBe('b sb1 sm sv1 sv2 v1/s2');
	await page.keyboard.press(`${COMMANDE}+x`);
	await expect.poll(() => sousTitres(vivant)).toEqual(['semis : h1 h2*']);
	await page.keyboard.press(`${COMMANDE}+v`);
	await expect.poll(() => sousTitres(vivant).sort()).toEqual(['semis : h1 h2*', 'v1 : s1 s2*']);
	await choisir(page, 'a', 'f', 'semis/h1', 'semis/h2');
	await page.keyboard.press(`${COMMANDE}+x`);
	await expect.poll(() => sousTitres(vivant)).toEqual(['v1 : s1 s2*']);
	await page.keyboard.press(`${COMMANDE}+v`);
	await expect.poll(() => sousTitres(vivant).sort()).toEqual(['semis : h1 h2*', 'v1 : s1 s2*']);
	expect(vivant.gestes).toHaveLength(4);
});

test('supprimer une copie entourée avec ses sous-titres les laisse à l’original', async ({ page }) => {
	const vivant = await ouvrir(page, SEMIS);
	await choisir(page, 'a');
	await page.keyboard.press(`${COMMANDE}+d`);
	await expect.poll(() => suite(vivant)).toEqual(['a 4', 'neuf 4', ...DEPART.slice(1)]);
	await cerner(page, await au(page, 'dessus 0', 4.6), await au(page, 'film', 7.5));
	await expect(page.getByText('3 éléments choisis', { exact: true })).toBeVisible();
	await page.keyboard.press('Delete');
	await expect.poll(() => suite(vivant)).toEqual(DEPART);
	expect(sousTitres(vivant)).toEqual(['semis : h1 h2*']);
	await expect(pose(page, 'semis/h2')).toBeVisible();
});

test('tout choisir, couper, puis coller dans le montage vidé remet tout', async ({ page }) => {
	const vivant = await ouvrir(page, SEMIS, VOIX);
	await expect(pose(page, 'a')).toBeVisible();
	await page.keyboard.press(`${COMMANDE}+a`);
	await page.keyboard.press(`${COMMANDE}+x`);
	await expect(page.locator('.pistes-vides')).toBeVisible();
	await expect.poll(() => [suite(vivant), sousTitres(vivant)]).toEqual([[], []]);
	await page.keyboard.press(`${COMMANDE}+v`);
	await expect.poll(() => suite(vivant)).toEqual(DEPART.map((un) => `neuf${un.slice(1)}`));
	expect(sousTitres(vivant).sort()).toEqual(['semis : h1 h2*', 'v1 : s1 s2*']);
	const { pistes, dessus } = vivant.etat.vu.montage;
	expect([pistes.map(({ parties }) => parties.length), dessus.length]).toEqual([[3, 1, 2], 1]);
	await expect(page.locator('.morceau.plan')).toHaveCount(6);
	expect(vivant.gestes).toHaveLength(2);
});

test('à plusieurs, enlever avant ou après ne touche que les choisis sous le trait, et le dit quand il n’y en a pas', async ({ page }) => {
	const vivant = await ouvrirPlein(page);
	const sv2 = () => { const { debut_s, duree_s } = vivant.etat.vu.montage.pistes[0].parties.find(({ id }) => id === 'sv2')!; return [Math.round(debut_s * 10) / 10, Math.round(duree_s! * 10) / 10]; };
	await auTrait(page, 10);
	await choisir(page, 'd', 'sv2');
	await page.keyboard.press('q');
	await expect.poll(sv2).toEqual([10, 4.5]);
	expect(suite(vivant), 'le plan sous le trait n’est pas choisi').toEqual(DEPART);
	await choisir(page, 'c', 'sv2');
	await auTrait(page, 12);
	await page.keyboard.press('w');
	await expect.poll(() => suite(vivant)).toEqual(['a 4', 'b 5', 'c 3', 'd 3', 'e 4', 'f 2']);
	expect(sv2()).toEqual([10, 2]);
	expect(vivant.gestes).toHaveLength(2);
	await choisir(page, 'a', 'sb1');
	await expect(page.getByRole('toolbar').getByRole('button', { name: /^Enlever ce qui est avant/ })).toBeDisabled();
	await page.keyboard.press('q');
	await expect(page.getByText(/mets d'abord le trait de lecture sur ce que tu as choisi/).last()).toBeVisible();
	expect(vivant.gestes).toHaveLength(2);
});

// L'enregistrement de la voix (avec un faux micro : aucune demande réelle).
import type { MontageVu } from '../ecrans/plateforme/contrat/MontageVu.ts';
import { auTrait, montagePlein, ouvrirPlein, partie, piste } from './montagePlein.ts';
import { expect, test, type Page } from './page.ts';
import { capture, sansFauteGrave, suivreErreurs, auClavier } from './regard.ts';

/** Un micro de synthèse : un son fabriqué par la page. `window.__micro` compte ce qui s'ouvre et se ferme. */
async function fauxMicro(page: Page, panne: 'NotAllowedError' | 'NotFoundError' | null = null): Promise<void> {
	await page.addInitScript((panne) => {
		const compte = { ouverts: 0, fermes: 0 };
		Object.assign(window, { __micro: compte });
		navigator.mediaDevices.getUserMedia = async (voulu) => {
			if (panne !== null) throw new DOMException('faux', panne);
			const appareil = (voulu?.audio as { deviceId?: { exact: string } }).deviceId?.exact ?? 'un';
			const contexte = new AudioContext();
			const sortie = contexte.createMediaStreamDestination();
			const source = contexte.createOscillator();
			source.connect(sortie);
			source.start();
			compte.ouverts += 1;
			for (const piste of sortie.stream.getTracks()) {
				const arreter = piste.stop.bind(piste);
				piste.getSettings = () => ({ deviceId: appareil });
				piste.stop = () => { compte.fermes += 1; arreter(); };
			}
			return sortie.stream;
		};
		navigator.mediaDevices.enumerateDevices = async () => [{ kind: 'audioinput', deviceId: 'un', label: 'Micro du bureau' }, { kind: 'audioinput', deviceId: 'deux', label: 'Casque' }] as MediaDeviceInfo[];
	}, panne);
}
const micro = (page: Page) => page.evaluate(() => (window as never as { __micro: { ouverts: number; fermes: number } }).__micro);
const rail = (page: Page, nom: string) => page.locator('.rail-ajouts').getByRole('button', { name: nom });
const zone = (page: Page) => page.locator('.enregistrer').first();
const sons = async (page: Page) => { await rail(page, 'Sons').click(); };

async function ouvrirPrise(page: Page, { statut = 204, echecs = 0 } = {}) {
	const envois: string[] = [];
	let vivant!: Awaited<ReturnType<typeof ouvrirPlein>>;
	const recu: { finir?: Record<string, unknown>; abandons: number } = { abandons: 0 };
	await page.route('**/prise/**', (route) => { envois.push(new URL(route.request().url()).search); return route.fulfill({ status: statut }); });
	vivant = await ouvrirPlein(page, montagePlein(), {
		commencer_prise: { prise: 'p1', adresse: 'prise/p1' },
		abandonner_prise: () => { recu.abandons += 1; return {}; },
		finir_prise: (action: Record<string, unknown>) => {
			recu.finir = action;
			if (echecs-- > 0) {
				setTimeout(() => void vivant.annoncer({ type: 'travail', travail: { id: 't8', genre: 'ajouter_au_montage', video: 'v1', etat: { type: 'echec', message: 'Disque plein.' } } }), 100);
				return { id: 't8', genre: 'ajouter_au_montage', video: 'v1', etat: { type: 'en_cours', part: 0 } };
			}
			setTimeout(async () => {
				const vu: MontageVu = vivant.etat.vu;
				const pistes = vu.montage.pistes.map((une) => (une.sorte === 'voix' ? piste(une.id, 'voix', ...une.parties, partie('neuve', 'porte', 12, 2)) : une));
				vivant.etat.vu = { ...vu, montage: { ...vu.montage, pistes, revision: vu.montage.revision + 1 } };
				await vivant.relire();
				await vivant.annoncer({ type: 'travail', travail: { id: 't9', genre: 'ajouter_au_montage', video: 'v1', etat: { type: 'fini', adresse: null } } });
			}, 100);
			return { id: 't9', genre: 'ajouter_au_montage', video: 'v1', etat: { type: 'en_cours', part: 0 } };
		},
	} as never);
	return { vivant, envois, recu };
}

test('enregistrer : choisir le micro, compte à rebours, arrêter, envoyer, poser au trait ; le micro se ferme', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	await fauxMicro(page);
	const { envois, recu } = await ouvrirPrise(page);
	await sons(page);
	await auTrait(page, 3);
	await zone(page).getByRole('button', { name: 'Enregistrer ma voix' }).click();
	await expect(zone(page).getByRole('button', { name: 'Commencer' })).toBeFocused();
	await expect(zone(page).getByRole('button', { name: /Micro/ })).toContainText('Micro du bureau');
	await zone(page).getByRole('button', { name: /Micro/ }).click();
	await page.getByRole('menuitemradio', { name: 'Casque' }).click();
	await expect(zone(page).getByRole('button', { name: /Micro/ })).toContainText('Casque');
	await expect.poll(async () => Number(await zone(page).getByRole('meter').getAttribute('aria-valuenow'))).toBeGreaterThan(0);
	await capture(page, 'c2-prise-prete');
	await sansFauteGrave(page);
	await zone(page).getByRole('button', { name: 'Commencer' }).click();
	await expect(zone(page)).toContainText('Ça commence dans');
	await capture(page, 'c2-prise-compte');
	await expect(zone(page)).toContainText('En cours', { timeout: 10_000 });
	await expect(zone(page)).toContainText(/En cours\s*:\s*([2-9]|\d\d)\s*s/, { timeout: 30_000 });
	await capture(page, 'c2-prise-cours');
	await zone(page).getByRole('button', { name: 'Arrêter' }).click();
	await expect(zone(page).getByRole('button', { name: 'Enregistrer ma voix' })).toBeVisible();
	expect(envois[0]).toBe('?p=0');
	expect(recu.finir).toMatchObject({ prise: 'p1', video: 'v1', remplace: null });
	expect(recu.finir!.a_s as number).toBeCloseTo(3, 1);
	expect(recu.abandons).toBe(0);
	expect(await micro(page)).toEqual({ ouverts: 2, fermes: 2 });
	// La voix posée vient d'ici : elle se refait, à sa place.
	await page.locator('[data-partie="neuve"]').click();
	await expect(page.locator('.volet-reglages').getByRole('button', { name: 'Refaire cette prise' })).toBeVisible();
	await capture(page, 'c2-prise-refaire');
	await page.locator('[data-partie="sv1"]').click();
	await expect(page.locator('.volet-reglages').getByRole('button', { name: 'Refaire cette prise' })).toHaveCount(0);
	expect(erreurs).toEqual([]);
});

test('au clavier : ouvrir, annuler pendant la prise ; changer d’écran ferme le micro et abandonne', async ({ page }) => {
	await fauxMicro(page);
	const { recu } = await ouvrirPrise(page);
	await sons(page);
	await auClavier(page, 'Enregistrer ma voix');
	await expect(zone(page).getByRole('button', { name: 'Commencer' })).toBeFocused();
	await page.keyboard.press('Enter');
	await expect(zone(page)).toContainText('Ça commence dans');
	await rail(page, 'Médias').click();
	await expect.poll(() => micro(page)).toEqual({ ouverts: 1, fermes: 1 });
	await expect.poll(() => recu.abandons).toBe(1);
	await sons(page);
	await zone(page).getByRole('button', { name: 'Enregistrer ma voix' }).click();
	await zone(page).getByRole('button', { name: 'Commencer' }).click();
	await expect(zone(page)).toContainText('En cours', { timeout: 10_000 });
	await page.goto('/#/videos');
	await expect.poll(() => micro(page)).toEqual({ ouverts: 2, fermes: 2 });
	await expect.poll(() => recu.abandons).toBe(2);
	await expect(page.getByText("La prise n'a pas été gardée.").last()).toBeVisible();
	expect(recu.finir).toBeUndefined();
});

test('une page qui part ferme le micro', async ({ page }) => {
	await fauxMicro(page);
	await ouvrirPrise(page);
	await sons(page);
	await zone(page).getByRole('button', { name: 'Enregistrer ma voix' }).click();
	await expect(zone(page).getByRole('button', { name: 'Commencer' })).toBeVisible();
	await page.evaluate(() => dispatchEvent(new PageTransitionEvent('pagehide')));
	await expect.poll(() => micro(page)).toEqual({ ouverts: 1, fermes: 1 });
});

test('une prise refusée à l’envoi se dit, rien n’est posé', async ({ page }) => {
	await fauxMicro(page);
	const { recu } = await ouvrirPrise(page, { statut: 500 });
	await sons(page);
	await zone(page).getByRole('button', { name: 'Enregistrer ma voix' }).click();
	await zone(page).getByRole('button', { name: 'Commencer' }).click();
	await expect(zone(page)).toContainText('En cours', { timeout: 10_000 });
	await zone(page).getByRole('button', { name: 'Arrêter' }).click();
	await expect(zone(page).getByRole('alert')).toContainText("La prise n'a pas abouti");
	await capture(page, 'c2-prise-ratee');
	expect(recu.finir).toBeUndefined();
	expect(recu.abandons).toBe(1);
	expect(await micro(page)).toEqual({ ouverts: 1, fermes: 1 });
});

test('le rangement rate : la prise reste, « Réessayer » la redemande sans la redire', async ({ page }) => {
	await fauxMicro(page);
	const { envois, recu } = await ouvrirPrise(page, { echecs: 1 });
	await sons(page);
	await zone(page).getByRole('button', { name: 'Enregistrer ma voix' }).click();
	await zone(page).getByRole('button', { name: 'Commencer' }).click();
	await expect(zone(page)).toContainText('En cours', { timeout: 10_000 });
	await zone(page).getByRole('button', { name: 'Arrêter' }).click();
	await expect(zone(page).getByRole('alert')).toContainText('Disque plein');
	expect(recu.abandons).toBe(0);
	const envoyes = envois.length;
	await page.keyboard.press('Enter');
	await expect(zone(page).getByRole('button', { name: 'Enregistrer ma voix' })).toBeVisible();
	expect(recu.finir?.prise).toBe('p1');
	expect(envois).toHaveLength(envoyes);
	expect(recu.abandons).toBe(0);
	expect(await micro(page)).toEqual({ ouverts: 1, fermes: 1 });
});

for (const [panne, texte, nom] of [['NotAllowedError', 'Le micro est refusé', 'refuse'], ['NotFoundError', 'Aucun micro trouvé', 'aucun']] as const) {
	test(`micro ${nom} : c’est dit, avec la suite`, async ({ page }) => {
		await fauxMicro(page, panne);
		await ouvrirPrise(page);
		await sons(page);
		await zone(page).getByRole('button', { name: 'Enregistrer ma voix' }).click();
		await expect(zone(page).getByRole('alert')).toContainText(texte);
		await capture(page, `c2-prise-${nom}`);
		await sansFauteGrave(page);
		await zone(page).getByRole('button', { name: 'Fermer' }).click();
		await expect(zone(page).getByRole('button', { name: 'Enregistrer ma voix' })).toBeVisible();
	});
}

// Le lecteur d'un montage sur ce que le moteur prépare vraiment : ses copies légères, ses sons, et ses réponses par morceaux.
import { execFileSync } from 'node:child_process';
import { copyFileSync, mkdirSync } from 'node:fs';
import path from 'node:path';
import type { MontageVu } from '../ecrans/plateforme/contrat/MontageVu.ts';
import type { Travail } from '../ecrans/plateforme/contrat/Travail.ts';
import { horsDesTrous, imageDuFilm, plan, son } from './montage/film.ts';
import type { Essai } from './montage/page.tsx';
import { compterCeQuiReste, fichier, type Reste } from './montageFichiers.ts';
import { expect } from './page.ts';
import { test, type VraiBanc } from './vraiBanc.ts';

declare const [essai, reste]: [Essai, Reste['reste']];

/** L'image numérotée et sa rampe de son, dans un seul fichier, comme une vraie vidéo. */
function filmer(reel: VraiBanc, nom: string): void {
	const lieu = reel.chemin(`videos/film/${nom}.mp4`);
	mkdirSync(path.dirname(lieu), { recursive: true });
	execFileSync('ffmpeg', ['-v', 'error', '-nostdin', '-y', '-i', fichier(`${nom}.mp4`), '-i', fichier(`${nom}.wav`), '-c:v', 'copy', '-c:a', 'aac', '-shortest', lieu]);
	reel.vieillir(`videos/film/${nom}.mp4`);
}

test('trois plans et deux sons préparés par le moteur : l’image suit le son, et rien ne reste', async ({ page, reel }) => {
	test.setTimeout(90_000);
	filmer(reel, 'longue');
	await reel.preparer('videos', 'dossier');
	const [{ id: video }] = await reel.agir<'videos'>({ type: 'videos' });
	const lire = async (): Promise<MontageVu> => {
		const lu = await reel.agir<'lire_montage'>({ type: 'lire_montage', video });
		if (lu.type !== 'ouvert') throw new Error(`Montage ${lu.type}`);
		return lu.vu;
	};
	const finir = async (travail: Travail) => expect.poll(async () => (await reel.agir<'travaux'>({ type: 'travaux' })).find(({ id }) => id === travail.id)?.etat.type ?? 'fini', { timeout: 30_000 }).toBe('fini');

	await reel.agir<'monter'>({ type: 'monter', video });
	filmer(reel, 'autre');
	for (const nom of ['voix.wav', 'musique.wav']) { copyFileSync(fichier(nom), reel.chemin(`videos/film/${nom}`)); reel.vieillir(`videos/film/${nom}`); }
	const { source } = (await reel.agir<'video'>({ type: 'video', video })).fiche;
	await finir(await reel.agir<'ajouter_au_montage'>({ type: 'ajouter_au_montage', video, ajouts: ['autre.mp4', 'voix.wav', 'musique.wav'].map((nom) => ({ type: 'fichier', source, chemin: `film/${nom}` })), copier: false, a_s: null, remplace: null }));
	const { montage } = await lire();
	const de = Object.fromEntries(montage.medias.map(({ id, nom }) => [nom, id]));
	await reel.agir<'changer_montage'>({
		type: 'changer_montage', video, revision: montage.revision, geste: 'ajouter', aimant: true, changements: [
			{ quoi: 'retirer_plan', id: montage.plans[0]!.id },
			...[plan('semis', de['longue.mp4']!, 2, 2), plan('arrosage', de['autre.mp4']!, 0, 1.5), plan('recolte', de['longue.mp4']!, 5, 2)].map((un, rang) => ({ quoi: 'poser_plan' as const, plan: un, rang })),
			{ quoi: 'poser_piste', id: 'pv', sorte: 'voix', coupee: false }, { quoi: 'poser_piste', id: 'pm', sorte: 'musique', coupee: false },
			{ quoi: 'poser_son', piste: 'pv', son: son('consigne', de['voix.wav']!, 1, 2) }, { quoi: 'poser_son', piste: 'pm', son: son('air', de['musique.wav']!, 0.5, 4.5, { vitesse: 1.2, baisse_db: 10 }) },
		],
	});
	await finir(await reel.agir<'preparer_montage'>({ type: 'preparer_montage', video }));
	const vu = await lire();
	expect(vu.a_preparer).toBe(0);
	expect(vu.sons.map(({ vitesse }) => vitesse).sort()).toEqual([1, 1, 1, 1, 1.2]);

	await compterCeQuiReste(page);
	await page.route('**/essai/m/*', async (route) => route.fulfill({ response: await route.fetch({ url: `${reel.adresse}/${new URL(route.request().url()).pathname.replace('/essai/', '')}` }) }));
	await page.goto(`/@fs${path.resolve('essais/montage/page.html')}`);
	await page.evaluate((montre) => essai.monter(montre), vu);
	await page.waitForFunction(() => essai.lecteur?.pret);
	const releves = page.evaluate(() => essai.relever());
	await page.getByRole('button', { name: 'Lire' }).click();
	const lus = await releves;
	const { vus, sautees } = horsDesTrous(lus);
	const ecarts = vus.map(({ son: t, peinte }) => Math.floor(Math.max(0, t) * 30 + 1e-6) - imageDuFilm(peinte));
	expect(await page.evaluate(() => essai.lecteur.panne)).toBe(false);
	expect(new Set(lus.map(({ peinte }) => peinte)).size, 'images vues sur 165').toBeGreaterThan(140 - sautees);
	expect(Math.max(...ecarts.map(Math.abs))).toBeLessThanOrEqual(1);
	// Le son accéléré vient du fichier que le moteur a étiré : il se joue à son allure.
	expect(await page.evaluate(() => [...new Set(essai.poses.map(({ allure }) => allure))])).toEqual([1]);
	await page.evaluate(() => essai.retirer());
	await expect.poll(() => page.evaluate(() => ({ ...reste(), sons: essai.enCours() })), { timeout: 1000 }).toEqual({ textures: 0, images: 0, decodeurs: 0, sons: 0 });
});

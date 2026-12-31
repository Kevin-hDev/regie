// Le son seul, de la feuille au fichier, contre le vrai moteur : à côté de la vidéo, sans image, à la durée du montage.
import { execFileSync } from 'node:child_process';
import { readdirSync } from 'node:fs';
import path from 'node:path';
import { avis, bouton, feuille } from './exportDonnees.ts';
import { ouvrirReel } from './montageReel.ts';
import { expect } from './page.ts';
import { test, type VraiBanc } from './vraiBanc.ts';

const FIN_MS = 60_000;
const mesurer = (fichier: string) => {
	const { streams, format } = JSON.parse(execFileSync('ffprobe', ['-v', 'error', '-show_streams', '-show_format', '-of', 'json', fichier]).toString()) as { streams: { codec_name: string }[]; format: { duration: string } };
	return { pistes: streams.map(({ codec_name }) => codec_name), dureeS: Number(format.duration) };
};
const exportes = (reel: VraiBanc) => readdirSync(reel.racine, { recursive: true, encoding: 'utf8' }).filter((lieu) => /-(son|finale)(-\d+)?\.(m4a|wav|mp4)$/.test(lieu)).sort();

test('en M4A puis en WAV : rien que du son, à la bonne durée ; un second M4A garde le premier', async ({ page, reel }) => {
	test.setTimeout(120_000);
	const { ecrit } = await ouvrirReel(page, reel);
	const dureeS = (await ecrit()).plans.reduce((somme, plan) => somme + plan.duree_s, 0);
	const ici = feuille(page);
	for (const [choix, fichier, codec] of [['Son M4A', 'jardin-son.m4a', 'aac'], ['Son WAV', 'jardin-son.wav', 'pcm_s16le'], ['Son M4A', 'jardin-son-2.m4a', 'aac']] as const) {
		await bouton(page).click();
		await ici.getByRole('textbox').fill('jardin');
		await ici.getByRole('radio', { name: choix }).click();
		await ici.getByRole('button', { name: 'Exporter' }).click();
		await expect(avis(page)).toContainText(`${fichier} est prêt`, { timeout: FIN_MS });
		const fini = mesurer(reel.chemin(exportes(reel).find((lieu) => path.basename(lieu) === fichier)!));
		console.log(`plans : ${dureeS} s ; ${fichier} : ${JSON.stringify(fini)}`);
		expect(fini.pistes).toEqual([codec]);
		expect(Math.abs(fini.dureeS - dureeS)).toBeLessThan(0.05);
	}
	expect(exportes(reel).map((lieu) => path.basename(lieu))).toEqual(['jardin-son-2.m4a', 'jardin-son.m4a', 'jardin-son.wav']);
	await avis(page).getByRole('button', { name: /^Montrer dans / }).click();
	await expect.poll(async () => JSON.stringify(await reel.gestes())).toContain('jardin-son-2.m4a');
});

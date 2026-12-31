// Une IA regarde un montage, du programme « --ia » à l'image posée : le vrai moteur, et la vraie page qui la dessine.
import { execFileSync } from 'node:child_process';
import { copyFileSync, mkdirSync, renameSync } from 'node:fs';
import { PROGRAMME, brancher } from './iaBranchee.ts';
import { expect } from './page.ts';
import { test } from './vraiBanc.ts';

const [L, H, BANDE] = [360, 640, 48];

const ffmpeg = (...args: string[]) => execFileSync('ffmpeg', ['-v', 'error', '-nostdin', '-y', ...args], { maxBuffer: 2 ** 26 });
/** Sa teinte tourne avec le temps : deux instants ne se confondent pas. */
const film = (source: string, duree: number, sortie: string) => ffmpeg('-f', 'lavfi', '-i', `${source}=s=${L}x${H}:r=30:d=${duree}`, '-vf', 'format=gbrp,gblur=4,hue=h=t*40,scale=out_color_matrix=bt709:out_range=tv,format=yuv420p,setparams=range=tv:colorspace=bt709:color_primaries=bt709:color_trc=bt709', '-c:v', 'libx264', '-preset', 'ultrafast', '-crf', '14', '-g', '30', sortie);
/** Les points RGB d'une image ; `filtre` choisit ce qu'on en lit. Un film s'écrit en bt709, un JPEG en bt601. */
const points = (fichier: string, filtre: string) => ffmpeg('-i', fichier, '-vf', `${filtre}scale=in_color_matrix=${fichier.endsWith('.jpg') ? 'bt601' : 'bt709'}:out_range=pc:flags=accurate_rnd+full_chroma_int,format=rgb24`, '-frames:v', '1', '-f', 'rawvideo', '-');
const psnr = (a: Buffer, b: Buffer) => { expect(a.length).toBe(b.length); return 10 * Math.log10(255 ** 2 / (a.reduce((s, v, i) => s + (v - b[i]!) ** 2, 0) / a.length)); };
const taille = (fichier: string) => execFileSync('ffprobe', ['-v', 'error', '-select_streams', 'v', '-show_entries', 'stream=width,height', '-of', 'csv=p=0', fichier]).toString().trim();

test('une IA demande trois instants d’un montage : la planche montre les trois images de la source', async ({ page, reel }) => {
	test.setTimeout(90_000);
	reel.options = ['--programme-ia', PROGRAMME];
	mkdirSync(reel.chemin('videos/film'), { recursive: true });
	film('testsrc2', 10, reel.chemin('videos/film/semis.mp4'));
	reel.vieillir('videos/film/semis.mp4');
	await reel.preparer('videos', 'dossier');
	film('smptebars', 3, reel.chemin('autre.mp4'));
	renameSync(reel.chemin('autre.mp4'), reel.chemin('videos/film/autre.mp4'));
	reel.vieillir('videos/film/autre.mp4');
	const [{ id: video }] = await reel.agir<'videos'>({ type: 'videos' });
	const { source } = (await reel.agir<'video'>({ type: 'video', video })).fiche;
	await page.goto(`${reel.adresse}/#/videos`);

	const ia = await brancher(reel);
	try {
		const agir = async (action: object) => {
			const [faite] = (await ia.outil('agir', { quoi: 'Essai', actions: [action] })).actions;
			expect(faite.fait, faite.refus).toBe(true);
		};
		await agir({ type: 'monter', video });
		await agir({ type: 'ajouter_au_montage', video, ajouts: [{ type: 'fichier', source, chemin: 'film/autre.mp4' }], copier: false, a_s: 10, remplace: null });
		await expect.poll(async () => (await ia.outil('lire_montage', { video })).plans?.length, { timeout: 30_000 }).toBe(2);

		// Loin dans le premier plan, puis sur le suivant : le décodeur saute, et la bonne image doit sortir.
		const voulus = [{ instant: 1, fichier: 'semis.mp4', image: 30 }, { instant: 8.5, fichier: 'semis.mp4', image: 255 }, { instant: 10.5, fichier: 'autre.mp4', image: 15 }];
		const planche = await ia.outil('voir_montage', { video, instants: voulus.map((v) => v.instant) });
		expect(planche.instants).toEqual([1, 8.5, 10.5]);
		expect(taille(planche.image)).toBe(`${3 * L + 2 * BANDE},${H + BANDE}`);
		const sources = voulus.map((v) => points(reel.chemin(`videos/film/${v.fichier}`), `select='eq(n,${v.image})',`));
		const cases = voulus.map((_, i) => points(planche.image, `crop=${L}:${H}:${i * (L + BANDE)}:0,`));
		const ecarts = cases.map((une) => sources.map((source) => psnr(une, source)));
		console.log(`planche : ${ecarts.map((ligne, i) => ligne[i]!.toFixed(1)).join(', ')} dB`);
		for (const [i, ligne] of ecarts.entries()) {
			expect(ligne[i]).toBeGreaterThanOrEqual(30);
			expect(Math.max(...ligne.filter((_, autre) => autre !== i))).toBeLessThan(25);
		}

		const seule = await ia.outil('voir_montage', { video, instants: [8.5] });
		expect(taille(seule.image)).toBe('1080,1920');
		expect(psnr(points(seule.image, `scale=${L}:${H}:flags=area,`), sources[1]!)).toBeGreaterThanOrEqual(28);
		mkdirSync('.cache/essais/reel-editeur-ia', { recursive: true });
		copyFileSync(planche.image, '.cache/essais/reel-editeur-ia/planche.jpg');
		copyFileSync(seule.image, '.cache/essais/reel-editeur-ia/image.jpg');
	} finally {
		ia.fermer();
	}
});

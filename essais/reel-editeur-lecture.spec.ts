// Ce que la personne attend du lecteur d'un montage, mesuré sur les écrans construits : la cadence, et le temps d'un saut. À part : npm run ecran:charge.
import { execFileSync } from 'node:child_process';
import { mkdirSync } from 'node:fs';
import { expect } from '@playwright/test';
import { test } from './vraiBanc.ts';

test.use({ profil: 'release' });
const DUREE_S = 12;
type Releve = { images: { t: number; vue: number }[]; /** Le dernier appui : ce qui est peint ensuite lui répond. */ clic: number };

test('un plan de 1080 par 1920 se lit à sa cadence, et un saut montre son image en moins de 100 ms @charge', async ({ page, reel }) => {
	test.setTimeout(180_000);
	mkdirSync(reel.chemin('Films/Semis'), { recursive: true });
	// Le débit d'un téléphone. Du grain : sans lui, deux images de suite se ressembleraient là où on les compare.
	execFileSync('ffmpeg', ['-v', 'error', '-nostdin', '-y', '-f', 'lavfi', '-i', `testsrc2=s=1080x1920:r=30:d=${DUREE_S},noise=alls=20:allf=t`, '-f', 'lavfi', '-i', `sine=d=${DUREE_S}`, '-c:v', 'libx264', '-preset', 'ultrafast', '-b:v', '16M', '-maxrate', '16M', '-bufsize', '16M', '-pix_fmt', 'yuv420p', '-c:a', 'aac', '-shortest', reel.chemin('Films/Semis/montage.mp4')]);
	reel.vieillir('Films/Semis/montage.mp4');
	await reel.preparer('Films', 'dossier');
	const video = await reel.id('Semis');
	await reel.agir<'monter'>({ type: 'monter', video });
	// Chaque image peinte, reconnue à un trait de pixels : la même repeinte ne compte pas.
	await page.addInitScript(() => {
		const images: Releve['images'] = [];
		Object.assign(window, { images, clic: 0 });
		addEventListener('pointerdown', () => { images.length = 0; Object.assign(window, { clic: performance.now() }); }, true);
		const { drawArrays } = WebGL2RenderingContext.prototype;
		const pixels = new Uint8Array(4 * 256);
		WebGL2RenderingContext.prototype.drawArrays = function (...args) {
			drawArrays.apply(this, args);
			if (this.getParameter(this.FRAMEBUFFER_BINDING) !== null) return;
			this.readPixels(Math.floor(this.drawingBufferWidth / 2), 0, 1, 256, this.RGBA, this.UNSIGNED_BYTE, pixels);
			const vue = pixels.reduce((somme, octet) => (somme * 31 + octet) % 1_000_003, 7);
			if (images.at(-1)?.vue !== vue) images.push({ t: performance.now(), vue });
			if (images.length > 5000) images.splice(0, 1000);
		};
	});
	await page.goto(`${reel.adresse}/#/montage/${video}`);
	await expect.poll(async () => { const lu = await reel.agir<'lire_montage'>({ type: 'lire_montage', video }); return lu.type === 'ouvert' ? lu.vu.a_preparer : null; }, { timeout: 60_000 }).toBe(0);
	await expect(page.locator('.morceau.plan')).toHaveCount(1);
	const regle = (await page.locator('.pistes-montage .graduations').boundingBox())!;
	const plan = (await page.locator('.morceau.plan').boundingBox())!;
	await expect.poll(() => page.evaluate(() => (window as unknown as Releve).images.length)).toBeGreaterThan(0);
	await page.waitForTimeout(1000);

	const sauts: number[] = [];
	for (const t of [7, 2.5, 10, 4.2, 9.1, 1.3, 6, 11]) {
		await page.mouse.click(plan.x + (t / DUREE_S) * plan.width, regle.y + regle.height / 2);
		await expect.poll(() => page.evaluate(() => (window as unknown as Releve).images.length)).toBeGreaterThan(0);
		sauts.push(await page.evaluate(() => { const { images, clic } = window as unknown as Releve; return images[0].t - clic; }));
		await page.waitForTimeout(300);
	}
	await page.mouse.click(plan.x + 1, regle.y + regle.height / 2);
	await page.waitForTimeout(500);
	await page.evaluate(() => { (window as unknown as Releve).images.length = 0; });
	await page.getByRole('button', { name: 'Lire', exact: true }).click();
	await expect(page.getByRole('button', { name: 'Pause', exact: true })).toBeVisible();
	await page.waitForTimeout(6000);
	const instants = await page.evaluate(() => (window as unknown as Releve).images.map(({ t }) => t));
	const cadence = ((instants.length - 1) * 1000) / (instants.at(-1)! - instants[0]);
	const trous = instants.slice(1).map((t, rang) => t - instants[rang]);
	console.table({ 'images par seconde': Math.round(cadence * 10) / 10, 'plus long trou (ms)': Math.round(Math.max(...trous)), 'saut, au milieu (ms)': Math.round(sauts.toSorted((une, autre) => une - autre)[4]), 'saut, au pire (ms)': Math.round(Math.max(...sauts)) });
	expect(cadence).toBeGreaterThan(28);
	expect(sauts.toSorted((une, autre) => une - autre)[4]).toBeLessThan(100);
});

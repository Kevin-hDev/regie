// Chaque transition, peinte par son vrai code : au départ l'image d'avant, à l'arrivée celle d'après, entre les deux ni l'une ni l'autre.
import { expect, test } from './page.ts';

test('chaque transition part de l’image d’avant, arrive sur celle d’après et les mêle entre les deux', async ({ page }) => {
	// Cinquante programmes à compiler sur une carte graphique imitée par le processeur.
	test.setTimeout(120_000);
	await page.goto('/planche.html');
	const mesures = await page.evaluate(async () => {
		const charger = (chemin: string) => import(chemin);
		const [{ transitions }, { porterExemple }, { TABLE }] = await Promise.all(['/montage/transitions.ts', '/montage/vignettes.ts', '/montage/transitions/table.ts'].map(charger));
		// Debout et couché : les formes rondes dépendent des proportions.
		return [[108, 192], [192, 108]].flatMap(([l, h]) => {
			const gl = new OffscreenCanvas(l, h).getContext('webgl2', { alpha: false })!;
			gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
			gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([0, 0, 1, 0, 0, 1, 1, 1]), gl.STATIC_DRAW);
			gl.enableVertexAttribArray(0);
			gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
			const [avant, apres] = [porterExemple(gl, 0, l, h), porterExemple(gl, 1, l, h)];
			const lire = (cadre: WebGLFramebuffer | null) => {
				const points = new Uint8Array(l * h * 4);
				gl.bindFramebuffer(gl.FRAMEBUFFER, cadre);
				gl.readPixels(0, 0, l, h, gl.RGBA, gl.UNSIGNED_BYTE, points);
				return points;
			};
			const ecart = (a: Uint8Array, b: Uint8Array) => a.reduce((somme, v, i) => somme + Math.abs(v - b[i]), 0) / (l * h * 3);
			const [a, b] = [lire(avant.cadre), lire(apres.cadre)];
			const passages = transitions(gl);
			return Object.keys(TABLE).map((sorte) => {
				const peinte = (part: number) => {
					gl.bindFramebuffer(gl.FRAMEBUFFER, null);
					passages.meler(sorte, part, avant, apres, 1);
					return lire(null);
				};
				const [debut, milieu, fin] = [peinte(0), peinte(0.5), peinte(1)];
				return { sorte: `${sorte} ${l}×${h}`, depart: ecart(debut, a), arrivee: ecart(fin, b), loin: Math.min(ecart(milieu, a), ecart(milieu, b)), erreur: gl.getError() };
			});
		});
	});
	expect(mesures.length).toBeGreaterThanOrEqual(80);
	expect(mesures.filter(({ depart, arrivee, loin, erreur }) => depart > 1 || arrivee > 1 || loin < 4 || erreur !== 0)).toEqual([]);
});

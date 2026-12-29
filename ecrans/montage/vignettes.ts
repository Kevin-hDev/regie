// Les vignettes du volet : deux images d'exemple dessinées ici, mêlées par le vrai code des transitions sur un seul contexte WebGL,
// partagé parce qu'un navigateur en limite le nombre.
import type { SorteTransition } from '../plateforme/contrat/SorteTransition.ts';
import { cachee, type Cachee, type Carte } from './carte.ts';
import { transitions } from './transitions.ts';

export const COTE_VIGNETTE = 192;

/** Un ciel, un astre et deux collines : des formes assez grosses pour que chaque mouvement se lise. */
export function imageExemple(rang: 0 | 1, l: number, h: number): OffscreenCanvas {
	const [haut, bas, astre, loin, pres] = rang === 0
		? ['#3b1d6e', '#ff8a4c', '#ffe27a', '#b8406b', '#5c1f4f']
		: ['#062a4a', '#38d6c4', '#f4fbff', '#1d8a8f', '#0b4550'];
	const toile = new OffscreenCanvas(l, h);
	const c = toile.getContext('2d')!;
	const ciel = c.createLinearGradient(0, 0, 0, h);
	ciel.addColorStop(0, haut);
	ciel.addColorStop(0.8, bas);
	c.fillStyle = ciel;
	c.fillRect(0, 0, l, h);
	c.fillStyle = astre;
	c.beginPath();
	c.arc(l * (rang === 0 ? 0.68 : 0.3), h * 0.3, Math.min(l, h) * 0.17, 0, 2 * Math.PI);
	c.fill();
	for (const [teinte, base, creux] of [[loin, 0.66, rang === 0 ? 0.25 : 0.75], [pres, 0.82, rang === 0 ? 0.72 : 0.2]] as const) {
		c.fillStyle = teinte;
		c.beginPath();
		c.moveTo(0, h);
		c.lineTo(0, h * base);
		c.quadraticCurveTo(l * creux, h * (base - 0.3), l, h * (base + 0.04));
		c.lineTo(l, h);
		c.fill();
	}
	return toile;
}

/** Une image d'exemple sur la carte, rangée comme une image qu'on y aurait peinte : sa première ligne est en bas. */
export function porterExemple(gl: Carte, rang: 0 | 1, l: number, h: number): Cachee {
	const portee = cachee(gl, l, h);
	gl.bindTexture(gl.TEXTURE_2D, portee.dessus);
	gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, true);
	gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, gl.RGBA, gl.UNSIGNED_BYTE, imageExemple(rang, l, h));
	gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, false);
	return portee;
}

function ouvrir() {
	const toile = new OffscreenCanvas(COTE_VIGNETTE, COTE_VIGNETTE);
	const gl = toile.getContext('webgl2', { alpha: false, antialias: false }) as Carte | null;
	if (gl === null || gl.isContextLost()) return null;
	gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
	gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([0, 0, 1, 0, 0, 1, 1, 1]), gl.STATIC_DRAW);
	gl.enableVertexAttribArray(0);
	gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
	const [avant, apres] = [porterExemple(gl, 0, COTE_VIGNETTE, COTE_VIGNETTE), porterExemple(gl, 1, COTE_VIGNETTE, COTE_VIGNETTE)];
	gl.bindFramebuffer(gl.FRAMEBUFFER, null);
	return { toile, gl, avant, apres, passages: transitions(gl) };
}

let atelier: ReturnType<typeof ouvrir> = null;

/** Peint `sorte` à `part` de sa course dans `dans`. Sans carte graphique, la vignette reste vide : son nom suffit. */
export function peindreVignette(sorte: SorteTransition, part: number, dans: HTMLCanvasElement): void {
	if (atelier === null || atelier.gl.isContextLost()) atelier = ouvrir();
	if (atelier === null) return;
	atelier.passages.meler(sorte, part, atelier.avant, atelier.apres, 1);
	dans.getContext('2d')!.drawImage(atelier.toile, 0, 0);
}

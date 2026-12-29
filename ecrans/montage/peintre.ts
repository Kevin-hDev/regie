// Le seul endroit qui dessine un montage : l'aperçu, l'export et les images pour une IA passent par lui, sur la carte graphique.
import type { Fond } from '../plateforme/contrat/Fond.ts';
import type { Couche } from './couches.ts';

export type Image = VideoFrame | ImageBitmap;
export type Peintre = {
	peindre: (fond: Fond, couches: { couche: Couche; image: Image }[]) => void;
	/** Ce qui vient d'être peint, la première ligne d'abord : `rgba`, 4 octets par point, ou `nv12`, 1,5. */
	lire: (format: 'rgba' | 'nv12', dans: Uint8Array) => void;
	fermer: () => void;
};

// `sens` à -1 range l'image la tête en bas : c'est l'ordre dans lequel readPixels rend la première ligne d'abord.
const PLACER = `#version 300 es
in vec2 coin; uniform vec4 coupe; uniform mat3x2 matrice; uniform vec2 cadre; uniform float sens; out vec2 uv;
void main() {
	uv = coupe.xy + coin * coupe.zw;
	vec2 part = matrice * vec3(coin - .5, 1) / cadre;
	gl_Position = vec4(part.x * 2. - 1., (1. - part.y * 2.) * sens, 0, 1);
}`;
const COLORER = `#version 300 es
precision highp float; in vec2 uv; uniform sampler2D image; uniform float opacite; out vec4 couleur;
void main() { couleur = texture(image, uv) * opacite; }`;
// Quatre octets de NV12 par point : d'abord la lumière, puis les couleurs, une moyenne de 2 × 2 points (BT.709, plage limitée).
const SERRER = `#version 300 es
precision highp float; uniform sampler2D image; uniform int haut; out vec4 couleur;
vec3 point(int x, int y) { return texelFetch(image, ivec2(x, y), 0).rgb; }
float lumiere(int x, int y) { return 16. / 255. + dot(point(x, y), vec3(.182586, .614231, .062007)); }
vec2 teinte(int x, int y) {
	vec3 m = (point(x, y) + point(x + 1, y) + point(x, y + 1) + point(x + 1, y + 1)) * .25;
	return 128. / 255. + vec2(dot(m, vec3(-.100644, -.338572, .439216)), dot(m, vec3(.439216, -.398942, -.040274)));
}
void main() {
	ivec2 q = ivec2(gl_FragCoord.xy); int x = q.x * 4;
	if (q.y < haut) couleur = vec4(lumiere(x, q.y), lumiere(x + 1, q.y), lumiere(x + 2, q.y), lumiere(x + 3, q.y));
	else { int y = (q.y - haut) * 2; couleur = vec4(teinte(x, y), teinte(x + 2, y)); }
}`;

type Carte = WebGL2RenderingContext;

function programme(gl: Carte, points: string): { p: WebGLProgram; u: (nom: string) => WebGLUniformLocation | null } {
	const p = gl.createProgram();
	for (const [sorte, texte] of [[gl.VERTEX_SHADER, PLACER], [gl.FRAGMENT_SHADER, points]] as const) {
		const morceau = gl.createShader(sorte)!;
		gl.shaderSource(morceau, texte);
		gl.compileShader(morceau);
		gl.attachShader(p, morceau);
		gl.deleteShader(morceau);
	}
	gl.bindAttribLocation(p, 0, 'coin');
	gl.linkProgram(p);
	if (!gl.getProgramParameter(p, gl.LINK_STATUS)) throw new Error(`Dessin impossible : ${gl.getProgramInfoLog(p)}`);
	return { p, u: (nom) => gl.getUniformLocation(p, nom) };
}

function texture(gl: Carte): WebGLTexture {
	const rendue = gl.createTexture();
	gl.bindTexture(gl.TEXTURE_2D, rendue);
	for (const [cle, valeur] of [[gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]]) gl.texParameteri(gl.TEXTURE_2D, cle, valeur);
	return rendue;
}

/** Une image qu'on peint sans la montrer, pour la relire. */
function cachee(gl: Carte, l: number, h: number) {
	const dessus = texture(gl);
	gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, l, h, 0, gl.RGBA, gl.UNSIGNED_BYTE, null);
	const cadre = gl.createFramebuffer();
	gl.bindFramebuffer(gl.FRAMEBUFFER, cadre);
	gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, dessus, 0);
	return { dessus, cadre, lacher: () => { gl.deleteFramebuffer(cadre); gl.deleteTexture(dessus); } };
}

/** `toile` garde la taille qu'on lui donne : c'est celle du cadre, à changer avant de peindre. */
export function peintre(toile: HTMLCanvasElement | OffscreenCanvas): Peintre {
	const gl = toile.getContext('webgl2', { alpha: false, antialias: false }) as Carte | null;
	if (gl === null || gl.isContextLost()) throw new Error('La carte graphique ne répond pas');
	const [placer, serrer] = [programme(gl, COLORER), programme(gl, SERRER)];
	const u = { coupe: placer.u('coupe'), matrice: placer.u('matrice'), cadre: placer.u('cadre'), sens: placer.u('sens'), opacite: placer.u('opacite') };
	const coins = gl.createBuffer();
	gl.bindBuffer(gl.ARRAY_BUFFER, coins);
	gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([0, 0, 1, 0, 0, 1, 1, 1]), gl.STATIC_DRAW);
	gl.enableVertexAttribArray(0);
	gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
	gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);

	/** Une par couche, avec l'image qu'elle porte : une photo ne remonte pas sur la carte à chaque image. */
	const portees: { dessus: WebGLTexture; image: Image }[] = [];
	let peint: { fond: Fond; couches: Couche[] } = { fond: 'noir', couches: [] };

	function porter(rang: number, image: Image): void {
		if (portees[rang]?.image === image) return;
		const dessus = portees[rang]?.dessus ?? texture(gl!);
		gl!.bindTexture(gl!.TEXTURE_2D, dessus);
		gl!.texImage2D(gl!.TEXTURE_2D, 0, gl!.RGBA8, gl!.RGBA, gl!.UNSIGNED_BYTE, image);
		// Une photo peut faire sept fois la largeur du cadre : réduite d'un coup, ses détails clignotent en escaliers.
		const photo = image instanceof ImageBitmap;
		if (photo) gl!.generateMipmap(gl!.TEXTURE_2D);
		gl!.texParameteri(gl!.TEXTURE_2D, gl!.TEXTURE_MIN_FILTER, photo ? gl!.LINEAR_MIPMAP_LINEAR : gl!.LINEAR);
		portees[rang] = { dessus, image };
	}
	function dessiner(vers: WebGLFramebuffer | null, sens: 1 | -1): void {
		const { width: l, height: h } = toile;
		gl!.bindFramebuffer(gl!.FRAMEBUFFER, vers);
		gl!.viewport(0, 0, l, h);
		const clair = peint.fond === 'blanc' ? 1 : 0;
		gl!.clearColor(clair, clair, clair, 1);
		gl!.clear(gl!.COLOR_BUFFER_BIT);
		gl!.useProgram(placer.p);
		gl!.enable(gl!.BLEND);
		gl!.uniform2f(u.cadre, l, h);
		gl!.uniform1f(u.sens, sens);
		for (const [rang, { coupe, matrice, opacite }] of peint.couches.entries()) {
			gl!.bindTexture(gl!.TEXTURE_2D, portees[rang].dessus);
			gl!.uniform4f(u.coupe, coupe.x, coupe.y, coupe.l, coupe.h);
			gl!.uniformMatrix3x2fv(u.matrice, false, matrice);
			gl!.uniform1f(u.opacite, opacite);
			gl!.drawArrays(gl!.TRIANGLE_STRIP, 0, 4);
		}
	}
	/** Une carte graphique qui a lâché ne dessine plus rien, sans une erreur : l'image resterait noire. */
	const verifier = () => { if (gl.isContextLost()) throw new Error('La carte graphique ne répond plus'); };

	return {
		peindre: (fond, couches) => {
			for (const [rang, { image }] of couches.entries()) porter(rang, image);
			peint = { fond, couches: couches.map(({ couche }) => couche) };
			dessiner(null, 1);
			verifier();
		},
		// Repeint à part, avec les images déjà sur la carte : ce qui est à l'écran s'efface dès qu'il est montré.
		lire: (format, dans) => {
			const { width: l, height: h } = toile;
			const [large, haut] = format === 'rgba' ? [l, h] : [l / 4, h * 1.5];
			if (!Number.isInteger(large) || h % 2 !== 0 || dans.length !== large * haut * 4) throw new RangeError(`Image ${format} de ${l} × ${h} : ${dans.length} octets`);
			const scene = cachee(gl, l, h);
			const sortie = format === 'rgba' ? scene : cachee(gl, large, haut);
			dessiner(scene.cadre, -1);
			if (format === 'nv12') {
				gl.bindFramebuffer(gl.FRAMEBUFFER, sortie.cadre);
				gl.viewport(0, 0, large, haut);
				gl.useProgram(serrer.p);
				gl.disable(gl.BLEND);
				gl.bindTexture(gl.TEXTURE_2D, scene.dessus);
				gl.uniform1i(serrer.u('haut'), h);
				gl.uniformMatrix3x2fv(serrer.u('matrice'), false, [1, 0, 0, 1, 0.5, 0.5]);
				gl.uniform2f(serrer.u('cadre'), 1, 1);
				gl.uniform1f(serrer.u('sens'), 1);
				gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
			}
			gl.readPixels(0, 0, large, haut, gl.RGBA, gl.UNSIGNED_BYTE, dans);
			scene.lacher();
			sortie.lacher();
			verifier();
		},
		fermer: () => {
			for (const { dessus } of portees.splice(0)) gl.deleteTexture(dessus);
			gl.deleteBuffer(coins);
			for (const { p } of [placer, serrer]) gl.deleteProgram(p);
			peint = { fond: 'noir', couches: [] };
		},
	};
}

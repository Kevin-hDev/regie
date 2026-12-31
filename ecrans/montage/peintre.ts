// Le seul endroit qui dessine un montage : l'aperçu, l'export et les images pour une IA passent par lui, sur la carte graphique.
import type { Fond } from '../plateforme/contrat/Fond.ts';
import { cachee, lacher, programme, texture, type Cachee, type Carte } from './carte.ts';
import type { Couche } from './couches.ts';
import { REGLER, reglages } from './couleurs.ts';
import { serreur } from './nv12.ts';
import { textesPeints } from './textesPeints.ts';
import { transitions } from './transitions.ts';

export type Image = VideoFrame | ImageBitmap;
/** `image` : null pour un texte, et pour un média qui n'a rien à montrer. */
export type APeindre = { couche: Couche; image: Image | null };
export type Peintre = {
	peindre: (fond: Fond, couches: APeindre[]) => void;
	/** Ce qui vient d'être peint, la première ligne d'abord : `rgba`, 4 octets par point, ou `nv12`, 1,5. */
	lire: (format: 'rgba' | 'nv12', dans: Uint8Array) => void;
	fermer: () => void;
};

// Les couleurs arrivent déjà mêlées à leur opacité : on l'en sort le temps de les régler.
// Le flou lit autour de chaque point, en spirale, de moins en moins fort vers le bord. Ses pentes se prennent avant la boucle : avec
// `texture` dedans, Windows (DirectX) joue la boucle même sans flou, et une image demande 262 ms au lieu de 3.
const COLORER = `uniform sampler2D image; uniform float opacite; uniform vec2 flou;
${REGLER}
vec4 brouiller(vec2 dx, vec2 dy) {
	vec4 somme = vec4(0); float poids = 0.;
	for (float n = .5; n < 96.; n++) {
		float loin = sqrt(n / 96.), pese = exp(-3. * loin * loin);
		somme += pese * textureGrad(image, uv + flou * loin * vec2(cos(n * 2.39996), sin(n * 2.39996)), dx, dy);
		poids += pese;
	}
	return somme / poids;
}
void main() {
	couleur = flou == vec2(0) ? texture(image, uv) : brouiller(dFdx(uv), dFdy(uv));
	if (couleurs != vec3(0) && couleur.a > 0.) couleur.rgb = regler(couleur.rgb / couleur.a) * couleur.a;
	couleur *= opacite;
}`;

/** Le rayon d'un flou à son plus fort, en part du petit côté du cadre. */
const FLOU = 0.03;

/** `toile` garde la taille qu'on lui donne : c'est celle du cadre, à changer avant de peindre. */
export function peintre(toile: HTMLCanvasElement | OffscreenCanvas): Peintre {
	const gl = toile.getContext('webgl2', { alpha: false, antialias: false }) as Carte | null;
	if (gl === null || gl.isContextLost()) throw new Error('La carte graphique ne répond pas');
	const placer = programme(gl, COLORER);
	const [nv12, textes, passages] = [serreur(gl), textesPeints(gl), transitions(gl)];
	const coins = gl.createBuffer();
	gl.bindBuffer(gl.ARRAY_BUFFER, coins);
	gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([0, 0, 1, 0, 0, 1, 1, 1]), gl.STATIC_DRAW);
	gl.enableVertexAttribArray(0);
	gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
	gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);

	/** Celles de la dernière peinture : une photo ne remonte pas sur la carte à chaque image. */
	let portees = new Map<Image, WebGLTexture>();
	/** Les deux plans d'une transition, chacun entier. Gardés d'une image à l'autre. */
	let plans: [Cachee, Cachee] | null = null;
	let peint: { fond: Fond; couches: { couche: Couche; dessus: WebGLTexture | null }[] } = { fond: 'noir', couches: [] };

	function porter(voulues: Set<Image>): void {
		const libres = [...portees].filter(([image]) => !voulues.has(image)).map(([, dessus]) => dessus);
		portees = new Map([...voulues].map((image) => [image, portees.get(image) ?? charger(image, libres.pop() ?? texture(gl!))]));
		for (const dessus of libres) gl!.deleteTexture(dessus);
	}
	function charger(image: Image, dessus: WebGLTexture): WebGLTexture {
		gl!.bindTexture(gl!.TEXTURE_2D, dessus);
		gl!.texImage2D(gl!.TEXTURE_2D, 0, gl!.RGBA8, gl!.RGBA, gl!.UNSIGNED_BYTE, image);
		// Une photo peut faire sept fois la largeur du cadre : réduite d'un coup, ses détails clignotent en escaliers.
		const photo = image instanceof ImageBitmap;
		if (photo) gl!.generateMipmap(gl!.TEXTURE_2D);
		gl!.texParameteri(gl!.TEXTURE_2D, gl!.TEXTURE_MIN_FILTER, photo ? gl!.LINEAR_MIPMAP_LINEAR : gl!.LINEAR);
		return dessus;
	}

	function viser(vers: WebGLFramebuffer | null): void {
		gl!.bindFramebuffer(gl!.FRAMEBUFFER, vers);
		gl!.viewport(0, 0, toile.width, toile.height);
	}
	function vider(): void {
		const clair = peint.fond === 'blanc' ? 1 : 0;
		gl!.clearColor(clair, clair, clair, 1);
		gl!.clear(gl!.COLOR_BUFFER_BIT);
	}
	function poser(couches: typeof peint.couches, sens: 1 | -1): void {
		const cadre = { l: toile.width, h: toile.height };
		for (const { couche, dessus } of couches) {
			const { dessus: sienne, matrice, coupe: { x, y, l, h } } = couche.sorte === 'texte' ? textes.prendre(couche, cadre) : { ...couche, dessus };
			if (sienne === null) continue;
			gl!.useProgram(placer.p);
			gl!.enable(gl!.BLEND);
			gl!.bindTexture(gl!.TEXTURE_2D, sienne);
			gl!.uniform2f(placer.u('cadre'), cadre.l, cadre.h);
			gl!.uniform1f(placer.u('sens'), sens);
			gl!.uniform4f(placer.u('coupe'), x, y, l, h);
			gl!.uniformMatrix3x2fv(placer.u('matrice'), false, matrice);
			gl!.uniform1f(placer.u('opacite'), couche.opacite);
			const rayon = (couche.flou ?? 0) * FLOU * Math.min(cadre.l, cadre.h);
			gl!.uniform2f(placer.u('flou'), (rayon * l) / Math.hypot(matrice[0], matrice[1]), (rayon * h) / Math.hypot(matrice[2], matrice[3]));
			gl!.uniform3f(placer.u('couleurs'), ...reglages(couche.sorte === 'texte' ? null : couche.couleurs));
			gl!.drawArrays(gl!.TRIANGLE_STRIP, 0, 4);
		}
	}
	function dessiner(vers: WebGLFramebuffer | null, sens: 1 | -1): void {
		const [bas, haut, ...reste] = peint.couches;
		const passage = haut?.couche.sorte === 'image' ? haut.couche.passage : null;
		if (passage === null) {
			viser(vers);
			vider();
			poser(peint.couches, sens);
			return;
		}
		const { width: l, height: h } = toile;
		if (plans?.[0].l !== l || plans[0].h !== h) {
			plans?.forEach((un) => lacher(gl!, un));
			plans = [cachee(gl!, l, h), cachee(gl!, l, h)];
		}
		for (const [rang, un] of [bas, haut].entries()) {
			viser(plans[rang].cadre);
			vider();
			poser([un], 1);
		}
		viser(vers);
		passages.meler(passage.sorte, passage.part, plans[0], plans[1], sens);
		poser(reste, sens);
	}
	/** Une carte graphique qui a lâché ne dessine plus rien, sans une erreur : l'image resterait noire. */
	const verifier = () => { if (gl.isContextLost()) throw new Error('La carte graphique ne répond plus'); };

	return {
		peindre: (fond, couches) => {
			porter(new Set(couches.flatMap(({ image }) => image ?? [])));
			peint = { fond, couches: couches.map(({ couche, image }) => ({ couche, dessus: image && portees.get(image)! })) };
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
			if (format === 'nv12') nv12.serrer(scene, sortie);
			gl.bindFramebuffer(gl.FRAMEBUFFER, sortie.cadre);
			gl.readPixels(0, 0, large, haut, gl.RGBA, gl.UNSIGNED_BYTE, dans);
			for (const une of new Set([scene, sortie])) lacher(gl, une);
			verifier();
		},
		fermer: () => {
			for (const dessus of portees.values()) gl.deleteTexture(dessus);
			portees.clear();
			plans?.forEach((un) => lacher(gl, un));
			for (const un of [nv12, textes, passages]) un.fermer();
			gl.deleteBuffer(coins);
			gl.deleteProgram(placer.p);
			[plans, peint] = [null, { fond: 'noir', couches: [] }];
		},
	};
}

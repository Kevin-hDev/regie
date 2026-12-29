// Les six transitions. Leur code vient de gl-transitions, recopié tel quel avec sa licence (`transitions/`) : ici, on le branche et on le règle.
import type { SorteTransition } from '../plateforme/contrat/SorteTransition.ts';
import { couvrir, programme, type Cachee, type Carte, type Programme } from './carte.ts';
import cercle from './transitions/CircleOpen.glsl?raw';
import flou from './transitions/DefocusBlur.glsl?raw';
import glisser from './transitions/Directional.glsl?raw';
import volet from './transitions/DirectionalWipe.glsl?raw';
import fondu from './transitions/Fade.glsl?raw';
import zoom from './transitions/SimpleZoom.glsl?raw';

/** `rond` : la forme garde ses proportions. Ce code compte en part du cadre : un cercle y serait un œuf dans une vidéo debout. */
const SORTES: Record<SorteTransition, { points: string; reglages: Record<string, number[]>; rond?: true }> = {
	fondu: { points: fondu, reglages: {} },
	glisser: { points: glisser, reglages: { direction: [1, 0] } },
	volet: { points: volet, reglages: { direction: [-1, 0], smoothness: [0.01] } },
	zoom: { points: zoom, reglages: { zoom_quickness: [0.8], center: [0.5, 0.5] } },
	flou: { points: flou, reglages: { blurSize: [0.02] }, rond: true },
	cercle: { points: cercle, reglages: { smoothness: [0.02], opening: [1], center: [0.5, 0.5] }, rond: true },
};

const brancher = (points: string) => `uniform float progress; uniform sampler2D avant, apres; uniform vec2 proportions;
vec4 getFromColor(vec2 p) { return texture(avant, (p - .5) / proportions + .5); }
vec4 getToColor(vec2 p) { return texture(apres, (p - .5) / proportions + .5); }
${points}
void main() { couleur = transition((uv - .5) * proportions + .5); }`;

export type Transitions = { /** `part` : de 0, tout `avant`, à 1, tout `apres`. Couvre ce qui est déjà peint. */ meler: (sorte: SorteTransition, part: number, avant: Cachee, apres: Cachee, sens: 1 | -1) => void; fermer: () => void };
export function transitions(gl: Carte): Transitions {
	const pretes = new Map<SorteTransition, Programme>();
	return {
		meler: (sorte, part, avant, apres, sens) => {
			const { points, reglages, rond } = SORTES[sorte];
			const prete = pretes.get(sorte) ?? programme(gl, brancher(points));
			pretes.set(sorte, prete);
			gl.useProgram(prete.p);
			gl.disable(gl.BLEND);
			for (const [rang, [nom, { dessus }]] of ([['avant', avant], ['apres', apres]] as const).entries()) {
				gl.activeTexture(gl.TEXTURE0 + rang);
				gl.bindTexture(gl.TEXTURE_2D, dessus);
				gl.uniform1i(prete.u(nom), rang);
			}
			gl.activeTexture(gl.TEXTURE0);
			gl.uniform1f(prete.u('progress'), part);
			// La diagonale garde sa longueur : la forme atteint les coins au même moment.
			const diagonale = Math.hypot(avant.l, avant.h) / Math.SQRT2;
			gl.uniform2f(prete.u('proportions'), rond ? avant.l / diagonale : 1, rond ? avant.h / diagonale : 1);
			for (const [nom, valeurs] of Object.entries(reglages)) {
				if (valeurs.length === 2) gl.uniform2fv(prete.u(nom), valeurs); else gl.uniform1f(prete.u(nom), valeurs[0]);
			}
			couvrir(gl, prete, sens, true);
		},
		fermer: () => { for (const { p } of pretes.values()) gl.deleteProgram(p); pretes.clear(); },
	};
}

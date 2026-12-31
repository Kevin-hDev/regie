/// <reference types="vite/client" />
// Branche le code de chaque transition (`transitions/*.glsl`) et la règle d'après `transitions/table.ts`. Les fichiers qui portent un
// auteur viennent de gl-transitions, recopiés tels quels sous sa licence ; les autres sont écrits ici.
import type { SorteTransition } from '../plateforme/contrat/SorteTransition.ts';
import { couvrir, programme, type Cachee, type Carte, type Programme } from './carte.ts';
import { TABLE } from './transitions/table.ts';

const CODES = import.meta.glob<string>('./transitions/*.glsl', { query: '?raw', import: 'default', eager: true });
const code = (nom: string) => CODES[`./transitions/${nom}.glsl`];

// `textureLod`, pour les boucles de certaines : voir le flou de `peintre.ts`. Les deux plans n'ont qu'une taille, l'image est la même.
const brancher = (points: string) => `uniform float progress; uniform sampler2D avant, apres; uniform vec2 proportions;
vec4 getFromColor(vec2 p) { return textureLod(avant, (p - .5) / proportions + .5, 0.); }
vec4 getToColor(vec2 p) { return textureLod(apres, (p - .5) / proportions + .5, 0.); }
${code('commun')}
${points}
void main() { couleur = transition((uv - .5) * proportions + .5); }`;

export type Transitions = { /** `part` : de 0, tout `avant`, à 1, tout `apres`. Couvre ce qui est déjà peint. */ meler: (sorte: SorteTransition, part: number, avant: Cachee, apres: Cachee, sens: 1 | -1) => void; fermer: () => void };
export function transitions(gl: Carte): Transitions {
	/** Un programme par fichier : les sortes qui partagent un code ne diffèrent que par leurs réglages. */
	const prets = new Map<string, Programme>();
	return {
		meler: (sorte, part, avant, apres, sens) => {
			const { code: nom = sorte, reglages = {}, rond } = TABLE[sorte];
			const pret = prets.get(nom) ?? programme(gl, brancher(code(nom)));
			prets.set(nom, pret);
			gl.useProgram(pret.p);
			gl.disable(gl.BLEND);
			for (const [rang, [image, { dessus }]] of ([['avant', avant], ['apres', apres]] as const).entries()) {
				gl.activeTexture(gl.TEXTURE0 + rang);
				gl.bindTexture(gl.TEXTURE_2D, dessus);
				gl.uniform1i(pret.u(image), rang);
			}
			gl.activeTexture(gl.TEXTURE0);
			gl.uniform1f(pret.u('progress'), part);
			// La diagonale garde sa longueur : la forme atteint les coins au même moment.
			const diagonale = Math.hypot(avant.l, avant.h) / Math.SQRT2;
			gl.uniform2f(pret.u('proportions'), rond ? avant.l / diagonale : 1, rond ? avant.h / diagonale : 1);
			for (const [reglage, valeurs] of Object.entries(reglages)) {
				if (valeurs.length === 2) gl.uniform2fv(pret.u(reglage), valeurs); else gl.uniform1f(pret.u(reglage), valeurs[0]);
			}
			couvrir(gl, pret, sens, true);
		},
		fermer: () => { for (const { p } of prets.values()) gl.deleteProgram(p); prets.clear(); },
	};
}

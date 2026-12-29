// Lumière, contraste et saturation d'un plan, réglés sur la couleur qu'on voit.
import type { Couleurs } from '../plateforme/contrat/Couleurs.ts';

export const REGLER = `uniform vec3 couleurs;
vec3 regler(vec3 c) {
	c = (c - .5) * (1. + couleurs.y) + .5 + couleurs.x * .5;
	return clamp(mix(vec3(dot(c, vec3(.2126, .7152, .0722))), c, 1. + couleurs.z), 0., 1.);
}`;

/** Dans l'ordre où `regler` les lit. */
export const reglages = (couleurs: Couleurs | null): [number, number, number] => (couleurs ? [couleurs.lumiere, couleurs.contraste, couleurs.saturation] : [0, 0, 0]);

// Un pied de tomates cerises pousse le long de son tuteur, puis rougit. Trois exports : les deux premiers sont des essais.
import { C, feuille, groupe, phrase, pot, rect, rond, soleil, titre, trait } from '../dessins.mjs';
import { doux, elan, entre, melange, part } from '../temps.mjs';

const FEUILLES = [[-4, -70, -62, 92], [5, -128, 58, 104], [-6, -196, -56, 100], [4, -262, 60, 92], [-4, -322, -48, 78], [2, -372, 34, 66]];
const GRAPPES = [[62, -170, 0], [-72, -246, 0.5], [58, -316, 1]];

const grappe = (x, y, t, retard) => {
	const rouge = part(t, 4.2 + retard, 2.2);
	return [[0, 0, 23], [27, 24, 21], [-20, 32, 22], [9, 55, 19]].map(([dx, dy, r], i) => {
		const taille = elan(part(t, 2.6 + retard + i * 0.12, 0.6));
		return groupe(rond(0, 0, r, melange(rouge, '#9CC75A', C.tomate)) + rond(-r * 0.32, -r * 0.34, r * 0.2, '#ffffff66') + groupe(feuille(0, 0, -50, 12, C.tige) + feuille(0, 0, 50, 12, C.tige), { y: -r + 2 }), { x: x + dx, y: y + dy, taille });
	}).join('');
};

const pied = (t) => {
	const pousse = doux(part(t, 0, 2.6));
	return groupe([
		rect(-5, -412, 10, 432, C.bois, 5),
		trait('M0 6C-16 -90 18 -170 0 -260S6 -360 2 -404', C.tige, 11, 0.12 + 0.88 * pousse),
		...FEUILLES.map(([x, y, tour, l], i) => feuille(x, y, tour + Math.sin(t * 1.6 + i) * 3, l * elan(part(t, i * 0.34 - 0.2, 0.7)), i % 2 ? C.jeune : C.feuille)),
		...GRAPPES.map(([x, y, retard]) => grappe(x, y, t, retard)),
	].join(''), { tour: Math.sin(t * 0.9) * 0.8 });
};

const CONSEILS = [
	[['Un pot de 30 cm de haut,', 'et 6 heures de soleil.'], 0.2, 3.1],
	[['Retire les petites pousses', 'entre la tige et la feuille.'], 3.1, 6.1],
	[['Arrose au pied,', 'jamais sur les feuilles.'], 6.1, 9.4],
];

const scene = ({ duree, fond, astre, lignes, conseils }) => ({
	duree,
	fond,
	dessiner: (t) => [
		soleil(446, entre(doux(part(t, 0, duree)), 372, 326), 56, t, astre),
		rect(0, 742, 540, 218, '#E9C9A0'),
		groupe(pied(t) + pot(0, 0, 230, 156), { x: 262, y: 640 }),
		titre(lignes, t),
		...conseils.map(([texte, de, a]) => phrase(texte, t, de, a)),
	].join(''),
});

export const tomatesV1 = scene({ duree: 6, fond: '#EFE6D6', astre: '#E3B565', lignes: ['Mes tomates'], conseils: [] });
export const tomatesV2 = scene({ duree: 8, fond: '#FBE3C0', astre: C.soleil, lignes: ['Des tomates', 'au balcon'], conseils: CONSEILS.slice(0, 2) });
export const tomates = scene({ duree: 9.4, fond: '#FFE2B8', astre: C.soleil, lignes: ['Des tomates', 'cerises en pot'], conseils: CONSEILS });

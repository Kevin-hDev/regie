// Les sons d'une piste : leur bloc, et leur onde d'après les niveaux que le moteur a mesurés.
import type { Partie } from '../../../plateforme/contrat/Partie.ts';
import { ampleurDe } from '../../video/pistes/LigneVolume.tsx';
import { forceEntre, type NiveauxDuSon } from './niveaux.ts';
import type { Feuille } from './Toile.tsx';

export type SonPeint = { son: Partie; debutS: number; finS: number };

const COIN_PX = 6;
/** Une barre et le vide qui la suit. */
const [BARRE_PX, PAS_PX] = [2, 3];

/** `niveauxDe` rend null tant qu'ils ne sont pas lus. */
export const peindreSons = (sons: SonPeint[], niveauxDe: (son: Partie) => NiveauxDuSon | null) => ({ c, vue: { deS, aS }, pxParS, hauteur, trait, fond, bord }: Feuille): void => {
	const largeur = (aS - deS) * pxParS;
	for (const { son, debutS, finS } of sons) {
		if (finS <= deS || debutS >= aS) continue;
		const [x, bout] = [(debutS - deS) * pxParS, Math.max((finS - deS) * pxParS, (debutS - deS) * pxParS + 1)];
		c.beginPath();
		c.roundRect(x + 0.5, 0.5, Math.max(0.5, bout - x - 1), hauteur - 1, Math.min(COIN_PX, (bout - x) / 4));
		c.fillStyle = fond;
		c.fill();
		c.strokeStyle = bord;
		c.stroke();
		const niveaux = niveauxDe(son);
		if (niveaux === null) continue;
		const ampleur = ampleurDe(son.volume) * (hauteur - 4);
		c.fillStyle = trait;
		// Calées sur le son, les barres le suivent quand la piste défile, au lieu de scintiller. Le bord reste net des deux côtés.
		for (let ici = x + Math.max(1, Math.floor(-x / PAS_PX)) * PAS_PX; ici < Math.min(largeur, bout - PAS_PX); ici += PAS_PX) {
			const t = (ici - x) / pxParS;
			const haut = Math.max(1, forceEntre(niveaux, son, t, t + PAS_PX / pxParS) * ampleur);
			c.fillRect(ici, (hauteur - haut) / 2, BARRE_PX, haut);
		}
	}
};

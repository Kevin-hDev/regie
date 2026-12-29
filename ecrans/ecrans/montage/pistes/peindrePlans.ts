// Les plans d'une piste : leurs images côte à côte, prises au bon instant de leur fichier, ou des hachures quand il manque.
import type { Bande } from '../../../plateforme/contrat/Bande.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import type { Plan } from '../../../plateforme/contrat/Plan.ts';
import type { Feuille } from './Toile.tsx';

export type Images = { type: 'bande'; bande: Bande; image: CanvasImageSource } | { type: 'photo'; image: HTMLCanvasElement } | { type: 'rien' } | { type: 'manque' };
export type PlanPeint = { plan: Plan; debutS: number; finS: number };

const COIN_PX = 6;
const HACHURE_PX = 10;
/** Entre deux plans, pour voir la coupe quand leurs images se ressemblent. */
const ECART_PX = 1;

/** Quelle image de la bande montrer à cet instant du fichier : la dernière prise. */
export const imageDeBande = ({ pas_s, nombre }: Bande, t: number): number => Math.max(0, Math.min(nombre - 1, Math.floor(t / pas_s + 1e-6)));

function hachurer(c: CanvasRenderingContext2D, gauche: number, droite: number, hauteur: number): void {
	c.beginPath();
	// Calées sur la piste, pas sur le plan : elles ne courent pas quand il s'allonge.
	for (let x = Math.floor((gauche - hauteur) / HACHURE_PX) * HACHURE_PX; x < droite; x += HACHURE_PX) { c.moveTo(x, hauteur); c.lineTo(x + hauteur, 0); }
	c.stroke();
}

/** `imagesDe` se demande au moment de peindre, et pour ce qui se voit : le reste ne se charge pas. */
export const peindrePlans = (plans: PlanPeint[], imagesDe: (media: Id) => Images) => ({ c, vue: { deS, aS }, pxParS, hauteur, trait, fond }: Feuille): void => {
	const largeur = (aS - deS) * pxParS;
	for (const { plan, debutS, finS } of plans) {
		if (finS <= deS || debutS >= aS) continue;
		const images = imagesDe(plan.media);
		const [x, bout] = [(debutS - deS) * pxParS, (finS - deS) * pxParS];
		const [gauche, droite] = [Math.max(0, x), Math.min(largeur, bout)];
		c.save();
		c.beginPath();
		c.roundRect(x, 0, Math.max(1, bout - x - ECART_PX), hauteur, Math.min(COIN_PX, (bout - x) / 4));
		c.clip();
		c.fillStyle = fond;
		c.fillRect(gauche, 0, droite - gauche, hauteur);
		if (images.type === 'manque') {
			c.strokeStyle = trait;
			hachurer(c, gauche, droite, hauteur);
		} else if (images.type !== 'rien') {
			const [l, h] = images.type === 'bande' ? [images.bande.largeur, images.bande.hauteur] : [images.image.width, images.image.height];
			const pas = Math.max(1, (hauteur * l) / h);
			for (let rang = Math.floor((gauche - x) / pas); x + rang * pas < droite; rang += 1) {
				const ici = x + rang * pas;
				// Agrandi, une même image remplit plusieurs cases : chacune montre celle de son bord gauche.
				const image = images.type === 'bande' ? imageDeBande(images.bande, plan.debut_s + (rang * pas) / pxParS) : 0;
				const colonnes = images.type === 'bande' ? images.bande.colonnes : 1;
				c.drawImage(images.image, (image % colonnes) * l, Math.floor(image / colonnes) * h, l, h, ici, 0, pas, hauteur);
			}
		}
		c.restore();
	}
};

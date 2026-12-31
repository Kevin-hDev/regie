// L'échelle des pistes : combien de pixels fait une seconde, et où commence ce qu'on voit. Raccourcir un plan ne la change pas :
// les autres glisseraient sous la souris.
export type Echelle = { pxParS: number; gaucheS: number };
export type Bornes = { dureeS: number; largeurPx: number; ips: number };

export const PX_PAR_IMAGE_MAX = 60;
/** « Voir tout » laisse un peu de vide après le dernier plan : de quoi l'allonger, ou en poser un autre. */
const REMPLI = 0.95;

export const versPx = (e: Echelle, t: number): number => (t - e.gaucheS) * e.pxParS;
export const versS = (e: Echelle, px: number): number => px / e.pxParS + e.gaucheS;

const plusGrande = ({ ips }: Bornes) => PX_PAR_IMAGE_MAX * ips;
/** Celle où le montage entier tient dans la largeur : on ne réduit pas davantage. */
export const toutVoir = (bornes: Bornes): number => (bornes.dureeS > 0 ? Math.min(plusGrande(bornes), (bornes.largeurPx * REMPLI) / bornes.dureeS) : plusGrande(bornes));

/** Le point sous la souris ne bouge pas. */
export function zoomer(e: Echelle, facteur: number, autourPx: number, bornes: Bornes): Echelle {
	const pxParS = Math.min(plusGrande(bornes), Math.max(toutVoir(bornes), e.pxParS * facteur));
	return { pxParS, gaucheS: Math.max(0, versS(e, autourPx) - autourPx / pxParS) };
}

/** Quand on voit tout, l'échelle ne bouge que si le montage déborde, ou n'occupe plus la moitié de la place. */
export function suivreLaDuree(pxParS: number, bornes: Bornes): number {
	const occupe = bornes.dureeS * pxParS;
	return occupe > bornes.largeurPx || occupe < bornes.largeurPx / 2 ? toutVoir(bornes) : pxParS;
}

/** Ce que la largeur des pistes représente en secondes, le vide de la fin compris. */
export const porteeDe = (pxParS: number, { dureeS, largeurPx }: Bornes): number => Math.max(largeurPx, dureeS * pxParS + largeurPx * (1 - REMPLI)) / pxParS;

/** Le curseur du zoom va de 0 à 100. Un cran agrandit d'autant partout : 1 px de plus par seconde se voit de loin, pas de près. */
export const versCran = (pxParS: number, bornes: Bornes): number => { const min = toutVoir(bornes); return min >= plusGrande(bornes) ? 0 : (100 * Math.log(Math.max(1, pxParS / min))) / Math.log(plusGrande(bornes) / min); };
export const deCran = (cran: number, bornes: Bornes): number => { const min = toutVoir(bornes); return min * (plusGrande(bornes) / min) ** (cran / 100); };

/** Un cran de molette, ou les petits pas d'un pavé tactile qu'on pince. */
export function facteurDeMolette({ deltaY, ctrlKey }: { deltaY: number; ctrlKey: boolean }): number {
	if (Math.abs(deltaY) >= 50) return 1.15 ** -Math.sign(deltaY);
	return Math.exp(-deltaY * (ctrlKey ? 0.01 : 0.003));
}

export type Vue = { deS: number; aS: number };
/** Ce qui se dessine : un peu plus que ce qu'on voit, par paliers d'une demi-largeur, pour ne pas tout refaire à chaque pixel défilé. */
export const palierDe = (defilePx: number, largeurPx: number): number => (largeurPx > 0 ? Math.max(0, Math.floor(defilePx / (largeurPx / 2))) : 0);
export function vueDe(palier: number, pxParS: number, largeurPx: number, porteeS: number): Vue {
	const pasS = largeurPx / 2 / pxParS;
	return { deS: Math.min(porteeS, Math.max(0, (palier - 0.5) * pasS)), aS: Math.min(porteeS, (palier + 3.5) * pasS) };
}

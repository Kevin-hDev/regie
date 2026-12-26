// Place une couche flottante contre son bouton, entièrement dans la fenêtre. La couche est un popover : aucun conteneur ne la coupe.
const MARGE = 8;
const ECART = 6;

/** Un élément de la page, ou un simple point. */
export type Ancre = Pick<Element, 'getBoundingClientRect'>;

export function placer(couche: HTMLElement, ancre: Ancre, { centre = false } = {}): void {
	const cote = ancre.getBoundingClientRect();
	const { offsetWidth: largeur, offsetHeight: hauteur } = couche;
	const gauche = centre ? cote.left + (cote.width - largeur) / 2 : cote.left;
	const dessous = cote.bottom + ECART;
	const tient = dessous + hauteur <= innerHeight - MARGE;
	const haut = tient || cote.top - ECART - hauteur < MARGE ? Math.min(dessous, innerHeight - MARGE - hauteur) : cote.top - ECART - hauteur;
	couche.style.left = `${Math.max(MARGE, Math.min(gauche, innerWidth - MARGE - largeur))}px`;
	couche.style.top = `${Math.max(MARGE, haut)}px`;
}

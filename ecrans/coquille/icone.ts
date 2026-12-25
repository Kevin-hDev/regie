// L'icône de l'appli, dessinée avec les couleurs du thème : trois pistes et une tête de lecture.
const COTE = 256;

export function dessinerIcone(): string {
	const toile = document.createElement('canvas');
	toile.width = COTE;
	toile.height = COTE;
	const dessin = toile.getContext('2d')!;
	const theme = getComputedStyle(document.documentElement);
	const barre = (couleur: string, x: number, y: number, largeur: number, hauteur: number, rayon: number) => {
		dessin.fillStyle = theme.getPropertyValue(couleur);
		dessin.beginPath();
		dessin.roundRect(x, y, largeur, hauteur, rayon);
		dessin.fill();
	};
	barre('--feuille', 12, 12, 232, 232, 54);
	barre('--onde-voix', 48, 70, 120, 30, 10);
	barre('--accent', 84, 113, 124, 30, 10);
	barre('--manque', 48, 156, 88, 30, 10);
	barre('--encre-forte', 143, 46, 10, 164, 5);
	return toile.toDataURL('image/png');
}

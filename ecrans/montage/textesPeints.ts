// Les textes déjà sur la carte graphique : écrire coûte cher, et un texte reste le même pendant des secondes.
import { decouvrir } from './animations.ts';
import { poser, type Matrice, type Rectangle, type Taille } from './cadrage.ts';
import { texture, type Carte } from './carte.ts';
import { familles } from './chargerPolices.ts';
import type { Cadre } from './composition.ts';
import type { CoucheTexte } from './couches.ts';
import { ecrire, emprise, mesurer } from './ecriture.ts';

const GARDES_MAX = 40;
/** En points, soit 160 Mo : quarante grands textes d'une vidéo en 4K en feraient huit fois plus. */
const POINTS_MAX = 40e6;

type Garde = { dessus: WebGLTexture; place: Cadre; /** Du bord du bas de ce qu'on voit à son centre, en points du cadre. */ demiH: number; points: number };
export type TextesPeints = { prendre: (couche: CoucheTexte, cadre: Taille) => { dessus: WebGLTexture; matrice: Matrice; coupe: Rectangle }; fermer: () => void };

export function textesPeints(gl: Carte): TextesPeints {
	/** Du plus ancien au dernier servi. */
	const gardes = new Map<string, Garde>();
	const jeter = (cle: string) => { gl.deleteTexture(gardes.get(cle)!.dessus); gardes.delete(cle); };

	function ecrit({ texte, style, vus, lettres, dits }: CoucheTexte, cadre: Cadre): Garde {
		const image = ecrire(texte, style, cadre, vus, { lettres, dits });
		const dessus = texture(gl);
		// Une toile se lit sans son opacité mêlée aux couleurs ; tout le reste du dessin les veut mêlées.
		gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, true);
		gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, gl.RGBA, gl.UNSIGNED_BYTE, image);
		gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, false);
		return { dessus, place: emprise(texte, style, cadre), demiH: (mesurer(texte, style, cadre).hauteur * cadre.hauteur) / 2, points: image.width * image.height };
	}
	return {
		prendre: (couche, { l, h }) => {
			const cle = JSON.stringify([couche.texte, couche.style, couche.vus, couche.lettres, couche.dits, l, h, familles(couche.style.police)]);
			const garde = gardes.get(cle) ?? ecrit(couche, { largeur: l, hauteur: h });
			gardes.delete(cle);
			gardes.set(cle, garde);
			const points = () => [...gardes.values()].reduce((somme, un) => somme + un.points, 0);
			while (gardes.size > 1 && (gardes.size > GARDES_MAX || points() > POINTS_MAX)) jeter(gardes.keys().next().value!);
			const { dessus, place, demiH } = garde;
			// À cheval sur deux points, un texte immobile serait flou.
			const [x, y] = [Math.round(couche.x), Math.round(couche.y - (couche.ancre === 'bas' ? demiH : 0))];
			const [matrice, coupe] = [poser({ l: place.largeur * couche.echelle, h: place.hauteur * couche.echelle }, couche.rotation, x, y), { x: 0, y: 0, l: 1, h: 1 }];
			return { dessus, ...(couche.decouverte ? decouvrir(couche.decouverte, matrice, coupe) : { matrice, coupe }) };
		},
		fermer: () => { for (const cle of [...gardes.keys()]) jeter(cle); },
	};
}

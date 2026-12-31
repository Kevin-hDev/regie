// Les images d'un export, ou les instants demandés par une IA, dans l'ordre. Ne restent ouverts que les médias qui se voient.
import type { ExportEnCours } from '../../plateforme/contrat/ExportEnCours.ts';
import type { Id } from '../../plateforme/contrat/Id.ts';
import { couches, type Couche, type CoucheImage } from '../couches.ts';
import { ouvrirUnePhoto } from '../images.ts';
import { ouvrirPhoto, ouvrirVideo } from '../lireMedia.ts';
import type { APeindre, Image } from '../peintre.ts';
import { instantDe, mediaDe } from '../temps.ts';

type Suite = AsyncGenerator<Image | null>;
type Ouvert = { suite: (instants: Iterable<number>) => Suite; fermer: () => void };

const image = (couche: Couche): couche is CoucheImage => couche.sorte === 'image';

/** Ce qu'il faut peindre pour chaque image, vide quand il ne reste que le fond. Rien ne s'en garde : la suivante la ferme. */
export async function* images({ montage, images: total, images_par_s, largeur, hauteur, instants: voulus }: ExportEnCours, medias: Record<Id, string>): AsyncGenerator<APeindre[]> {
	const cadre = { l: largeur, h: hauteur };
	/** Chacune se demande plusieurs fois : le décodage a quelques images d'avance. */
	const scenes = new Map<number, Couche[]>();
	const scene = (n: number): Couche[] => {
		const connue = scenes.get(n) ?? (n < total ? couches(montage, voulus?.[n] ?? instantDe(n, images_par_s), cadre) : []);
		scenes.set(n, connue);
		return connue;
	};
	const ouverts = new Map<Id, Ouvert>();
	const suites = new Map<string, Suite>();

	async function ouvrir(media: Id): Promise<Ouvert> {
		if (medias[media] === undefined) throw new Error('Un média du montage manque');
		const ouvert = await (mediaDe(montage, media)?.genre === 'image' ? ouvrirUnePhoto(ouvrirPhoto(medias[media])) : ouvrirVideo(medias[media]));
		ouverts.set(media, ouvert);
		return ouvert;
	}
	const instants = function* (cle: string, depart: number) {
		for (let n = depart; ; n += 1) {
			const couche = scene(n).filter(image).find((une) => une.cle === cle);
			if (couche === undefined) return;
			yield couche.instantS;
		}
	};
	async function prendre({ cle, media }: CoucheImage, n: number): Promise<Image> {
		const suite = suites.get(cle) ?? (ouverts.get(media) ?? await ouvrir(media)).suite(instants(cle, n));
		suites.set(cle, suite);
		const { value } = await suite.next();
		if (!value) throw new Error('Une image manque');
		return value;
	}
	/** Ce que l'image `n` ne montre plus. */
	async function ranger(n: number): Promise<void> {
		const vues = scene(n).filter(image);
		for (const [cle, suite] of suites) if (!vues.some((une) => une.cle === cle)) { suites.delete(cle); await suite.return(undefined); }
		for (const [media, ouvert] of ouverts) if (!vues.some((une) => une.media === media)) { ouverts.delete(media); ouvert.fermer(); }
	}

	try {
		for (let n = 0; n < total; n += 1) {
			const aPeindre: APeindre[] = [];
			try {
				for (const couche of scene(n)) aPeindre.push({ couche, image: image(couche) ? await prendre(couche, n) : null });
				yield aPeindre;
			} finally {
				// Une photo appartient à son média, qui la ferme.
				for (const { image: une } of aPeindre) if (une && 'timestamp' in une) une.close();
			}
			scenes.delete(n);
			await ranger(n + 1);
		}
	} finally {
		for (const suite of suites.values()) await suite.return(undefined);
		for (const ouvert of ouverts.values()) ouvert.fermer();
	}
}

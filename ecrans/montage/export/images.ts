// Les images d'un export, ou les instants demandés par une IA, dans l'ordre, avec un seul média ouvert à la fois.
import type { ExportEnCours } from '../../plateforme/contrat/ExportEnCours.ts';
import type { Id } from '../../plateforme/contrat/Id.ts';
import { couches, type Couche } from '../couches.ts';
import { ouvrirPhoto, ouvrirVideo } from '../lireMedia.ts';
import type { Image } from '../peintre.ts';
import { instantDe, mediaDe } from '../temps.ts';

type Ouvert = { suite: (instants: Iterable<number>) => AsyncGenerator<Image | null>; fermer: () => void };

async function photo(adresse: string): Promise<Ouvert> {
	const image = await ouvrirPhoto(adresse);
	return { suite: async function* (instants) { for (const _ of instants) yield image; }, fermer: () => image.close() };
}

/** Ce qu'il faut peindre pour chaque image, vide quand il ne reste que le fond. Rien ne s'en garde : la suivante la ferme. */
export async function* images({ montage, images: total, images_par_s, largeur, hauteur, instants: voulus }: ExportEnCours, medias: Record<Id, string>): AsyncGenerator<{ couche: Couche; image: Image }[]> {
	const cadre = { l: largeur, h: hauteur };
	const couche = (n: number): Couche | undefined => (n < total ? couches(montage, voulus?.[n] ?? instantDe(n, images_par_s), cadre)[0] : undefined);
	let tenu = null as { media: Id; ouvert: Ouvert } | null;
	try {
		for (let n = 0; n < total;) {
			const [depart, premiere] = [n, couche(n)];
			if (premiere === undefined) { n += 1; yield []; continue; }
			const { plan, media } = premiere;
			if (tenu?.media !== media) {
				tenu?.ouvert.fermer();
				tenu = null;
				if (medias[media] === undefined) throw new Error('Un média du montage manque');
				tenu = { media, ouvert: await (mediaDe(montage, media)?.genre === 'image' ? photo : ouvrirVideo)(medias[media]) };
			}
			const prevues: Couche[] = [];
			const instants = function* () { for (let m = depart, c = couche(m); c?.plan === plan; c = couche(++m)) { prevues.push(c); yield c.instantS; } };
			for await (const image of tenu.ouvert.suite(instants())) {
				if (image === null) throw new Error('Une image manque');
				n += 1;
				// Une photo appartient à son média, qui la ferme.
				try { yield [{ couche: prevues.shift()!, image }]; } finally { if ('timestamp' in image) image.close(); }
			}
			if (n === depart) throw new Error('Une image manque');
		}
	} finally {
		tenu?.ouvert.fermer();
	}
}

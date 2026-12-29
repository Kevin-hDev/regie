// Les images que l'aperçu tient prêtes, et leur fin : au plus trois médias ouverts, et pour chacun celle qu'on voit, la suivante
// et les quatre que `lireMedia` prépare. Ce qui sort d'ici ne se garde pas : la fermer est l'affaire de ce fichier seul.
import type { Id } from '../plateforme/contrat/Id.ts';
import type { Montage } from '../plateforme/contrat/Montage.ts';
import type { Taille } from './cadrage.ts';
import { couches, type Couche } from './couches.ts';
import { ouvrirPhoto, ouvrirVideo } from './lireMedia.ts';
import type { Image } from './peintre.ts';
import { imageDe, instantDe, instantDuMedia, mediaDe, planA } from './temps.ts';

/** `adresse` : null tant qu'un média n'a rien à montrer. */
export type Regarde = { montage: Montage; cadre: Taille; adresse: (media: Id) => string | null };
export type Images = {
	/** À l'arrêt : l'image `n`, dès qu'elle est lue. Demandées coup sur coup, seule la dernière compte. */
	viser: (n: number) => void;
	/** En lecture, à chaque passage : l'image `n`, ou la dernière prête avant elle. Après un saut ou un échec, `viser` d'abord : il rouvre tout. */
	suivre: (n: number) => void;
	/** Le montage a changé. Ce qui sert encore reste ouvert ; à l'appelant de redemander son image. */
	changer: (regarde: Regarde) => void;
	fermer: () => void;
};

type Ouvert = { imageA: (instantS: number) => Promise<Image | null>; suite: (instants: Iterable<number>) => AsyncGenerator<Image | null>; fermer: () => void };
export type Ouvrir = { video: (adresse: string) => Promise<Ouvert>; photo: (adresse: string) => Promise<ImageBitmap> };
type Flux = { adresse: string; avancer: (n: number) => Image | null; fermer: () => void };

const MEDIAS_MAX = 3;
/** Le plan suivant s'ouvre avant sa coupe, sinon elle attend son premier décodage. */
const AVANCE_S = 1;

/** Une photo appartient à son média, qui la ferme ; une image de vidéo, à qui l'a reçue. */
const lacher = (image: Image) => { if ('timestamp' in image) image.close(); };

export async function ouvrirUnePhoto(lire: Promise<ImageBitmap>): Promise<Ouvert> {
	const photo = await lire;
	return { imageA: async () => photo, suite: async function* (instants) { for (const _ of instants) yield photo; }, fermer: () => photo.close() };
}

/** Un plan qu'on lit : l'image montrée, et la suivante. En retard, il saute au lieu de courir après. */
function couler(adresse: string, media: Promise<Ouvert>, instant: (n: number) => number, de: number, echec: (cause: unknown) => void): Flux {
	let [voulu, ferme] = [de, false];
	let [ici, suivante]: ({ n: number; image: Image } | null)[] = [null, null];
	let reprendre = () => {};
	const rangs: number[] = [];
	const instants = function* () { for (let n = de; !ferme; n = Math.max(n + 1, voulu)) { rangs.push(n); yield instant(n); } };
	const passer = () => {
		if (!suivante || suivante.n > voulu) return;
		if (ici) lacher(ici.image);
		[ici, suivante] = [suivante, null];
		reprendre();
	};
	const lire = async () => {
		for await (const image of (await media).suite(instants())) {
			if (image === null) throw new Error('Une image manque');
			if (ferme) { lacher(image); break; }
			suivante = { n: rangs.shift()!, image };
			passer();
			while (suivante && !ferme) await new Promise<void>((suite) => { reprendre = suite; });
		}
	};
	lire().catch((cause: unknown) => { if (!ferme) echec(cause); });
	return {
		adresse,
		avancer: (n) => { voulu = n; passer(); return ici?.image ?? null; },
		fermer: () => {
			ferme = true;
			for (const prete of [ici, suivante]) if (prete) lacher(prete.image);
			[ici, suivante] = [null, null];
			reprendre();
		},
	};
}

/** `peindre` reçoit le montage dont viennent les couches : sur l'écran, un plus récent peut déjà attendre son image. */
export function images(depart: Regarde, peindre: (regarde: Regarde, couches: { couche: Couche; image: Image }[]) => void, echec: (cause: unknown) => void, ouvrir: Ouvrir = { video: ouvrirVideo, photo: ouvrirPhoto }): Images {
	let regarde = depart;
	let [ferme, cherche, tour] = [false, false, 0];
	let demande: { vu: Regarde; couche: Couche; adresse: string } | null = null;
	let fixe: { cle: string; image: Image } | null = null;
	/** Ce qui est à l'écran, pour ne pas repeindre la même chose. */
	let peint: { montage: Montage; plan: Id | undefined; image: Image | null } | null = null;
	const medias = new Map<string, Promise<Ouvert>>();
	const flux = new Map<string, Flux>();

	const oublier = (adresse: string) => {
		const media = medias.get(adresse);
		medias.delete(adresse);
		// Un média qui ne s'est pas ouvert l'a déjà dit à celui qui l'attendait.
		media?.then((ouvert) => ouvert.fermer(), () => undefined);
	};
	/** Le dernier demandé passe en fin de file : le plus ancien part le premier, sauf s'il est en train d'être lu. */
	function ouvert(adresse: string, id: Id): Promise<Ouvert> {
		const connu = medias.get(adresse);
		medias.delete(adresse);
		const lus = new Set([...flux.values()].map((un) => un.adresse));
		for (const vieux of [...medias.keys()].filter((une) => !lus.has(une)).slice(0, Math.max(0, medias.size + 1 - MEDIAS_MAX))) oublier(vieux);
		const photo = mediaDe(regarde.montage, id)?.genre === 'image';
		const media = connu ?? (photo ? ouvrirUnePhoto(ouvrir.photo(adresse)) : ouvrir.video(adresse));
		medias.set(adresse, media);
		media.catch(() => { if (medias.get(adresse) === media) medias.delete(adresse); });
		return media;
	}
	function montrer(vu: Regarde, couche?: Couche, image: Image | null = null): void {
		// Deux plans d'une même photo ont la même image, et chacun son cadrage.
		if (peint?.montage === vu.montage && peint.plan === couche?.plan && peint.image === image) return;
		peint = { montage: vu.montage, plan: couche?.plan, image };
		peindre(vu, couche && image ? [{ couche, image }] : []);
	}
	const fermerLesFlux = (sauf: string[] = []) => {
		for (const [cle, un] of flux) if (!sauf.includes(cle)) { flux.delete(cle); un.fermer(); }
	};

	/** Une recherche à la fois : pendant qu'on fait glisser le curseur, chaque image lue se montre, puis on lit la dernière demandée. */
	async function chercher(): Promise<void> {
		if (cherche) return;
		cherche = true;
		while (demande !== null) {
			const [{ vu, couche, adresse }, lui]: [NonNullable<typeof demande>, number] = [demande, tour];
			const cle = `${adresse} ${couche.instantS}`;
			demande = null;
			try {
				if (fixe?.cle === cle) { montrer(vu, couche, fixe.image); continue; }
				const image = await (await ouvert(adresse, couche.media)).imageA(couche.instantS);
				if (image === null) throw new Error('Une image manque');
				if (ferme || (lui !== tour && demande === null)) { lacher(image); continue; }
				if (fixe) lacher(fixe.image);
				fixe = { cle, image };
				montrer(vu, couche, image);
			} catch (cause) {
				if (!ferme && lui === tour) echec(cause);
			}
		}
		cherche = false;
	}

	return {
		viser: (n) => {
			tour += 1;
			demande = null;
			const { montage, cadre } = regarde;
			const couche = couches(montage, instantDe(n, montage.format.images_par_s), cadre)[0];
			const adresse = couche && regarde.adresse(couche.media);
			if (adresse) { demande = { vu: regarde, couche, adresse }; void chercher(); } else montrer(regarde);
			fermerLesFlux();
		},
		suivre: (n) => {
			tour += 1;
			demande = null;
			const { montage, cadre } = regarde;
			const ips = montage.format.images_par_s;
			const t = instantDe(n, ips);
			const ici = planA(montage, t);
			const apres = ici && planA(montage, ici.place + ici.plan.duree_s);
			const utiles = [ici, apres].flatMap((un) => {
				const adresse = un && un.place - t <= AVANCE_S ? regarde.adresse(un.plan.media) : null;
				return un && adresse ? [{ ...un, adresse, cle: `${adresse} ${un.place} ${un.plan.debut_s} ${ips}` }] : [];
			});
			fermerLesFlux(utiles.map(({ cle }) => cle));
			for (const { cle, adresse, plan, place } of utiles) {
				if (flux.has(cle)) continue;
				flux.set(cle, couler(adresse, ouvert(adresse, plan.media), (rang) => instantDuMedia(plan, place, instantDe(rang, ips)), Math.max(n, imageDe(place, ips)), echec));
			}
			const lu = utiles.find(({ plan }) => plan === ici?.plan);
			if (lu === undefined) return montrer(regarde);
			const image = flux.get(lu.cle)!.avancer(n);
			if (image !== null) montrer(regarde, couches(montage, t, cadre)[0], image);
		},
		changer: (nouveau) => { regarde = nouveau; },
		fermer: () => {
			ferme = true;
			demande = null;
			fermerLesFlux();
			if (fixe) lacher(fixe.image);
			[fixe, peint] = [null, null];
			for (const adresse of [...medias.keys()]) oublier(adresse);
		},
	};
}

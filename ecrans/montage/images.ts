// Les images que l'aperçu tient prêtes, et leur fin : `MEDIAS_MAX` médias ouverts, plus s'il s'en voit davantage à la fois, et pour
// chacun celle qu'on voit, la suivante et les quatre que `lireMedia` prépare. Ce qui sort d'ici ne se garde pas : la fermer est
// l'affaire de ce fichier seul.
import type { Id } from '../plateforme/contrat/Id.ts';
import type { Montage } from '../plateforme/contrat/Montage.ts';
import type { Taille } from './cadrage.ts';
import { couches, type Couche } from './couches.ts';
import { dure, extraits, premiereImage, type Duree } from './extraits.ts';
import { ouvrirPhoto, ouvrirVideo } from './lireMedia.ts';
import type { APeindre, Image } from './peintre.ts';
import { instantDe, mediaDe } from './temps.ts';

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

/** Les deux plans d'une transition, le suivant, et trois vidéos posées dessus. */
const MEDIAS_MAX = 6;
/** Ce qui va paraître s'ouvre avant, sinon la coupe attend son premier décodage. */
const AVANCE_S = 1;

/** Une photo appartient à son média, qui la ferme ; une image de vidéo, à qui l'a reçue. */
const lacher = (image: Image) => { if ('timestamp' in image) image.close(); };

export async function ouvrirUnePhoto(lire: Promise<ImageBitmap>): Promise<Ouvert> {
	const photo = await lire;
	return { imageA: async () => photo, suite: async function* (instants) { for (const _ of instants) yield photo; }, fermer: () => photo.close() };
}

/** Un extrait qu'on lit, de l'image `de` à l'image `a`, non comprise : celle qu'on montre, et la suivante. En retard, il saute au lieu de courir après. */
function couler(adresse: string, media: Promise<Ouvert>, instant: (n: number) => number, { de, a }: Duree, echec: (cause: unknown) => void): Flux {
	let [voulu, ferme] = [de, false];
	let [ici, suivante]: ({ n: number; image: Image } | null)[] = [null, null];
	let reprendre = () => {};
	const rangs: number[] = [];
	/** Mediabunny prend sans frein les instants qui n'apportent pas d'image nouvelle : une suite sans fin, ou qui se répète, figerait la page. */
	const instants = function* () {
		let dernier = Number.NaN;
		for (let n = de; !ferme && n < a; n = Math.max(n + 1, voulu)) {
			if (instant(n) === dernier) continue;
			dernier = instant(n);
			rangs.push(n);
			yield dernier;
		}
	};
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
export function images(depart: Regarde, peindre: (regarde: Regarde, couches: APeindre[]) => void, echec: (cause: unknown) => void, ouvrir: Ouvrir = { video: ouvrirVideo, photo: ouvrirPhoto }): Images {
	let regarde = depart;
	let [ferme, cherche, tour] = [false, false, 0];
	let demande: { vu: Regarde; scene: Couche[] } | null = null;
	/** Les dernières lues à l'arrêt, par adresse et instant. */
	let fixes = new Map<string, Image>();
	/** Ce qui est à l'écran, pour ne pas repeindre la même chose. */
	let peint: { montage: Montage; scene: string; images: (Image | null)[] } | null = null;
	const medias = new Map<string, Promise<Ouvert>>();
	const flux = new Map<string, Flux>();
	/** Les adresses de ce qu'on montre ou qu'on va montrer. */
	let utiles = new Set<string>();

	const oublier = (adresse: string) => {
		// Une photo se ferme avec son média : gardée ici, elle se montrerait vide.
		for (const [cle, image] of fixes) if (cle.startsWith(`${adresse} `)) { fixes.delete(cle); lacher(image); }
		const media = medias.get(adresse);
		medias.delete(adresse);
		// Un média qui ne s'est pas ouvert l'a déjà dit à celui qui l'attendait.
		media?.then((ouvert) => ouvert.fermer(), () => undefined);
	};
	/** Le dernier demandé passe en fin de file : le plus ancien part le premier, sauf s'il sert encore. */
	function ouvert(adresse: string, id: Id): Promise<Ouvert> {
		const connu = medias.get(adresse);
		medias.delete(adresse);
		for (const vieux of [...medias.keys()].filter((une) => !utiles.has(une)).slice(0, Math.max(0, medias.size + 1 - MEDIAS_MAX))) oublier(vieux);
		const photo = mediaDe(regarde.montage, id)?.genre === 'image';
		const media = connu ?? (photo ? ouvrirUnePhoto(ouvrir.photo(adresse)) : ouvrir.video(adresse));
		medias.set(adresse, media);
		media.catch(() => { if (medias.get(adresse) === media) medias.delete(adresse); });
		return media;
	}
	function montrer(vu: Regarde, couches: APeindre[]): void {
		// L'instant dans le média n'y compte pas : seule compte l'image qu'il a donnée.
		const scene = JSON.stringify(couches.map(({ couche }) => ({ ...couche, instantS: 0 })));
		if (peint?.montage === vu.montage && peint.scene === scene && couches.every(({ image }, rang) => image === peint!.images[rang])) return;
		peint = { montage: vu.montage, scene, images: couches.map(({ image }) => image) };
		peindre(vu, couches);
	}
	const fermerLesFlux = (sauf: string[] = []) => {
		for (const [cle, un] of flux) if (!sauf.includes(cle)) { flux.delete(cle); un.fermer(); }
	};
	const adresseDe = (vu: Regarde, couche: Couche) => (couche.sorte === 'image' ? vu.adresse(couche.media) : null);
	const cleFixe = (vu: Regarde, couche: Couche) => { const adresse = adresseDe(vu, couche); return adresse === null || couche.sorte === 'texte' ? null : `${adresse} ${couche.instantS}`; };

	/** Une recherche à la fois : pendant qu'on fait glisser le curseur, chaque image lue se montre, puis on lit la dernière demandée. */
	async function chercher(): Promise<void> {
		if (cherche) return;
		cherche = true;
		while (demande !== null) {
			const [{ vu, scene }, lui]: [NonNullable<typeof demande>, number] = [demande, tour];
			demande = null;
			// Deux couches peuvent montrer la même image : elle ne se lit qu'une fois.
			const lectures = new Map(scene.flatMap((couche) => {
				const cle = cleFixe(vu, couche);
				return cle === null || couche.sorte === 'texte' || fixes.has(cle) ? [] : [[cle, { adresse: vu.adresse(couche.media)!, couche }] as const];
			}));
			const rendues = await Promise.allSettled([...lectures.values()].map(async ({ adresse, couche }) => (await ouvert(adresse, couche.media)).imageA(couche.instantS)));
			const neuves = new Map([...lectures.keys()].flatMap((cle, rang) => { const rendue = rendues[rang]; return rendue.status === 'fulfilled' && rendue.value !== null ? [[cle, rendue.value] as const] : []; }));
			const prises = scene.map((couche) => { const cle = cleFixe(vu, couche); return { couche, cle, image: cle === null ? null : (neuves.get(cle) ?? fixes.get(cle) ?? null) }; });
			if (ferme || (lui !== tour && demande === null) || prises.some(({ cle, image }) => cle !== null && image === null)) {
				for (const image of neuves.values()) lacher(image);
				if (!ferme && lui === tour) echec(rendues.find((une) => une.status === 'rejected')?.reason ?? new Error('Une image manque'));
				continue;
			}
			const avant = fixes;
			fixes = new Map(prises.flatMap(({ cle, image }) => (cle !== null && image !== null ? [[cle, image] as const] : [])));
			for (const [cle, image] of avant) if (!fixes.has(cle)) lacher(image);
			montrer(vu, prises);
		}
		cherche = false;
	}

	return {
		viser: (n) => {
			tour += 1;
			const { montage, cadre } = regarde;
			const scene = couches(montage, instantDe(n, montage.format.images_par_s), cadre);
			utiles = new Set(scene.flatMap((couche) => adresseDe(regarde, couche) ?? []));
			demande = null;
			if (utiles.size > 0) { demande = { vu: regarde, scene }; void chercher(); } else montrer(regarde, scene.map((couche) => ({ couche, image: null })));
			fermerLesFlux();
		},
		suivre: (n) => {
			tour += 1;
			demande = null;
			const { montage, cadre } = regarde;
			const ips = montage.format.images_par_s;
			const t = instantDe(n, ips);
			const { plans, dessus } = extraits(montage);
			const proches = [...plans, ...dessus.values()].flatMap((un) => {
				const adresse = un.de - AVANCE_S <= t && t < un.a ? regarde.adresse(un.media) : null;
				return adresse === null ? [] : [{ ...un, adresse, flux: `${adresse} ${un.cle} ${ips}` }];
			});
			const vus = proches.filter((un) => dure(un, t));
			const bientot = proches.filter((un) => !vus.includes(un)).sort((a, b) => a.de - b.de);
			const lus = [...vus, ...bientot.slice(0, Math.max(0, MEDIAS_MAX - vus.length))];
			utiles = new Set(lus.map(({ adresse }) => adresse));
			fermerLesFlux(lus.map((un) => un.flux));
			for (const un of lus) {
				if (!flux.has(un.flux)) flux.set(un.flux, couler(un.adresse, ouvert(un.adresse, un.media), (rang) => un.instant(instantDe(rang, ips)), { de: Math.max(n, premiereImage(un.de, ips)), a: premiereImage(un.a, ips) }, echec));
			}
			const images = new Map(vus.map((un) => [un.cle, flux.get(un.flux)!.avancer(n)]));
			// L'image d'avant reste tant qu'il en manque une.
			if ([...images.values()].includes(null)) return;
			montrer(regarde, couches(montage, t, cadre).map((couche) => ({ couche, image: (couche.sorte === 'image' && images.get(couche.cle)) || null })));
		},
		changer: (nouveau) => { regarde = nouveau; peint = null; },
		fermer: () => {
			ferme = true;
			demande = null;
			fermerLesFlux();
			for (const image of fixes.values()) lacher(image);
			fixes.clear();
			peint = null;
			for (const adresse of [...medias.keys()]) oublier(adresse);
		},
	};
}

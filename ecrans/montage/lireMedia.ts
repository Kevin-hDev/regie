// Lire les images d’une vidéo dans la page. Avec `export/encodeur.ts`, les deux seules portes vers Mediabunny.
import { Input, MP4, QTFF, UrlSource, VideoSampleSink, type VideoSample } from 'mediabunny';
import { lireMorceau, lireOctets } from '../plateforme/octets.ts';

/** `l` et `h` : redressées, comme on les voit. Chaque image rendue se ferme par celui qui la reçoit. */
export type MediaLu = {
	dureeS: number; l: number; h: number;
	/** La dernière image qui ne dépasse pas cet instant ; avant la première, la première. */
	imageA: (instantS: number) => Promise<VideoFrame | null>;
	/** Les mêmes, l'une après l'autre, pour des instants qui avancent : quatre d'avance au plus. */
	suite: (instants: Iterable<number>) => AsyncGenerator<VideoFrame | null>;
	fermer: () => void;
};

// Le moteur ne donne à la page que des MP4 et des MOV. Une liste de lecture y ferait demander d'autres adresses.
const FORMATS = [MP4, QTFF];
const MEMOIRE_MAX = 16 * 1024 * 1024;

/** Un téléphone couché range ses images de travers, avec l'ordre de les tourner : `VideoFrame` perd cet ordre. */
function redresser(lue: VideoSample): VideoFrame {
	try {
		if (lue.rotation === 0) return lue.toVideoFrame();
		const toile = new OffscreenCanvas(lue.displayWidth, lue.displayHeight);
		lue.draw(toile.getContext('2d')!, 0, 0, toile.width, toile.height);
		return new VideoFrame(toile, { timestamp: lue.microsecondTimestamp });
	} finally {
		lue.close();
	}
}

export async function ouvrirVideo(adresse: string): Promise<MediaLu> {
	const source = new UrlSource(adresse, {
		maxCacheSize: MEMOIRE_MAX, fetchFn: lireMorceau,
		// Le moteur est sur la même machine : ce qu'il refuse, il le refusera encore.
		getRetryDelay: () => null,
		handleUnhandledError: (cause) => console.warn('Lecture en avance interrompue', cause),
	});
	const entree = new Input({ formats: FORMATS, source });
	try {
		const piste = await entree.getPrimaryVideoTrack();
		const premierS = await piste?.getFirstTimestampOrNull();
		if (!piste || typeof premierS !== 'number' || !(await piste.canDecode())) throw new Error('Aucune image lisible dans ce média');
		const lecteur = new VideoSampleSink(piste);
		const [dureeS, l, h] = await Promise.all([piste.computeDuration(), piste.getDisplayWidth(), piste.getDisplayHeight()]);
		const depuis = (instantS: number) => Math.max(instantS, premierS);
		return {
			dureeS, l, h,
			imageA: async (instantS) => {
				const lue = await lecteur.getSample(depuis(instantS));
				return lue && redresser(lue);
			},
			suite: async function* (instants) {
				const vises = function* () { for (const instantS of instants) yield depuis(instantS); };
				for await (const lue of lecteur.samplesAtTimestamps(vises())) yield lue && redresser(lue);
			},
			fermer: () => entree.dispose(),
		};
	} catch (cause) {
		entree.dispose();
		throw cause;
	}
}

export const ouvrirPhoto = async (adresse: string): Promise<ImageBitmap> =>
	createImageBitmap(new Blob([await lireOctets(adresse)]), { premultiplyAlpha: 'premultiply' });

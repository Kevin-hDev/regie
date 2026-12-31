// Une image peinte devient un morceau de vidéo : codée par la page, ou, en secours, envoyée entière à FFmpeg.
import { Mp4OutputFormat, Output, StreamTarget, VideoSample, VideoSampleSource } from 'mediabunny';
import { ENVOI_OCTETS } from '../../plateforme/contrat/bornes.ts';
import type { ExportEnCours } from '../../plateforme/contrat/ExportEnCours.ts';
import type { Peintre } from '../peintre.ts';
import type { Envoi } from './envois.ts';

export type Sortie = {
	/** L'image `n`, celle qui vient d'être peinte. */
	ajouter: (n: number) => Promise<void>;
	finir: () => Promise<void>;
	/** Rend tout, fini ou non. */
	fermer: () => Promise<void>;
};

/** L'encodeur a lâché : ni un média illisible, ni un envoi refusé. */
export class EncodageImpossible extends Error {}

/** Celles de `peintre.lire('nv12')`, et ce que le moteur écrit dans la vidéo finie. */
const COULEURS = { primaries: 'bt709', transfer: 'bt709', matrix: 'bt709', fullRange: false } as const;
const ENTRE_IMAGES_CLES_S = 2;

const tamponDe = ({ largeur, hauteur }: ExportEnCours) => new Uint8Array(largeur * hauteur * 3 / 2);

/** L'encodeur reçoit des couleurs déjà converties : d'une toile, WebKit les code en plage limitée et Chromium en plage complète, sans que
 * l'un ni l'autre permette de le choisir. */
export async function coder(peintre: Peintre, voulu: ExportEnCours, envoi: Envoi): Promise<Sortie> {
	const { largeur, hauteur, images_par_s, debit, codec } = voulu;
	const tampon = tamponDe(voulu);
	let [codees, refus]: [number, unknown] = [0, null];
	const source = new VideoSampleSource({
		codec: 'avc', fullCodecString: codec, bitrate: debit, keyFrameInterval: ENTRE_IMAGES_CLES_S, hardwareAcceleration: 'prefer-hardware',
		// WebKit annonce une plage complète, même alors : le film sortirait délavé.
		onEncodedPacket: (_, infos) => { if (infos?.decoderConfig) infos.decoderConfig.colorSpace = COULEURS; },
	});
	const sortie = new Output({
		format: new Mp4OutputFormat({ fastStart: false }),
		target: new StreamTarget(new WritableStream({
			write: ({ data, position }) => envoi(position, codees, data).catch((cause: unknown) => { refus = cause; throw cause; }),
		}), { chunked: true, chunkSize: ENVOI_OCTETS }),
	});
	sortie.addVideoTrack(source, { frameRate: images_par_s });
	const tenter = async (geste: () => Promise<void>) => {
		try {
			await geste();
		} catch (cause) {
			throw refus ?? new EncodageImpossible(`Codage impossible : ${String(cause)}`, { cause });
		}
	};
	await tenter(() => sortie.start());
	return {
		ajouter: async (n) => {
			peintre.lire('nv12', tampon);
			await tenter(async () => {
				const image = new VideoSample(tampon, { format: 'NV12', codedWidth: largeur, codedHeight: hauteur, timestamp: n / images_par_s, duration: 1 / images_par_s, colorSpace: COULEURS });
				try { await source.add(image); } finally { image.close(); }
			});
			codees = n + 1;
		},
		finir: () => tenter(() => sortie.finalize()),
		fermer: async () => { if (sortie.state !== 'finalized') await sortie.cancel(); },
	};
}

/** Une image en route pendant que la suivante se prépare, chacune dans son tampon. */
export function envoyerEntieres(peintre: Peintre, voulu: ExportEnCours, envoi: Envoi): Sortie {
	const tampons = [tamponDe(voulu), tamponDe(voulu)];
	let enRoute: Promise<void> = Promise.resolve();
	return {
		ajouter: async (n) => {
			const tampon = tampons[n % 2];
			const T = (self as any).T; const a = performance.now();
			peintre.lire('nv12', tampon);
			const b = performance.now(); T.lire = (T.lire ?? 0) + b - a;
			await enRoute;
			const c = performance.now(); T.attendre = (T.attendre ?? 0) + c - b;
			enRoute = envoi(0, n, tampon).then(() => { T.envoi = (T.envoi ?? 0) + performance.now() - c; });
			// Le refus se lit à l'image suivante : d'ici là, il n'est pas perdu.
			enRoute.catch(() => undefined);
		},
		finir: () => enRoute,
		fermer: async () => undefined,
	};
}

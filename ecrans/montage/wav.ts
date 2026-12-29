// Lire le son préparé par le moteur, par morceaux : une heure de son décodée d'un coup prendrait plus d'un gigaoctet. Le moteur
// l'écrit toujours de la même façon (`crates/commandes/src/medias/wav.rs`) : tout autre fichier se refuse.
import { lireMorceau } from '../plateforme/octets.ts';
import { HERTZ } from '../son/contexte.ts';

export const VOIES = 2;
const TRAME = VOIES * 2;
const DEBUT = 44;

/** `trames` : une valeur par voie. */
export type Wav = { trames: number; /** Les deux voies, entrelacées ; moins que demandé au bout du son. */ lire: (de: number, nombre: number, arret: AbortSignal) => Promise<Int16Array<ArrayBuffer>> };

/** Les octets de `de` à `fin`, elle exclue. Une réponse d'une autre taille ou d'un autre endroit se refuse avant d'être lue. */
async function plage(adresse: string, de: number, fin: number, arret: AbortSignal): Promise<{ octets: ArrayBuffer; total: number }> {
	const reponse = await lireMorceau(adresse, { headers: { Range: `bytes=${de}-${fin - 1}` }, signal: arret });
	const [place, total] = reponse.headers.get('Content-Range')!.split('/');
	if (place !== `bytes ${de}-${fin - 1}` || !(Number(total) >= fin)) {
		await reponse.body?.cancel();
		throw new Error('Son illisible (mauvais morceau)');
	}
	const octets = await reponse.arrayBuffer();
	if (octets.byteLength !== fin - de) throw new Error('Son coupé en route');
	return { octets, total: Number(total) };
}

export async function ouvrirWav(adresse: string, arret: AbortSignal): Promise<Wav> {
	const { octets, total } = await plage(adresse, 0, DEBUT, arret);
	const [vue, texte] = [new DataView(octets), String.fromCharCode(...new Uint8Array(octets))];
	const reglages = [vue.getUint16(20, true), vue.getUint16(22, true), vue.getUint32(24, true), vue.getUint16(34, true)];
	if (!texte.startsWith('RIFF') || !texte.startsWith('WAVEfmt ', 8) || !texte.startsWith('data', 36) || reglages.join() !== `1,${VOIES},${HERTZ},16`) throw new Error('Son illisible (format)');
	const trames = Math.floor(Math.min(vue.getUint32(40, true), total - DEBUT) / TRAME);
	return {
		trames,
		lire: async (de, nombre, coupe) => {
			const fin = Math.min(trames, de + nombre);
			if (fin <= de) return new Int16Array(0);
			return new Int16Array((await plage(adresse, DEBUT + de * TRAME, DEBUT + fin * TRAME, coupe)).octets);
		},
	};
}

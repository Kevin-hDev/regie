// Lire un son de Régie, et en tirer une forme d'onde. Un son décodé pèse lourd (environ 20 Mo par minute) : on en garde six,
// de quoi reprendre les morceaux d'une vidéo sans les relire.
import { etirer } from './etirer.ts';

const FREQUENCE = 48_000;
const GARDES = 6;
export const BARRES = 260;
/** Au-delà, décoder toute la bande son prendrait trop de mémoire sur un téléphone. */
export const DUREE_MAX_ONDE_S = 300;

export async function decoder(adresse: string, arret?: AbortSignal): Promise<AudioBuffer> {
	const reponse = await fetch(adresse, { signal: arret });
	if (!reponse.ok) throw new Error(`Son introuvable (${reponse.status})`);
	return new OfflineAudioContext(2, 1, FREQUENCE).decodeAudioData(await reponse.arrayBuffer());
}

const gardes = new Map<string, Promise<AudioBuffer>>();
function garder(cle: string, lire: () => Promise<AudioBuffer>): Promise<AudioBuffer> {
	const son = gardes.get(cle) ?? lire();
	gardes.delete(cle);
	gardes.set(cle, son);
	if (gardes.size > GARDES) gardes.delete(gardes.keys().next().value!);
	son.catch(() => { if (gardes.get(cle) === son) gardes.delete(cle); });
	return son;
}
/** Un morceau de musique, décodé une seule fois tant qu'il sert. */
export const lireMorceau = (adresse: string): Promise<AudioBuffer> => garder(adresse, () => decoder(adresse));

/** Le même son à une autre vitesse, sans changer sa hauteur. */
export async function auTempo(son: AudioBuffer, vitesse: number): Promise<AudioBuffer> {
	const voies = await etirer(son, vitesse);
	const tampon = new AudioBuffer({ numberOfChannels: voies.length, length: voies[0].length, sampleRate: son.sampleRate });
	for (const [rang, voie] of voies.entries()) tampon.copyToChannel(voie, rang);
	return tampon;
}
export const cleEtire = (adresse: string, vitesse: number) => `${adresse} ${vitesse}`;
export const lireEtire = (adresse: string, vitesse: number): Promise<AudioBuffer> => garder(cleEtire(adresse, vitesse), async () => auTempo(await lireMorceau(adresse), vitesse));
/** Chaque arrêt d'un curseur de vitesse étire le morceau entier : seuls les sons étirés qui servent encore restent. */
export function lacherEtires(utiles: string[]): void {
	for (const cle of gardes.keys()) if (cle.includes(' ') && !utiles.includes(cle)) gardes.delete(cle);
}

/** La hauteur de chaque barre, de 0 à 1, la plus forte valant 1. */
export function piquer(son: Pick<AudioBuffer, 'length' | 'getChannelData'>, barres = BARRES): number[] {
	const voie = son.getChannelData(0);
	const largeur = son.length / barres;
	const pics = Array.from({ length: barres }, (_, rang) => {
		let pic = 0;
		const fin = Math.min(voie.length, Math.floor((rang + 1) * largeur));
		for (let i = Math.floor(rang * largeur); i < fin; i += 4) pic = Math.max(pic, Math.abs(voie[i]));
		return pic;
	});
	const fort = Math.max(...pics);
	return fort === 0 ? pics : pics.map((pic) => pic / fort);
}

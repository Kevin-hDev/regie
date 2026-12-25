// Les pistes de musique, et ce qu'on entend d'une partie à un instant de la vidéo : volume, fondus, bords et croisement
// avec les autres parties de sa piste. Le fichier final se calcule de la même façon.

/** t en secondes depuis le début de la partie. */
type Point = { t: number; db: number };
type Volume = number | Point[];
/** debutS, dureeS et les points de volume se comptent en secondes de la vidéo ; departS dans le morceau d'origine.
 *  dureeS null : jusqu'au bout du morceau ou de la vidéo. */
export type Partie = { morceau: string; debutS: number; departS: number; dureeS: number | null; vitesse: number; garderHauteur: boolean; volume: Volume; fonduDebutS: number; fonduFinS: number };
export type Piste = { coupee: boolean; parties: Partie[] };
export type PartieBornee = Pick<Partie, 'debutS' | 'volume' | 'fonduDebutS' | 'fonduFinS'> & { finS: number };

/** Ce qu'on entend. */
export const pistesEntendues = (pistes: Piste[]): Piste[] => pistes.filter(({ coupee, parties }) => !coupee && parties.length > 0);

// Une partie monte en 10 ms après son début et descend en 10 ms après sa fin : deux parties recollées du même son se
// recouvrent, et leur somme redonne le son d'origine. Un vrai chevauchement est plus long que ce bord.
export const BORD_S = 0.01;

/** Droit entre deux points, constant avant le premier et après le dernier. */
function volumeA(volume: Volume, t: number): number {
	if (typeof volume === 'number') return volume;
	const suivant = volume.findIndex((point) => point.t >= t);
	if (suivant === 0) return volume[0].db;
	if (suivant === -1) return volume[volume.length - 1].db;
	const avant = volume[suivant - 1];
	const apres = volume[suivant];
	return avant.db + ((apres.db - avant.db) * (t - avant.t)) / (apres.t - avant.t);
}

/** L'instant de la vidéo où la partie s'arrête : sa durée, la fin du morceau, ou celle de la vidéo. */
export function finDe({ debutS, departS, dureeS, vitesse }: Pick<Partie, 'debutS' | 'departS' | 'dureeS' | 'vitesse'>, dureeMorceauS: number, dureeVideoS: number): number {
	const reste = Math.max(0, (dureeMorceauS - departS) / vitesse);
	return Math.max(debutS, Math.min(dureeVideoS, debutS + Math.min(dureeS ?? Infinity, reste)));
}

const entre0et1 = (valeur: number) => Math.max(0, Math.min(1, valeur));

function croisement(parties: PartieBornee[], rang: number, t: number): number {
	const ici = parties[rang];
	let gain = 1;
	for (const [autre, { debutS, finS }] of parties.entries()) {
		const a = Math.max(debutS, ici.debutS);
		const b = Math.min(finS, ici.finS);
		// L'une contient l'autre : croisées, la plus longue descendrait sans jamais remonter. Elles s'ajoutent.
		if (autre === rang || b - a <= BORD_S || b - a >= Math.min(finS - debutS, ici.finS - ici.debutS)) continue;
		const angle = (entre0et1((t - a) / (b - a)) * Math.PI) / 2;
		const monte = debutS < ici.debutS || (debutS === ici.debutS && autre < rang);
		gain *= monte ? Math.sin(angle) : Math.cos(angle);
	}
	return gain;
}

/** Le gain, à l'instant t de la vidéo, de la partie `rang` d'une piste. */
export function gainA(parties: PartieBornee[], rang: number, t: number): number {
	const { debutS, finS, volume, fonduDebutS, fonduFinS } = parties[rang];
	const depuis = t - debutS;
	const duree = finS - debutS;
	if (duree <= 0 || depuis <= 0 || t >= finS + BORD_S) return 0;
	const bords = entre0et1(depuis / BORD_S) * entre0et1((finS + BORD_S - t) / BORD_S);
	const montee = fonduDebutS > 0 ? entre0et1(depuis / Math.min(fonduDebutS, duree)) : 1;
	const descente = fonduFinS > 0 ? entre0et1((finS - t) / Math.min(fonduFinS, duree)) : 1;
	return 10 ** (volumeA(volume, depuis) / 20) * bords * montee * descente * croisement(parties, rang, t);
}

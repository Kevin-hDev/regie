// Les pistes de musique, et ce qu'on entend d'une partie à un instant de la vidéo : volume, fondus, bords et croisement
// avec les autres parties de sa piste. Le fichier final se calcule de la même façon.

import type { Partie } from '../plateforme/contrat/Partie.ts';
import type { Piste } from '../plateforme/contrat/Piste.ts';
import type { Volume } from '../plateforme/contrat/Volume.ts';

/** fin_s : l'instant de la vidéo où elle s'arrête vraiment, d'après `finDe`. */
export type PartieBornee = Pick<Partie, 'debut_s' | 'volume' | 'fondu_debut_s' | 'fondu_fin_s'> & { fin_s: number };

/** Ce qu'on entend. */
export const pistesEntendues = (pistes: Piste[]): Piste[] => pistes.filter(({ coupee, parties }) => !coupee && parties.length > 0);

// Une partie monte en 10 ms après son début et descend en 10 ms après sa fin : deux parties recollées du même son se
// recouvrent, et leur somme redonne le son d'origine. Un vrai chevauchement est plus long que ce bord.
export const BORD_S = 0.01;

/** Droit entre deux points, constant avant le premier et après le dernier. */
export function volumeA(volume: Volume, t: number): number {
	if (typeof volume === 'number') return volume;
	const suivant = volume.findIndex((point) => point.t >= t);
	if (suivant === 0) return volume[0].db;
	if (suivant === -1) return volume[volume.length - 1].db;
	const avant = volume[suivant - 1];
	const apres = volume[suivant];
	return avant.db + ((apres.db - avant.db) * (t - avant.t)) / (apres.t - avant.t);
}

/** L'instant de la vidéo où la partie s'arrête : sa durée, la fin du morceau, ou celle de la vidéo. */
export function finDe({ debut_s, depart_s, duree_s, vitesse }: Pick<Partie, 'debut_s' | 'depart_s' | 'duree_s' | 'vitesse'>, dureeMorceauS: number, dureeVideoS: number): number {
	const reste = Math.max(0, (dureeMorceauS - depart_s) / vitesse);
	return Math.max(debut_s, Math.min(dureeVideoS, debut_s + Math.min(duree_s ?? Infinity, reste)));
}

const entre0et1 = (valeur: number) => Math.max(0, Math.min(1, valeur));

function croisement(parties: PartieBornee[], rang: number, t: number): number {
	const ici = parties[rang];
	let gain = 1;
	for (const [autre, { debut_s, fin_s }] of parties.entries()) {
		const a = Math.max(debut_s, ici.debut_s);
		const b = Math.min(fin_s, ici.fin_s);
		// L'une contient l'autre : croisées, la plus longue descendrait sans jamais remonter. Elles s'ajoutent.
		if (autre === rang || b - a <= BORD_S || b - a >= Math.min(fin_s - debut_s, ici.fin_s - ici.debut_s)) continue;
		const angle = (entre0et1((t - a) / (b - a)) * Math.PI) / 2;
		const monte = debut_s < ici.debut_s || (debut_s === ici.debut_s && autre < rang);
		gain *= monte ? Math.sin(angle) : Math.cos(angle);
	}
	return gain;
}

/** Le gain, à l'instant t de la vidéo, de la partie `rang` d'une piste. */
export function gainA(parties: PartieBornee[], rang: number, t: number): number {
	const { debut_s, fin_s, volume, fondu_debut_s, fondu_fin_s } = parties[rang];
	const depuis = t - debut_s;
	const duree = fin_s - debut_s;
	if (duree <= 0 || depuis <= 0 || t >= fin_s + BORD_S) return 0;
	const bords = entre0et1(depuis / BORD_S) * entre0et1((fin_s + BORD_S - t) / BORD_S);
	const montee = fondu_debut_s > 0 ? entre0et1(depuis / Math.min(fondu_debut_s, duree)) : 1;
	const descente = fondu_fin_s > 0 ? entre0et1((fin_s - t) / Math.min(fondu_fin_s, duree)) : 1;
	return 10 ** (volumeA(volume, depuis) / 20) * bords * montee * descente * croisement(parties, rang, t);
}

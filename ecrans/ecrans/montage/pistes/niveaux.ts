// Le volume d'un son au fil du temps, mesuré par le moteur : un octet toutes les 10 ms, en demi-décibels sous zéro.
import type { Partie } from '../../../plateforme/contrat/Partie.ts';

/** `fort` : l'octet du moment le plus fort ; plus il est petit, plus c'est fort. */
export type Niveaux = { octets: Uint8Array; fort: number };
/** `etire` : ce sont ceux du son déjà mis à la vitesse de la partie. */
export type NiveauxDuSon = Niveaux & { etire: boolean };

const NIVEAU_S = 0.01;
const SILENCE = 255;

export const niveauxLus = (octets: Uint8Array): Niveaux => ({ octets, fort: octets.reduce((fort, octet) => Math.min(fort, octet), SILENCE) });

/** De 0 à 1, entre deux instants comptés depuis le début de la partie ; 1 : le moment le plus fort de tout le son. */
export function forceEntre({ octets, fort, etire }: NiveauxDuSon, { depart_s, vitesse }: Pick<Partie, 'depart_s' | 'vitesse'>, deS: number, aS: number): number {
	// Le départ se compte dans le son d'origine : une fois étiré, il y passe plus vite.
	const rang = (t: number) => (etire ? depart_s / vitesse + t : depart_s + t * vitesse) / NIVEAU_S;
	const debut = Math.max(0, Math.floor(rang(deS) + 1e-6));
	const fin = Math.min(octets.length, Math.max(debut + 1, Math.ceil(rang(aS) - 1e-6)));
	let haut = SILENCE;
	for (let ici = debut; ici < fin; ici += 1) if (octets[ici] < haut) haut = octets[ici];
	return haut === SILENCE ? 0 : 10 ** ((fort - haut) / 40);
}

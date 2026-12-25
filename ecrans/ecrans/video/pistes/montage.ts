// Les gestes sur les pistes de musique : chacun part des pistes d'avant et en rend de nouvelles, dans les bornes que le
// moteur accepte, ou dit pourquoi il n'est pas possible. Un morceau se désigne par son identifiant, jamais par sa place.
import { PARTIE_MIN_S, PARTIES_MAX, PISTES_MAX } from '../../../plateforme/contrat/bornes.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import type { Partie } from '../../../plateforme/contrat/Partie.ts';
import type { Piste } from '../../../plateforme/contrat/Piste.ts';
import { finDe } from '../../../son/mixage.ts';
import { auPas, borner, recouper } from './volume.ts';

/** dureeS : celle de la vidéo. dureeDe : celle d'un morceau de la bibliothèque, Infinity tant qu'on ne la connaît pas. */
export type Cadre = { dureeS: number; dureeDe: (morceau: Id) => number };
export type Empechement = 'trop_de_pistes' | 'trop_de_morceaux' | 'hors_du_morceau' | 'dans_un_fondu';
/** ailleurs : la partie en recouvrait une autre en entier, elle n'est pas dans la piste visée. */
export type Montage = { pistes: Piste[]; choisi: Id | null; ailleurs?: boolean };
export type Resultat = Montage | Empechement;
/** Un geste, à faire sur les pistes qu'on lui donne : il se refait si elles ont changé avant de partir. */
export type Calcul = (pistes: Piste[]) => Resultat;
type Etendue = { debut: number; fin: number };

// La milliseconde suffit à une place ; le départ se garde plus finement, pour que deux moitiés recollées redonnent le même son.
const PLACE = 0.001;
const DEPART = 1e-6;
const DE_DEPART = { depart_s: 0, duree_s: null, vitesse: 1, garder_hauteur: true, volume: -19, fondu_debut_s: 0, fondu_fin_s: 1.5 };

export const nouvelId = (): Id => crypto.randomUUID();
export const trouver = (pistes: Piste[], id: Id | null): { piste: number; partie: Partie } | null => {
	const piste = pistes.findIndex(({ parties }) => parties.some((partie) => partie.id === id));
	return piste === -1 ? null : { piste, partie: pistes[piste].parties.find((partie) => partie.id === id)! };
};
/** Le morceau visé n'y est plus, une annulation vient de le reprendre : le geste ne change rien. */
export const rien = (pistes: Piste[]): Montage => ({ pistes, choisi: null });
export const combienDeParties = (pistes: Piste[]) => pistes.reduce((total, { parties }) => total + parties.length, 0);
export const etendueDe = (partie: Partie, { dureeS, dureeDe }: Cadre): Etendue => ({ debut: partie.debut_s, fin: finDe(partie, dureeDe(partie.morceau), dureeS) });
const dernierDebut = ({ dureeS }: Cadre) => Math.max(0, dureeS - PARTIE_MIN_S);

const contient = (a: Etendue, b: Etendue) => a.debut <= b.debut && a.fin >= b.fin;
const tient = (partie: Partie, { parties }: Piste, cadre: Cadre) => {
	const ici = etendueDe(partie, cadre);
	return parties.every((autre) => { const la = etendueDe(autre, cadre); return !contient(ici, la) && !contient(la, ici); });
};
const sansPartie = (pistes: Piste[], id: Id) => pistes.map((piste) => (piste.parties.some((partie) => partie.id === id) ? { ...piste, parties: piste.parties.filter((partie) => partie.id !== id) } : piste));
const enPlace = (pistes: Piste[], id: Id, change: (partie: Partie) => Partie[]) =>
	pistes.map((piste) => (piste.parties.some((partie) => partie.id === id) ? { ...piste, parties: piste.parties.flatMap((partie) => (partie.id === id ? change(partie) : [partie])) } : piste));

/** Pose une partie dans la première piste visée où elle tient ; à défaut, ou si la première visée n'existe pas, dans une nouvelle. */
function poser(pistes: Piste[], visees: number[], partie: Partie, cadre: Cadre, idPiste: Id): Resultat {
	const nouvelle = visees.length === 0 || visees[0] >= pistes.length;
	const cible = nouvelle ? undefined : visees.find((place) => tient(partie, pistes[place], cadre));
	const ailleurs = !nouvelle && cible !== visees[0];
	if (cible === undefined) return pistes.length >= PISTES_MAX ? 'trop_de_pistes' : { pistes: [...pistes, { id: idPiste, coupee: false, parties: [partie] }], choisi: partie.id, ailleurs };
	const parties = [...pistes[cible].parties, partie].sort((a, b) => a.debut_s - b.debut_s);
	return { pistes: pistes.map((piste, place) => (place === cible ? { ...piste, parties } : piste)), choisi: partie.id, ailleurs };
}

/** Pendant un glissement, une piste vidée reste en place sous le doigt ; elle part au lâcher. */
export const sansVides = (montage: Montage): Montage => ({ ...montage, pistes: montage.pistes.filter(({ parties }) => parties.length > 0) });

/** Le premier morceau commence avec la vidéo, les suivants là où en est la lecture, chacun dans sa piste. */
export function ajouter(pistes: Piste[], morceau: Id, instantS: number, cadre: Cadre, neuf = nouvelId()): Resultat {
	if (combienDeParties(pistes) >= PARTIES_MAX) return 'trop_de_morceaux';
	const debut_s = pistes.length === 0 ? 0 : auPas(borner(instantS, 0, dernierDebut(cadre)), PLACE);
	return poser(pistes, [], { ...DE_DEPART, id: neuf, morceau, debut_s }, cadre, nouvelId());
}

/** versPiste peut valoir pistes.length : une nouvelle piste, qui portera idPiste. */
export function deplacer(pistes: Piste[], id: Id, debutS: number, versPiste: number, cadre: Cadre, idPiste = nouvelId()): Resultat {
	const ici = trouver(pistes, id);
	if (ici === null) return rien(pistes);
	const { piste, partie } = ici;
	const reste = sansPartie(pistes, id);
	// Seule dans sa piste, la sortir vers une nouvelle ne changerait rien.
	const vise = versPiste >= pistes.length && reste[piste].parties.length === 0 ? piste : versPiste;
	return poser(reste, [...new Set([vise, piste])], { ...partie, debut_s: auPas(borner(debutS, 0, dernierDebut(cadre)), PLACE) }, cadre, idPiste);
}

/** Tire un bout, dans la limite du son d'origine, sans recouvrir une voisine en entier ni finir dedans. */
export function rogner(pistes: Piste[], id: Id, bord: 'debut' | 'fin', instantS: number, cadre: Cadre): Montage {
	const ici = trouver(pistes, id);
	if (ici === null) return rien(pistes);
	const { piste, partie } = ici;
	const { debut, fin } = etendueDe(partie, cadre);
	const voisines = pistes[piste].parties.filter((autre) => autre.id !== id).map((autre) => etendueDe(autre, cadre));
	const rendre = (changement: Partial<Partie>): Montage => ({ pistes: enPlace(pistes, id, () => [{ ...partie, ...changement }]), choisi: id });
	if (bord === 'fin') {
		const auBout = finDe({ ...partie, duree_s: null }, cadre.dureeDe(partie.morceau), cadre.dureeS);
		const max = Math.min(auBout, ...voisines.filter((autre) => autre.debut > debut).map((autre) => autre.fin - PARTIE_MIN_S));
		const min = Math.max(debut + PARTIE_MIN_S, ...voisines.filter((autre) => autre.debut < debut).map((autre) => autre.fin + PARTIE_MIN_S));
		const voulue = borner(instantS, min, Math.max(min, max));
		const duree_s = voulue >= auBout - PLACE ? null : auPas(voulue - debut, PLACE);
		return rendre({ duree_s, volume: recouper(partie.volume, 0, duree_s ?? Infinity) });
	}
	const min = Math.max(0, debut - partie.depart_s / partie.vitesse, ...voisines.filter((autre) => autre.fin < fin).map((autre) => autre.debut + PARTIE_MIN_S));
	const max = Math.min(fin - PARTIE_MIN_S, ...voisines.filter((autre) => autre.fin > fin).map((autre) => autre.debut - PARTIE_MIN_S));
	const debut_s = auPas(borner(instantS, min, Math.max(min, max)), PLACE);
	const decalage = debut_s - debut;
	return rendre({ debut_s, depart_s: auPas(Math.max(0, partie.depart_s + decalage * partie.vitesse), DEPART), duree_s: partie.duree_s === null ? null : auPas(fin - debut_s, PLACE), volume: recouper(partie.volume, decalage) });
}

/** Deux parties qui se suivent, sans rien changer au son. Celle de droite est choisie. */
export function couper(pistes: Piste[], id: Id, instantS: number, cadre: Cadre, neuf = nouvelId()): Resultat {
	const ici = trouver(pistes, id);
	if (ici === null) return rien(pistes);
	const { piste, partie } = ici;
	const instant = auPas(instantS, PLACE);
	const passe = auPas(instant - partie.debut_s, PLACE);
	const { fin } = etendueDe(partie, cadre);
	if (passe < PARTIE_MIN_S || instant > fin - PARTIE_MIN_S) return 'hors_du_morceau';
	if (combienDeParties(pistes) >= PARTIES_MAX) return 'trop_de_morceaux';
	// Un fondu ou un croisement coupé en deux repartirait de zéro : le son changerait.
	const croisee = pistes[piste].parties.some((autre) => { const la = etendueDe(autre, cadre); return autre.id !== id && instant > la.debut && instant < la.fin; });
	if (passe < partie.fondu_debut_s || instant > fin - partie.fondu_fin_s || croisee) return 'dans_un_fondu';
	const gauche = { ...partie, duree_s: passe, volume: recouper(partie.volume, 0, passe), fondu_fin_s: 0 };
	const droite = { ...partie, id: neuf, debut_s: instant, depart_s: auPas(partie.depart_s + passe * partie.vitesse, DEPART), duree_s: partie.duree_s === null ? null : auPas(partie.duree_s - passe, PLACE), volume: recouper(partie.volume, passe), fondu_debut_s: 0 };
	return { pistes: enPlace(pistes, id, () => [gauche, droite]), choisi: droite.id };
}

/** La copie suit l'original ; s'il va jusqu'à la fin de la vidéo, elle va dans une nouvelle piste, là où en est la lecture. */
export function dupliquer(pistes: Piste[], id: Id, instantS: number, cadre: Cadre, neuf = nouvelId()): Resultat {
	const ici = trouver(pistes, id);
	if (ici === null) return rien(pistes);
	if (combienDeParties(pistes) >= PARTIES_MAX) return 'trop_de_morceaux';
	const { piste, partie } = ici;
	const { fin } = etendueDe(partie, cadre);
	const suit = fin <= dernierDebut(cadre);
	return poser(pistes, suit ? [piste] : [], { ...partie, id: neuf, debut_s: auPas(suit ? fin : borner(instantS, 0, dernierDebut(cadre)), PLACE) }, cadre, nouvelId());
}

export const supprimer = (pistes: Piste[], id: Id): Montage => sansVides({ pistes: sansPartie(pistes, id), choisi: null });

/** Une vitesse plus lente allonge la partie : si elle en recouvre alors une autre en entier, elle change de piste. */
export function modifier(pistes: Piste[], id: Id, changement: Partial<Omit<Partie, 'id'>>, cadre: Cadre): Resultat {
	const ici = trouver(pistes, id);
	if (ici === null) return rien(pistes);
	const { piste, partie } = ici;
	const changee = { ...partie, ...changement };
	if (etendueDe(changee, cadre).fin === etendueDe(partie, cadre).fin) return { pistes: enPlace(pistes, id, () => [changee]), choisi: id };
	const resultat = poser(sansPartie(pistes, id), [piste], changee, cadre, nouvelId());
	return typeof resultat === 'string' ? resultat : sansVides(resultat);
}

/** Le nouveau morceau prend la place, le volume, la vitesse et les fondus de l'ancien, depuis son début. */
export const remplacer = (pistes: Piste[], id: Id, morceau: Id, cadre: Cadre) => modifier(pistes, id, { morceau, depart_s: 0 }, cadre);

export const basculerLeSon = (pistes: Piste[], id: Id): Piste[] => pistes.map((piste) => (piste.id === id ? { ...piste, coupee: !piste.coupee } : piste));

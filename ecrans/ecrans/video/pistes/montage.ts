// Les gestes sur les pistes de son, celles de Musique ou d'un montage : chacun part des pistes d'avant et en rend de nouvelles,
// dans les bornes que le moteur accepte, ou dit pourquoi il n'est pas possible. Un morceau se désigne par son identifiant, jamais par sa place.
import { PARTIE_MIN_S, PARTIES_MAX, PISTES_MAX } from '../../../plateforme/contrat/bornes.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import type { Partie } from '../../../plateforme/contrat/Partie.ts';
import type { Piste } from '../../../plateforme/contrat/Piste.ts';
import { finDe } from '../../../son/mixage.ts';
import { auPas, borner, recouper } from './volume.ts';

type Reglages<P extends Piste> = { /** Les places et les durées tombent sur ses multiples, en secondes. */ pas: number; partiesMax: number; pistesMax: number; pisteNeuve: (id: Id) => P };
/**
 * dureeS : celle de la vidéo. dureeDe : celle d'un morceau, Infinity tant qu'on ne la connaît pas. Musique se passe du reste ;
 * des pistes qui portent plus que les siennes doivent tout dire, sinon une piste neuve naîtrait incomplète.
 */
export type Cadre<P extends Piste = Piste> = { dureeS: number; dureeDe: (morceau: Id) => number } & (Piste extends P ? Partial<Reglages<P>> : Reglages<P>);
type Empechement = 'trop_de_pistes' | 'trop_de_morceaux' | 'hors_du_morceau' | 'dans_un_fondu';
/** ailleurs : la partie en recouvrait une autre en entier, elle n'est pas dans la piste visée. */
export type EtatPistes<P extends Piste = Piste> = { pistes: P[]; choisi: Id | null; ailleurs?: boolean };
export type Resultat<P extends Piste = Piste> = EtatPistes<P> | Empechement;
/** Un geste, à faire sur les pistes qu'on lui donne : il se refait si elles ont changé avant de partir. */
export type Calcul<P extends Piste = Piste> = (pistes: P[]) => Resultat<P>;
type Etendue = { debut: number; fin: number };

// La milliseconde suffit à une place.
const MUSIQUE: Reglages<Piste> = { pas: 0.001, partiesMax: PARTIES_MAX, pistesMax: PISTES_MAX, pisteNeuve: (id) => ({ id, coupee: false, parties: [] }) };
const reglagesDe = <P extends Piste>(cadre: Cadre<P>): Reglages<P> => ({ ...(MUSIQUE as Reglages<P>), ...cadre });
// Plus fin qu'une place : deux moitiés recollées redonnent le même son.
const DEPART = 1e-6;
const DE_DEPART = { depart_s: 0, duree_s: null, vitesse: 1, garder_hauteur: true, volume: -19, fondu_debut_s: 0, fondu_fin_s: 1.5 };

export const nouvelId = (): Id => crypto.randomUUID();
export const trouver = (pistes: Piste[], id: Id | null): { piste: number; partie: Partie } | null => {
	const piste = pistes.findIndex(({ parties }) => parties.some((partie) => partie.id === id));
	return piste === -1 ? null : { piste, partie: pistes[piste].parties.find((partie) => partie.id === id)! };
};
/** Le morceau visé n'y est plus, une annulation vient de le reprendre : le geste ne change rien. */
export const rien = <P extends Piste>(pistes: P[]): EtatPistes<P> => ({ pistes, choisi: null });
const combienDeParties = (pistes: Piste[]) => pistes.reduce((total, { parties }) => total + parties.length, 0);
export const etendueDe = (partie: Partie, { dureeS, dureeDe }: Pick<Cadre, 'dureeS' | 'dureeDe'>): Etendue => ({ debut: partie.debut_s, fin: finDe(partie, dureeDe(partie.morceau), dureeS) });
/** La plus courte partie qui tombe sur le pas. La marge rattrape les traces de calcul : 0,1 ÷ (1 ÷ 30) dépasse 3 de peu. */
const plusCourte = <P extends Piste>(cadre: Cadre<P>) => { const { pas } = reglagesDe(cadre); return Math.ceil(PARTIE_MIN_S / pas - 1e-6) * pas; };
const dernierDebut = <P extends Piste>(cadre: Cadre<P>) => Math.max(0, cadre.dureeS - plusCourte(cadre));

const contient = (a: Etendue, b: Etendue) => a.debut <= b.debut && a.fin >= b.fin;
const tient = <P extends Piste>(partie: Partie, { parties }: P, cadre: Cadre<P>) => {
	const ici = etendueDe(partie, cadre);
	return parties.every((autre) => { const la = etendueDe(autre, cadre); return !contient(ici, la) && !contient(la, ici); });
};
const sansPartie = <P extends Piste>(pistes: P[], id: Id): P[] => pistes.map((piste) => (piste.parties.some((partie) => partie.id === id) ? { ...piste, parties: piste.parties.filter((partie) => partie.id !== id) } : piste));
const enPlace = <P extends Piste>(pistes: P[], id: Id, change: (partie: Partie) => Partie[]): P[] =>
	pistes.map((piste) => (piste.parties.some((partie) => partie.id === id) ? { ...piste, parties: piste.parties.flatMap((partie) => (partie.id === id ? change(partie) : [partie])) } : piste));

/** Pose une partie dans la première piste visée où elle tient ; à défaut, ou si la première visée n'existe pas, dans une nouvelle. */
function poser<P extends Piste>(pistes: P[], visees: number[], partie: Partie, cadre: Cadre<P>, idPiste: Id): Resultat<P> {
	const { pistesMax, pisteNeuve } = reglagesDe(cadre);
	const nouvelle = visees.length === 0 || visees[0] >= pistes.length;
	const cible = nouvelle ? undefined : visees.find((place) => tient(partie, pistes[place], cadre));
	const ailleurs = !nouvelle && cible !== visees[0];
	if (cible === undefined) return pistes.length >= pistesMax ? 'trop_de_pistes' : { pistes: [...pistes, { ...pisteNeuve(idPiste), parties: [partie] }], choisi: partie.id, ailleurs };
	const parties = [...pistes[cible].parties, partie].sort((a, b) => a.debut_s - b.debut_s);
	return { pistes: pistes.map((piste, place) => (place === cible ? { ...piste, parties } : piste)), choisi: partie.id, ailleurs };
}

/** Pendant un glissement, une piste vidée reste en place sous le doigt ; elle part au lâcher. */
export const sansVides = <P extends Piste>(etat: EtatPistes<P>): EtatPistes<P> => ({ ...etat, pistes: etat.pistes.filter(({ parties }) => parties.length > 0) });

/** Le premier morceau commence avec la vidéo, les suivants là où en est la lecture, chacun dans sa piste. */
export function ajouter<P extends Piste>(pistes: P[], morceau: Id, instantS: number, cadre: Cadre<P>, neuf = nouvelId()): Resultat<P> {
	const { pas, partiesMax } = reglagesDe(cadre);
	if (combienDeParties(pistes) >= partiesMax) return 'trop_de_morceaux';
	const debut_s = pistes.length === 0 ? 0 : auPas(borner(instantS, 0, dernierDebut(cadre)), pas);
	return poser(pistes, [], { ...DE_DEPART, id: neuf, morceau, debut_s }, cadre, nouvelId());
}

/** versPiste peut valoir pistes.length : une nouvelle piste, qui portera idPiste. */
export function deplacer<P extends Piste>(pistes: P[], id: Id, debutS: number, versPiste: number, cadre: Cadre<P>, idPiste = nouvelId()): Resultat<P> {
	const ici = trouver(pistes, id);
	if (ici === null) return rien(pistes);
	const { piste, partie } = ici;
	const { pas } = reglagesDe(cadre);
	const reste = sansPartie(pistes, id);
	// Seule dans sa piste, la sortir vers une nouvelle ne changerait rien.
	const vise = versPiste >= pistes.length && reste[piste].parties.length === 0 ? piste : versPiste;
	return poser(reste, [...new Set([vise, piste])], { ...partie, debut_s: auPas(borner(debutS, 0, dernierDebut(cadre)), pas) }, cadre, idPiste);
}

/** Tire un bout, dans la limite du son d'origine, sans recouvrir une voisine en entier ni finir dedans. */
export function rogner<P extends Piste>(pistes: P[], id: Id, bord: 'debut' | 'fin', instantS: number, cadre: Cadre<P>): EtatPistes<P> {
	const ici = trouver(pistes, id);
	if (ici === null) return rien(pistes);
	const { piste, partie } = ici;
	const [{ pas }, minS] = [reglagesDe(cadre), plusCourte(cadre)];
	const { debut, fin } = etendueDe(partie, cadre);
	const voisines = pistes[piste].parties.filter((autre) => autre.id !== id).map((autre) => etendueDe(autre, cadre));
	const rendre = (changement: Partial<Partie>): EtatPistes<P> => ({ pistes: enPlace(pistes, id, () => [{ ...partie, ...changement }]), choisi: id });
	if (bord === 'fin') {
		const auBout = finDe({ ...partie, duree_s: null }, cadre.dureeDe(partie.morceau), cadre.dureeS);
		const max = Math.min(auBout, ...voisines.filter((autre) => autre.debut > debut).map((autre) => autre.fin - minS));
		const min = Math.max(debut + minS, ...voisines.filter((autre) => autre.debut < debut).map((autre) => autre.fin + minS));
		const voulue = borner(instantS, min, Math.max(min, max));
		const duree_s = voulue >= auBout - pas ? null : auPas(voulue - debut, pas);
		return rendre({ duree_s, volume: recouper(partie.volume, 0, duree_s ?? Infinity) });
	}
	const min = Math.max(0, debut - partie.depart_s / partie.vitesse, ...voisines.filter((autre) => autre.fin < fin).map((autre) => autre.debut + minS));
	const max = Math.min(fin - minS, ...voisines.filter((autre) => autre.fin > fin).map((autre) => autre.debut - minS));
	const debut_s = auPas(borner(instantS, min, Math.max(min, max)), pas);
	const decalage = debut_s - debut;
	return rendre({ debut_s, depart_s: auPas(Math.max(0, partie.depart_s + decalage * partie.vitesse), DEPART), duree_s: partie.duree_s === null ? null : auPas(partie.duree_s - decalage, pas), volume: recouper(partie.volume, decalage) });
}

/** Deux parties qui se suivent, sans rien changer au son. Celle de droite est choisie. */
export function couper<P extends Piste>(pistes: P[], id: Id, instantS: number, cadre: Cadre<P>, neuf = nouvelId()): Resultat<P> {
	const ici = trouver(pistes, id);
	if (ici === null) return rien(pistes);
	const { piste, partie } = ici;
	const [{ pas, partiesMax }, minS] = [reglagesDe(cadre), plusCourte(cadre)];
	const instant = auPas(instantS, pas);
	const passe = auPas(instant - partie.debut_s, pas);
	const { fin } = etendueDe(partie, cadre);
	if (passe < minS || instant > fin - minS) return 'hors_du_morceau';
	if (combienDeParties(pistes) >= partiesMax) return 'trop_de_morceaux';
	// Un fondu ou un croisement coupé en deux repartirait de zéro : le son changerait.
	const croisee = pistes[piste].parties.some((autre) => { const la = etendueDe(autre, cadre); return autre.id !== id && instant > la.debut && instant < la.fin; });
	if (passe < partie.fondu_debut_s || instant > fin - partie.fondu_fin_s || croisee) return 'dans_un_fondu';
	const gauche = { ...partie, duree_s: passe, volume: recouper(partie.volume, 0, passe), fondu_fin_s: 0 };
	const droite = { ...partie, id: neuf, debut_s: instant, depart_s: auPas(partie.depart_s + passe * partie.vitesse, DEPART), duree_s: partie.duree_s === null ? null : auPas(partie.duree_s - passe, pas), volume: recouper(partie.volume, passe), fondu_debut_s: 0 };
	return { pistes: enPlace(pistes, id, () => [gauche, droite]), choisi: droite.id };
}

/** La copie suit l'original, sur une autre piste si la place y est prise ; s'il va jusqu'à la fin de la vidéo, sur une nouvelle, là où en est la lecture. */
export function dupliquer<P extends Piste>(pistes: P[], id: Id, instantS: number, cadre: Cadre<P>, neuf = nouvelId()): Resultat<P> {
	const { pas, partiesMax } = reglagesDe(cadre);
	const ici = trouver(pistes, id);
	if (ici === null) return rien(pistes);
	if (combienDeParties(pistes) >= partiesMax) return 'trop_de_morceaux';
	const { piste, partie } = ici;
	const { fin } = etendueDe(partie, cadre);
	const suit = fin <= dernierDebut(cadre);
	const copie = { ...partie, id: neuf, debut_s: auPas(suit ? fin : borner(instantS, 0, dernierDebut(cadre)), pas) };
	const prise = (la: number) => pistes[la].parties.some((autre) => { const [a, b] = [copie, autre].map((un) => etendueDe(un, { ...cadre, dureeS: Infinity })); return Math.min(a.fin, b.fin) - Math.max(a.debut, b.debut) > pas / 2 + 1e-9; });
	const libres = [piste, ...pistes.keys()].filter((la) => pistes[la].coupee === pistes[piste].coupee && !prise(la));
	return poser(pistes, suit ? libres : [], copie, cadre, nouvelId());
}

export const supprimer = <P extends Piste>(pistes: P[], id: Id): EtatPistes<P> => sansVides({ pistes: sansPartie(pistes, id), choisi: null });

/** Une vitesse plus lente allonge la partie : si elle en recouvre alors une autre en entier, elle change de piste. */
export function modifier<P extends Piste>(pistes: P[], id: Id, changement: Partial<Omit<Partie, 'id'>>, cadre: Cadre<P>): Resultat<P> {
	const ici = trouver(pistes, id);
	if (ici === null) return rien(pistes);
	const { piste, partie } = ici;
	const changee = { ...partie, ...changement };
	if (etendueDe(changee, cadre).fin === etendueDe(partie, cadre).fin) return { pistes: enPlace(pistes, id, () => [changee]), choisi: id };
	const resultat = poser(sansPartie(pistes, id), [piste], changee, cadre, nouvelId());
	return typeof resultat === 'string' ? resultat : sansVides(resultat);
}

/** Le nouveau morceau prend la place, le volume, la vitesse et les fondus de l'ancien, depuis son début. */
export const remplacer = <P extends Piste>(pistes: P[], id: Id, morceau: Id, cadre: Cadre<P>) => modifier(pistes, id, { morceau, depart_s: 0 }, cadre);

export const basculerLeSon = <P extends Piste>(pistes: P[], id: Id): P[] => pistes.map((piste) => (piste.id === id ? { ...piste, coupee: !piste.coupee } : piste));

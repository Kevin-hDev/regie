// Ce que donne un morceau qu'on tire, d'où qu'on l'attrape. Tout part de l'état d'avant le geste : revenir sur ses pas ne laisse rien.
import { FONDU_MAX_S } from '../../../plateforme/contrat/bornes.ts';
import type { GesteMusique } from '../../../plateforme/contrat/GesteMusique.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import type { Piste } from '../../../plateforme/contrat/Piste.ts';
import { deplacer, etendueDe, modifier, rien, rogner, trouver, type Cadre, type Resultat } from './montage.ts';

export type Prise = 'corps' | 'debut' | 'fin' | 'fonduDebut' | 'fonduFin';
export type Tirage = {
	prise: Prise; deltaS: number;
	/** La piste sous le doigt ; leur nombre : une nouvelle, qui portera idPiste pendant tout le geste. */
	versPiste: number; idPiste: Id;
	lectureS: number; /** À cette distance, un bord se colle. */ seuilS: number;
	/** D'autres instants où s'arrêter, hors de ces pistes. */ aimants?: number[];
};
export const GESTES = { corps: 'deplacer', debut: 'raccourcir', fin: 'raccourcir', fonduDebut: 'fondu', fonduFin: 'fondu' } as const satisfies Record<Prise, GesteMusique>;

/** Les instants où les bords s'arrêtent d'eux-mêmes : le début, la fin, la lecture, les bords des autres parties. */
const aimantsDe = <P extends Piste>(pistes: P[], id: Id, lectureS: number, cadre: Cadre<P>): number[] =>
	[0, cadre.dureeS, lectureS, ...pistes.flatMap(({ parties }) => parties.flatMap((partie) => { const { debut, fin } = etendueDe(partie, cadre); return partie.id === id ? [] : [debut, fin]; }))];

/** Le plus proche des aimants à moins de seuilS, sinon l'instant lui-même. */
export function coller(instantS: number, aimants: number[], seuilS: number): number {
	const proche = aimants.reduce((mieux, aimant) => (Math.abs(aimant - instantS) < Math.abs(mieux - instantS) ? aimant : mieux), Infinity);
	return Math.abs(proche - instantS) <= seuilS ? proche : instantS;
}

export function tirer<P extends Piste>(pistes: P[], id: Id, { prise, deltaS, versPiste, idPiste, lectureS, seuilS, aimants: ailleurs = [] }: Tirage, cadre: Cadre<P>): Resultat<P> {
	const partie = trouver(pistes, id)?.partie;
	if (partie === undefined) return rien(pistes);
	const { debut, fin } = etendueDe(partie, cadre);
	const longueur = fin - debut;
	const aimants = [...aimantsDe(pistes, id, lectureS, cadre), ...ailleurs];
	const aimanter = (instantS: number) => coller(instantS, aimants, seuilS);
	if (prise === 'debut' || prise === 'fin') return rogner(pistes, id, prise, aimanter((prise === 'debut' ? debut : fin) + deltaS), cadre);
	if (prise === 'corps') {
		const vise = debut + deltaS;
		const place = aimanter(vise);
		return deplacer(pistes, id, place === vise ? aimanter(vise + longueur) - longueur : place, versPiste, cadre, idPiste);
	}
	const [champ, sens] = prise === 'fonduDebut' ? (['fondu_debut_s', 1] as const) : (['fondu_fin_s', -1] as const);
	const voulu = Math.max(0, Math.min(FONDU_MAX_S, longueur, partie[champ] + sens * deltaS));
	// Vers le bas : arrondi au plus proche, un fondu dépasserait un morceau plus court que lui.
	return modifier(pistes, id, { [champ]: Math.floor(voulu * 10 + 0.001) / 10 }, cadre);
}

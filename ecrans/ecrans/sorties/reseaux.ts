// Les réseaux d'une vidéo : ceux de son compte d'abord.
import type { Compte } from '../../plateforme/contrat/Compte.ts';
import type { Reseau } from '../../plateforme/contrat/Reseau.ts';
import type { VideoDetail } from '../../plateforme/contrat/VideoDetail.ts';
import { RESEAUX } from '../../textes/francais.ts';

const TOUS = Object.keys(RESEAUX) as Reseau[];

export type ReseauxVideo = { compte: Compte | null; siens: Reseau[]; autres: Reseau[] };

export function reseauxDe({ controle, fiche }: Pick<VideoDetail, 'controle' | 'fiche'>, comptes: Compte[]): ReseauxVideo {
	const voulu = controle?.compte ?? fiche.controle.compte;
	// Un seul compte : c'est le sien, sans avoir à le dire.
	const compte = comptes.find(({ id }) => id === voulu) ?? (comptes.length === 1 ? comptes[0] : null);
	const siens = TOUS.filter((reseau) => compte?.reseaux[reseau] !== undefined && !fiche.controle.sans.includes(reseau));
	return { compte, siens, autres: TOUS.filter((reseau) => !siens.includes(reseau)) };
}

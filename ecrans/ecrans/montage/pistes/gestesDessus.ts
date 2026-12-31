// Les dessus et les sous-titres sur les pistes : où ils sont, et ce que leur font les outils. `gestes.ts` aiguille ici.
import type { ChangementMontage } from '../../../plateforme/contrat/ChangementMontage.ts';
import type { Dessus } from '../../../plateforme/contrat/Dessus.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import type { Montage } from '../../../plateforme/contrat/Montage.ts';
import { imageDe, instantDe, mediaDe, plusCourt } from '../../../montage/temps.ts';
import { phrasesVues, type PhraseVue } from '../../../montage/sousTitres.ts';
import { coller } from '../../video/pistes/tirer.ts';
import type { Voulu } from './gestes.ts';

export type CibleDessus = { id: Id; debutS: number; finS: number } & ({ genre: 'texte' | 'image'; dessus: Dessus; rang: number } | { genre: 'sous-titre'; phrase: PhraseVue });
export type Prise = 'corps' | 'debut' | 'fin';

/** Un fichier lu deux fois porte deux fois ses phrases : la même se choisit, où qu'elle soit. */
export const idPhrase = ({ media, id }: { media: Id; id: Id }): Id => `${media}/${id}`;

export function ciblesDessus(montage: Montage): CibleDessus[] {
	return [
		...montage.dessus.map((dessus, rang) => ({ genre: dessus.contenu.sorte === 'texte' ? ('texte' as const) : ('image' as const), id: dessus.id, dessus, rang, debutS: dessus.debut_s, finS: dessus.debut_s + dessus.duree_s })),
		...phrasesVues(montage).map((phrase) => ({ genre: 'sous-titre' as const, id: idPhrase(phrase), phrase, debutS: phrase.debut_s, finS: phrase.fin_s })),
	];
}

const poser = (dessus: Dessus, rang: number | null = null): ChangementMontage => ({ quoi: 'poser_dessus', dessus, rang });
/** Le nombre d'images que peut encore durer un dessus qui commence à `depart_s` de son fichier. */
function auPlus(montage: Montage, { contenu }: Dessus): number {
	const media = contenu.sorte === 'media' ? mediaDe(montage, contenu.media) : undefined;
	return contenu.sorte === 'media' && media?.genre === 'video' ? imageDe(media.mesures.duree_s - contenu.depart_s, montage.format.images_par_s) : Infinity;
}
const avecDepart = ({ contenu }: Dessus, secondes: number): Dessus['contenu'] => (contenu.sorte === 'media' ? { ...contenu, depart_s: Math.max(0, contenu.depart_s + secondes) } : contenu);

/** En images : `bord` gagne ou perd `images` au bout qu'on tire. */
function rogne(montage: Montage, dessus: Dessus, bord: 'debut' | 'fin', images: number): Dessus {
	const ips = montage.format.images_par_s;
	const [debut, duree, court] = [imageDe(dessus.debut_s, ips), imageDe(dessus.duree_s, ips), plusCourt(ips)];
	if (bord === 'fin') return { ...dessus, duree_s: instantDe(Math.max(court, Math.min(duree + images, auPlus(montage, dessus))), ips) };
	const depart = dessus.contenu.sorte === 'media' && mediaDe(montage, dessus.contenu.media)?.genre === 'video' ? -imageDe(dessus.contenu.depart_s, ips) : -Infinity;
	const pris = Math.max(-debut, depart, Math.min(images, duree - court));
	return { ...dessus, debut_s: instantDe(debut + pris, ips), duree_s: instantDe(duree - pris, ips), contenu: avecDepart(dessus, instantDe(pris, ips)) };
}

/** Ce que devient un dessus tiré de `ecartS` ; ses bords se collent aux `aimants`. */
export function tirer(montage: Montage, dessus: Dessus, prise: Prise, ecartS: number, aimants: number[], seuilS: number): Dessus {
	const ips = montage.format.images_par_s;
	if (prise !== 'corps') {
		const bord = prise === 'debut' ? dessus.debut_s : dessus.debut_s + dessus.duree_s;
		return rogne(montage, dessus, prise, imageDe(coller(bord + ecartS, aimants, seuilS) - bord, ips));
	}
	let debut = dessus.debut_s + ecartS;
	const colle = coller(debut, aimants, seuilS);
	debut = colle !== debut ? colle : coller(debut + dessus.duree_s, aimants, seuilS) - dessus.duree_s;
	return { ...dessus, debut_s: instantDe(Math.max(0, imageDe(debut, ips)), ips) };
}

export function couperDessus(montage: Montage, cible: CibleDessus, t: number, neuf: Id): Voulu | 'suit_la_voix' | 'trop_pres_du_bord' {
	if (cible.genre === 'sous-titre') return 'suit_la_voix';
	const ips = montage.format.images_par_s;
	const passe = imageDe(t, ips) - imageDe(cible.debutS, ips);
	const reste = imageDe(cible.finS, ips) - imageDe(t, ips);
	if (passe < plusCourt(ips) || reste < plusCourt(ips)) return 'trop_pres_du_bord';
	const avant: Dessus = { ...cible.dessus, duree_s: instantDe(passe, ips), depart: 'aucune' };
	const apres: Dessus = { ...rogne(montage, cible.dessus, 'debut', passe), id: neuf, arrivee: 'aucune' };
	return { geste: 'couper', changements: [poser(avant), poser(apres, cible.rang + 1)], choisi: neuf };
}

export function enleverDessus(montage: Montage, cible: CibleDessus, t: number, cote: 'avant' | 'apres'): Voulu | 'suit_la_voix' | 'trop_pres_du_bord' {
	if (cible.genre === 'sous-titre') return 'suit_la_voix';
	const ips = montage.format.images_par_s;
	const passe = imageDe(t, ips) - imageDe(cible.debutS, ips);
	const reste = imageDe(cible.finS, ips) - imageDe(t, ips);
	if (cote === 'avant' ? passe === 0 || reste < plusCourt(ips) : passe < plusCourt(ips)) return 'trop_pres_du_bord';
	return { geste: 'raccourcir', changements: [poser(rogne(montage, cible.dessus, cote === 'avant' ? 'debut' : 'fin', cote === 'avant' ? passe : -reste))], choisi: cible.id };
}

/** La copie suit l'original, juste après lui. */
export function dupliquerDessus(cible: CibleDessus, neuf: Id): Voulu | 'suit_la_voix' {
	if (cible.genre === 'sous-titre') return 'suit_la_voix';
	return { geste: 'dupliquer', changements: [poser({ ...cible.dessus, id: neuf, debut_s: cible.finS }, cible.rang + 1)], choisi: neuf };
}

export function retirerDessus(cible: CibleDessus): Voulu {
	const changement: ChangementMontage = cible.genre === 'sous-titre' ? { quoi: 'retirer_phrase', media: cible.phrase.media, id: cible.phrase.id } : { quoi: 'retirer_dessus', id: cible.dessus.id };
	return { geste: 'retirer', changements: [changement], choisi: null };
}

/** Au clavier, `dx` images depuis là où on le voit. */
export function deplacerDessus(montage: Montage, cible: CibleDessus, ici: CibleDessus, dx: number): Voulu | 'suit_la_voix' {
	if (cible.genre === 'sous-titre') return 'suit_la_voix';
	const ips = montage.format.images_par_s;
	const debut_s = instantDe(Math.max(0, imageDe(ici.debutS, ips) + dx), ips);
	return { geste: 'deplacer', changements: [poser({ ...cible.dessus, debut_s })], choisi: cible.id };
}

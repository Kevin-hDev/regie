// Prendre un morceau pour la vidéo. Un son trouvé dans un dossier se copie d'abord : sa prise attend ici, dans la vidéo ouverte, et non dans la liste, qui part au premier autre geste.
import { useEffect, type Dispatch, type SetStateAction } from 'react';
import { useAvis } from '../../../composants/Avis.tsx';
import type { Lecteur } from '../../../lecteur/useLecteur.ts';
import { PARTIES_MAX } from '../../../plateforme/contrat/bornes.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import type { SonDesigne } from '../../../plateforme/contrat/SonDesigne.ts';
import type { SonTrouve } from '../../../plateforme/contrat/SonTrouve.ts';
import { EMPECHEMENTS } from '../../../textes/musique.ts';
import { useAjouter } from '../../bibliotheque/ajout.ts';
import { ajouter, nouvelId, remplacer, type Cadre } from '../pistes/montage.ts';
import type { MusiqueVideo } from './useMusique.ts';

/** Ce que le geste voulait, au moment du clic. aLaPlaceDe : le morceau qu'on remplaçait. */
type Vise = { instantS: number; dejaDedans: boolean; aLaPlaceDe: Id | null };
/** id : null pendant la copie, puis ce qu'elle a donné à la bibliothèque. */
export type Prise = { son: SonTrouve; vise: Vise; id: Id | null };

const meme = (a: SonDesigne, b: SonDesigne) => a.source === b.source && a.chemin === b.chemin;

/** Les prises vivent dans l'écran : tant qu'il en reste, `useMusique` garde la bibliothèque lue. */
export function usePrise(musique: MusiqueVideo, cadre: Cadre, lecteur: Lecteur, prises: Prise[], setPrises: Dispatch<SetStateAction<Prise[]>>) {
	const copier = useAjouter();
	const dire = useAvis();
	const viser = (): Vise => ({ instantS: lecteur.instant(), dejaDedans: musique.choix === 'deja_dedans', aLaPlaceDe: musique.remplace ? musique.choisi : null });

	/** « + » ou double-clic : sur une piste, à la place du morceau qu'on remplace, ou coché parmi ceux déjà dans la vidéo. */
	const prendre = (id: Id, { instantS, dejaDedans, aLaPlaceDe } = viser()) => {
		const neuf = nouvelId();
		if (dejaDedans) musique.choisirMusique('deja_dedans', (notes) => (notes.includes(id) ? notes.filter((un) => un !== id) : [...notes, id]));
		else if (aLaPlaceDe !== null) musique.faire('remplacer', (avant) => remplacer(avant, aLaPlaceDe, id, cadre));
		else musique.faire('ajouter', (avant) => ajouter(avant, id, instantS, cadre, neuf));
	};

	// Une par affichage : la suivante part des pistes que celle-ci laisse. La pose a besoin de la durée, donc de la bibliothèque relue ; et elle change le morceau choisi, donc pas pendant qu'on en tient un.
	useEffect(() => {
		const prete = prises.find(({ id }) => id !== null && musique.morceaux.has(id));
		if (prete === undefined || musique.enGeste) return;
		setPrises((file) => file.filter((une) => une !== prete));
		// Déjà coché, le reprendre le décocherait.
		if (!prete.vise.dejaDedans || !musique.deja.includes(prete.id!)) prendre(prete.id!, prete.vise);
	}, [prises, musique.morceaux, musique.enGeste]);

	const enPrise = (son: SonTrouve) => prises.some((une) => meme(une.son, son));
	/** Rend vrai une fois le son dans la bibliothèque. */
	const prendreTrouve = async (son: SonTrouve): Promise<boolean> => {
		if (enPrise(son)) return false;
		if (prises.length >= PARTIES_MAX) { dire(EMPECHEMENTS.trop_de_morceaux); return false; }
		const vise = viser();
		setPrises((file) => [...file, { son, vise, id: null }]);
		const id = await copier(son.rayon, son);
		setPrises((file) => (id === undefined ? file.filter((une) => !meme(une.son, son)) : file.map((une) => (meme(une.son, son) ? { ...une, id } : une))));
		return id !== undefined;
	};
	return { prendre, prendreTrouve, enPrise };
}
export type PriseVideo = ReturnType<typeof usePrise>;

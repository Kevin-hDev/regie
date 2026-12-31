// Les fichiers qu'on apporte, choisis ou lâchés : Régie dit d'abord où ils sont, et ce qui vient d'ailleurs se demande.
import { useEffect, useRef, useState } from 'react';
import { useAvis } from '../../composants/Avis.tsx';
import { useAction } from '../../donnees/useAction.ts';
import type { AjoutMontage } from '../../plateforme/contrat/AjoutMontage.ts';
import type { Depot } from '../../plateforme/contrat/Depot.ts';
import type { Id } from '../../plateforme/contrat/Id.ts';
import type { MediaMontage } from '../../plateforme/contrat/MediaMontage.ts';
import type { Rayon } from '../../plateforme/contrat/Rayon.ts';
import type { VideoVue } from '../../plateforme/contrat/VideoVue.ts';
import { MONTAGE_MAX_S, PHOTO_S } from '../../plateforme/contrat/bornes.ts';
import { usePlateforme } from '../../plateforme/contexte.tsx';
import { enErreur } from '../../plateforme/plateforme.ts';
import { SANS_FILM, SEUL_A_RETROUVER, refuse } from '../../textes/montage.ts';
import { useAjouter } from '../bibliotheque/ajout.ts';
import { coupeProche, places } from '../../montage/temps.ts';
import { recevoirDepot } from './depot.ts';
import type { EtatMontage } from './useMontage.ts';

export type Ailleurs = Extract<Depot, { type: 'ailleurs' }>;
/** Les plans d'avant le premier ajout, combien il en vient, où finit le dernier, et où était le trait. */
type Suite = { avant: Set<Id>; attendus: number; finS: number; trait: number };
/** `remplace` : le fichier manquant que celui-ci remplace. */
export type Demande = { fichiers: Ailleurs[]; remplace: Id | null };

export const ajoutDe = ({ id, origine }: MediaMontage): AjoutMontage => (origine.type === 'fichier' ? { type: 'fichier', source: origine.source, chemin: origine.chemin } : { type: 'element', element: id });
const pris = (un: Depot) => un.type === 'connu' || (un.type === 'ailleurs' && ['video', 'son', 'image'].includes(un.genre));

export function useApport(montage: EtatMontage, instant: () => number, aller: (secondes: number) => void) {
	const { agir } = useAction();
	const plateforme = usePlateforme();
	const dire = useAvis();
	const ranger = useAjouter();
	const [demande, setDemande] = useState<Demande | null>(null);
	const direLErreur = (cause: unknown) => dire(enErreur(cause).message, { erreur: true });
	/** Un montage encore vide reçoit ses premières images sur la piste ; ensuite, les fichiers attendent dans le volet. */
	const place = (remplace: Id | null) => (remplace === null && montage.vu.montage.plans.length === 0 && !montage.enAjout ? 0 : null);

	const recevoir = async (lieux: string[], remplace: Id | null = null) => {
		if (lieux.length === 0 || montage.vu.lecture_seule) return;
		try {
			const depots = await agir({ type: 'examiner_depot', lieux });
			if (remplace !== null && depots.length !== 1) return dire(SEUL_A_RETROUVER, { erreur: true });
			const ecarte = depots.find((un) => !pris(un));
			if (ecarte !== undefined) dire(refuse(ecarte.nom), { erreur: true });
			// Régie répond dans l'ordre des lieux : un fichier connu ne redit pas le sien.
			const connus = lieux.filter((_, rang) => depots[rang]?.type === 'connu');
			montage.ajouter(connus.map((lieu) => ({ type: 'lieu', lieu })), place(remplace), false, remplace);
			const fichiers = depots.filter((un): un is Ailleurs => un.type === 'ailleurs' && pris(un));
			if (fichiers.length > 0) setDemande({ fichiers, remplace });
		} catch (cause) {
			direLErreur(cause);
		}
	};

	const choisir = (remplace: Id | null = null) => plateforme.choisirFichiers('autre').then((lieux) => recevoir(lieux, remplace), direLErreur);

	/** Les images se copient à côté de la vidéo ; les sons passent par la bibliothèque, puis se posent au trait de lecture. */
	const accepter = async ({ fichiers, remplace }: Demande, rayon: Rayon) => {
		setDemande(null);
		const images = fichiers.filter(({ genre }) => genre !== 'son');
		montage.ajouter(images.map(({ lieu }) => ({ type: 'lieu', lieu })), place(remplace), true, remplace);
		const elements: Id[] = [];
		for (const { lieu } of fichiers.filter(({ genre }) => genre === 'son')) {
			const element = await ranger(rayon, [lieu]);
			if (element !== undefined) elements.push(element);
		}
		montage.ajouter(elements.map((element) => ({ type: 'element', element })), instant());
	};

	/** Le film d'une autre vidéo de Régie : sa version finale, sinon celle qu'on regarde. */
	const prendre = async ({ id }: VideoVue) => {
		try {
			const { fiche } = await agir({ type: 'video', video: id });
			const piece = fiche.pieces.finale ?? fiche.pieces.regarder;
			if (piece === undefined) return dire(SANS_FILM, { erreur: true });
			montage.ajouter([{ type: 'fichier', source: fiche.source, chemin: piece.chemin }], place(null));
		} catch (cause) {
			direLErreur(cause);
		}
	};

	/** Des plans posés au trait l'un après l'autre se suivent, même si le premier n'est pas encore arrivé, et le trait passe après eux. */
	const suite = useRef<Suite | null>(null);
	const { plans } = montage.vu.montage;
	useEffect(() => {
		if (suite.current === null) return;
		const { avant, attendus, trait } = suite.current;
		const neufs = plans.filter(({ id }) => !avant.has(id));
		if (neufs.length === 0) return;
		// Déplacé entre-temps, le trait reste où on l'a mis.
		if (instant() !== trait) { suite.current = null; return; }
		const rang = plans.indexOf(neufs.at(-1)!);
		aller(places(plans, montage.vu.montage.format.images_par_s)[rang] + plans[rang].duree_s);
		suite.current = neufs.length < attendus ? { ...suite.current, trait: instant() } : null;
	}, [plans]);
	useEffect(() => { if (montage.ajoutRate !== null) suite.current = null; }, [montage.ajoutRate]);
	const poserAuTrait = (media: MediaMontage) => {
		const trait = instant();
		const enCours = suite.current?.trait === trait ? suite.current : { avant: new Set(plans.map(({ id }) => id)), attendus: 0, finS: trait };
		const { place: debut } = enCours.attendus > 0 ? { place: enCours.finS } : coupeProche(montage.vu.montage, trait);
		suite.current = { ...enCours, trait, attendus: enCours.attendus + 1, finS: debut + (media.genre === 'image' ? PHOTO_S : media.mesures.duree_s) };
		montage.ajouter([ajoutDe(media)], enCours.finS);
	};

	const dernier = useRef(recevoir);
	dernier.current = recevoir;
	useEffect(() => recevoirDepot((lieux) => void dernier.current(lieux)), []);

	return {
		demande, recevoir, choisir, prendre, accepter, renoncer: () => setDemande(null),
		/** Le même fichier, déjà dans le montage, posé à la fin, même si d'autres arrivent avant lui ; un son, au trait de lecture. */
		poser: (media: MediaMontage) => montage.ajouter([ajoutDe(media)], media.genre === 'son' ? instant() : MONTAGE_MAX_S),
		/** Un plan se met à la coupe la plus proche du trait : aucun plan ne se coupe en deux pour lui. */
		poserAuTrait,
	};
}
export type Apport = ReturnType<typeof useApport>;

// Une prise de voix, du micro demandé à la voix posée. Le micro se ferme à chaque sortie, et rien n'est à moitié posé.
import { useQueryClient } from '@tanstack/react-query';
import { useEffect, useRef, useState } from 'react';
import { useAvis } from '../../composants/Avis.tsx';
import { noterTravail } from '../../donnees/relecture.ts';
import { useAction } from '../../donnees/useAction.ts';
import { useLecture } from '../../donnees/useLecture.ts';
import type { LecteurMontage } from '../../montage/useLecteurMontage.ts';
import { MicroEnPanne, ouvrirMicro, type Ecoute, type Panne } from '../../montage/prise.ts';
import type { Id } from '../../plateforme/contrat/Id.ts';
import { usePlateforme } from '../../plateforme/contexte.tsx';
import { enErreur } from '../../plateforme/plateforme.ts';
import { envoyerOctets } from '../../plateforme/octets.ts';
import * as T from '../../textes/prise.ts';
import { PRISE_OCTETS, PRISE_S } from '../../plateforme/contrat/bornes.ts';
import type { PriseEnCours } from '../../plateforme/contrat/PriseEnCours.ts';
import { attendrePrise, voixDe } from './prises.ts';
import type { EtatMontage } from './useMontage.ts';
import type { Volet } from './useVoletReglages.ts';

export const COMPTE_S = 3;
const MORCEAU = 1024 * 1024;
export type Etape =
	| { a: 'repos' } | { a: 'demande' } | { a: 'pret'; ecoute: Ecoute } | { a: 'compte'; reste: number }
	| { a: 'cours'; dureeS: number; ecoute: Ecoute } | { a: 'envoi' } | { a: 'panne'; texte: string };

const TEXTES: Record<Panne, string> = { refuse: T.REFUSE, aucun: T.AUCUN_MICRO, erreur: T.RATEE };

export function useEnregistrement(montage: EtatMontage, lecteur: LecteurMontage, remplace: Id | null, aS: () => number) {
	const plateforme = usePlateforme();
	const client = useQueryClient();
	const dire = useAvis();
	const { agir } = useAction();
	const [etape, setEtape] = useState<Etape>({ a: 'repos' });
	const [travail, setTravail] = useState<Id | null>(null);
	/** Ce qui est ouvert, hors de React : un écran qui part le ferme tout de suite. `tour` écarte une réponse arrivée trop tard. `demandee` : de « Commencer » à l'arrêt, chacun une seule fois. */
	const ouvert = useRef({ tour: 0, demandee: false, ecoute: null as Ecoute | null, prise: null as PriseEnCours | null, rangee: null as PriseEnCours | null, ratee: null as PriseEnCours | null, depart: 0, muet: false, joue: false, minuteur: undefined as ReturnType<typeof setInterval> | undefined });
	const lecteurs = useRef(lecteur);
	lecteurs.current = lecteur;

	const abandonner = ({ prise }: PriseEnCours) => { agir({ type: 'abandonner_prise', prise }).catch((cause: unknown) => console.warn('Prise non abandonnée', cause)); };
	const lacher = () => {
		const ici = ouvert.current;
		ici.tour += 1;
		ici.demandee = false;
		clearInterval(ici.minuteur);
		ici.ecoute?.fermer();
		ici.ecoute = null;
		if (ici.joue) {
			ici.joue = false;
			lecteurs.current.pause();
			if (lecteurs.current.muet !== ici.muet) lecteurs.current.changerMuet();
		}
		const perdue = ici.prise ?? ici.ratee;
		ici.prise = ici.ratee = null;
		if (perdue !== null) abandonner(perdue);
	};
	const annuler = () => { lacher(); setEtape({ a: 'repos' }); };
	const rater = (cause: unknown) => {
		lacher();
		setEtape({ a: 'panne', texte: cause instanceof MicroEnPanne ? TEXTES[cause.panne] : enErreur(cause).message });
	};
	const quitte = useRef(() => {});
	quitte.current = () => {
		const enPrise = (ouvert.current.prise ?? ouvert.current.ratee) !== null;
		lacher();
		if (enPrise) dire(T.PERDUE, { erreur: true });
	};
	useEffect(() => {
		const partir = () => quitte.current();
		addEventListener('pagehide', partir);
		return () => { removeEventListener('pagehide', partir); partir(); };
	}, []);

	// Du micro ouvert jusqu'au bout : un micro qui écoute, « Arrêter » ou une prise ratée ne se cachent pas.
	const { garderDevant } = montage;
	const enPrise = etape.a !== 'repos';
	useEffect(() => {
		if (!enPrise) return;
		const volet: Volet = remplace === null ? 'ajouts' : 'reglages';
		garderDevant(volet);
		return () => garderDevant(null);
	}, [enPrise]);

	const ecouter = async (micro?: string) => {
		lacher();
		const tour = ouvert.current.tour;
		setEtape({ a: 'demande' });
		try {
			const ecoute = await ouvrirMicro({ octets: PRISE_OCTETS, secondes: PRISE_S }, micro);
			if (ouvert.current.tour !== tour) return ecoute.fermer();
			ouvert.current.ecoute = ecoute;
			setEtape({ a: 'pret', ecoute });
		} catch (cause) {
			if (ouvert.current.tour === tour) rater(cause);
		}
	};

	const envoyer = async (octets: Uint8Array<ArrayBuffer>, voulue: PriseEnCours, tour: number) => {
		const adresse = plateforme.media(voulue.adresse);
		for (let place = 0; place < octets.length; place += MORCEAU) {
			const statut = await envoyerOctets(`${adresse}?p=${place}`, octets.slice(place, place + MORCEAU));
			if (ouvert.current.tour !== tour) return;
			if (statut !== 204) throw new MicroEnPanne('erreur');
		}
		// La prise passe au moteur : un écran qui part pendant qu'il la range ne l'abandonne plus.
		ouvert.current.prise = null;
		await ranger(voulue, tour);
	};
	/** La prise est au moteur, mais pas rangée : elle reste, on peut redemander. */
	const garder = (texte: string) => {
		attendrePrise(null);
		ouvert.current.ratee = ouvert.current.rangee;
		setEtape({ a: 'panne', texte });
	};
	const ranger = async (voulue: PriseEnCours, tour: number) => {
		ouvert.current.ratee = null;
		ouvert.current.rangee = voulue;
		setEtape({ a: 'envoi' });
		attendrePrise(voixDe(montage.actuel().montage));
		try {
			const parti = await agir({ type: 'finir_prise', prise: voulue.prise, video: montage.actuel().montage.video, a_s: ouvert.current.depart, remplace });
			noterTravail(client, parti);
			if (ouvert.current.tour === tour) setTravail(parti.id);
		} catch (cause) {
			if (ouvert.current.tour === tour) return garder(enErreur(cause).message);
			attendrePrise(null);
			abandonner(voulue);
		}
	};
	const arreter = async () => {
		const ici = ouvert.current;
		const { ecoute, prise, tour } = ici;
		// La limite, le micro débranché et « Arrêter » peuvent tomber ensemble : la prise partirait deux fois.
		if (ecoute === null || prise === null || !ici.demandee) return;
		ici.demandee = false;
		clearInterval(ici.minuteur);
		setEtape({ a: 'envoi' });
		try {
			const octets = await ecoute.arreter();
			if (ouvert.current.tour !== tour) return;
			ecoute.fermer();
			ici.ecoute = null;
			ici.joue = false;
			lecteurs.current.pause();
			if (lecteurs.current.muet !== ici.muet) lecteurs.current.changerMuet();
			await envoyer(octets, prise, tour);
		} catch (cause) {
			if (ouvert.current.tour === tour) rater(cause);
		}
	};

	const enregistrer = () => {
		const ici = ouvert.current;
		const { ecoute } = ici;
		if (ecoute === null) return;
		ici.depart = aS();
		ici.joue = true;
		ici.muet = lecteurs.current.muet;
		if (!ici.muet) lecteurs.current.changerMuet();
		lecteurs.current.aller(ici.depart);
		lecteurs.current.lire();
		let dureeS = 0;
		setEtape({ a: 'cours', dureeS, ecoute });
		ecoute.commencer(() => void arreter(), () => { dire(T.MICRO_COUPE, { erreur: true }); void arreter(); });
		ici.minuteur = setInterval(() => setEtape({ a: 'cours', dureeS: (dureeS += 1), ecoute }), 1000);
	};
	const commencer = async () => {
		const ici = ouvert.current;
		// Un double clic : une seconde prise remplacerait la première, et deux comptes à rebours courraient.
		if (ici.demandee) return;
		ici.demandee = true;
		const tour = ici.tour;
		try {
			// Avant de parler : le moteur refuse tout de suite s'il manque de place.
			const prise = await agir({ type: 'commencer_prise', video: montage.actuel().montage.video });
			if (ouvert.current.tour !== tour) return void agir({ type: 'abandonner_prise', prise: prise.prise });
			ici.prise = prise;
			let reste = COMPTE_S;
			setEtape({ a: 'compte', reste });
			ici.minuteur = setInterval(() => {
				reste -= 1;
				if (reste > 0) return setEtape({ a: 'compte', reste });
				clearInterval(ici.minuteur);
				try { enregistrer(); } catch (cause) { rater(cause); }
			}, 1000);
		} catch (cause) {
			if (ouvert.current.tour === tour) rater(cause);
		}
	};

	const travaux = useLecture({ type: 'travaux' }).donnees;
	useEffect(() => {
		if (travail === null) return;
		const etat = travaux?.find(({ id }) => id === travail)?.etat;
		if (etat === undefined || etat.type === 'en_attente' || etat.type === 'en_cours') return;
		setTravail(null);
		if (etat.type === 'fini') setEtape({ a: 'repos' });
		else garder(etat.type === 'echec' ? etat.message : T.RATEE);
	}, [travaux, travail]);

	const reessayer = () => {
		const { ratee, tour } = ouvert.current;
		void (ratee === null ? ecouter() : ranger(ratee, tour));
	};

	return { etape, ouvrir: () => ecouter(), reessayer, choisirMicro: (id: string) => ecouter(id), commencer, arreter: () => void arreter(), annuler };
}

// Metricool, lu par Régie : la connexion se fait dans le navigateur de l'utilisateur, la lecture se refait seule quand la dernière date.
import { useCallback, useEffect, useRef, useState } from 'react';
import { useAvis } from '../../composants/Avis.tsx';
import { tourne } from '../../donnees/relecture.ts';
import { useAction } from '../../donnees/useAction.ts';
import { useAnnulation } from '../../donnees/useAnnulation.ts';
import { useLecture } from '../../donnees/useLecture.ts';
import type { Erreur } from '../../plateforme/contrat/Erreur.ts';
import type { GenreTravail } from '../../plateforme/contrat/GenreTravail.ts';
import type { Id } from '../../plateforme/contrat/Id.ts';
import { enErreur } from '../../plateforme/plateforme.ts';
import * as T from '../../textes/metricool.ts';

/** Metricool ne met ses chiffres à jour qu'une fois par jour ; les dates prévues, elles, bougent dans la journée. */
const ANCIENNE_MS = 6 * 3_600_000;

export function useMetricool() {
	const { agir: agirLecture, enCours: lectureDemandee } = useAction();
	const { agir: agirConnexion, enCours: connexionDemandee } = useAction();
	const { agir, enCours: enGeste } = useAction();
	const { direAvecAnnuler } = useAnnulation();
	const dire = useAvis();
	const vu = useLecture({ type: 'metricool' }).donnees;
	const travaux = useLecture({ type: 'travaux' }).donnees;
	const [refus, setRefus] = useState<Erreur | null>(null);
	const enRoute = (genre: GenreTravail) => travaux?.some((un) => un.genre === genre && tourne(un)) === true;
	const enLecture = lectureDemandee || enRoute('metricool');
	const enConnexion = connexionDemandee || enRoute('connexion_metricool');
	/** Arrêté par l'utilisateur, il n'y a rien à lui dire. */
	const refuser = useCallback((cause: unknown) => { const erreur = enErreur(cause); if (erreur.code !== 'arrete') setRefus(erreur); }, []);
	const signaler = (cause: unknown) => dire(enErreur(cause).message, { erreur: true });

	const lire = useCallback((parLui: boolean) => {
		setRefus(null);
		agirLecture({ type: 'lire_metricool' }).then(({ videos, action }) => {
			if (action !== null) direAvecAnnuler(T.lu(videos), { action });
			else if (parLui) dire(T.RIEN_DE_NEUF);
		}, refuser);
	}, [agirLecture, dire, direAvecAnnuler, refuser]);

	// Une fois par visite : en panne, elle ne se relance pas toute seule.
	const demandee = useRef(false);
	const aRelire = travaux !== undefined && !enLecture && !enConnexion && vu?.connecte === true && (vu.lu_le === null || Date.now() - Date.parse(vu.lu_le) > ANCIENNE_MS);
	useEffect(() => {
		if (!aRelire || demandee.current) return;
		demandee.current = true;
		lire(false);
	}, [aRelire, lire]);
	// Lu ou reconnecté depuis : l'ancien refus ne vaut plus.
	useEffect(() => setRefus(null), [vu?.lu_le]);

	const connecter = () => {
		if (enConnexion) return;
		demandee.current = true;
		setRefus(null);
		agirConnexion({ type: 'connecter_metricool' }).then(() => lire(true), refuser);
	};
	const renoncer = () => {
		for (const un of travaux ?? []) if (un.genre === 'connexion_metricool' && tourne(un)) agir({ type: 'arreter_travail', travail: un.id }).catch(signaler);
	};
	const deconnecter = () => { setRefus(null); agir({ type: 'oublier_metricool' }).then(() => dire(T.RELIE.deconnectee), signaler); };
	/** null : ce n'est pas une vidéo de Régie. */
	const relier = (choix: Record<string, Id | null>, dit: string) => {
		if (enGeste) return;
		agir({ type: 'relier_publications', choix }).then(({ action }) => (action === null ? dire(dit) : direAvecAnnuler(dit, { action })), signaler);
	};
	const revoir = () => { agir({ type: 'revoir_publications' }).catch(signaler); };
	return { vu, refus, enLecture, enConnexion, enGeste, lire: () => lire(true), connecter, renoncer, deconnecter, relier, revoir };
}
export type LectureMetricool = ReturnType<typeof useMetricool>;
/** Refusée ou terminée : relire n'y changerait rien, il faut se connecter à nouveau. */
export const aReconnecter = (refus: Erreur | null): boolean => refus?.code === 'demande_invalide' || refus?.code === 'introuvable';

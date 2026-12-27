// Metricool, lu par Régie : la connexion se fait dans le navigateur de l'utilisateur, la lecture se refait seule, à l'ouverture puis chaque heure.
import { useCallback, useEffect, useRef, useState } from 'react';
import { useAvis } from '../../composants/Avis.tsx';
import { tourne } from '../../donnees/relecture.ts';
import { useAction } from '../../donnees/useAction.ts';
import { useAnnulation } from '../../donnees/useAnnulation.ts';
import { useLecture } from '../../donnees/useLecture.ts';
import { useMaintenant } from '../../donnees/useMaintenant.ts';
import { METRICOOL_RELU_S } from '../../plateforme/contrat/bornes.ts';
import type { Erreur } from '../../plateforme/contrat/Erreur.ts';
import type { GenreTravail } from '../../plateforme/contrat/GenreTravail.ts';
import type { Id } from '../../plateforme/contrat/Id.ts';
import type { MetricoolVu } from '../../plateforme/contrat/MetricoolVu.ts';
import type { PublicationVue } from '../../plateforme/contrat/PublicationVue.ts';
import { enErreur } from '../../plateforme/plateforme.ts';
import * as T from '../../textes/metricool.ts';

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

	const dernierEssai = useRef<number | null>(null);
	const lire = useCallback((parLui: boolean) => {
		dernierEssai.current = Date.now();
		setRefus(null);
		agirLecture({ type: 'lire_metricool' }).then(({ videos, action }) => {
			// Seule, elle ne dit rien : son avis prendrait la place d'un « Annuler » en cours. L'historique garde ce qu'elle a changé.
			if (!parLui) return;
			if (action !== null) direAvecAnnuler(T.lu(videos), { action });
			else dire(T.RIEN_DE_NEUF);
		}, refuser);
	}, [agirLecture, dire, direAvecAnnuler, refuser]);

	const maintenant = useMaintenant();
	const libre = travaux !== undefined && !enLecture && !enConnexion && vu?.connecte === true && !aReconnecter(refus);
	const luLe = vu?.lu_le ?? null;
	useEffect(() => {
		// Au réveil de l'ordinateur, internet revient après la fenêtre : la minute suivante la relance.
		if (!libre || !navigator.onLine) return;
		// En panne, elle attend aussi son heure : le dernier essai compte autant que la dernière lecture.
		const depuis = maintenant - Math.max(dernierEssai.current ?? 0, luLe === null ? 0 : Date.parse(luLe));
		if (dernierEssai.current === null || depuis >= METRICOOL_RELU_S * 1000) lire(false);
	}, [libre, luLe, maintenant, lire]);
	// Lu ou reconnecté depuis : l'ancien refus ne vaut plus.
	useEffect(() => setRefus(null), [vu?.lu_le]);

	const connecter = () => {
		if (enConnexion) return;
		dernierEssai.current = Date.now();
		setRefus(null);
		agirConnexion({ type: 'connecter_metricool' }).then(() => lire(true), refuser);
	};
	const renoncer = () => {
		for (const un of travaux ?? []) if (un.genre === 'connexion_metricool' && tourne(un)) agir({ type: 'arreter_travail', travail: un.id }).catch(signaler);
	};
	const deconnecter = () => { setRefus(null); agir({ type: 'oublier_metricool' }).then(() => dire(T.RELIE.deconnectee), signaler); };
	/** null : ce n'est pas une vidéo de Régie. `apres` : où va le clavier une fois la ligne partie. */
	const relier = (choix: Record<string, Id | null>, dit: string, apres: () => void) => {
		if (enGeste) return;
		agir({ type: 'relier_publications', choix }).then(({ action }) => { if (action === null) dire(dit); else direAvecAnnuler(dit, { action }); apres(); }, signaler);
	};
	const revoir = (apres: () => void) => { agir({ type: 'revoir_publications' }).then(apres, signaler); };
	return { vu, refus, enLecture, enConnexion, enGeste, lire: () => lire(true), connecter, renoncer, deconnecter, relier, revoir };
}
export type LectureMetricool = ReturnType<typeof useMetricool>;
/** Celles qui attendent une réponse. Les autres n'ont sans doute pas leur vidéo dans Régie : rien à demander. */
export const proposees = ({ a_relier }: MetricoolVu): PublicationVue[] => a_relier.filter(({ video }) => video !== null);
/** Refusée ou terminée : relire n'y changerait rien, il faut se connecter à nouveau. */
export const aReconnecter = (refus: Erreur | null): boolean => refus?.code === 'demande_invalide' || refus?.code === 'introuvable';

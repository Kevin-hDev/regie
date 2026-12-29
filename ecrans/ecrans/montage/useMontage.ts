// La seule porte de l'écran vers le montage : ce qui est montré, ce qu'on tient, et ce qui part vers le moteur.
import { useQueryClient } from '@tanstack/react-query';
import { useEffect, useMemo, useRef, useState } from 'react';
import { useAvis } from '../../composants/Avis.tsx';
import { cleDe } from '../../donnees/cles.ts';
import { aSonTour } from '../../donnees/envois.ts';
import { lirePreference, noterPreference } from '../../donnees/preferences.ts';
import { useAction } from '../../donnees/useAction.ts';
import { useAnnulation } from '../../donnees/useAnnulation.ts';
import { useLecture } from '../../donnees/useLecture.ts';
import { useTravail } from '../../donnees/useTravail.ts';
import { appliquer } from '../../montage/appliquer.ts';
import type { AjoutMontage } from '../../plateforme/contrat/AjoutMontage.ts';
import type { ChangementMontage } from '../../plateforme/contrat/ChangementMontage.ts';
import type { GesteMontage } from '../../plateforme/contrat/GesteMontage.ts';
import type { Id } from '../../plateforme/contrat/Id.ts';
import type { MontageLu } from '../../plateforme/contrat/MontageLu.ts';
import type { MontageVu } from '../../plateforme/contrat/MontageVu.ts';
import { enErreur } from '../../plateforme/plateforme.ts';
import { CHANGE_AILLEURS, EMPECHEMENTS, RETIRE } from '../../textes/montage.ts';
import { heure } from '../../textes/temps.ts';

export function useMontage(recu: MontageVu) {
	const video = recu.montage.video;
	const cle = cleDe({ type: 'lire_montage', video });
	const client = useQueryClient();
	const dire = useAvis();
	const { agir } = useAction();
	const { direAvecAnnuler } = useAnnulation(video);
	// Lu dans le cache, pas seulement reçu : un geste s'y pose avant la réponse du moteur.
	const lu = useLecture({ type: 'lire_montage', video });
	const vu = lu.donnees?.type === 'ouvert' ? lu.donnees.vu : recu;
	const [aimant, setAimant] = useState(() => lirePreference('montage-aimant') !== false);
	const [voulu, choisir] = useState<Id | null>(null);
	const [essai, setEssai] = useState<ChangementMontage[] | null>(null);
	const tenu = useRef<ChangementMontage[] | null>(null);
	const [enregistre, setEnregistre] = useState<string | null>(null);
	/** Change à chaque refus : ce qui attendait derrière ne part plus. */
	const tour = useRef(0);

	const tenir = (changements: ChangementMontage[] | null) => { tenu.current = changements; setEssai(changements); };
	const montre = useMemo((): MontageVu => {
		const apres = essai === null ? null : appliquer(vu.montage, aimant, essai);
		return apres === null || typeof apres === 'string' ? vu : { ...vu, montage: apres };
	}, [vu, essai, aimant]);

	const actuel = () => {
		const garde = client.getQueryData<MontageLu>(cle);
		return garde?.type === 'ouvert' ? garde.vu : vu;
	};
	const poser = (changer: (avant: MontageVu) => MontageVu) => client.setQueryData<MontageLu>(cle, { type: 'ouvert', vu: changer(actuel()) });

	const faire = (geste: GesteMontage, changements = tenu.current ?? []) => {
		tenir(null);
		if (vu.lecture_seule || changements.length === 0) return;
		const apres = appliquer(actuel().montage, aimant, changements);
		if (typeof apres === 'string') return dire(EMPECHEMENTS[apres], { erreur: true });
		poser((avant) => ({ ...avant, montage: apres }));
		const demande = tour.current;
		void aSonTour(video, async () => {
			if (demande !== tour.current) return;
			try {
				const fait = await agir({ type: 'changer_montage', video, revision: actuel().montage.revision, geste, aimant, changements });
				poser((avant) => ({ ...avant, montage: { ...avant.montage, revision: fait.revision, modifie_le: fait.modifie_le } }));
				setEnregistre(heure(fait.modifie_le));
				if (geste === 'retirer') direAvecAnnuler(RETIRE, fait);
			} catch (cause) {
				tour.current += 1;
				const erreur = enErreur(cause);
				dire(erreur.code === 'change_ailleurs' ? CHANGE_AILLEURS : erreur.message, { erreur: true });
				await client.invalidateQueries({ queryKey: cle, exact: true });
			}
		});
	};

	const ajout = useTravail('ajouter_au_montage', video);
	const ajouter = (ajouts: AjoutMontage[], aS: number | null, copier = false, remplace: Id | null = null) => {
		if (!vu.lecture_seule && ajouts.length > 0) ajout.lancer({ type: 'ajouter_au_montage', video, ajouts, copier, a_s: aS, remplace });
	};
	const vue = useRef(ajout.erreur);
	useEffect(() => {
		if (ajout.erreur !== null && ajout.erreur !== vue.current) dire(ajout.erreur, { erreur: true });
		vue.current = ajout.erreur;
	}, [ajout.erreur, dire]);

	// Les copies de lecture se demandent une fois par montée de `a_preparer` : un échec ne se relance pas tout seul.
	const preparation = useTravail('preparer_montage', video);
	const travaux = useLecture({ type: 'travaux' }).donnees;
	const demandee = useRef(false);
	const preparer = () => preparation.lancer({ type: 'preparer_montage', video });
	useEffect(() => {
		if (vu.a_preparer === 0) demandee.current = false;
		else if (travaux !== undefined && !demandee.current) {
			demandee.current = true;
			if (!preparation.enRoute) preparer();
		}
	});

	return {
		vu: montre, lecture: { etat: lu.etat, reessayer: lu.reessayer }, choisi: voulu, choisir, aimant,
		basculerAimant: () => { noterPreference('montage-aimant', !aimant); setAimant(!aimant); },
		/** Montre sans envoyer, le temps d'un geste. */ essayer: (changements: ChangementMontage[]) => tenir(changements),
		/** Envoie ce qu'on tient, ou `changements`. */ faire, abandonner: () => tenir(null), ajouter,
		empeche: ajout.erreur, enAjout: ajout.enRoute, enregistre,
		preparation: { etat: preparation.etat, erreur: preparation.erreur, relancer: preparer },
	};
}
export type EtatMontage = ReturnType<typeof useMontage>;

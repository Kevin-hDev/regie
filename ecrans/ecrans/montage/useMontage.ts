// La seule porte de l'écran vers le montage : ce qui est montré, ce qu'on tient, et ce qui part vers le moteur.
import { useQueryClient } from '@tanstack/react-query';
import { useCallback, useEffect, useMemo, useRef, useState, useSyncExternalStore } from 'react';
import { useAvis } from '../../composants/Avis.tsx';
import { cleDe } from '../../donnees/cles.ts';
import { lirePreference, noterPreference } from '../../donnees/preferences.ts';
import { useAction } from '../../donnees/useAction.ts';
import { useAnnulation } from '../../donnees/useAnnulation.ts';
import { useLecture } from '../../donnees/useLecture.ts';
import { useTravail } from '../../donnees/useTravail.ts';
import { appliquer } from '../../montage/appliquer.ts';
import { mediaDe } from '../../montage/temps.ts';
import { CHANGEMENTS_MAX } from '../../plateforme/contrat/bornes.ts';
import type { AjoutMontage } from '../../plateforme/contrat/AjoutMontage.ts';
import type { ChangementMontage } from '../../plateforme/contrat/ChangementMontage.ts';
import type { GesteMontage } from '../../plateforme/contrat/GesteMontage.ts';
import type { Id } from '../../plateforme/contrat/Id.ts';
import type { MediaMontage } from '../../plateforme/contrat/MediaMontage.ts';
import type { MontageLu } from '../../plateforme/contrat/MontageLu.ts';
import type { MontageVu } from '../../plateforme/contrat/MontageVu.ts';
import { enErreur } from '../../plateforme/plateforme.ts';
import { CHANGE_AILLEURS, EMPECHEMENTS, RETIRE, TROP_D_UN_COUP } from '../../textes/montage.ts';
import { heure } from '../../textes/temps.ts';
import { attendu, enregistrer, envoyer, suivre } from './envois.ts';
import { cibles } from './pistes/gestes.ts';
import { basculer } from './pistes/groupe.ts';
import { regarderPrises } from './prises.ts';
import type { Volet } from './useVoletReglages.ts';

/** Ce qu'on tient, et le montage d'où il part : ce qu'on lit entre-temps ne bouge pas sous la souris. */
type Essai = { base: MontageVu; changements: ChangementMontage[] };

export function useMontage(recu: MontageVu) {
	const video = recu.montage.video;
	const cle = cleDe({ type: 'lire_montage', video });
	const client = useQueryClient();
	const dire = useAvis();
	const { agir } = useAction();
	const { annuler } = useAnnulation(video);
	/** L'« Annuler » d'un retrait ne survit pas au geste d'après : il vise ce retrait, que le moteur ne défait plus dès qu'autre chose l'a suivi. */
	const retirerAvis = useRef(() => {});
	const lu = useLecture({ type: 'lire_montage', video });
	const enRoute = useSyncExternalStore(suivre, () => attendu(video));
	const vu = enRoute ?? (lu.donnees?.type === 'ouvert' ? lu.donnees.vu : recu);
	const [aimant, setAimant] = useState(() => lirePreference('montage-aimant') !== false);
	const [voulus, setVoulus] = useState<readonly Id[]>([]);
	const [essai, setEssai] = useState<Essai | null>(null);
	const tenu = useRef<Essai | null>(null);
	const [enregistre, setEnregistre] = useState<string | null>(null);
	const [gardeDevant, garderDevant] = useState<Volet | null>(null);

	const actuel = (): MontageVu => {
		const garde = client.getQueryData<MontageLu>(cle);
		return attendu(video) ?? (garde?.type === 'ouvert' ? garde.vu : vu);
	};
	const tenir = (suivant: Essai | null) => { tenu.current = suivant; setEssai(suivant); };
	const montre = useMemo((): MontageVu => {
		if (essai === null) return vu;
		const apres = appliquer(essai.base.montage, aimant, essai.changements);
		return { ...vu, montage: typeof apres === 'string' ? essai.base.montage : apres };
	}, [vu, essai, aimant]);
	const choisir = useCallback((ids: Id | readonly Id[] | null) => setVoulus((avant) => {
		const suivants = ids === null ? [] : typeof ids === 'string' ? [ids] : ids;
		return suivants.length === avant.length && suivants.every((id, rang) => id === avant[rang]) ? avant : suivants;
	}), []);
	// À plusieurs, celui qu'une annulation vient de reprendre ne compte plus : « 3 éléments choisis » en montrerait deux.
	const choisis = useMemo((): ReadonlySet<Id> => {
		if (voulus.length < 2) return new Set(voulus);
		const la = new Set(cibles(montre.montage).map(({ id }) => id));
		return new Set(voulus.filter((id) => la.has(id)));
	}, [voulus, montre.montage]);
	const relire = () => client.invalidateQueries({ queryKey: cle, exact: true });

	const faire = (geste: GesteMontage, demandes?: ChangementMontage[], medias: MediaMontage[] = []): boolean => {
		const [tient, base] = [tenu.current, actuel()];
		const changements = demandes ?? tient?.changements ?? [];
		tenir(null);
		const refuser = (raison: string) => { dire(raison, { erreur: true }); return false; };
		if (base.lecture_seule || changements.length === 0) return !base.lecture_seule;
		// Ce qu'on tenait a été calculé sur un montage que quelqu'un d'autre a changé depuis : l'envoyer écraserait son travail.
		if (demandes === undefined && tient?.base.montage.revision !== base.montage.revision) return refuser(CHANGE_AILLEURS);
		if (changements.length > CHANGEMENTS_MAX) return refuser(TROP_D_UN_COUP);
		const remis = medias.filter(({ id }) => mediaDe(base.montage, id) === undefined);
		const apres = appliquer({ ...base.montage, medias: [...base.montage.medias, ...remis] }, aimant, changements);
		if (typeof apres === 'string') return refuser(EMPECHEMENTS[apres]);
		const agirSur = async (revision: number) => {
			const fait = await agir({ type: 'changer_montage', video, revision, geste, aimant, changements });
			// Le geste d'après se tenait déjà : il suit celui-ci, pas un autre.
			if (tenu.current?.base.montage.revision === revision) tenu.current = { ...tenu.current, base: enregistrer(tenu.current.base, fait) };
			return fait;
		};
		retirerAvis.current();
		envoyer(video, { ...base, montage: apres }, agirSur, (acquis, dernier) => {
			client.setQueryData<MontageLu>(cle, { type: 'ouvert', vu: acquis });
			if (dernier) void relire();
		}).then((fait) => {
			if (fait === null) return;
			setEnregistre(heure(fait.modifie_le));
			const { action } = fait;
			if (geste === 'retirer' && action !== null && attendu(video) === null) retirerAvis.current = dire(RETIRE, { annuler: () => annuler(action) });
		}, (cause: unknown) => {
			const erreur = enErreur(cause);
			dire(erreur.code === 'change_ailleurs' ? CHANGE_AILLEURS : erreur.message, { erreur: true });
			return relire();
		});
		return true;
	};

	const ajout = useTravail('ajouter_au_montage', video);
	const ajouter = (ajouts: AjoutMontage[], aS: number | null, copier = false, remplace: Id | null = null) => {
		if (vu.lecture_seule || ajouts.length === 0) return;
		retirerAvis.current();
		ajout.lancer({ type: 'ajouter_au_montage', video, ajouts, copier, a_s: aS, remplace });
	};
	const vue = useRef(ajout.erreur);
	useEffect(() => regarderPrises(vu.montage), [vu.montage]);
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
		vu: montre, /** Celui d'avant le geste qu'on tient. */ base: essai?.base ?? vu, /** Celui de maintenant, gestes envoyés compris. */ actuel, tenu: essai !== null, aimant,
		/** Tout ce qui est choisi. */ choisis, /** Le seul choisi ; null s'il n'y en a aucun, ou plusieurs. */ choisi: choisis.size === 1 ? [...choisis][0] : null, /** Remplace tout le choix. */ choisir,
		/** Ajoute ou retire. */ basculer: useCallback((id: Id) => setVoulus((avant) => basculer(avant, id)), []),
		basculerAimant: () => { noterPreference('montage-aimant', !aimant); setAimant(!aimant); },
		/** Montre sans envoyer, le temps d'un geste. */ essayer: (changements: ChangementMontage[]) => tenir({ base: tenu.current?.base ?? actuel(), changements }),
		/** Envoie ce qu'on tient, ou `demandes`. Rend false quand c'est refusé, et le dit. `medias` : voir `VouluGroupe`. */ faire, abandonner: () => tenir(null), ajouter,
		enAjout: ajout.enRoute, ajoutRate: ajout.erreur, enregistre,
		/** Le volet où une prise se fait. */ gardeDevant, garderDevant,
		preparation: { etat: preparation.etat, erreur: preparation.erreur, relancer: preparer },
	};
}
export type EtatMontage = ReturnType<typeof useMontage>;

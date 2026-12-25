// Les gestes sur les retours d'une vidéo : écrire, montrer, changer d'état, retirer.
import { useState } from 'react';
import { useAvis } from '../../../composants/Avis.tsx';
import { useAction } from '../../../donnees/useAction.ts';
import { useAnnulation } from '../../../donnees/useAnnulation.ts';
import type { EtatRetour } from '../../../plateforme/contrat/EtatRetour.ts';
import type { Retour } from '../../../plateforme/contrat/Retour.ts';
import { enErreur } from '../../../plateforme/plateforme.ts';
import type { Lecteur } from '../../../lecteur/useLecteur.ts';
import * as T from '../../../textes/retours.ts';
import { lireBrouillon, noterBrouillon, type Brouillon } from './brouillon.ts';

export function useRetours(video: string, retours: Retour[], lecteur: Lecteur) {
	const [brouillon, setBrouillon] = useState(() => lireBrouillon(video));
	const [ouverte, setOuverte] = useState(false);
	const [montre, setMontre] = useState<string | null>(null);
	const [erreur, setErreur] = useState<string | null>(null);
	const { agir, enCours } = useAction();
	const { direAvecAnnuler } = useAnnulation();
	const dire = useAvis();

	const changer = (suite: Brouillon | null) => { setBrouillon(suite); noterBrouillon(video, suite); };
	const aller = (instantS: number) => { lecteur.pause(); lecteur.aller(instantS); };
	const ouvrir = (suite: Brouillon) => { aller(suite.instantS); changer(suite); setMontre(null); setErreur(null); setOuverte(true); };
	/** Un texte commencé se reprend là où il était ; sinon, à la seconde affichée. */
	const ecrire = () => ouvrir(brouillon?.texte.trim() ? brouillon : { id: null, instantS: Math.round(lecteur.instant() * 10) / 10, texte: '', point: null });
	const corriger = ({ id, instant_s, texte, point }: Retour) => ouvrir(brouillon?.id === id ? brouillon : { id, instantS: instant_s, texte, point });
	const jeter = () => {
		const garde = brouillon;
		changer(null);
		setOuverte(false);
		if (garde?.texte.trim()) dire(T.BROUILLON_JETE, { annuler: () => ouvrir(garde) });
	};
	const enregistrer = () => {
		const texte = brouillon?.texte.trim();
		if (!brouillon || !texte || enCours) return;
		const envoi = brouillon.id === null
			? agir({ type: 'ajouter_retour', video, instant_s: brouillon.instantS, texte, point: brouillon.point })
			: agir({ type: 'modifier_retour', video, retour: brouillon.id, texte, etat: null, reponse: null });
		envoi.then((fait) => { changer(null); setOuverte(false); setErreur(null); direAvecAnnuler(brouillon.id === null ? T.AJOUTE : T.CORRIGE, fait); }, (cause: unknown) => setErreur(enErreur(cause).message));
	};
	const signaler = (cause: unknown) => dire(enErreur(cause).message, { erreur: true });
	const passer = (retour: Retour, etat: EtatRetour, reponse: string | null = null) =>
		agir({ type: 'modifier_retour', video, retour: retour.id, texte: null, etat, reponse }).then((fait) => direAvecAnnuler({ fait: T.MARQUE_FAIT, clos: T.MARQUE_CLOS, ouvert: T.ROUVERT }[etat], fait), signaler);
	const retirer = (retour: Retour) => agir({ type: 'retirer_retour', video, retour: retour.id }).then((fait) => direAvecAnnuler(T.RETIRE, fait), signaler);
	const montrer = (retour: Retour) => { setOuverte(false); setMontre(retour.id); aller(retour.instant_s); };

	const liste = [...retours].sort((un, autre) => un.instant_s - autre.instant_s);
	return {
		liste, brouillon, ouverte, erreur, enCours,
		montre: liste.find(({ id }) => id === montre) ?? null,
		ecrire, corriger, changer, jeter, enregistrer, passer, retirer, montrer,
		fermer: () => setOuverte(false),
	};
}
export type Retours = ReturnType<typeof useRetours>;

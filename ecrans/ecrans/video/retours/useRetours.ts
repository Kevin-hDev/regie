// Les gestes sur les retours d'une vidéo : écrire, montrer, changer d'état, retirer.
import { useState } from 'react';
import { flushSync } from 'react-dom';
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
	const [note, setNote] = useState(() => lireBrouillon(video));
	const [ouverte, setOuverte] = useState(false);
	const [montre, setMontre] = useState<string | null>(null);
	const [erreur, setErreur] = useState<string | null>(null);
	const { agir } = useAction();
	// À part : un autre geste en route ne fige pas la saisie.
	const { agir: envoyer, enCours } = useAction();
	const { direAvecAnnuler } = useAnnulation(video);
	const dire = useAvis();

	/** La correction d'un retour qui n'est plus là devient un nouveau retour : l'enregistrer serait refusé. */
	const actuel = (lu: Brouillon | null) => (lu !== null && !retours.some(({ id }) => id === lu.id) ? { ...lu, id: null } : lu);
	const brouillon = actuel(note);
	const changer = (suite: Brouillon | null) => { setNote(suite); noterBrouillon(video, suite); };
	const aller = (instantS: number) => { lecteur.pause(); lecteur.aller(instantS); };
	/** Un texte commencé ne s'efface pas sans de quoi le reprendre. Une correction encore identique au retour n'est pas un texte perdu. */
	const annoncerEfface = (efface: Brouillon | null) => {
		if (!efface?.texte.trim() || retours.some(({ id, texte }) => id === efface.id && texte === efface.texte)) return;
		dire(T.BROUILLON_JETE, { annuler: () => ouvrir(efface) });
	};
	const ouvrir = (suite: Brouillon) => {
		// Relu, et non pris dans l'état : « Annuler » sur un avis rappelle cette fonction bien après le geste.
		const avant = actuel(lireBrouillon(video));
		aller(suite.instantS);
		changer(suite);
		setMontre(null);
		setErreur(null);
		setOuverte(true);
		if (avant?.id !== suite.id || avant.texte !== suite.texte) annoncerEfface(avant);
	};
	/** Le bouton qui ouvre la saisie revient à sa place : il reprend le clavier, sauf si la personne l'a emmené ailleurs. */
	const fermer = (rendre = true) => {
		flushSync(() => setOuverte(false));
		if (rendre) document.querySelector<HTMLElement>('.volet-retours .ecrire')?.focus();
	};
	/** Un texte commencé se reprend là où il était ; sinon, à la seconde affichée. */
	const ecrire = () => ouvrir(brouillon?.texte.trim() ? brouillon : { id: null, instantS: Math.round(lecteur.instant() * 10) / 10, texte: '', point: null });
	const corriger = ({ id, instant_s, texte, point }: Retour) => ouvrir(brouillon?.id === id ? brouillon : { id, instantS: instant_s, texte, point });
	const jeter = () => {
		changer(null);
		fermer();
		annoncerEfface(brouillon);
	};
	const enregistrer = () => {
		const texte = brouillon?.texte.trim();
		if (!brouillon || !texte || enCours) return;
		const clavier = document.activeElement;
		const envoi = brouillon.id === null
			? envoyer({ type: 'ajouter_retour', video, instant_s: brouillon.instantS, texte, point: brouillon.point })
			: envoyer({ type: 'modifier_retour', video, retour: brouillon.id, texte, etat: null, reponse: null });
		envoi.then((fait) => {
			changer(null);
			setErreur(null);
			fermer(document.activeElement === clavier);
			direAvecAnnuler(brouillon.id === null ? T.AJOUTE : T.CORRIGE, fait);
		}, (cause: unknown) => setErreur(enErreur(cause).message));
	};
	const signaler = (cause: unknown) => dire(enErreur(cause).message, { erreur: true });
	const passer = (retour: Retour, etat: EtatRetour, ensuite?: () => void) =>
		agir({ type: 'modifier_retour', video, retour: retour.id, texte: null, etat, reponse: null }).then((fait) => { direAvecAnnuler({ fait: T.MARQUE_FAIT, clos: T.MARQUE_CLOS, ouvert: T.ROUVERT }[etat], fait); ensuite?.(); }, signaler);
	/** Rejette un refus : il se montre à côté du texte écrit. */
	const repondre = (retour: Retour, reponse: string | null) =>
		envoyer({ type: 'modifier_retour', video, retour: retour.id, texte: null, etat: 'fait', reponse }).then((fait) => direAvecAnnuler(T.MARQUE_FAIT, fait));
	const retirer = (retour: Retour, ensuite: () => void) => agir({ type: 'retirer_retour', video, retour: retour.id }).then((fait) => { direAvecAnnuler(T.RETIRE, fait); ensuite(); }, signaler);
	const montrer = (retour: Retour) => { setOuverte(false); setMontre(retour.id); aller(retour.instant_s); };

	const liste = [...retours].sort((un, autre) => un.instant_s - autre.instant_s);
	return {
		liste, brouillon, ouverte, erreur, enCours,
		montre: liste.find(({ id }) => id === montre) ?? null,
		video, ecrire, corriger, changer, jeter, enregistrer, passer, repondre, retirer, montrer, fermer: () => fermer(),
	};
}
export type Retours = ReturnType<typeof useRetours>;

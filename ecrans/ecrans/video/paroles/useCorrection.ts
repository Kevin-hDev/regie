// Corriger une phrase à la fois : ouvrir, enregistrer, abandonner. Ce qui est tapé reste jusqu'à ce que Régie l'ait noté, ou qu'on y renonce.
import { useQueryClient } from '@tanstack/react-query';
import { useEffect, useRef, useState } from 'react';
import { useAvis } from '../../../composants/Avis.tsx';
import { cleDe } from '../../../donnees/cles.ts';
import { aSonTour } from '../../../donnees/envois.ts';
import { useAction } from '../../../donnees/useAction.ts';
import { useAnnulation } from '../../../donnees/useAnnulation.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import type { ParolesVues } from '../../../plateforme/contrat/ParolesVues.ts';
import type { Phrase } from '../../../plateforme/contrat/Phrase.ts';
import { enErreur, type ErreurRegie } from '../../../plateforme/plateforme.ts';
import * as T from '../../../textes/paroles.ts';
import { lireBrouillon, noterBrouillon, suivreBrouillon, type Brouillon } from './brouillon.ts';
import { texteDe } from './motDit.ts';

export function useCorrection(video: Id) {
	const [brouillon, setBrouillon] = useState(() => lireBrouillon(video));
	const [erreur, setErreur] = useState<ErreurRegie | null>(null);
	const [enCours, setEnCours] = useState(false);
	/** La saisie vient d'être demandée : elle prend le clavier en paraissant. Retrouvée en revenant, elle ne le prend pas. */
	const aSaisir = useRef(false);
	/** Un envoi est en route : rien ne prend la place de ce qu'il porte. */
	const part = useRef(false);
	const { agir } = useAction();
	const { direAvecAnnuler } = useAnnulation(video);
	const dire = useAvis();
	const client = useQueryClient();
	const cle = cleDe({ type: 'paroles', video });

	useEffect(() => suivreBrouillon((de, suite) => { if (de === video) setBrouillon(suite); }), [video]);
	const changer = (suite: Brouillon | null) => noterBrouillon(video, suite);
	/** Ce qui est gardé maintenant : le volet a pu être rouvert pendant l'envoi, et la saisie continuée. */
	const garde = (sinon: Brouillon) => lireBrouillon(video) ?? sinon;
	const poser = (suite: Brouillon | null) => {
		if (part.current) return;
		// Relu, et non pris dans l'état : « Annuler » sur un avis rappelle cette fonction bien après le geste.
		const avant = lireBrouillon(video);
		changer(suite);
		setErreur(null);
		aSaisir.current = suite !== null;
		if (avant !== null && avant.texte !== avant.avant && avant.phrase !== suite?.phrase) dire(T.CORRECTION_ABANDONNEE, { annuler: () => poser(avant) });
	};
	/** Rend vrai quand la phrase est à jour à l'écran. */
	const enregistrer = async (): Promise<boolean> => {
		if (brouillon === null || part.current) return false;
		const { phrase, avant } = brouillon;
		const texte = brouillon.texte.trim().replace(/\s+/g, ' ');
		if (texte === avant) { poser(null); return true; }
		part.current = true;
		setEnCours(true);
		setErreur(null);
		try {
			const fait = await aSonTour(video, () => agir({ type: 'corriger_phrase', video, phrase, avant, texte }));
			// La saisie reste jusqu'à la relecture : l'ancien texte ne reparaît pas un instant.
			await client.refetchQueries({ queryKey: cle });
			const reste = garde(brouillon);
			if (reste.phrase === phrase && reste.texte === brouillon.texte) changer(null);
			direAvecAnnuler(texte === '' ? T.PHRASE_RETIREE : T.PHRASE_CORRIGEE, fait);
			return true;
		} catch (cause) {
			const refus = enErreur(cause);
			if (refus.code === 'change_ailleurs') {
				await client.refetchQueries({ queryKey: cle });
				const lue = client.getQueryData<ParolesVues>(cle)?.ecoute?.phrases.find(({ id }) => id === phrase);
				// Le nouveau texte se montre avec le refus : le prochain essai part de lui.
				const reste = garde(brouillon);
				if (lue !== undefined && reste.phrase === phrase) changer({ ...reste, avant: texteDe(lue) });
			}
			setErreur(refus);
			return false;
		} finally {
			part.current = false;
			setEnCours(false);
		}
	};
	return {
		brouillon, erreur, enCours, aSaisir, enregistrer, abandonner: () => poser(null),
		ecrire: (texte: string) => { if (brouillon !== null) changer({ ...brouillon, texte }); },
		ouvrir: (phrase: Phrase) => poser({ phrase: phrase.id, avant: texteDe(phrase), texte: texteDe(phrase) }),
	};
}
export type Correction = ReturnType<typeof useCorrection>;

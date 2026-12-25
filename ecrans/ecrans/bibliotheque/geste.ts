import { useQueryClient } from '@tanstack/react-query';
import { useCallback, useRef, useState } from 'react';
import { useAvis } from '../../composants/Avis.tsx';
import { cleDe } from '../../donnees/cles.ts';
import { useAction } from '../../donnees/useAction.ts';
import { useAnnulation } from '../../donnees/useAnnulation.ts';
import type { ChampElement } from '../../plateforme/contrat/ChampElement.ts';
import type { Fait } from '../../plateforme/contrat/Fait.ts';
import type { Id } from '../../plateforme/contrat/Id.ts';
import { enErreur } from '../../plateforme/plateforme.ts';
import { NOTES } from '../../textes/bibliotheque.ts';

/**
 * Les gestes d'une commande de la fiche. Un second appui ne part pas, et `enCours` dure jusqu'à la fiche relue : sans
 * ça, la valeur d'avant reparaîtrait un instant, et une deuxième étiquette partirait sans la première.
 * Rend vrai si c'est fait ; un refus se dit dans un avis.
 */
export function useGeste(element: Id) {
	const client = useQueryClient();
	const { agir } = useAction();
	const { direAvecAnnuler } = useAnnulation();
	const dire = useAvis();
	const parti = useRef(false);
	const [enCours, setEnCours] = useState(false);
	const faire = useCallback(async (geste: () => Promise<Fait>, texte: string): Promise<boolean> => {
		if (parti.current) return false;
		parti.current = true;
		setEnCours(true);
		try {
			direAvecAnnuler(texte, await geste());
			await client.invalidateQueries({ queryKey: cleDe({ type: 'element', element }) });
			return true;
		} catch (cause) {
			dire(enErreur(cause).message, { erreur: true });
			return false;
		} finally {
			parti.current = false;
			setEnCours(false);
		}
	}, [client, direAvecAnnuler, dire, element]);
	const modifier = useCallback((champ: ChampElement) => faire(() => agir({ type: 'modifier_element', element, champ }), NOTES[champ.type]), [faire, agir, element]);
	return { agir, faire, modifier, enCours };
}

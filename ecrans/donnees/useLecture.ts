import { keepPreviousData, useQuery } from '@tanstack/react-query';
import { useEffect, useState } from 'react';
import { usePlateforme } from '../plateforme/contexte.tsx';
import type { Donnees, ErreurRegie } from '../plateforme/plateforme.ts';
import { cleDe, type Lecture, type TypeLecture } from './cles.ts';

/** Au-delà, la zone le dit. */
const LENT_MS = 5000;

/** Ce que `Zone` demande. */
export type EtatLecture = { confirme: boolean; lent: boolean; erreur: ErreurRegie | null };
export type Lu<T extends TypeLecture> = { donnees: Donnees<T> | undefined; etat: EtatLecture; reessayer: () => void };

function useLent(enCours: boolean): boolean {
	const [lent, setLent] = useState(false);
	useEffect(() => {
		if (!enCours) return;
		const minuteur = setTimeout(() => setLent(true), LENT_MS);
		return () => { clearTimeout(minuteur); setLent(false); };
	}, [enCours]);
	return lent;
}

/** actif faux : rien n'est demandé (une recherche vide, par exemple). trace : l'adresse du fichier lu, qui change avec lui ; tant qu'elle tient, il ne se relit pas. relueMs : relu seul à ce rythme, fenêtre cachée comprise. */
export function useLecture<T extends TypeLecture>(action: Lecture<T>, { actif = true, trace, relueMs }: { actif?: boolean; trace?: string; relueMs?: number } = {}): Lu<T> {
	const plateforme = usePlateforme();
	const { data, error, isFetching, isPlaceholderData, refetch } = useQuery<Donnees<T>, ErreurRegie>({
		queryKey: trace === undefined ? cleDe(action) : [...cleDe(action), trace],
		queryFn: () => plateforme.agir<T>(action),
		enabled: actif,
		refetchInterval: relueMs,
		refetchIntervalInBackground: true,
		// Pendant la frappe, les trouvailles d'avant restent, et le texte d'un fichier renommé ou l'onde d'un fichier exporté à nouveau aussi ; ailleurs, une autre clé est un autre contenu.
		placeholderData: ['rechercher', 'lire_texte', 'onde'].includes((action as Lecture).type) ? keepPreviousData : undefined,
	});
	const lent = useLent(isFetching);
	return { donnees: data, etat: { confirme: data !== undefined && !isPlaceholderData, lent, erreur: error }, reessayer: () => void refetch() };
}

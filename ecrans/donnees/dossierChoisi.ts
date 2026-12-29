// Le dossier dont l'onglet choisi montre les vidéos. Chaque dossier ajouté est souvent un projet à part : leurs vidéos ne se
// mélangent que si l'utilisateur veut tous les voir. Les écrans qui montrent des vidéos passent par `useVideos`.
import { useMemo } from 'react';
import { poserDossier, useDossierChoisi } from '../coquille/onglets.ts';
import type { Id } from '../plateforme/contrat/Id.ts';
import type { SourceVue } from '../plateforme/contrat/SourceVue.ts';
import { useLecture, type Lu } from './useLecture.ts';

/** null : tous. */
export const choisirDossier = (id: Id | null): void => poserDossier(id);

/** null : tous, aussi quand le dossier choisi a été retiré de Régie. */
export function useDossier(): SourceVue | null {
	const choisi = useDossierChoisi();
	return useLecture({ type: 'demarrage' }).donnees?.atelier?.sources.find(({ id }) => id === choisi) ?? null;
}

/** Les vidéos du dossier choisi. */
export function useVideos(): Lu<'videos'> {
	const lues = useLecture({ type: 'videos' });
	const dossier = useDossier()?.id;
	const { donnees } = lues;
	return { ...lues, donnees: useMemo(() => (dossier === undefined ? donnees : donnees?.filter(({ source }) => source === dossier)), [donnees, dossier]) };
}

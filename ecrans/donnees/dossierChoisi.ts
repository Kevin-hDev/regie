// Le dossier dont on regarde les vidéos. Chaque dossier ajouté est souvent un projet à part : leurs vidéos ne se
// mélangent que si l'utilisateur veut tous les voir. Les écrans qui montrent des vidéos passent par `useVideos`.
import { useMemo, useSyncExternalStore } from 'react';
import type { Id } from '../plateforme/contrat/Id.ts';
import type { SourceVue } from '../plateforme/contrat/SourceVue.ts';
import { lirePreference, noterPreference } from './preferences.ts';
import { useLecture, type Lu } from './useLecture.ts';

const PREFERENCE = 'dossier';
const oreilles = new Set<() => void>();
const abonner = (oreille: () => void) => { oreilles.add(oreille); return () => { oreilles.delete(oreille); }; };
const lire = () => lirePreference(PREFERENCE) ?? null;

/** null : tous. */
export function choisirDossier(id: Id | null): void {
	noterPreference(PREFERENCE, id);
	oreilles.forEach((oreille) => oreille());
}

/** null : tous, aussi quand le dossier choisi a été retiré de Régie. */
export function useDossier(): SourceVue | null {
	const choisi = useSyncExternalStore(abonner, lire);
	return useLecture({ type: 'demarrage' }).donnees?.atelier?.sources.find(({ id }) => id === choisi) ?? null;
}

/** Les vidéos du dossier choisi. */
export function useVideos(): Lu<'videos'> {
	const lues = useLecture({ type: 'videos' });
	const dossier = useDossier()?.id;
	const { donnees } = lues;
	return { ...lues, donnees: useMemo(() => (dossier === undefined ? donnees : donnees?.filter(({ source }) => source === dossier)), [donnees, dossier]) };
}

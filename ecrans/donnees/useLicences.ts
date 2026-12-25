// Les licences, lues à l'ouverture de leur fenêtre.
import { useQuery } from '@tanstack/react-query';
import { lireLicences } from '../plateforme/licences.ts';
import { ErreurRegie } from '../plateforme/plateforme.ts';
import { LICENCES_ILLISIBLES } from '../textes/aPropos.ts';
import type { EtatLecture } from './useLecture.ts';

async function lire(): Promise<string> {
	const texte = await lireLicences();
	if (texte.trim() === '') throw new ErreurRegie({ code: 'fichier_illisible', message: LICENCES_ILLISIBLES, reessayable: false });
	return texte;
}

export function useLicences(): { texte: string | undefined; etat: EtatLecture; reessayer: () => void } {
	const { data, error, refetch } = useQuery<string, ErreurRegie>({ queryKey: ['licences'], queryFn: lire });
	return { texte: data, etat: { confirme: data !== undefined, lent: false, erreur: error }, reessayer: () => void refetch() };
}

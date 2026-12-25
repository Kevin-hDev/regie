// L'idée en cours de saisie, gardée sur l'appareil.
import { lireSaisie, noterSaisie } from '../../donnees/preferences.ts';
import type { Idee } from '../../plateforme/contrat/Idee.ts';

const CHAMPS = ['phrase', 'notes', 'etiquettes', 'lien'] as const;
export type Saisie = Record<(typeof CHAMPS)[number], string>;

/** Avec sa révision : une saisie commencée avant qu'une idée change ailleurs ne la recouvre pas. */
const cle = (idee?: Idee): string => (idee === undefined ? 'idee nouvelle' : `idee ${idee.id} ${idee.revision}`);

export function lireBrouillon(idee?: Idee): Saisie {
	const depart: Saisie = { phrase: idee?.note.phrase ?? '', notes: idee?.note.notes ?? '', etiquettes: idee?.note.etiquettes.join(', ') ?? '', lien: idee?.note.lien ?? '' };
	const gardee = lireSaisie(cle(idee));
	for (const champ of CHAMPS) if (typeof gardee[champ] === 'string') depart[champ] = gardee[champ];
	return depart;
}

export const noterBrouillon = (idee: Idee | undefined, saisie: Saisie | null): void => noterSaisie(cle(idee), saisie);

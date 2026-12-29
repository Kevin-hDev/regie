// L'ajout du premier dossier dure plus que l'écran de lancement, que l'appli remplace dès que le dossier de Régie
// existe : ce qu'il devient vit ici.
import { useSyncExternalStore } from 'react';
import { enErreur, type Plateforme } from '../../plateforme/plateforme.ts';
import type { Decoupe } from '../../plateforme/contrat/Decoupe.ts';
import type { UsageSource } from '../../plateforme/contrat/UsageSource.ts';

export type Source = { lieu: string; nom: string; decoupe: Decoupe; ignores: string[]; usage: UsageSource };
type Ajout = { source: Source; erreur: string | null };

let ajout: Ajout | null = null;
const oreilles = new Set<() => void>();

function noter(suivant: Ajout | null): void {
	ajout = suivant;
	oreilles.forEach((oreille) => oreille());
}

export async function ajouterSource(plateforme: Plateforme, source: Source): Promise<void> {
	noter({ source, erreur: null });
	try {
		await plateforme.agir({ type: 'ajouter_source', ...source });
		noter(null);
	} catch (cause) {
		noter({ source, erreur: enErreur(cause).message });
	}
}

export const oublierAjout = () => noter(null);

export const useAjout = (): Ajout | null => useSyncExternalStore((oreille) => { oreilles.add(oreille); return () => { oreilles.delete(oreille); }; }, () => ajout);

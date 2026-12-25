// La feuille d'envoi, ouverte de trois endroits : ce qu'elle attend vit ici, hors des écrans. L'adresse du lien n'est gardée nulle part ailleurs que dans la lecture `envoi`.
import type { QueryClient } from '@tanstack/react-query';
import { useSyncExternalStore } from 'react';
import { cleDe } from '../../donnees/cles.ts';
import type { Cible } from '../../plateforme/contrat/Cible.ts';
import type { Id } from '../../plateforme/contrat/Id.ts';
import { enErreur, type Plateforme } from '../../plateforme/plateforme.ts';

export type Demande = { fichiers: Cible[]; legende_de: Id | null };
export type Feuille = { ouverte: boolean; demande: Demande | null; enCours: boolean; erreur: string | null; /** Un autre lien était ouvert : celui-ci l'a fermé. */ remplace: boolean };

let feuille: Feuille = { ouverte: false, demande: null, enCours: false, erreur: null, remplace: false };
/** Une réponse d'avant la dernière demande n'est plus attendue. */
let dernier = 0;
const oreilles = new Set<() => void>();
function noter(suite: Partial<Feuille>): void {
	feuille = { ...feuille, ...suite };
	oreilles.forEach((oreille) => oreille());
}

export async function envoyer(plateforme: Plateforme, client: QueryClient, demande: Demande): Promise<void> {
	const celui = ++dernier;
	noter({ ouverte: true, demande, enCours: true, erreur: null, remplace: false });
	try {
		const ancien = await plateforme.agir({ type: 'envoi' });
		const vu = await plateforme.agir({ type: 'ouvrir_envoi', ...demande });
		if (celui !== dernier) return;
		client.setQueryData(cleDe({ type: 'envoi' }), vu);
		noter({ enCours: false, remplace: ancien !== null });
	} catch (cause) {
		if (celui === dernier) noter({ enCours: false, erreur: enErreur(cause).message });
	}
}

/** Montre le lien en cours, sans rien demander. */
export const rouvrir = (): void => noter({ ouverte: true, erreur: null });
export const fermerFeuille = (): void => noter({ ouverte: false });
export const useFeuilleEnvoi = (): Feuille => useSyncExternalStore((oreille) => { oreilles.add(oreille); return () => { oreilles.delete(oreille); }; }, () => feuille);

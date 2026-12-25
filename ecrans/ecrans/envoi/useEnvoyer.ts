import { useQueryClient } from '@tanstack/react-query';
import { useCallback } from 'react';
import { usePlateforme } from '../../plateforme/contexte.tsx';
import type { Cible } from '../../plateforme/contrat/Cible.ts';
import type { Id } from '../../plateforme/contrat/Id.ts';
import { envoyer } from './demande.ts';

export function useEnvoyer() {
	const plateforme = usePlateforme();
	const client = useQueryClient();
	return useCallback((fichiers: Cible[], legende_de: Id | null = null) => void envoyer(plateforme, client, { fichiers, legende_de }), [plateforme, client]);
}

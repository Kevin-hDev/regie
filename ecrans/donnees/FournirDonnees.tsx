import { QueryClientProvider } from '@tanstack/react-query';
import { useEffect, useState, type ReactNode } from 'react';
import { usePlateforme } from '../plateforme/contexte.tsx';
import { creerClient } from './client.ts';
import { relireOuvertes, relire } from './relecture.ts';

export function FournirDonnees({ children }: { children: ReactNode }) {
	const plateforme = usePlateforme();
	const [client] = useState(creerClient);
	useEffect(() => plateforme.ecouter((evenement) => relire(client, evenement)), [plateforme, client]);
	useEffect(() => {
		const revenir = () => relireOuvertes(client);
		addEventListener('focus', revenir);
		return () => removeEventListener('focus', revenir);
	}, [client]);
	return <QueryClientProvider client={client}>{children}</QueryClientProvider>;
}

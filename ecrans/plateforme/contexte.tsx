// La plateforme est choisie une fois, au démarrage, selon la présence de Tauri.
import { createContext, use, type ReactNode } from 'react';
import { creerBanc } from './banc.ts';
import { dansFenetre } from './dansFenetre.ts';
import { creerFenetre } from './fenetre.ts';
import type { Plateforme } from './plateforme.ts';

const Contexte = createContext<Plateforme | null>(null);

export const creerPlateforme = (): Plateforme => (dansFenetre() ? creerFenetre() : creerBanc());

export function FournirPlateforme({ plateforme, children }: { plateforme: Plateforme; children: ReactNode }) {
	return <Contexte value={plateforme}>{children}</Contexte>;
}

export function usePlateforme(): Plateforme {
	const plateforme = use(Contexte);
	if (plateforme === null) throw new Error('usePlateforme hors de FournirPlateforme');
	return plateforme;
}

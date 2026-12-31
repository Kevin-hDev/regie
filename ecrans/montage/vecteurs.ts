// Réservé aux essais : les valeurs que le moteur lit aussi. Ce que la page montre et ce qu'il garde ne divergent pas.
import { readFileSync } from 'node:fs';
import { MONTAGE_NEUTRE, PLAN_NEUTRE } from './neutre.ts';

/** Ces fichiers sont restés au premier format, que le moteur complète en les lisant ; la page, elle, ne reçoit que des montages complets. */
function completer(cle: string, valeur: unknown): unknown {
	if (cle === 'plan') return { ...PLAN_NEUTRE, ...(valeur as object) };
	if (cle !== 'avant') return valeur;
	const montage = valeur as { plans: object[] };
	return { ...MONTAGE_NEUTRE, ...montage, plans: montage.plans.map((plan) => ({ ...PLAN_NEUTRE, ...plan })) };
}

export const vecteurs = <T>(nom: string): T => JSON.parse(readFileSync(new URL(`../../crates/commandes/src/montages/${nom}`, import.meta.url), 'utf8'), completer) as T;

// Réservé aux essais : les valeurs que le moteur lit aussi. Ce que la page montre et ce qu'il garde ne divergent pas.
import { readFileSync } from 'node:fs';

export const vecteurs = <T>(nom: string): T => JSON.parse(readFileSync(new URL(`../../crates/commandes/src/montages/${nom}`, import.meta.url), 'utf8')) as T;

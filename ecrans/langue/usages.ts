// Le premier jour de la semaine et le format de l'heure, connus avant le premier affichage comme la langue (choisir.ts).
import type { Preferences } from '../plateforme/contrat/Preferences.ts';
import { langue } from './dire.ts';

type Usages = Pick<Preferences, 'premier_jour' | 'format_heure'>;

let choisis: Usages = { premier_jour: 'selon_la_langue', format_heure: 'selon_la_langue' };

/** 0 : dimanche, 1 : lundi, 6 : samedi, comme `getUTCDay`. */
export function premierJour(): number {
	const { premier_jour: choisi } = choisis;
	if (choisi === 'selon_la_langue') return langue() === 'en' || langue() === 'zh-Hant' ? 0 : 1;
	return { lundi: 1, samedi: 6, dimanche: 0 }[choisi];
}

export function cycleHeure(): 'h12' | 'h23' {
	const { format_heure: choisi } = choisis;
	if (choisi === 'selon_la_langue') return langue() === 'en' ? 'h12' : 'h23';
	return choisi === 'h12' ? 'h12' : 'h23';
}

/** Rend vrai si ce qui s'affiche change. */
export function suivreUsages({ premier_jour, format_heure }: Usages): boolean {
	const avant = `${premierJour()} ${cycleHeure()}`;
	choisis = { premier_jour, format_heure };
	return `${premierJour()} ${cycleHeure()}` !== avant;
}

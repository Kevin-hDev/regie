// L'explication d'une page est ouverte tant que l'utilisateur ne l'a pas fermée, et le reste d'un lancement à l'autre.
import { useState } from 'react';
import { lirePreference, noterPreference } from '../donnees/preferences.ts';
import { EXPLICATIONS, type Explication } from '../textes/explications.ts';

export const cleExplication = (page: string): string => `explique-${page}`;
const lire = (page: string) => ({ page, ouverte: lirePreference(cleExplication(page)) !== false });

/** L'adresse se tape à la main : « constructor » ne doit pas passer pour une page expliquée. */
export const explicationDe = (page: string): Explication | undefined => (Object.hasOwn(EXPLICATIONS, page) ? EXPLICATIONS[page] : undefined);

export function useExplication(page: string) {
	const [vue, setVue] = useState(() => lire(page));
	// Le même écran sert plusieurs pages (les vidéos, la bibliothèque) : il ne se remonte pas de l'une à l'autre.
	if (vue.page !== page) setVue(lire(page));
	const ouvrir = (ouverte: boolean) => {
		noterPreference(cleExplication(page), ouverte ? null : false);
		setVue({ page, ouverte });
	};
	return { explication: explicationDe(page), ouverte: vue.ouverte, ouvrir };
}

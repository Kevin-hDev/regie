// La langue du démarrage : celle que le moteur garde dans les réglages, ou celle de l'ordinateur au premier lancement.
import type { LangueAppli } from '../plateforme/contrat/LangueAppli.ts';
import type { Plateforme } from '../plateforme/plateforme.ts';
import { langue as parlee, parler } from './dire.ts';
import { recharger, suivreSaisies } from './recharger.ts';
import { suivreUsages } from './usages.ts';

type Phrases = Record<string, string>;
const VERS: Record<LangueAppli, () => Promise<{ default: Phrases }>> = {
	fr: async () => ({ default: {} }),
	en: () => import('./en.json'),
	es: () => import('./es.json'),
	it: () => import('./it.json'),
	ru: () => import('./ru.json'),
	'zh-Hant': () => import('./zh-Hant.json'),
};

/** Le moteur ne répond pas : la fenêtre s'ouvre quand même, et dit ce qui ne va pas dans une langue de l'ordinateur. */
function duNavigateur(): LangueAppli {
	const voulues = navigator.languages.map((une) => (une.startsWith('zh') ? 'zh-Hant' : une.split('-')[0]));
	return voulues.find((une): une is LangueAppli => Object.hasOwn(VERS, une)) ?? 'en';
}

export async function choisirLangue(plateforme: Plateforme): Promise<void> {
	// La semaine et l'heure : sans réponse, celles de la langue.
	const lireUsages = () => plateforme.agir({ type: 'preferences' }).then(({ preferences }) => preferences).catch((cause: unknown) => {
		console.warn('Préférences non lues', cause);
		return null;
	});
	const lireLangue = () => plateforme.agir({ type: 'langue' }).catch((cause: unknown) => {
		console.warn('Langue non lue', cause);
		return null;
	});
	const [choisie, usages] = await Promise.all([lireLangue(), lireUsages()]);
	const langue = choisie ?? duNavigateur();
	parler(langue, (await VERS[langue]()).default);
	if (usages) suivreUsages(usages);
	document.documentElement.lang = langue;
	// Les textes sont déjà lus : ils se relisent tous avec la page, qui garde son adresse. La semaine et l'heure de même.
	suivreSaisies();
	plateforme.ecouter(({ type }) => {
		if (type === 'langue') void lireLangue().then((neuve) => { if (neuve !== null && neuve !== parlee()) recharger(); });
		if (type === 'preferences') void lireUsages().then((neuves) => { if (neuves && suivreUsages(neuves)) recharger(); });
	});
}

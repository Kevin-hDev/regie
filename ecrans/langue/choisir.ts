// La langue du démarrage : celle que le moteur garde dans les réglages, ou celle de l'ordinateur au premier lancement.
import type { LangueAppli } from '../plateforme/contrat/LangueAppli.ts';
import type { Plateforme } from '../plateforme/plateforme.ts';
import { parler } from './dire.ts';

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
	const langue = await plateforme.agir({ type: 'langue' }).catch((cause: unknown) => {
		console.warn('Langue non lue', cause);
		return duNavigateur();
	});
	parler(langue, (await VERS[langue]()).default);
	document.documentElement.lang = langue;
	// Les textes sont déjà lus : ils se relisent tous avec la page, qui garde son adresse.
	plateforme.ecouter(({ type }) => { if (type === 'langue') location.reload(); });
}

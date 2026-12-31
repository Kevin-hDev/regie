// L'adresse de la page dit quel écran on voit : le retour arrière et un lien vers une vidéo marchent ainsi tout seuls.
import { useSyncExternalStore } from 'react';

export type Route = { chemin: string; parametres: URLSearchParams };

const evenement = 'regie-adresse';
const lireAdresse = () => location.hash;
export const suivreAdresse = (quand: () => void) => {
	addEventListener('hashchange', quand);
	addEventListener(evenement, quand);
	return () => { removeEventListener('hashchange', quand); removeEventListener(evenement, quand); };
};

/** L'adresse a changé sans que le navigateur le dise, ou l'onglet qui la montre. */
export const annoncerAdresse = (): void => { dispatchEvent(new Event(evenement)); };

export function lireRoute(adresse: string): Route {
	const [chemin, suite = ''] = adresse.replace(/^#\/?/, '').split('?');
	return { chemin: chemin === '' ? 'accueil' : chemin, parametres: new URLSearchParams(suite) };
}

export function useRoute(): Route {
	return lireRoute(useSyncExternalStore(suivreAdresse, lireAdresse));
}

export const lien = (chemin: string): string => `#/${chemin}`;

export const lienVideo = (id: string, onglet?: string, fichier?: string): string => lien(`video/${encodeURIComponent(id)}${onglet === undefined ? '' : `?onglet=${onglet}`}${fichier === undefined ? '' : `&fichier=${encodeURIComponent(fichier)}`}`);

export const lienMontage = (id: string): string => lien(`montage/${encodeURIComponent(id)}`);

/** La page montre une vidéo : la sienne, ou son montage. */
export const surUneVideo = (chemin: string): boolean => chemin.startsWith('video/') || chemin.startsWith('montage/');

/** La vidéo, placée à cette seconde, sur ce volet. */
export const lienInstant = (id: string, secondes: number, onglet?: string): string => `${lienVideo(id, onglet)}${onglet === undefined ? '?' : '&'}instant=${secondes}`;

export const aller = (adresse: string): void => { location.hash = adresse; };

/** Change d'écran à la place du pas en cours du retour arrière. */
export function remplacer(adresse: string): void {
	history.replaceState(history.state, '', adresse);
	annoncerAdresse();
}

/** Change les réglages de l'écran dans l'adresse sans ajouter un pas au retour arrière. */
export function noterParametres(changements: Record<string, string | null>): void {
	const { chemin, parametres } = lireRoute(location.hash);
	for (const [nom, valeur] of Object.entries(changements)) {
		if (valeur === null || valeur === '') parametres.delete(nom);
		else parametres.set(nom, valeur);
	}
	const suite = parametres.toString();
	remplacer(`${lien(chemin)}${suite === '' ? '' : `?${suite}`}`);
}

/** L'identifiant d'une adresse `video/<id>` ou `montage/<id>`. Une adresse tapée de travers ne doit pas casser la page. */
export function idVideo(chemin: string): string {
	try {
		return decodeURIComponent(chemin.slice(chemin.indexOf('/') + 1));
	} catch {
		return '';
	}
}

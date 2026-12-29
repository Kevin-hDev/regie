// Un onglet retrouvé reprend à la hauteur où on l'avait laissé. Ses zones se reconnaissent à leur classe et à leur rang.
import { useLayoutEffect, type RefObject, type UIEvent } from 'react';
import { noterPlace, placesNotees } from './onglets.ts';

const HAUTEUR = 'hauteur ';
/** Le contenu arrive avec les données ; passé ce délai, on n'attend plus la suite. */
const ATTENTE_MS = 3000;

const semblables = (ecran: Element, classe: string) => ecran.getElementsByClassName(classe);

export const hauteurNotee = (): boolean => placesNotees().some(([cle, hauteur]) => cle.startsWith(HAUTEUR) && hauteur > 0);

export function noterHauteur({ target, currentTarget }: UIEvent<HTMLElement>): void {
	const zone = target as Element;
	noterPlace(`${HAUTEUR}${[...semblables(currentTarget, zone.className)].indexOf(zone)} ${zone.className}`, zone.scrollTop);
}

/** À chaque onglet choisi, rend leur hauteur aux zones de `ecran` ; le premier geste de la personne l'arrête. */
export function useHauteurs(ecran: RefObject<HTMLElement | null>, onglet: string): void {
	useLayoutEffect(() => {
		let reste = placesNotees().filter(([cle, hauteur]) => cle.startsWith(HAUTEUR) && hauteur > 0);
		if (reste.length === 0) return;
		const gestes = new AbortController();
		const rendre = () => {
			reste = reste.filter(([cle, hauteur]) => {
				const [rang, ...classe] = cle.slice(HAUTEUR.length).split(' ');
				const zone = semblables(ecran.current!, classe.join(' '))[Number(rang)];
				if (zone) zone.scrollTop = hauteur;
				return !zone || Math.abs(zone.scrollTop - hauteur) > 1;
			});
			if (reste.length === 0) arreter();
		};
		const veille = new MutationObserver(rendre);
		const arreter = () => { veille.disconnect(); clearTimeout(minuteur); gestes.abort(); };
		const minuteur = setTimeout(arreter, ATTENTE_MS);
		veille.observe(ecran.current!, { childList: true, subtree: true, attributeFilter: ['style'] });
		for (const geste of ['wheel', 'pointerdown', 'keydown']) addEventListener(geste, arreter, { capture: true, signal: gestes.signal });
		rendre();
		return arreter;
	}, [ecran, onglet]);
}

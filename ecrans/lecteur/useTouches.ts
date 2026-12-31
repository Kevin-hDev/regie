// Les touches du lecteur : Espace, flèches, J K L, et celles que l'écran ajoute. Jamais pendant une saisie.
import { useEffect, useRef } from 'react';
import { useEspace } from './useEspace.ts';
import { VITESSES, type Lecteur } from './useLecteur.ts';

export const SAISIES = 'input:not([type="range"]), textarea, dialog, [popover]:popover-open';
/** Ceux-là se servent eux-mêmes des flèches : seules les lettres restent au lecteur. */
export const A_FLECHES = '[role="listbox"], [role="slider"], [role="tablist"], [role="radiogroup"], input[type="range"]';

export function useTouches(lecteur: Lecteur, autres: Record<string, () => void> = {}): void {
	const dernieres = useRef({ lecteur, autres });
	dernieres.current = { lecteur, autres };
	useEspace(lecteur.basculer);
	useEffect(() => {
		const surTouche = (evenement: KeyboardEvent) => {
			const { target, key, shiftKey } = evenement;
			if (evenement.defaultPrevented || evenement.metaKey || evenement.ctrlKey || evenement.altKey || !(target instanceof Element)) return;
			if (target.closest(SAISIES) !== null || document.querySelector('dialog[open]') !== null) return;
			if (key.length > 1 && target.closest(A_FLECHES) !== null) return;
			const { lecteur: actuel, autres: ajoutees } = dernieres.current;
			const sauter = (sens: number) => actuel.aller(actuel.instant() + sens * (shiftKey ? 5 : 1));
			const image = (sens: number) => { actuel.pause(); actuel.aller(actuel.instant() + sens * actuel.imageS); };
			const plusVite = () => {
				const suivante = actuel.lecture ? VITESSES[Math.min(VITESSES.length - 1, VITESSES.indexOf(actuel.vitesse) + 1)] : 1;
				actuel.changerVitesse(suivante);
				actuel.lire();
			};
			const touches: Record<string, () => void> = {
				k: actuel.pause, l: plusVite, j: () => actuel.aller(actuel.instant() - 2),
				ArrowLeft: () => sauter(-1), ArrowRight: () => sauter(1), ',': () => image(-1), '.': () => image(1), Home: () => actuel.aller(0), End: () => actuel.aller(actuel.dureeS), ...ajoutees,
			};
			const faire = touches[key.length === 1 ? key.toLowerCase() : key];
			if (faire === undefined) return;
			evenement.preventDefault();
			faire();
		};
		addEventListener('keydown', surTouche);
		return () => removeEventListener('keydown', surTouche);
	}, []);
}

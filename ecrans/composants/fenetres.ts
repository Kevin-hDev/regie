// Les fenêtres ouvertes, la dernière devant. Le navigateur éteint tout ce qui est hors d'elle : un avis doit donc s'y poser.
import { useSyncExternalStore } from 'react';

let ouvertes: HTMLDialogElement[] = [];
const abonnes = new Set<() => void>();
const changer = (suivantes: HTMLDialogElement[]) => { ouvertes = suivantes; for (const quand of abonnes) quand(); };

export function ouvrirFenetre(fenetre: HTMLDialogElement): () => void {
	fenetre.showModal();
	// Sans cela, le navigateur vise la croix : on arrive dans le champ à remplir, ou sur la fenêtre elle-même.
	(fenetre.querySelector<HTMLElement>('.corps-feuille :is(input, textarea)') ?? fenetre).focus();
	changer([...ouvertes, fenetre]);
	return () => {
		// Fermée avant de quitter la page : le navigateur rend alors le focus à l'élément qui l'avait.
		fenetre.close();
		changer(ouvertes.filter((autre) => autre !== fenetre));
	};
}

export const useFenetreDevant = (): HTMLDialogElement | undefined => useSyncExternalStore((quand) => { abonnes.add(quand); return () => abonnes.delete(quand); }, () => ouvertes.at(-1));

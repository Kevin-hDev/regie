// Un choix parmi quelques cartes, avec les flèches comme une capsule.
import type { KeyboardEvent } from 'react';
import { fr } from '../../textes/francais.ts';

type Props<Valeur extends string> = { nom: string; valeur: Valeur; quand: (valeur: Valeur) => void; choix: { valeur: Valeur; titre: string; detail: string }[] };

export function Cartes<Valeur extends string>({ nom, valeur, quand, choix }: Props<Valeur>) {
	const surTouche = (evenement: KeyboardEvent<HTMLDivElement>) => {
		const pas = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 }[evenement.key];
		if (pas === undefined) return;
		evenement.preventDefault();
		const suivant = (choix.findIndex((possible) => possible.valeur === valeur) + pas + choix.length) % choix.length;
		quand(choix[suivant].valeur);
		evenement.currentTarget.querySelectorAll('button')[suivant].focus();
	};
	return (
		<div className="cartes" role="radiogroup" aria-label={fr(nom)} onKeyDown={surTouche}>
			{choix.map((carte) => (
				<button key={carte.valeur} type="button" role="radio" aria-checked={carte.valeur === valeur} tabIndex={carte.valeur === valeur ? 0 : -1} onClick={() => quand(carte.valeur)}>
					<b>{fr(carte.titre)}</b>
					<span className="discret petit">{fr(carte.detail)}</span>
				</button>
			))}
		</div>
	);
}

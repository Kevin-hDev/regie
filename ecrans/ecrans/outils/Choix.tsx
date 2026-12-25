// Des choix l'un sous l'autre, un seul à la fois. Un choix qui ne vaut pas reste lisible, grisé, avec sa raison.
import type { KeyboardEvent } from 'react';
import { Bouton } from '../../composants/Bouton.tsx';
import { Infobulle } from '../../composants/Infobulle.tsx';
import { fr } from '../../textes/francais.ts';

export type Option<V extends string> = { valeur: V; texte: string; detail?: string; /** Pourquoi il ne vaut pas. */ raison?: string | null };

export function Choix<V extends string>({ nom, options, valeur, quand }: { nom: string; options: Option<V>[]; valeur: V; quand: (valeur: V) => void }) {
	const surTouche = (evenement: KeyboardEvent<HTMLDivElement>) => {
		const pas = { ArrowDown: 1, ArrowRight: 1, ArrowUp: -1, ArrowLeft: -1 }[evenement.key];
		if (pas === undefined) return;
		evenement.preventDefault();
		const boutons = [...evenement.currentTarget.querySelectorAll('button')];
		let rang = boutons.indexOf(document.activeElement as HTMLButtonElement);
		// Un choix grisé se lit au passage, mais ne se choisit pas.
		rang = (rang + pas + options.length) % options.length;
		boutons[rang].focus();
		if (!options[rang].raison) quand(options[rang].valeur);
	};
	return (
		<fieldset className="choix">
			<legend>{fr(nom)}</legend>
			<div role="radiogroup" aria-label={fr(nom)} onKeyDown={surTouche}>
				{options.map(({ valeur: possible, texte, detail, raison }) => {
					const choisi = possible === valeur;
					const bouton = (
						<Bouton key={possible} genre={choisi ? 'fort' : 'normal'} role="radio" aria-checked={choisi} aria-disabled={raison ? true : undefined} tabIndex={choisi ? 0 : -1} onClick={() => { if (!raison) quand(possible); }}>
							<>{fr(texte)}{detail && <> <span className="petit">{fr(detail)}</span></>}</>
						</Bouton>
					);
					return raison ? <Infobulle key={possible} texte={raison}>{bouton}</Infobulle> : bouton;
				})}
			</div>
		</fieldset>
	);
}

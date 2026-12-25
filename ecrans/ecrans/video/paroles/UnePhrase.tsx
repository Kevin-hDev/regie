// Une phrase : son instant, ses mots, et de quoi la corriger.
import { Pencil } from 'lucide-react';
import { Fragment } from 'react';
import { BoutonIcone } from '../../../composants/Bouton.tsx';
import type { MotDit } from '../../../plateforme/contrat/MotDit.ts';
import type { Phrase } from '../../../plateforme/contrat/Phrase.ts';
import { fr } from '../../../textes/francais.ts';
import * as T from '../../../textes/paroles.ts';
import { horloge } from '../../../textes/temps.ts';
import { texteDe } from './motDit.ts';

type Props = { phrase: Phrase; /** Le bouton où Tab s'arrête, parmi ceux de cette phrase ; null : il est dans une autre. */ arret: number | null; dit: MotDit | null; /** null : pas de vidéo où aller. */ aller: ((secondes: number) => void) | null; corriger: () => void };

export function UnePhrase({ phrase, arret, dit, aller, corriger }: Props) {
	const instant = horloge(phrase.debut_s);
	const boutons = aller === null ? 0 : phrase.mots.length;
	const tab = (place: number) => (arret !== null && Math.min(arret, boutons) === place ? 0 : -1);
	return (
		<>
			<span className="discret">{instant}</span>
			<p dir="auto">
				{aller === null ? texteDe(phrase) : phrase.mots.map((mot, rang) => (
					<Fragment key={rang}>{rang > 0 && ' '}<button type="button" className="mot" tabIndex={tab(rang)} aria-current={mot === dit || undefined} onClick={() => aller(mot.debut_s)}>{mot.texte}</button></Fragment>
				))}
				{phrase.corrigee && <span className="corrigee discret petit"> {fr(T.CORRIGEE)}</span>}
			</p>
			<BoutonIcone icone={Pencil} nom={T.corrigerA(instant)} tabIndex={tab(boutons)} onClick={corriger} />
		</>
	);
}

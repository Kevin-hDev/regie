// Les lignes d'une trouvaille hors des vidéos : un élément de la bibliothèque, une idée ou une accroche.
import { Lightbulb, Quote } from 'lucide-react';
import { Fragment } from 'react';
import { Affiche } from '../../composants/Affiche.tsx';
import { lien } from '../../coquille/route.ts';
import type { Trouvaille } from '../../plateforme/contrat/Trouvaille.ts';
import { RAYONS } from '../../textes/bibliotheque.ts';
import { fr } from '../../textes/francais.ts';
import { NOM_GENRE } from '../../textes/idees.ts';
import { ICONES } from '../bibliotheque/LigneElement.tsx';
import { lienElement } from '../bibliotheque/rayons.ts';
import { morceaux } from './evidence.ts';

export function Evidence({ texte, recherche }: { texte: string; recherche: string }) {
	return morceaux(fr(texte), recherche).map(({ texte: un, trouve }, rang) => (trouve ? <mark key={rang}>{un}</mark> : <Fragment key={rang}>{un}</Fragment>));
}

type Trouve<T extends Trouvaille['type']> = Extract<Trouvaille, { type: T }>;

export function UnElement({ trouve: { element, titre, rayon, extrait }, vignette, recherche }: { trouve: Trouve<'element'>; vignette: string | null; recherche: string }) {
	return (
		<li>
			<a href={lienElement(rayon, element)}>
				<Affiche petite adresse={vignette} icone={ICONES[rayon]} />
				<span>
					<b><Evidence texte={titre} recherche={recherche} /></b>{' '}
					<span className="discret petit">{RAYONS[rayon].titre}{extrait !== titre && <>{' · '}<Evidence texte={extrait} recherche={recherche} /></>}</span>
				</span>
			</a>
		</li>
	);
}

export function UneIdeeTrouvee({ trouve: { genre, phrase, extrait }, recherche }: { trouve: Trouve<'idee'>; recherche: string }) {
	return (
		<li>
			<a href={lien(`idees?genre=${genre}`)}>
				<Affiche petite adresse={null} icone={genre === 'idee' ? Lightbulb : Quote} />
				<span>
					<b><Evidence texte={phrase} recherche={recherche} /></b>{' '}
					<span className="discret petit">{NOM_GENRE[genre]}{extrait !== phrase && <>{' · '}<Evidence texte={extrait} recherche={recherche} /></>}</span>
				</span>
			</a>
		</li>
	);
}

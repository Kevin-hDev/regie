// La bande qui explique une page, sous sa barre d'outils.
import { X } from 'lucide-react';
import { BoutonIcone } from '../composants/Bouton.tsx';
import { CHEMIN, ETAPES_DU_CHEMIN, EXPLIQUER, FERMER, QUESTIONS, type Explication as Textes } from '../textes/explications.ts';
import { fr } from '../textes/francais.ts';
import { ACCUEIL } from './rubriques.ts';
import './explication.css';

type Props = { id: string; page: string; textes: Textes; quandFermer: () => void };

export function Explication({ id, page, textes, quandFermer }: Props) {
	return (
		<section id={id} className="explique" aria-label={EXPLIQUER}>
			{(Object.keys(QUESTIONS) as (keyof Textes)[]).map((cle) => (
				<div key={cle}><h2>{QUESTIONS[cle]}</h2><p>{fr(textes[cle])}</p></div>
			))}
			<BoutonIcone icone={X} nom={FERMER} onClick={quandFermer} />
			{page === ACCUEIL.chemin && (
				<p className="chemin">
					{fr(CHEMIN)}
					{ETAPES_DU_CHEMIN.map(({ nom, geste }, rang) => (
						<span key={nom}>{rang > 0 && <span aria-hidden>→</span>}{geste ? nom : <b>{nom}</b>}</span>
					))}
				</p>
			)}
		</section>
	);
}

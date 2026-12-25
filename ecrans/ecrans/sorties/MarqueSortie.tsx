import { CircleCheck, CircleQuestionMark, Clock } from 'lucide-react';
import type { EtatSortie } from '../../donnees/sorties.ts';
import { fr } from '../../textes/francais.ts';
import { ETATS } from '../../textes/sorties.ts';
import './sorties.css';

const ICONES = { prevue: Clock, a_confirmer: CircleQuestionMark, en_ligne: CircleCheck };

/** Où en est une sortie : trois dessins différents, que la couleur ne fait que souligner. `muette` : le texte d'à côté le dit déjà. */
export function MarqueSortie({ etat, muette = false }: { etat: EtatSortie; muette?: boolean }) {
	const Icone = ICONES[etat];
	return <span className="marque-sortie" data-etat={etat}><Icone className="icone petite" aria-hidden />{!muette && <span className="lu-seulement">{fr(ETATS[etat])}</span>}</span>;
}

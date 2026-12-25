// La réponse du contrôle, dite pareil sous le titre et en haut du volet. Le moteur compte ce qui reste ; l'écran ne dit « Prête » que d'une vidéo mesurée.
import type { Controle } from '../../../plateforme/contrat/Controle.ts';
import type { ReseauControle } from '../../../plateforme/contrat/ReseauControle.ts';
import * as T from '../../../textes/controle.ts';

export type Reponse = { genre: 'prete' | 'manque' | 'en_cours' | 'pas_verifiee'; texte: string };

export function reponseDe({ analyse, restent }: Controle): Reponse {
	if (analyse === 'en_cours') return { genre: 'en_cours', texte: T.EN_COURS };
	if (restent > 0) return { genre: 'manque', texte: T.ilManque(restent) };
	return analyse === 'faite' ? { genre: 'prete', texte: T.PRETE } : { genre: 'pas_verifiee', texte: T.PAS_VERIFIEE };
}

export function reponseReseau({ analyse }: Controle, { restent }: ReseauControle): Reponse {
	if (analyse === 'en_cours') return { genre: 'en_cours', texte: T.EN_COURS_RESEAU };
	if (restent > 0) return { genre: 'manque', texte: T.restentReseau(restent) };
	return analyse === 'faite' ? { genre: 'prete', texte: T.PRETE_RESEAU } : { genre: 'pas_verifiee', texte: T.PAS_VERIFIEE_RESEAU };
}

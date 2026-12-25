// La réponse du contrôle, dite pareil sous le titre et en haut du volet. « Prête » ne sort que si tout a été vérifié.
import type { Controle } from '../../../plateforme/contrat/Controle.ts';
import type { EtatAnalyse } from '../../../plateforme/contrat/EtatAnalyse.ts';
import type { ReseauControle } from '../../../plateforme/contrat/ReseauControle.ts';
import * as T from '../../../textes/controle.ts';

export type Reponse = { genre: 'prete' | 'manque' | 'en_cours' | 'pas_verifiee'; texte: string };

const VERIFIEE: Record<EtatAnalyse, boolean> = { faite: true, sans_objet: true, en_cours: false, a_faire: false, ratee: false };

const ouverts = ({ points }: Controle) => points.filter(({ etat }) => etat === 'a_regler' || etat === 'pas_verifie');
/** Le moteur compte ; un point resté ouvert ou un compte absent l'emportent quand même sur un compte à zéro. */
const manquent = (controle: Controle): number => Math.max(controle.restent, ouverts(controle).length, controle.compte === null ? 1 : 0);

export function reponseDe(controle: Controle): Reponse {
	if (controle.analyse === 'en_cours') return { genre: 'en_cours', texte: T.EN_COURS };
	const nombre = manquent(controle);
	if (nombre > 0) return { genre: 'manque', texte: T.ilManque(nombre) };
	return VERIFIEE[controle.analyse] ? { genre: 'prete', texte: T.PRETE } : { genre: 'pas_verifiee', texte: T.PAS_VERIFIEE };
}

/** Il manque à un réseau tout ce qui manque à la vidéo, sauf ce qui n'en touche que d'autres. */
export function reponseReseau(controle: Controle, { reseau, restent }: ReseauControle): Reponse {
	if (controle.analyse === 'en_cours') return { genre: 'en_cours', texte: T.EN_COURS_RESEAU };
	const ailleurs = ouverts(controle).filter(({ constats }) => constats.length > 0 && constats.every((un) => 'reseau' in un && un.reseau !== reseau)).length;
	const nombre = Math.max(restent, manquent(controle) - ailleurs);
	if (nombre > 0) return { genre: 'manque', texte: T.restentReseau(nombre) };
	return VERIFIEE[controle.analyse] ? { genre: 'prete', texte: T.PRETE_RESEAU } : { genre: 'pas_verifiee', texte: T.PAS_VERIFIEE_RESEAU };
}

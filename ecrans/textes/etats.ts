// Les états d'une vidéo et de ses pièces, en mots de tous les jours.
import type { Demande } from '../../../formats/demande.mjs';
import type { Fiche } from '../../../formats/fiche.mjs';
import type { Musique } from '../../../formats/musique.mjs';

type Dit = { texte: string; genre: 'fait' | 'manque' | 'neutre' };

const MUSIQUES: Record<Musique['etat'], Dit> = {
	a_poser: { texte: 'Musique à poser', genre: 'manque' },
	posee: { texte: 'Musique posée', genre: 'fait' },
	dans_l_application: { texte: "Musique dans l'application", genre: 'fait' },
	sans_objet: { texte: 'Sans musique', genre: 'fait' },
};
// Tant que l'ordinateur n'a pas appliqué la demande, rien n'est posé.
const attend = (attente: Demande[], piece: 'musique' | 'couverture') => attente.some(({ type }) => type.startsWith(`${piece}-`));

export function etatMusique({ musique }: Fiche, attente: Demande[]): Dit {
	if (attend(attente, 'musique')) return { texte: 'Musique en attente', genre: 'neutre' };
	return musique === null ? { texte: 'Musique non notée', genre: 'neutre' } : MUSIQUES[musique.etat];
}
export function etatCouverture({ manque, pieces }: Fiche, attente: Demande[]): Dit {
	if (attend(attente, 'couverture')) return { texte: 'Couverture en attente', genre: 'neutre' };
	if (manque.includes('couverture')) return { texte: 'Couverture à poser', genre: 'manque' };
	return pieces.couverture === null ? { texte: 'Sans couverture', genre: 'neutre' } : { texte: 'Couverture posée', genre: 'fait' };
}

/** « Musique et couverture à poser » */
export function ceQuiManque({ manque }: Fiche): string {
	if (manque.length === 2) return 'Musique et couverture à poser';
	if (manque[0] === 'musique') return 'Musique à poser';
	return manque[0] === 'couverture' ? 'Couverture à poser' : 'Rien ne manque';
}

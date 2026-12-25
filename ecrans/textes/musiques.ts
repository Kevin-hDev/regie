// Ce qu'il faut savoir d'un morceau avant de le poser.
import type { Fiche, Refus } from '../../../formats/fiche.mjs';
import { PHRASES_DE_REFUS } from '../../../formats/refus.mjs';
import type { Morceau } from '../../../formats/morceau.mjs';
import { duree } from './temps.ts';

export const db = (valeur: number): string => `${valeur.toLocaleString('fr-FR', { maximumFractionDigits: 1 }).replace('-', '−')}\u00a0dB`;
export const nombre = (valeur: number, decimales: number): string => valeur.toLocaleString('fr-FR', { minimumFractionDigits: decimales, maximumFractionDigits: decimales });

export const CONTENT_ID: Record<Morceau['contentId'], string> = { oui: 'Inscrit', non: 'Non inscrit', inconnu: 'Inconnu' };

/** fin : l'instant de la vidéo où le morceau s'arrête. */
export function alertes(morceau: Morceau, fin: number | null, dureeVideoS: number): string[] {
	return [
		...(morceau.contentId === 'oui' ? ['Inscrit à Content ID : YouTube peut réclamer la vidéo.'] : []),
		...(morceau.contentId === 'inconnu' ? ["Personne n'a vérifié s'il est inscrit à Content ID."] : []),
		...morceau.reclamations.map((reclamation) => `Déjà réclamé : ${reclamation}`),
		...(fin !== null && fin < dureeVideoS - 0.1 ? [`Le morceau finit à ${duree(fin)}, avant la vidéo.`] : []),
	];
}

const REFUS: Record<Refus, string> = { ...PHRASES_DE_REFUS, video_absente: "La vidéo finale n'existe pas encore : il n'y a rien sur quoi poser." };
/** Une musique « à poser » dit que la vidéo n'en a pas : la version sans musique n'est alors pas nécessaire. */
export function raisonDuRefus({ refus, musique }: Fiche, piece: 'musique' | 'couverture'): string | null {
	const code = refus[piece];
	return code === null || (code === 'sans_version_sans_musique' && musique?.etat === 'a_poser') ? null : REFUS[code];
}

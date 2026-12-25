// Le fichier que le lecteur montre.
import type { FichierVu } from '../../plateforme/contrat/FichierVu.ts';
import type { VideoDetail } from '../../plateforme/contrat/VideoDetail.ts';

export const seRegarde = ({ genre }: FichierVu): boolean => genre === 'video' || genre === 'son';

export function fichierRegarde({ fiche, fichiers }: VideoDetail): FichierVu | null {
	const lisibles = fichiers.filter(seRegarde);
	return lisibles.find(({ chemin }) => chemin === fiche.pieces.regarder?.chemin)
		?? lisibles.find(({ role }) => role === 'regarder') ?? lisibles.find(({ role }) => role === 'finale') ?? lisibles[0] ?? null;
}

/** L'adresse de la couverture de cette vidéo. */
export const couverturePosee = ({ fiche, fichiers }: VideoDetail): string | null => fichiers.find(({ chemin }) => chemin === fiche.pieces.couverture?.chemin)?.adresse ?? null;

/** Avec des pistes, la vidéo se regarde depuis sa version sans musique, celle sur laquelle on pose : les morceaux jouent par-dessus. */
export function fichierDepart({ musique: { depart }, fichiers }: VideoDetail): FichierVu | null {
	return depart === null ? null : fichiers.find(({ adresse }) => adresse === depart) ?? null;
}

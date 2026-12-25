// Le fichier que le lecteur montre.
import type { FichierVu } from '../../plateforme/contrat/FichierVu.ts';
import type { VideoDetail } from '../../plateforme/contrat/VideoDetail.ts';

export const seRegarde = ({ genre }: FichierVu): boolean => genre === 'video' || genre === 'son';

export function fichierRegarde({ fiche, fichiers }: VideoDetail): FichierVu | null {
	const lisibles = fichiers.filter(seRegarde);
	return lisibles.find(({ chemin }) => chemin === fiche.pieces.regarder?.chemin)
		?? lisibles.find(({ role }) => role === 'regarder') ?? lisibles.find(({ role }) => role === 'finale') ?? lisibles[0] ?? null;
}

/** La couverture de cette vidéo, à mettre dans une image. */
export function couverturePosee({ fiche, fichiers }: VideoDetail, media: (adresse: string) => string): string | null {
	const adresse = fichiers.find(({ chemin }) => chemin === fiche.pieces.couverture?.chemin)?.adresse ?? null;
	return adresse === null ? null : media(adresse);
}

/** Avec des pistes, la vidéo se regarde depuis sa version sans musique, celle sur laquelle on pose : les morceaux jouent par-dessus. */
export function fichierDepart({ musique: { depart }, fichiers }: VideoDetail): FichierVu | null {
	return depart === null ? null : fichiers.find(({ chemin }) => chemin === depart) ?? null;
}

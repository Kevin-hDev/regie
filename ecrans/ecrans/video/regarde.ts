// Le fichier que le lecteur montre.
import type { FichierVu } from '../../plateforme/contrat/FichierVu.ts';
import type { VideoDetail } from '../../plateforme/contrat/VideoDetail.ts';

export const seRegarde = ({ genre }: FichierVu): boolean => genre === 'video' || genre === 'son';

export function fichierRegarde({ fiche, fichiers }: VideoDetail): FichierVu | null {
	const lisibles = fichiers.filter(seRegarde);
	return lisibles.find(({ chemin }) => chemin === fiche.pieces.regarder?.chemin)
		?? lisibles.find(({ role }) => role === 'regarder') ?? lisibles.find(({ role }) => role === 'finale') ?? lisibles[0] ?? null;
}

/** Un fichier fabriqué à nouveau garde son nom et son adresse : son poids et sa date, eux, changent. */
export const traceDe = ({ octets, modifie_le }: FichierVu): string => `${octets} ${modifie_le}`;

/** La couverture de cette vidéo, à mettre dans une image. La trace suit l'adresse : sans elle, l'ancienne image resterait à l'écran. */
export function couverturePosee({ fiche, fichiers }: VideoDetail, media: (adresse: string) => string): string | null {
	const posee = fichiers.find(({ chemin }) => chemin === fiche.pieces.couverture?.chemin);
	return posee?.adresse == null ? null : `${media(posee.adresse)}?${encodeURIComponent(traceDe(posee))}`;
}

/** Avec des pistes, la vidéo se regarde depuis sa version sans musique, celle sur laquelle on pose : les morceaux jouent par-dessus. */
export function fichierDepart({ musique: { depart }, fichiers }: VideoDetail): FichierVu | null {
	return depart === null ? null : fichiers.find(({ adresse }) => adresse === depart) ?? null;
}

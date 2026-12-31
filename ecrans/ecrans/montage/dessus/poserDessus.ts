// Poser une image ou une vidéo du montage par-dessus, et ce qu'on lit d'un morceau choisi quel que soit son genre.
import type { Id } from '../../../plateforme/contrat/Id.ts';
import type { MediaMontage } from '../../../plateforme/contrat/MediaMontage.ts';
import type { Cible } from '../pistes/gestes.ts';
import type { EtatMontage } from '../useMontage.ts';
import { LARGEUR_DE_DEPART, neuf } from './reglerDessus.ts';

export function mediaDeCible(cible: Cible): Id | null {
	if (cible.genre === 'plan') return cible.plan.media;
	if (cible.genre === 'son') return cible.son.morceau;
	return cible.genre === 'image' && cible.dessus.contenu.sorte === 'media' ? cible.dessus.contenu.media : null;
}
/** null : le nom du fichier le dit. */
export function nomDeCible(cible: Cible): string | null {
	if (cible.genre === 'texte' && cible.dessus.contenu.sorte === 'texte') return cible.dessus.contenu.texte;
	return cible.genre === 'sous-titre' ? cible.phrase.mots.map(({ texte }) => texte).join(' ') : null;
}

/** Au trait de lecture, au centre : 3 s pour une image, la durée du fichier pour une vidéo. */
export function poserDessus(montage: EtatMontage, media: MediaMontage, t: number, depart_s = 0): void {
	const { montage: ecrit, lecture_seule } = montage.actuel();
	if (lecture_seule) return;
	const duree = media.genre === 'video' ? media.mesures.duree_s - depart_s : undefined;
	const dessus = neuf({ sorte: 'media', media: media.id, depart_s, largeur: LARGEUR_DE_DEPART }, t, ecrit.format.images_par_s, duree);
	montage.faire('ajouter', [{ quoi: 'poser_dessus', dessus, rang: null }]);
	montage.choisir(dessus.id);
}
/** Depuis le menu d'un plan : le même fichier, à partir de là où le plan le lit. */
export function mettreDessus(montage: EtatMontage, cible: Extract<Cible, { genre: 'plan' }>, t: number): void {
	const media = montage.actuel().montage.medias.find(({ id }) => id === cible.plan.media);
	if (media !== undefined) poserDessus(montage, media, t, media.genre === 'video' ? cible.plan.debut_s : 0);
}

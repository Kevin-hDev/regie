// Un montage de jardinage, pour les essais des calculs.
import type { Montage } from '../../../plateforme/contrat/Montage.ts';
import type { MediaMontage } from '../../../plateforme/contrat/MediaMontage.ts';
import type { Partie } from '../../../plateforme/contrat/Partie.ts';
import type { PisteMontage } from '../../../plateforme/contrat/PisteMontage.ts';
import type { Plan } from '../../../plateforme/contrat/Plan.ts';
import { MONTAGE_NEUTRE, PLAN_NEUTRE } from '../../../montage/neutre.ts';

const media = (id: string, genre: MediaMontage['genre'], duree_s: number, codec_son: string | null): MediaMontage => ({
	id, genre, nom: `${id}.mp4`, origine: { type: 'fichier', source: 's', chemin: `jardin/${id}.mp4`, repere: { octets: 1, bouts: 'x' } },
	mesures: { duree_s, largeur: 1080, hauteur: 1920, images_par_s: 30, codec_video: 'h264', codec_son },
});
export const planJoue = (id: string, de: string, suite: Partial<Plan> = {}): Plan => ({ ...PLAN_NEUTRE, id, media: de, duree_s: 4, ...suite });
export const sonJoue = (id: string, debut_s: number, duree_s: number | null, suite: Partial<Partie> = {}): Partie =>
	({ id, morceau: 'son', debut_s, depart_s: 0, duree_s, vitesse: 1, garder_hauteur: true, volume: -19, fondu_debut_s: 0, fondu_fin_s: 0, ...suite });
export const pisteJouee = (id: string, sorte: PisteMontage['sorte'], ...parties: Partie[]): PisteMontage => ({ id, sorte, coupee: false, parties });
export const montageJoue = (suite: Partial<Montage> = {}): Montage => ({
	...MONTAGE_NEUTRE, video: 'v',
	medias: [media('m', 'video', 20, 'aac'), media('muet', 'video', 20, null), media('photo', 'image', 0, null), media('son', 'son', 42, 'aac')],
	plans: [planJoue('a', 'm'), planJoue('b', 'm', { debut_s: 4, duree_s: 6 }), planJoue('c', 'photo', { duree_s: 5 })], ...suite,
});

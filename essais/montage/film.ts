// Un montage de trois plans et deux sons, sur les fichiers de `montageFichiers.ts`. À 30 images par seconde, le rang peint dit
// où en est le montage : 60 à 119 pour le premier plan, 0 à 44 pour le deuxième, 150 à 209 pour le troisième.
import type { MediaVu } from '../../ecrans/plateforme/contrat/MediaVu.ts';
import type { MontageVu } from '../../ecrans/plateforme/contrat/MontageVu.ts';
import type { Partie } from '../../ecrans/plateforme/contrat/Partie.ts';
import type { Plan } from '../../ecrans/plateforme/contrat/Plan.ts';

export const plan = (id: string, media: string, debut_s: number, duree_s: number, suite: Partial<Plan> = {}): Plan => ({
	id, media, debut_s, duree_s, volume: 0, fondu_debut_s: 0, fondu_fin_s: 0, muet: false, compte_comme_voix: false,
	cadrage: { mode: 'remplir', zoom: 1, rotation: 0, x: 0, y: 0, opacite: 1, miroir: false, coupe: { gauche: 0, haut: 0, droite: 0, bas: 0 } }, ...suite,
});
export const son = (id: string, morceau: string, debut_s: number, duree_s: number, suite: Partial<Partie> = {}): Partie => ({
	id, morceau, debut_s, depart_s: 0, duree_s, vitesse: 1, garder_hauteur: true, volume: 0, fondu_debut_s: 0, fondu_fin_s: 0, ...suite,
});

const [IMAGE, SON] = [{ largeur: 360, hauteur: 640, images_par_s: 30, codec_video: 'h264', codec_son: 'aac' }, { largeur: null, hauteur: null, images_par_s: null, codec_video: null, codec_son: 'aac' }];
const DUREES = { longue: 8, autre: 3, voix: 6, musique: 20 };
const legere = (nom: string): MediaVu => ({ fichier: 'present', legere: nom, original: null, bande: null, panne: null });

export const FILM: MontageVu = {
	montage: {
		version: 1, video: 'tomates', revision: 1, format: { proportions: '9:16', images_par_s: 30, fond: 'noir' }, plans_muets: false, modifie_le: '2026-03-04T10:20:00Z',
		medias: Object.entries(DUREES).map(([id, duree_s]) => ({ id, nom: id, origine: { type: 'bibliotheque' }, genre: duree_s === 8 || duree_s === 3 ? 'video' : 'son', mesures: { duree_s, ...(duree_s === 8 || duree_s === 3 ? IMAGE : SON) } })),
		plans: [plan('semis', 'longue', 2, 2), plan('arrosage', 'autre', 0, 1.5), plan('recolte', 'longue', 5, 2)],
		pistes: [
			{ id: 'pv', sorte: 'voix', coupee: false, parties: [son('consigne', 'voix', 1, 2)] },
			{ id: 'pm', sorte: 'musique', coupee: false, parties: [son('air', 'musique', 0.5, 4.5, { baisse_db: 10 })] },
		],
	},
	medias: { longue: legere('longue.mp4'), autre: legere('autre.mp4') },
	sons: Object.keys(DUREES).map((media) => ({ media, vitesse: 1, garder_hauteur: true, adresse: `${media}.wav`, niveaux: '' })),
	voix: [[1, 3]], a_preparer: 0, lecture_seule: false,
};
/** L'image du montage qui porte ce rang ; NaN pour un rang qui n'a rien à faire là. */
export const imageDuFilm = (rang: number): number => (rang >= 60 && rang < 120 ? rang - 60 : rang < 45 ? 60 + rang : rang >= 150 && rang < 210 ? rang - 45 : Number.NaN);
/**
 * Les relevés à juger, et les images qu'un long arrêt de la page a empêché de montrer. Un ordinateur très occupé fige la page un instant : le son
 * continue, et l'image a une image de temps pour se recaler. Seuls les relevés de ce rattrapage sont mis de côté.
 */
export function horsDesTrous<T extends { son: number }>(releves: T[]): { vus: T[]; sautees: number } {
	let [recale, sautees] = [-Infinity, 0];
	const vus = releves.filter(({ son }, n) => {
		const trou = n === 0 ? 0 : son - releves[n - 1]!.son;
		if (trou > 1 / 30) recale = son + 1 / 30;
		if (trou > 0.1) sautees += Math.ceil(trou * 30);
		return son >= recale;
	});
	return { vus, sautees };
}

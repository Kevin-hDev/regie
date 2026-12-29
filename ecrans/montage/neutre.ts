import type { Montage } from '../plateforme/contrat/Montage.ts';
import type { Plan } from '../plateforme/contrat/Plan.ts';

/** Un plan tel qu'il arrive, sans aucun réglage. */
export const PLAN_NEUTRE: Omit<Plan, 'id' | 'media' | 'duree_s'> = {
	debut_s: 0, vitesse: 1, garder_hauteur: true, mouvement: null, couleurs: { lumiere: 0, contraste: 0, saturation: 0 }, transition: null,
	cadrage: { mode: 'remplir', zoom: 1, rotation: 0, x: 0, y: 0, opacite: 1, miroir: false, coupe: { gauche: 0, haut: 0, droite: 0, bas: 0 } },
	volume: 0, fondu_debut_s: 0, fondu_fin_s: 0, muet: false, compte_comme_voix: true,
};

/** Un montage vide, comme le moteur le crée. */
export const MONTAGE_NEUTRE: Omit<Montage, 'video'> = {
	version: 2, revision: 1, format: { proportions: '9:16', images_par_s: 30, fond: 'noir' }, plans_muets: false, medias: [], plans: [], pistes: [], dessus: [],
	sous_titres: {
		style: { police: 'inter', gras: true, taille: 64, couleur: '#ffffff', contour: null, fond: { couleur: '#000000', opacite: 0.6 }, alignement: 'centre', largeur: 0.86 },
		hauteur: 0.18, mot_par_mot: false, medias: [],
	},
	modifie_le: '2026-03-04T10:20:00Z',
};

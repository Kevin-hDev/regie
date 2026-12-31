// Un montage qui se sert de tout ce que le peintre sait faire, sur les fichiers de `montageFichiers.ts`. Coupes à 1,5, 3 et 4,4 s ; 5,4 s en tout.
import type { Dessus } from '../../ecrans/plateforme/contrat/Dessus.ts';
import type { MontageVu } from '../../ecrans/plateforme/contrat/MontageVu.ts';
import type { StyleTexte } from '../../ecrans/plateforme/contrat/StyleTexte.ts';
import { MONTAGE_NEUTRE } from '../../ecrans/montage/neutre.ts';
import { FILM, plan } from './film.ts';

export const LETTRES: StyleTexte = { police: 'inter', gras: true, taille: 96, couleur: '#ffffff', contour: null, fond: null, alignement: 'centre', largeur: 0.86 };
export const pose = (id: string, debut_s: number, duree_s: number, contenu: Dessus['contenu'], suite: Partial<Dessus> = {}): Dessus => ({ id, debut_s, duree_s, x: 0, y: 0, rotation: 0, opacite: 1, arrivee: 'aucune', depart: 'aucune', contenu, ...suite });

const FICHIERS: Record<string, [fichier: string, genre: 'video' | 'image', duree_s: number, largeur: number, hauteur: number]> = {
	jardin: ['jardin.mp4', 'video', 21, 360, 640], longue: ['longue.mp4', 'video', 8, 360, 640], autre: ['autre.mp4', 'video', 3, 360, 640],
	recolte: ['recolte.png', 'image', 0, 640, 800], photo: ['photo.png', 'image', 0, 400, 400],
};
const mots = (phrase: string, de: number, pas: number) => phrase.split(' ').map((texte, rang) => ({ texte, debut_s: de + rang * pas, fin_s: de + (rang + 1) * pas }));

export const RICHE: MontageVu = {
	...FILM, sons: [], voix: [],
	montage: {
		...MONTAGE_NEUTRE, video: 'tomates',
		medias: Object.entries(FICHIERS).map(([id, [, genre, duree_s, largeur, hauteur]]) => ({ id, nom: id, origine: { type: 'bibliotheque' }, genre, mesures: { duree_s, largeur, hauteur, images_par_s: 30, codec_video: null, codec_son: null } })),
		plans: [
			plan('semis', 'jardin', 1, 1.5, { mouvement: { de: 1, a: 1.3 }, couleurs: { lumiere: 0.1, contraste: 0.2, saturation: -0.4 }, transition: { sorte: 'volet', duree_s: 0.6 } }),
			plan('arrosage', 'autre', 0.5, 1.5, { vitesse: 0.5, transition: { sorte: 'cercle', duree_s: 0.5 } }),
			// Va jusqu'au bout de son fichier.
			plan('taille', 'longue', 5.2, 1.4, { vitesse: 2, transition: { sorte: 'flou', duree_s: 0.6 } }),
			plan('recolte', 'recolte', 0, 1),
		],
		dessus: [
			pose('titre', 0, 2, { sorte: 'texte', texte: 'Récolte du jardin', style: { ...LETTRES, contour: { couleur: '#000000', epaisseur: 0.12 } } }, { y: -0.3, arrivee: 'zoom', depart: 'glisser' }),
			pose('logo', 0.9, 2.7, { sorte: 'media', media: 'photo', depart_s: 0, largeur: 0.3 }, { x: 0.25, y: 0.1, rotation: 20, opacite: 0.7, arrivee: 'fondu', depart: 'fondu' }),
			pose('arrosoir', 1.9, 2, { sorte: 'media', media: 'longue', depart_s: 1, largeur: 0.4 }, { x: -0.25, y: 0.15, arrivee: 'glisser' }),
			pose('potager', 2.4, 2.9, { sorte: 'media', media: 'jardin', depart_s: 6, largeur: 0.35 }, { x: 0.2, y: -0.15, rotation: -8 }),
			pose('chinois', 3.4, 2, { sorte: 'texte', texte: '第二十五天，收成開始了。', style: { ...LETTRES, police: 'oswald', taille: 60, fond: { couleur: '#c2185b', opacite: 0.9 } } }, { y: 0.32 }),
		],
		sous_titres: {
			...MONTAGE_NEUTRE.sous_titres, mot_par_mot: true, medias: [
				{ media: 'autre', phrases: [{ id: 'p1', debut_s: 0.55, fin_s: 1.25, corrigee: false, mots: mots('On arrose doucement le matin', 0.55, 0.14) }] },
				{ media: 'longue', phrases: [{ id: 'p2', debut_s: 5.4, fin_s: 7.8, corrigee: false, mots: mots('Puis on taille les gourmands', 5.4, 0.45) }] },
			],
		},
	},
	medias: Object.fromEntries(Object.entries(FICHIERS).map(([id, [nom]]) => [id, { fichier: 'present', legere: nom, original: null, bande: null, panne: null }])),
};

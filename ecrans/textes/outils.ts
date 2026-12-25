// La boîte à outils.
import type { Allegement } from '../plateforme/contrat/Allegement.ts';
import type { Cadrage } from '../plateforme/contrat/Cadrage.ts';
import type { FormatFichier } from '../plateforme/contrat/FormatFichier.ts';
import type { Genre } from '../plateforme/contrat/Genre.ts';
import type { Outil } from '../plateforme/contrat/Outil.ts';
import { combien, fr } from './francais.ts';
import { duree, poids } from './temps.ts';

export const DEPOSE = 'Dépose des vidéos, des sons ou des images.';
export const ORIGINES = "Tes fichiers d'origine ne bougent pas.";
export const CHOISIR = 'Choisir des fichiers';
export const LISTE = 'Fichiers à transformer';
export const retirer = (nom: string): string => `Retirer de la liste : ${nom}`;
export const EXAMEN = 'Lecture du fichier…';
export const REESSAYER = 'Réessayer';
export const tropDeFichiers = (max: number): string => `La liste en garde ${max} au plus. Les autres n'ont pas été ajoutés.`;

const GENRES: Record<Genre, string> = { video: 'Vidéo', son: 'Son', image: 'Image', texte: 'Texte', autre: 'Fichier' };
export const resume = (genre: Genre, largeur: number | null, hauteur: number | null, secondes: number | null, octets: number): string =>
	fr([GENRES[genre], largeur !== null && hauteur !== null && `${largeur} × ${hauteur}`, secondes !== null && duree(secondes), poids(octets)].filter(Boolean).join(', '));

export const QUOI = "Ce qu'on en fait";
export const NOMS_OUTILS = { alleger: 'Alléger', convertir: 'Convertir', extraire: 'Extraire le son', volume: 'Régler le volume', vertical: 'Passer en vertical' } as const;
export type NomOutil = keyof typeof NOMS_OUTILS;

export const FORCE = 'Force';
export const FORCES = { leger: 'Légère', moyen: 'Moyenne', fort: 'Forte', taille: 'Une taille' } as const;
export const auPlus = (octets: number): string => fr(`${poids(octets)} au plus`);
export const DEJA_LEGER = 'déjà léger';
export const TAILLE = 'Taille en Mo';
export const auMoins = (mo: number, plusieurs: boolean): string => fr(`${plusieurs ? 'Par fichier, au' : 'Au'} moins ${mo.toLocaleString('fr-FR')} Mo.`);
export const tailleTropPetite = (mo: number): string => fr(`Trop petit : au moins ${mo.toLocaleString('fr-FR')} Mo.`);
export const TAILLE_ILLISIBLE = 'Écris un nombre, comme 12,5.';
export const TAILLE_TROP_GRANDE = 'Ce nombre est trop grand.';

export const FORMAT = 'Format';
export const nomFormat = (format: FormatFichier): string => `.${format}`;
export const VOLUME = 'Volume';
export const lufsEcrit = (lufs: number): string => `−${-lufs} LUFS`;
export const RESEAUX_LUFS = '−14 LUFS : le niveau des réseaux';

export const CADRAGE = 'Cadrage';
export const CADRAGES: Record<Cadrage['type'], string> = { bandes: 'Bandes noires', flou: 'Fond flou', recadrer: 'Recadrer' };
export const CADRE = 'Partie gardée';
export const CADRE_AIDE = 'Déplace le cadre à la souris ou avec les flèches.';
export const cadreOu = (x: number, y: number): string => fr(`à ${Math.round(x * 100)} % de la gauche, ${Math.round(y * 100)} % du haut`);
export const MEME_ENDROIT = 'Le même endroit pour tous les fichiers.';

export const fabriquer = (nombre: number): string => `Fabriquer ${combien(nombre, 'fichier', 'fichiers', 'un fichier')}`;
export const PAS_D_OUTIL = 'Ajoute une vidéo, un son ou une image que Régie peut lire.';
export const PAS_EXAMINES = 'Lecture des fichiers…';
export const surCombien = (partants: number, total: number, raison: string): string => fr(`${partants} ${partants > 1 ? 'fichiers' : 'fichier'} sur ${total} : ${raison}`);

export const RAISONS = {
	imagesSansSon: "les images n'ont pas de son.",
	diverses: 'les autres ne conviennent pas à cet outil.',
	sansSon: "certaines vidéos n'ont pas de son.",
	imagesPasAlleger: "les images ne s'allègent pas.",
	dejaLegers: 'les autres sont déjà légers.',
	videosSeules: 'seules les vidéos passent en vertical.',
	format: (format: FormatFichier): string => `certains ne se convertissent pas en .${format}.`,
	extraire: 'seules les vidéos avec du son donnent leur son.',
} as const;

export const FABRIQUES = 'Ce qui se fabrique';
export const RIEN_FABRIQUE = "Rien n'a encore été fabriqué depuis l'ouverture de Régie.";
export const ARRETE = 'Arrêté.';
export const RECOMMENCER = 'Recommencer';
export const SORTIES = 'Rangé dans Sorties.';
export const REPRENDRE = 'Reprendre dans la boîte à outils';
export const OUVRIR_BOITE = 'Ouvrir dans la boîte à outils';
export const termine = (apres: number, avant: number): string => fr(`Terminé, ${poids(apres)} au lieu de ${poids(avant)}`);

const FORCE_MOTS: Record<Exclude<Allegement['type'], 'taille'>, string> = { leger: 'léger', moyen: 'moyen', fort: 'fort' };
const VERTICAL_MOTS: Record<Cadrage['type'], string> = { bandes: 'avec des bandes noires', flou: 'avec un fond flou', recadrer: 'recadré' };
export function outilEnMots(outil: Outil): string {
	if (outil.type === 'alleger') return fr(outil.comment.type === 'taille' ? `Allégé à ${poids(outil.comment.octets)}` : `Allégement ${FORCE_MOTS[outil.comment.type]}`);
	if (outil.type === 'convertir') return `Converti en ${nomFormat(outil.vers)}`;
	if (outil.type === 'volume') return fr(`Volume à ${lufsEcrit(outil.lufs)}`);
	return `Passé en vertical, ${VERTICAL_MOTS[outil.cadrage.type]}`;
}

// La boîte à outils.
import { dit } from '../langue/dire.ts';
import type { Allegement } from '../plateforme/contrat/Allegement.ts';
import type { Cadrage } from '../plateforme/contrat/Cadrage.ts';
import type { FormatFichier } from '../plateforme/contrat/FormatFichier.ts';
import type { Genre } from '../plateforme/contrat/Genre.ts';
import type { Outil } from '../plateforme/contrat/Outil.ts';
import { fr } from './francais.ts';
import { duree, poids } from './temps.ts';

export const DEPOSE = dit('Dépose des vidéos, des sons ou des images.');
export const ORIGINES = dit("Tes fichiers d'origine ne bougent pas.");
export const CHOISIR = dit('Choisir des fichiers');
export const LISTE = dit('Fichiers à transformer');
export const retirer = (nom: string): string => dit`Retirer de la liste : ${nom}`;
export const EXAMEN = dit('Lecture du fichier…');
export const REESSAYER = dit('Réessayer');
export const tropDeFichiers = (max: number): string => dit`La liste en garde ${max} au plus. Les autres n'ont pas été ajoutés.`;

const GENRES: Record<Genre, string> = { video: dit('Vidéo'), son: dit('Son'), image: dit('Image'), texte: dit('Texte'), autre: dit('Fichier') };
export const resume = (genre: Genre, largeur: number | null, hauteur: number | null, secondes: number | null, octets: number): string =>
	fr([GENRES[genre], largeur !== null && hauteur !== null && `${largeur} × ${hauteur}`, secondes !== null && duree(secondes), poids(octets)].filter(Boolean).join(dit(', ')));

export const QUOI = dit("Ce qu'on en fait");
export const NOMS_OUTILS = { alleger: dit('Alléger'), convertir: dit('Convertir'), extraire: dit('Extraire le son'), volume: dit('Régler le volume'), vertical: dit('Passer en vertical') } as const;
export type NomOutil = keyof typeof NOMS_OUTILS;

export const FORCE = dit('Force');
export const FORCES = { leger: dit('Légère'), moyen: dit('Moyenne'), fort: dit('Forte'), taille: dit('Une taille') } as const;
export const auPlus = (octets: number): string => fr(dit`${poids(octets)} au plus`);
export const DEJA_LEGER = dit('déjà léger');
export const TAILLE = dit('Taille en Mo');
export const auMoins = (mo: number, plusieurs: boolean): string => fr(plusieurs ? dit`Par fichier, au moins ${mo} Mo.` : dit`Au moins ${mo} Mo.`);
export const tailleTropPetite = (mo: number): string => fr(dit`Trop petit : au moins ${mo} Mo.`);
export const TAILLE_ILLISIBLE = dit('Écris un nombre, comme 12,5.');
export const TAILLE_TROP_GRANDE = dit('Ce nombre est trop grand.');

export const FORMAT = dit('Format');
export const nomFormat = (format: FormatFichier): string => `.${format}`;
export const VOLUME = dit('Volume');
export const lufsEcrit = (lufs: number): string => dit`−${-lufs} LUFS`;
export const RESEAUX_LUFS = dit('−14 LUFS : le niveau des réseaux');

export const CADRAGE = dit('Cadrage');
export const CADRAGES: Record<Cadrage['type'], string> = { bandes: dit('Bandes noires'), flou: dit('Fond flou'), recadrer: dit('Recadrer') };
export const CADRE = dit('Partie gardée');
export const CADRE_AIDE = dit('Déplace le cadre à la souris ou avec les flèches.');
export const cadreOu = (x: number, y: number): string => fr(dit`à ${Math.round(x * 100)} % de la gauche, ${Math.round(y * 100)} % du haut`);
export const MEME_ENDROIT = dit('Le même endroit pour tous les fichiers.');

export const fabriquer = (nombre: number): string => (nombre === 0 ? dit('Fabriquer un fichier') : dit`Fabriquer ${nombre} {0#fichier|fichiers}`);
export const PAS_D_OUTIL = dit('Ajoute une vidéo, un son ou une image que Régie peut lire.');
export const PAS_EXAMINES = dit('Lecture des fichiers…');
export const surCombien = (partants: number, total: number, raison: string): string => fr(dit`${partants} ${partants > 1 ? 'fichiers' : 'fichier'} sur ${total} : ${raison}`);

export const RAISONS = {
	imagesSansSon: dit("les images n'ont pas de son."),
	diverses: dit('les autres ne conviennent pas à cet outil.'),
	sansSon: dit("certaines vidéos n'ont pas de son."),
	imagesPasAlleger: dit("les images ne s'allègent pas."),
	dejaLegers: dit('les autres sont déjà légers.'),
	videosSeules: dit('seules les vidéos passent en vertical.'),
	format: (format: FormatFichier): string => dit`certains ne se convertissent pas en .${format}.`,
	extraire: dit('seules les vidéos avec du son donnent leur son.'),
} as const;

export const FABRIQUES = dit('Ce qui se fabrique');
export const RIEN_FABRIQUE = dit("Rien n'a encore été fabriqué depuis l'ouverture de Régie.");
export const ARRETE = dit('Arrêté.');
export const RECOMMENCER = dit('Recommencer');
export const SORTIES = dit('Rangé dans Sorties.');
export const REPRENDRE = dit('Reprendre dans la boîte à outils');
export const OUVRIR_BOITE = dit('Ouvrir dans la boîte à outils');
export const termine = (apres: number, avant: number): string => fr(dit`Terminé, ${poids(apres)} au lieu de ${poids(avant)}`);

const FORCE_MOTS: Record<Exclude<Allegement['type'], 'taille'>, string> = { leger: dit('léger'), moyen: dit('moyen'), fort: dit('fort') };
const VERTICAL_MOTS: Record<Cadrage['type'], string> = { bandes: dit('avec des bandes noires'), flou: dit('avec un fond flou'), recadrer: dit('recadré') };
export function outilEnMots(outil: Outil): string {
	if (outil.type === 'alleger') return fr(outil.comment.type === 'taille' ? dit`Allégé à ${poids(outil.comment.octets)}` : dit`Allégement ${FORCE_MOTS[outil.comment.type]}`);
	if (outil.type === 'convertir') return dit`Converti en ${nomFormat(outil.vers)}`;
	if (outil.type === 'volume') return fr(dit`Volume à ${lufsEcrit(outil.lufs)}`);
	return dit`Passé en vertical, ${VERTICAL_MOTS[outil.cadrage.type]}`;
}

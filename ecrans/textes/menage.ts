// Le ménage du disque.
import { dit } from '../langue/dire.ts';
import { OUBLIE_JOURS, OUBLIE_OCTETS_MIN } from '../plateforme/contrat/bornes.ts';
import { fr } from './francais.ts';
import { poids } from './temps.ts';

export const CHERCHER = dit('Chercher les fichiers en trop');
export const AVANT = dit('Régie compare tes fichiers entre eux. Elle ne jette rien sans toi.');
export const DOUBLONS = dit('Doublons');
export const AUCUN_DOUBLON = dit('Aucun doublon.');
export const identiques = (nombre: number, octets: number): string => fr(dit`${nombre} fichiers identiques, ${poids(octets)} chacun`);
export const gardeParVideo = (titre: string): string => fr(dit`Gardé : la vidéo « ${titre} » s'en sert`);
export const IL_EN_FAUT_UN = dit('Il en faut un.');
export const OUBLIES = dit('Gros fichiers oubliés');
export const OUBLIES_REGLE = fr(dit`Plus de ${poids(OUBLIE_OCTETS_MIN)}, dans aucune vidéo, pas modifiés depuis ${OUBLIE_JOURS} jours`);
export const AUCUN_OUBLIE = dit('Aucun gros fichier oublié.');
export const modifieLe = (quand: string): string => dit`modifié le ${quand}`;

export const RESTES = dit('Restes de Régie');
export const cacheGarde = (octets: number): string => fr(dit`Images et mesures gardées pour aller plus vite, ${poids(octets)}. Régie les refait au besoin.`);
export const copiesGardees = (octets: number): string => fr(dit`Copies des vidéos montées : ${poids(octets)}. Elles se refont quand tu ouvres le montage.`);
export const versionsGardees = (octets: number): string => fr(dit`Anciennes versions de tes textes et de tes couvertures, ${poids(octets)}.`);
export const RESTE_SERT = dit('Le reste sert en ce moment.');
export const VIDER = dit('Vider');
export const VIDER_CACHE = dit('Vider les images et les mesures');
export const VIDER_COPIES = dit('Vider les copies des vidéos montées');
export const VIDER_VERSIONS = dit('Vider les anciennes versions');
export const VIDER_SUR = dit('Vider : plus rien ne sera annulable');

const liste = (noms: string[]) => noms.map((nom) => dit`« ${nom} »`).join(dit(', '));
export const pasToutVu = (noms: string[]): string => fr(dit`Pas tout vu dans ${liste(noms)} : disque débranché, fichiers restés en ligne, dossier illisible ou trop de fichiers.`);
export const TRONQUE = dit('Il y en a trop pour tout montrer. Jette ceux-ci, puis relance la recherche.');

export const choisis = (nombre: number, octets: number): string => fr(dit`${nombre} {0#fichier|fichiers}, ${poids(octets)}`);
export const JETER = dit('Mettre à la corbeille');
export const PROJET = dit("Un projet de montage peut encore s'en servir : CapCut ne copie pas les fichiers, il retient leur place.");
export const partis = (nombre: number, octets: number): string => fr(dit`${nombre} {0#fichier|fichiers} dans la corbeille, ${poids(octets)}. Tu peux {0#l'y|les y} reprendre.`);
export const SELECTION = dit('Fichiers choisis');
export const caseDe = (nom: string, place: string): string => dit`${nom}, ${place}`;

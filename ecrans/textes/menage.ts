// Le ménage du disque.
import { OUBLIE_JOURS, OUBLIE_OCTETS_MIN } from '../plateforme/contrat/bornes.ts';
import { combien, fr } from './francais.ts';
import { poids } from './temps.ts';

export const CHERCHER = 'Chercher les fichiers en trop';
export const AVANT = 'Régie compare tes fichiers entre eux. Elle ne jette rien sans toi.';
export const DOUBLONS = 'Doublons';
export const AUCUN_DOUBLON = 'Aucun doublon.';
export const identiques = (nombre: number, octets: number): string => fr(`${nombre} fichiers identiques, ${poids(octets)} chacun`);
export const gardeParVideo = (titre: string): string => fr(`Gardé : la vidéo « ${titre} » s'en sert`);
export const IL_EN_FAUT_UN = 'Il en faut un.';
export const OUBLIES = 'Gros fichiers oubliés';
export const OUBLIES_REGLE = fr(`Plus de ${poids(OUBLIE_OCTETS_MIN)}, dans aucune vidéo, pas modifiés depuis ${OUBLIE_JOURS} jours`);
export const AUCUN_OUBLIE = 'Aucun gros fichier oublié.';
export const modifieLe = (quand: string): string => `modifié le ${quand}`;

export const RESTES = 'Restes de Régie';
export const cacheGarde = (octets: number): string => fr(`Images et mesures gardées pour aller plus vite, ${poids(octets)}. Régie les refait au besoin.`);
export const versionsGardees = (octets: number): string => fr(`Anciennes versions de tes textes et de tes couvertures, ${poids(octets)}.`);
export const RESTE_SERT = 'Le reste sert en ce moment.';
export const VIDER = 'Vider';
export const VIDER_SUR = 'Vider : plus rien ne sera annulable';

const liste = (noms: string[]) => noms.map((nom) => `« ${nom} »`).join(', ');
export const pasToutVu = (noms: string[]): string => fr(`Pas tout vu : ${noms.length > 1 ? 'les disques' : 'le disque'} ${liste(noms)} ${noms.length > 1 ? 'sont débranchés ou illisibles' : 'est débranché ou illisible'} en partie.`);
export const TRONQUE = 'Il y en a trop pour tout montrer. Jette ceux-ci, puis relance la recherche.';

export const choisis = (nombre: number, octets: number): string => fr(`${combien(nombre, 'fichier')}, ${poids(octets)}`);
export const JETER = 'Mettre à la corbeille';
export const PROJET = "Un projet de montage peut encore s'en servir : CapCut ne copie pas les fichiers, il retient leur place.";
export const partis = (nombre: number, octets: number): string => fr(`${combien(nombre, 'fichier')} dans la corbeille, ${poids(octets)}. Tu peux ${nombre > 1 ? 'les y' : "l'y"} reprendre.`);
export const SELECTION = 'Fichiers choisis';
export const caseDe = (nom: string, place: string): string => `${nom}, ${place}`;

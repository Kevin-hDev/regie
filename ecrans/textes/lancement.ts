// Le premier lancement, l'examen d'un dossier et le dossier de Régie perdu.
import type { Decoupe } from '../plateforme/contrat/Decoupe.ts';
import type { Role } from '../plateforme/contrat/Role.ts';
import { combien } from './francais.ts';

export const PHRASE = "Régie suit tes vidéos, du tournage à la publication. Tout reste sur ton ordinateur.";
export const CHOISIR = 'Choisir mon dossier de vidéos';
export const EXEMPLE = 'Essayer avec un exemple';
export const DE_ZERO = 'Je pars de zéro';
export const DANS_L_EXEMPLE = "Tu es dans l'exemple. Ce que tu y changes disparaît quand tu le quittes.";
export const QUITTER_EXEMPLE = "Quitter l'exemple";
export const fichiersGardes = (lieu: string): string => `Les fichiers que tu avais ajoutés à l'exemple sont gardés dans ${lieu}`;
export const RETOUR = 'Retour';
export const CONTINUER = 'Continuer';
export const COMMENCER = 'Commencer';
export const AUTRE_DOSSIER = 'Choisir un autre dossier';

export const TROUVE = 'Voici ce que Régie a trouvé';
export const DECOUPE = 'Comment tes vidéos sont rangées';
export const DECOUPES: Record<Decoupe, string> = { dossier: 'Un dossier par vidéo', fichier: 'Un fichier par vidéo' };
export const ROLES: Record<Role, string> = { regarder: 'Vidéo à regarder', finale: 'Finale', couverture: 'Couverture', script: 'Script', legende: 'Légende' };
export const AUCUN_ROLE = 'Aucun fichier reconnu';
const trouvees = (nombre: number): string => combien(nombre, 'vidéo trouvée', 'vidéos trouvées', 'Aucune vidéo trouvée');
export const fichiersDe = (nombre: number): string => combien(nombre, 'fichier');
export const laisses = (nombre: number): string => `${combien(nombre, 'vidéo ou son laissé', 'vidéos ou sons laissés')} de côté avec cette façon de lire.`;
export const videosDe = (nombre: number): string => combien(nombre, 'vidéo');
export const aAjouter = (gardees: number, nombre: number): string => (gardees === nombre ? trouvees(nombre) : `${combien(gardees, 'vidéo à ajouter', 'vidéos à ajouter', 'Aucune vidéo choisie')} sur ${nombre}`);
export const TOUTES = 'Toutes les vidéos trouvées';
export const DECOCHER = 'Décoche les dossiers ou les vidéos que tu ne veux pas dans Régie. Tes fichiers ne bougent pas.';
export const dossierNomme = (nom: string): string => `Dossier ${nom}`;
export const montrerLaSuite = (nombre: number): string => `Montrer la suite (${nombre})`;
export const TRONQUE = 'Le dossier est très grand : Régie en montre seulement une partie.';
export const DOSSIER_VIDE = "Aucune vidéo dans ce dossier. Choisis le dossier qui contient tes vidéos, ou change la façon de lire ci-dessus.";
export const EXAMEN = 'Régie regarde ton dossier…';

export const ETAPES_TITRE = 'Choisis tes étapes';
export const ETAPES_AIDE = 'Tu pourras les renommer et les changer plus tard dans les réglages.';
export const EMPLACEMENT = 'Le dossier de Régie';
export const EMPLACEMENT_AIDE = "Régie y note tes étapes et tes retours, et y range ce que tu crées avec elle. Les vidéos que tu as déjà ne bougent pas. Dans un dossier déjà rempli, un projet par exemple, elle se fait son propre dossier « Régie ».";
export const EMPLACEMENT_NEUF = "Régie y crée « Mes vidéos », avec un dossier par vidéo, et « Bibliothèque », pour tes musiques, tes bruitages et tes images. Dans un dossier déjà rempli, un projet par exemple, elle se fait d'abord son propre dossier « Régie ».";
export const CHANGER_EMPLACEMENT = "Choisir un autre emplacement";
export const PREPARATION = 'Régie prépare ton dossier…';

export const PERDU = "Le dossier de Régie n'est plus à sa place";
export const PERDU_AIDE = "Le disque est peut-être débranché. Branche-le puis réessaie, ou montre à Régie où est passé ce dossier.";
export const DESIGNER = 'Le désigner';

export const AJOUT_RATE = "Ton dossier de vidéos n'a pas pu être ajouté";
export const PLUS_TARD = 'Plus tard';
export const videosAjoutees = (nombre: number): string => combien(nombre, 'vidéo ajoutée', 'vidéos ajoutées', 'Aucune nouvelle vidéo');

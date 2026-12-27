// Le premier lancement, l'examen d'un dossier et le dossier de Régie perdu.
import { dit } from '../langue/dire.ts';
import type { Decoupe } from '../plateforme/contrat/Decoupe.ts';
import type { Role } from '../plateforme/contrat/Role.ts';

export const PHRASE = dit("Régie suit tes vidéos, du tournage à la publication. Tout reste sur ton ordinateur.");
export const CHOISIR = dit('Choisir mon dossier de vidéos');
export const EXEMPLE = dit('Essayer avec un exemple');
export const DE_ZERO = dit('Je pars de zéro');
export const DANS_L_EXEMPLE = dit("Tu es dans l'exemple. Ce que tu y changes disparaît quand tu le quittes.");
export const QUITTER_EXEMPLE = dit("Quitter l'exemple");
export const fichiersGardes = (lieu: string): string => dit`Les fichiers que tu avais ajoutés à l'exemple sont gardés dans ${lieu}`;
export const RETOUR = dit('Retour');
export const CONTINUER = dit('Continuer');
export const COMMENCER = dit('Commencer');
export const AUTRE_DOSSIER = dit('Choisir un autre dossier');

export const TROUVE = dit('Voici ce que Régie a trouvé');
export const DECOUPE = dit('Comment tes vidéos sont rangées');
export const DECOUPES: Record<Decoupe, string> = { dossier: dit('Un dossier par vidéo'), fichier: dit('Un fichier par vidéo') };
export const ROLES: Record<Role, string> = { regarder: dit('Vidéo à regarder'), finale: dit('Finale'), couverture: dit('Couverture'), script: dit('Script'), legende: dit('Légende') };
export const AUCUN_ROLE = dit('Aucun fichier reconnu');
const trouvees = (nombre: number): string => (nombre === 0 ? dit('Aucune vidéo trouvée') : dit`${nombre} {0#vidéo trouvée|vidéos trouvées}`);
export const fichiersDe = (nombre: number): string => dit`${nombre} {0#fichier|fichiers}`;
export const laisses = (nombre: number): string => dit`${nombre} {0#vidéo ou son laissé|vidéos ou sons laissés} de côté avec cette façon de lire.`;
export const videosDe = (nombre: number): string => dit`${nombre} {0#vidéo|vidéos}`;
export const aAjouter = (gardees: number, nombre: number): string => (gardees === nombre ? trouvees(nombre) : gardees === 0 ? dit`Aucune vidéo choisie sur ${nombre}` : dit`${gardees} {0#vidéo à ajouter|vidéos à ajouter} sur ${nombre}`);
export const TOUTES = dit('Toutes les vidéos trouvées');
export const DECOCHER = dit('Décoche les dossiers ou les vidéos que tu ne veux pas dans Régie. Tes fichiers ne bougent pas.');
export const dossierNomme = (nom: string): string => dit`Dossier ${nom}`;
export const montrerLaSuite = (nombre: number): string => dit`Montrer la suite (${nombre})`;
export const TRONQUE = dit('Le dossier est très grand : Régie en montre seulement une partie.');
export const DOSSIER_VIDE = dit("Aucune vidéo dans ce dossier. Choisis le dossier qui contient tes vidéos, ou change la façon de lire ci-dessus.");
export const EXAMEN = dit('Régie regarde ton dossier…');

export const ETAPES_TITRE = dit('Choisis tes étapes');
export const ETAPES_AIDE = dit('Tu pourras les renommer et les changer plus tard dans les réglages.');
export const EMPLACEMENT = dit('Le dossier de Régie');
export const EMPLACEMENT_AIDE = dit("Régie y note tes étapes et tes retours, et y range ce que tu crées avec elle. Les vidéos que tu as déjà ne bougent pas. Dans un dossier déjà rempli, un projet par exemple, elle se fait son propre dossier « Régie ».");
export const EMPLACEMENT_NEUF = dit("Régie y crée « Mes vidéos », avec un dossier par vidéo, et « Bibliothèque », pour tes musiques, tes bruitages et tes images. Dans un dossier déjà rempli, un projet par exemple, elle se fait d'abord son propre dossier « Régie ».");
export const CHANGER_EMPLACEMENT = dit("Choisir un autre emplacement");
export const PREPARATION = dit('Régie prépare ton dossier…');

export const PERDU = dit("Le dossier de Régie n'est plus à sa place");
export const PERDU_AIDE = dit("Le disque est peut-être débranché. Branche-le puis réessaie, ou montre à Régie où est passé ce dossier.");
export const DESIGNER = dit('Le désigner');

export const AJOUT_RATE = dit("Ton dossier de vidéos n'a pas pu être ajouté");
export const PLUS_TARD = dit('Plus tard');
export const videosAjoutees = (nombre: number): string => (nombre === 0 ? dit('Aucune nouvelle vidéo') : dit`${nombre} {0#vidéo ajoutée|vidéos ajoutées}`);

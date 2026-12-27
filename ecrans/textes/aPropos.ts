// Le bas des réglages : le journal, ce qu'est Régie, ses licences et la nouvelle version.
import { dit } from '../langue/dire.ts';

export const JOURNAL = dit('Journal');
export const PHRASE_JOURNAL = dit("Régie note ce qu'elle fait et ce qui échoue. Le journal ne contient ni nom de fichier, ni dossier, ni texte à toi : tu peux l'envoyer à quelqu'un qui t'aide.");
export const MONTRER_JOURNAL = dit('Montrer le journal');
export const A_PROPOS = dit('À propos');
export const PHRASE = dit('Régie est gratuite, et son code est ouvert à tous sous licence MIT.');
export const version = (numero: string): string => dit`Version ${numero}`;
export const CHERCHER = dit('Chercher maintenant');
export const A_JOUR = dit('Régie est déjà à jour.');
export const INSTALLER = dit('Installer');
export const VOIR_CODE = dit('Voir le code');
export const LICENCES = dit('Licences des programmes');
export const LICENCES_ILLISIBLES = dit("Les licences n'ont pas pu être lues. Relance Régie ; si ça continue, réinstalle-la.");
export const PREVENIR = dit('Chercher les nouvelles versions');
export const NOTE_PREVENIR = dit("Une fois par heure au plus, Régie demande à GitHub le numéro de la dernière version. S'il a changé, un bouton apparaît au-dessus de Réglages, dans la barre de gauche. Comme tout site, GitHub voit ton adresse Internet ; rien sur toi ni sur tes vidéos ne part avec. Rien ne s'installe tout seul.");
export const sortie = (numero: string): string => dit`La version ${numero} est sortie.`;
export const VOIR_PAGE = dit('Voir la page');

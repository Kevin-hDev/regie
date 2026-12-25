// Le bas des réglages : le journal, ce qu'est Régie, ses licences et la nouvelle version.
export const JOURNAL = 'Journal';
export const PHRASE_JOURNAL = "Régie note ce qu'elle fait et ce qui échoue. Le journal ne contient ni nom de fichier, ni dossier, ni texte à toi : tu peux l'envoyer à quelqu'un qui t'aide.";
export const MONTRER_JOURNAL = 'Montrer le journal';
export const A_PROPOS = 'À propos';
export const PHRASE = 'Régie est gratuite, et son code est ouvert à tous sous licence MIT.';
export const version = (numero: string): string => `Version ${numero}`;
export const VOIR_CODE = 'Voir le code';
export const LICENCES = 'Licences des programmes';
export const LICENCES_ILLISIBLES = "Les licences n'ont pas pu être lues. Relance Régie ; si ça continue, réinstalle-la.";
export const PREVENIR = 'Prévenir quand une nouvelle version sort';
export const NOTE_PREVENIR = "Une fois par jour au plus, en s'ouvrant, Régie demande à GitHub le numéro de la dernière version. Comme tout site, GitHub voit ton adresse Internet ; rien sur toi ni sur tes vidéos ne part avec. Rien ne s'installe tout seul.";
export const sortie = (numero: string): string => `La version ${numero} est sortie.`;
export const VOIR_PAGE = 'Voir la page';
export const avisSortie = (numero: string): string => `La version ${numero} de Régie est sortie. Elle t'attend dans les Réglages, à « ${A_PROPOS} ».`;

// Ce que dit une zone qui attend des données.
export const LECTURE = 'Lecture en cours…';
export const LECTURE_LONGUE = 'La lecture prend plus de temps que prévu. Patiente, ou réessaie.';
export const PEUT_ETRE_ANCIEN = 'Les données tardent : ce que tu vois peut être ancien.';
export const depuisLaDerniereLecture = (message: string): string => `${message} Ce que tu vois date de la dernière lecture.`;
export const REESSAYER = 'Réessayer';
export const PANNE = 'Écran en panne';
export const ECRAN_EN_PANNE = "Cet écran n'a pas pu s'afficher. Tes vidéos ne sont pas touchées, et les autres écrans marchent. Réessaie, ou relance Régie si ça recommence.";

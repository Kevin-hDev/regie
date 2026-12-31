import type { EtatFichier } from '../../plateforme/contrat/EtatFichier.ts';
import type { MediaVu } from '../../plateforme/contrat/MediaVu.ts';

const PERDUS: EtatFichier[] = ['introuvable', 'source_absente', 'aucun'];
/** Son fichier a bougé, ou le disque où il est n'est pas branché. Pas encore vu, ou encore dans le nuage, il n'est pas perdu. */
export const introuvable = (vu: MediaVu | undefined): boolean => vu !== undefined && PERDUS.includes(vu.fichier);

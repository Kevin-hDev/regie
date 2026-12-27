// Le bouton de la nouvelle version, dans la barre de gauche. Son numéro seul se voit ; le reste se lit au survol.
import { dit } from '../langue/dire.ts';

export const installer = (numero: string): string => dit`Installer la version ${numero}. Régie se ferme, puis se rouvre toute seule.`;
export const recoit = (numero: string): string => dit`La version ${numero} arrive. Tu peux continuer : Régie se fermera à la fin, puis se rouvrira toute seule.`;
export const prete = (numero: string): string => dit`La version ${numero} est prête. Régie finit ses travaux en cours, se ferme, puis se rouvre toute seule.`;
export const voir = (numero: string): string => dit`Voir la page de la version ${numero}, pour la télécharger.`;

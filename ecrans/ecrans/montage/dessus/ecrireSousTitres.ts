// Demander au moteur d'écrire les sous-titres, et suivre ce travail.
import { useTravail } from '../../../donnees/useTravail.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';

export function useEcriture(video: Id) {
	const travail = useTravail('sous_titres', video);
	return { ...travail, ecrire: (garder_corrigees: boolean) => travail.lancer({ type: 'ecrire_sous_titres', video, garder_corrigees }) };
}

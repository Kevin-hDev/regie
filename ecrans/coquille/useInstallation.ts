// Installer la nouvelle version, depuis la barre de gauche ou les réglages.
import { useEffect } from 'react';
import { useAvis } from '../composants/Avis.tsx';
import { useTravail } from '../donnees/useTravail.ts';

/** Demandée d'ici : son échec se dit une fois, même quand la barre s'est refermée entre-temps. */
let demandee = false;

export function useInstallation() {
	const { etat, enRoute, erreur, lancer, arreter } = useTravail('mise_a_jour', null);
	const dire = useAvis();
	useEffect(() => {
		if (erreur === null || !demandee) return;
		demandee = false;
		dire(erreur, { erreur: true });
	}, [erreur, dire]);
	const installer = () => {
		demandee = true;
		lancer({ type: 'mettre_a_jour' });
	};
	return { etat, enRoute, installer, arreter };
}

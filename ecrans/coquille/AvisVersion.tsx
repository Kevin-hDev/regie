// Une version plus récente est sortie : Régie le dit une fois, et l'avis reste jusqu'à ce qu'on le ferme.
// La recherche part avant que la fenêtre écoute : l'avis suit donc ce que le moteur a lu, pas son annonce.
import { useEffect } from 'react';
import { useAvis } from '../composants/Avis.tsx';
import { lirePreference, noterPreference } from '../donnees/preferences.ts';
import { useLecture } from '../donnees/useLecture.ts';
import { avisSortie } from '../textes/aPropos.ts';

const DITE = 'version-dite';

export function AvisVersion() {
	const { donnees: vue } = useLecture({ type: 'version' });
	const dire = useAvis();
	const sortie = vue?.chercher ? vue.nouvelle : null;
	useEffect(() => {
		if (sortie === null || lirePreference(DITE) === sortie) return;
		noterPreference(DITE, sortie);
		dire(avisSortie(sortie), { reste: true });
	}, [sortie, dire]);
	return null;
}

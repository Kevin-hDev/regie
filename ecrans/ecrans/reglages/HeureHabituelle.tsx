// L'heure à laquelle les vidéos d'un compte sortent d'habitude : gardée sur 24 heures, écrite dans le format choisi.
import { useState } from 'react';
import { useAvis } from '../../composants/Avis.tsx';
import * as T from '../../textes/habitudes.ts';
import { HEURE_FAUSSE, ecrireHeure, lireHeure } from '../../textes/saisieDate.ts';
import { Saisie } from './Saisie.tsx';

export function HeureHabituelle({ heure, refus, quand }: { heure: string | null; refus: number; quand: (heure: string | null) => void }) {
	const dire = useAvis();
	/** Fait réécrire le champ quand ce qui est tapé ne change rien. */
	const [redit, setRedit] = useState(0);
	const noter = (ecrite: string) => {
		const lue = ecrite === '' ? null : lireHeure(ecrite);
		if (ecrite !== '' && lue === null) dire(HEURE_FAUSSE, { erreur: true });
		else if (lue !== heure) return quand(lue);
		setRedit((avant) => avant + 1);
	};
	return (
		<li>
			<p aria-hidden>{T.HEURE_HABITUELLE}</p>
			<Saisie nom={T.HEURE_HABITUELLE} valeur={heure === null ? '' : ecrireHeure(heure)} refus={refus + redit} videPermis quand={noter} />
		</li>
	);
}

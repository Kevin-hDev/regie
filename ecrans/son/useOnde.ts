import { useEffect, useState } from 'react';
import { decoder, lireMorceau, piquer } from './ondes.ts';

/** pics null et panne faux : le son se lit encore. */
export type EtatOnde = { pics: number[] | null; dureeS: number; panne: boolean };
const RIEN: EtatOnde = { pics: null, dureeS: 0, panne: false };
const GARDEES = 50;
const connues = new Map<string, EtatOnde>();

/** La forme d'onde d'un son. garder : c'est un morceau qu'on va aussi jouer, son contenu décodé est gardé. */
export function useOnde(adresse: string | null, garder = false): EtatOnde {
	const [lue, setLue] = useState<{ adresse: string; onde: EtatOnde } | null>(null);
	useEffect(() => {
		if (adresse === null || connues.has(adresse)) return;
		const arret = new AbortController();
		(garder ? lireMorceau(adresse) : decoder(adresse, arret.signal)).then((son) => {
			const onde = { pics: piquer(son), dureeS: son.duration, panne: false };
			connues.set(adresse, onde);
			if (connues.size > GARDEES) connues.delete(connues.keys().next().value!);
			if (!arret.signal.aborted) setLue({ adresse, onde });
		}).catch((cause: unknown) => {
			if (arret.signal.aborted) return;
			console.warn('Son illisible', cause);
			setLue({ adresse, onde: { ...RIEN, panne: true } });
		});
		return () => arret.abort();
	}, [adresse, garder]);
	if (adresse === null) return RIEN;
	return connues.get(adresse) ?? (lue?.adresse === adresse ? lue.onde : RIEN);
}

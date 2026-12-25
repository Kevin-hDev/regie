import { useEffect, useState, useSyncExternalStore } from 'react';
import { usePlateforme } from '../../../plateforme/contexte.tsx';
import type { TexteLu } from '../../../plateforme/contrat/TexteLu.ts';
import { creerEnregistreur, type Enregistreur } from './enregistreur.ts';
import { lireGarde, noterGarde } from './garde.ts';

/** Un seul enregistreur par texte, même quand on quitte l'écran et qu'on revient pendant qu'il écrit. */
const ouverts = new Map<string, Enregistreur>();

export function useEnregistreur(video: string, chemin: string, lu: TexteLu) {
	const plateforme = usePlateforme();
	const [enregistreur] = useState(() => {
		const cle = `${video}\0${chemin}`;
		for (const [autre, un] of ouverts) if (autre !== cle && un.inutile()) ouverts.delete(autre);
		const deja = ouverts.get(cle);
		if (deja !== undefined) return deja;
		const neuf = creerEnregistreur({
			ecrire: (contenu, empreinte) => plateforme.agir({ type: 'ecrire_texte', video, chemin, contenu, empreinte }),
			lu, garde: lireGarde(video, chemin), garder: (garde) => noterGarde(video, chemin, garde),
		});
		ouverts.set(cle, neuf);
		return neuf;
	});
	const etat = useSyncExternalStore(enregistreur.abonner, enregistreur.lire);
	useEffect(() => { enregistreur.relu(lu.contenu, lu.empreinte); }, [enregistreur, lu.contenu, lu.empreinte]);
	useEffect(() => {
		const partir = () => void enregistreur.vider();
		addEventListener('pagehide', partir);
		return () => { removeEventListener('pagehide', partir); partir(); };
	}, [enregistreur]);
	return { enregistreur, etat };
}

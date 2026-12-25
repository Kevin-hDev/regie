import { useEffect, useState, useSyncExternalStore } from 'react';
import { usePlateforme } from '../../../plateforme/contexte.tsx';
import type { TexteEcrit } from '../../../plateforme/contrat/TexteEcrit.ts';
import { creerEnregistreur, type Enregistreur } from './enregistreur.ts';
import { lireGarde, noterGarde } from './garde.ts';

/** Un seul enregistreur par texte, même quand on quitte l'écran et qu'on revient pendant qu'il écrit. */
const ouverts = new Map<string, { enregistreur: Enregistreur; /** Où il écrit. */ fichier: { chemin: string } }>();
const cleDe = (video: string, chemin: string) => `${video}\0${chemin}`;

/**
 * Le fichier `de` n'est plus là. « suit » : l'éditeur ouvert continue sur `vers`, avec ce qui n'est pas encore écrit.
 * L'empreinte part avec : un simple changement de nom s'enregistre, un autre texte montre les deux versions.
 * Si `vers` a déjà un texte en attente, l'un effacerait l'autre. « reste » : il y en a un ici aussi. « change » : rien à garder ici.
 */
export function emporter(video: string, de: string, vers: string): 'suit' | 'change' | 'reste' {
	const garde = lireGarde(video, de);
	if (lireGarde(video, vers) !== null) return garde === null ? 'change' : 'reste';
	if (garde !== null) { noterGarde(video, vers, garde); noterGarde(video, de, null); }
	const ouvert = ouverts.get(cleDe(video, de));
	if (ouvert === undefined) return 'change';
	ouverts.delete(cleDe(video, de));
	ouverts.set(cleDe(video, vers), ouvert);
	ouvert.fichier.chemin = vers;
	// Deux fois : une écriture partie vers l'ancien nom échoue d'abord.
	void ouvert.enregistreur.vider().then(ouvert.enregistreur.vider);
	return 'suit';
}

type Ecrire = (contenu: string, empreinte: string) => Promise<TexteEcrit>;
type Lu = { contenu: string; empreinte: string; /** Change à chaque relecture, même quand une annulation rend un texte déjà vu. */ revision?: number };

/** `ecrire` : pour un texte qui n'est pas un fichier ; `chemin` ne fait alors que le nommer. */
export function useEnregistreur(video: string, chemin: string, lu: Lu, ecrire?: Ecrire) {
	const plateforme = usePlateforme();
	const [enregistreur] = useState(() => {
		const cle = cleDe(video, chemin);
		for (const [autre, un] of ouverts) if (autre !== cle && un.enregistreur.inutile()) ouverts.delete(autre);
		const deja = ouverts.get(cle);
		if (deja !== undefined) return deja.enregistreur;
		const fichier = { chemin };
		const neuf = creerEnregistreur({
			ecrire: ecrire ?? ((contenu, empreinte) => plateforme.agir({ type: 'ecrire_texte', video, chemin: fichier.chemin, contenu, empreinte })),
			lu, garde: lireGarde(video, chemin), garder: (garde) => noterGarde(video, fichier.chemin, garde),
		});
		ouverts.set(cle, { enregistreur: neuf, fichier });
		return neuf;
	});
	const etat = useSyncExternalStore(enregistreur.abonner, enregistreur.lire);
	useEffect(() => { enregistreur.relu(lu.contenu, lu.empreinte); }, [enregistreur, lu.contenu, lu.empreinte, lu.revision]);
	useEffect(() => {
		const partir = () => void enregistreur.vider();
		addEventListener('pagehide', partir);
		return () => { removeEventListener('pagehide', partir); partir(); };
	}, [enregistreur]);
	return { enregistreur, etat };
}

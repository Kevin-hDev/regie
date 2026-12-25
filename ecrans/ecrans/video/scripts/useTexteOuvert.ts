// Le texte ouvert, suivi quand son fichier change de nom ou s'en va.
import { useEffect, useRef, useState } from 'react';
import { noterParametres } from '../../../coquille/route.ts';
import type { FichierVu } from '../../../plateforme/contrat/FichierVu.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import { emporter } from './useEnregistreur.ts';

/** `reconnu` s'ouvre d'office, sauf si l'adresse en demande un autre. */
export function useTexteOuvert(video: Id, textes: FichierVu[], reconnu: FichierVu | undefined, demande: string | null) {
	const [voulu, setVoulu] = useState(() => textes.find(({ chemin }) => chemin === demande)?.chemin ?? null);
	/** Change avec le texte choisi, pas avec le nom de son fichier : l'éditeur garde alors le clavier. */
	const [tour, setTour] = useState(0);
	const ouvrir = (chemin: string) => { setVoulu(chemin); setTour((avant) => avant + 1); noterParametres({ fichier: null }); };
	const chemin = voulu ?? reconnu?.chemin ?? null;
	const ouvert = textes.find((texte) => texte.chemin === chemin);
	const nom = ouvert?.nom ?? chemin?.split('/').at(-1) ?? '';
	// Une fois ouvert, un texte reste ouvert : un autre fichier qui arrive ne le remplace pas sous les doigts.
	if (voulu === null && reconnu !== undefined) setVoulu(reconnu.chemin);
	const vu = useRef(ouvert);
	useEffect(() => {
		if (ouvert !== undefined) { vu.current = ouvert; return; }
		const avant = vu.current;
		// Jamais vu dans la liste : on vient de le créer, elle n'est pas encore relue.
		if (avant === undefined || avant.chemin !== chemin) return;
		// Renommé, un fichier garde sa taille et sa date. Retiré du dossier, il laisse la place au texte reconnu.
		const suivant = textes.find(({ octets, modifie_le }) => octets === avant.octets && modifie_le === avant.modifie_le) ?? reconnu;
		if (suivant === undefined) return;
		const passage = emporter(video, avant.chemin, suivant.chemin);
		if (passage === 'suit') setVoulu(suivant.chemin);
		if (passage === 'change') ouvrir(suivant.chemin);
	});
	return { chemin, nom, tour, ouvrir };
}

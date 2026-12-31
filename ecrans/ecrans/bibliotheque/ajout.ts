// Copier des fichiers dans la bibliothèque dure plus que l'écran qui le demande : ce que la copie devient vit ici.
import { useQueryClient } from '@tanstack/react-query';
import { useCallback, useSyncExternalStore } from 'react';
import { useAvis } from '../../composants/Avis.tsx';
import { lireRoute, noterParametres } from '../../coquille/route.ts';
import { cleDe } from '../../donnees/cles.ts';
import { useAnnulation } from '../../donnees/useAnnulation.ts';
import { usePlateforme } from '../../plateforme/contexte.tsx';
import type { ElementVu } from '../../plateforme/contrat/ElementVu.ts';
import type { Rayon } from '../../plateforme/contrat/Rayon.ts';
import type { Refuse } from '../../plateforme/contrat/Refuse.ts';
import type { SonDesigne } from '../../plateforme/contrat/SonDesigne.ts';
import { enErreur } from '../../plateforme/plateforme.ts';
import { bilanAjout } from '../../textes/bibliotheque.ts';
import { SANS_FILTRE } from './filtres.ts';
import { CHEMINS } from './rayons.ts';

/** `copies` : un rayon par copie en route. `refuses` : à lire dans une fenêtre, quand il y en a plusieurs. */
type Ajouts = { copies: Rayon[]; refuses: Refuse[] };
let ajouts: Ajouts = { copies: [], refuses: [] };
const oreilles = new Set<() => void>();

function noter(suite: Partial<Ajouts>): void {
	ajouts = { ...ajouts, ...suite };
	oreilles.forEach((oreille) => oreille());
}

export const useAjouts = (): Ajouts => useSyncExternalStore((oreille) => { oreilles.add(oreille); return () => { oreilles.delete(oreille); }; }, () => ajouts);
export const oublierRefus = (): void => noter({ refuses: [] });

/** Le même geste pour le bouton, pour des fichiers déposés et pour un son pris dans un dossier. Rend l'élément à montrer, neuf ou déjà là. */
export function useAjouter(): (rayon: Rayon, quoi: string[] | SonDesigne) => Promise<string | undefined> {
	const client = useQueryClient();
	const plateforme = usePlateforme();
	const { annuler } = useAnnulation();
	const dire = useAvis();
	return useCallback(async (rayon, quoi) => {
		const lieux = Array.isArray(quoi) ? quoi : null;
		if (lieux?.length === 0) return;
		noter({ copies: [...ajouts.copies, rayon] });
		try {
			const { action, ajoutes, deja_la, refuses } = await plateforme.agir(lieux === null
				? { type: 'prendre_sons', rayon, sons: [{ source: (quoi as SonDesigne).source, chemin: (quoi as SonDesigne).chemin }] }
				: { type: 'ajouter_elements', rayon, lieux });
			const cle = cleDe({ type: 'bibliotheque' });
			// Choisi avant d'être dans la liste, il laisserait paraître la fiche d'un autre.
			await client.invalidateQueries({ queryKey: cle });
			const aMontrer = ajoutes[0] ?? deja_la[0];
			const ou = client.getQueryData<ElementVu[]>(cle)?.find(({ id }) => id === aMontrer)?.rayon;
			// Pris dans « Dans tes dossiers », la recherche reste : on en prend souvent plusieurs.
			if (lieux !== null && ou === rayon && lireRoute(location.hash).chemin === CHEMINS[rayon]) noterParametres({ ...SANS_FILTRE, element: aMontrer });
			if (refuses.length > 1) noter({ refuses: [...ajouts.refuses, ...refuses] });
			const texte = bilanAjout(rayon, { ajoutes: ajoutes.length, dejaLa: deja_la.length, refuses, ailleurs: ajoutes.length === 0 && ou !== rayon ? ou : undefined });
			if (texte !== '') dire(texte, { annuler: action === null ? undefined : () => annuler(action), erreur: refuses.length > 0 && ajoutes.length === 0, reste: refuses.length > 0 });
			return aMontrer;
		} catch (cause) {
			dire(enErreur(cause).message, { erreur: true });
		} finally {
			noter({ copies: ajouts.copies.toSpliced(ajouts.copies.indexOf(rayon), 1) });
		}
	}, [client, plateforme, annuler, dire]);
}

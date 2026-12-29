// Les polices d'un texte : les livrées, puis celles que l'utilisateur a ajoutées, qu'il ajoute et retire d'ici.
import { useCallback, useEffect, useMemo } from 'react';
import { useAvis } from '../../composants/Avis.tsx';
import { useAction } from '../../donnees/useAction.ts';
import { useAnnulation } from '../../donnees/useAnnulation.ts';
import { useLecture } from '../../donnees/useLecture.ts';
import { oublierPolices } from '../../montage/chargerPolices.ts';
import { POLICES } from '../../montage/polices.ts';
import { usePlateforme } from '../../plateforme/contexte.tsx';
import type { PoliceVue } from '../../plateforme/contrat/PoliceVue.ts';
import type { Id } from '../../plateforme/contrat/Id.ts';
import { enErreur, type Plateforme } from '../../plateforme/plateforme.ts';
import { AJOUTEE, RETIREE } from '../../textes/polices.ts';
import { POLICES_MAX } from '../../plateforme/contrat/bornes.ts';

/** `adresse` : celle d'une police de l'utilisateur, à donner à qui la charge. Les livrées n'en ont pas. */
export type Police = { cle: Id; nom: string; adresse?: string };

const adresses = (lues: PoliceVue[], plateforme: Plateforme): Record<Id, string> => Object.fromEntries(lues.map(({ cle, adresse }) => [cle, plateforme.media(adresse)]));

/** Pour le lecteur : les adresses de celles de l'utilisateur, par clé, le même objet tant qu'elles ne changent pas. */
export function useAdressesPolices(): Record<Id, string> {
	const plateforme = usePlateforme();
	const { donnees } = useLecture({ type: 'lire_polices' });
	const lues = useMemo(() => adresses(donnees ?? [], plateforme), [donnees, plateforme]);
	// Avant les effets de qui redessine, qui viennent après ce crochet.
	useEffect(() => { if (donnees !== undefined) oublierPolices(lues); }, [donnees, lues]);
	return lues;
}

/** Les mêmes, hors d'un écran : l'export les lit au moment de partir. */
export const lireAdressesPolices = async (plateforme: Plateforme) => adresses(await plateforme.agir({ type: 'lire_polices' }), plateforme);

export function usePolices() {
	const plateforme = usePlateforme();
	const dire = useAvis();
	const { agir, enCours } = useAction();
	const { direAvecAnnuler } = useAnnulation();
	const lus = useLecture({ type: 'lire_polices' });
	const ajoutees = lus.donnees;
	const polices = useMemo<Police[]>(() => [...POLICES, ...(ajoutees ?? []).map(({ cle, nom, adresse }) => ({ cle, nom, adresse: plateforme.media(adresse) }))], [ajoutees, plateforme]);
	const relire = lus.reessayer;
	const rater = useCallback((cause: unknown) => dire(enErreur(cause).message, { erreur: true }), [dire]);
	/** Ouvre le choix de fichiers ; la première police ajoutée, ou `null` si rien n'est entré. */
	const ajouter = async (): Promise<Id | null> => {
		let premiere: Id | null = null;
		try {
			// Le moteur en borne le nombre ; ici, un choix démesuré ne part pas en entier.
			for (const lieu of (await plateforme.choisirFichiers('autre')).slice(0, POLICES_MAX)) {
				const { cle } = await agir({ type: 'ajouter_police', lieu });
				premiere ??= cle;
			}
			if (premiere !== null) dire(AJOUTEE);
		} catch (cause) {
			rater(cause);
		}
		relire();
		return premiere;
	};
	const retirer = (cle: Id): void => {
		agir({ type: 'retirer_police', cle }).then((fait) => { direAvecAnnuler(RETIREE, fait); relire(); }, rater);
	};
	return { polices, ajoutees: polices.slice(POLICES.length), etat: lus.etat, reessayer: relire, ajouter, retirer, enCours };
}

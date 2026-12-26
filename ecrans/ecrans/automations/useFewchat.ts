// La lecture de Fewchat par Régie : elle se refait seule à l'ouverture de la page quand la dernière date.
import { useCallback, useEffect, useRef, useState } from 'react';
import { tourne } from '../../donnees/relecture.ts';
import { useAction } from '../../donnees/useAction.ts';
import { useLecture } from '../../donnees/useLecture.ts';
import type { FewchatVu } from '../../plateforme/contrat/FewchatVu.ts';
import type { Erreur } from '../../plateforme/contrat/Erreur.ts';
import { enErreur } from '../../plateforme/plateforme.ts';

/** Fewchat interroge Instagram à chaque page qu'on lui demande, sur le même quota que ses envois. */
const ANCIENNE_MS = 86_400_000;

export function useFewchat(vu: FewchatVu | undefined) {
	const { agir, enCours } = useAction();
	const [refus, setRefus] = useState<Erreur | null>(null);
	const travaux = useLecture({ type: 'travaux' }).donnees;
	const enRoute = enCours || travaux?.some((un) => un.genre === 'automations' && tourne(un)) === true;
	const relire = useCallback(() => {
		setRefus(null);
		agir({ type: 'lire_fewchat' }).catch((cause: unknown) => {
			const erreur = enErreur(cause);
			if (erreur.code !== 'arrete') setRefus(erreur);
		});
	}, [agir]);
	// Lu depuis, par une nouvelle connexion par exemple : l'ancien refus ne vaut plus.
	useEffect(() => setRefus(null), [vu?.lu_le]);
	// Une fois par visite : en panne, elle ne se relance pas toute seule.
	const demandee = useRef(false);
	const aRelire = travaux !== undefined && !enRoute && vu !== undefined && vu.adresse !== null && (vu.lu_le === null || Date.now() - Date.parse(vu.lu_le) > ANCIENNE_MS);
	useEffect(() => {
		if (!aRelire || demandee.current) return;
		demandee.current = true;
		relire();
	}, [aRelire, relire]);
	return { enRoute, refus: vu?.adresse === null ? null : refus, relire };
}
export type LectureFewchat = ReturnType<typeof useFewchat>;

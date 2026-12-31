// Ce que le choix de police liste : les siennes en tête, puis les livrées par famille, chaque nom écrit dans sa police.
import { useEffect, useRef } from 'react';
import type { Entree, Section } from '../../../composants/Menu.tsx';
import { chargerPolice } from '../../../montage/chargerPolices.ts';
import { POLICES } from '../../../montage/polices.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import { contient, fr } from '../../../textes/francais.ts';
import * as T from '../../../textes/polices.ts';
import type { Police } from '../usePolices.ts';

/** Sa police ne se charge qu'à l'approche de la ligne : en ouvrant, on n'en lit pas soixante. */
function NomPolice({ cle, nom, adresse }: Police) {
	const ligne = useRef<HTMLSpanElement>(null);
	useEffect(() => {
		const guette = new IntersectionObserver(([vue]) => { if (vue.isIntersecting) void chargerPolice(cle, adresse); });
		guette.observe(ligne.current!);
		return () => guette.disconnect();
	}, [cle, adresse]);
	return <span ref={ligne} className="dessin-police" style={{ fontFamily: `"${cle}", var(--police)` }}>{nom}</span>;
}

type Choix = { ajoutees: Police[]; choisie: Id | undefined; recherche: string; gestes: Entree[]; quand: (cle: Id) => void };

export function sectionsPolices({ ajoutees, choisie, recherche, gestes, quand }: Choix): Section[] {
	const ligne = (police: Police): Entree => ({ cle: `police-${police.cle}`, texte: police.nom, dessin: <NomPolice {...police} />, coche: police.cle === choisie, faire: () => quand(police.cle) });
	const trouvees = (polices: Police[], famille: string) => polices.filter(({ nom }) => contient(`${nom} ${fr(famille)}`, recherche)).map(ligne);
	const familles = Object.entries(T.FAMILLES).map(([famille, titre]) => ({ titre, unSeul: true, entrees: trouvees(POLICES.filter((une) => une.famille === famille), titre) }));
	// Pendant une recherche, la première flèche va droit à ce qu'on a trouvé.
	const tiennes = [...trouvees(ajoutees, T.LES_TIENNES), ...(recherche === '' ? gestes : [])];
	return [{ titre: T.LES_TIENNES, unSeul: true, entrees: tiennes }, ...familles].filter(({ entrees }) => entrees.length > 0);
}

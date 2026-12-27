import { ArrowUpDown, ListFilter } from 'lucide-react';
import { Menu, type Section } from '../../composants/Menu.tsx';
import { noterParametres } from '../../coquille/route.ts';
import { deuxPoints } from '../../langue/ponctuation.ts';
import type { ElementVu } from '../../plateforme/contrat/ElementVu.ts';
import type { Rayon } from '../../plateforme/contrat/Rayon.ts';
import { A_REGLER, A_RENOUVELER, FILTRE_ETIQUETTES, TRIER_PAR, TRIS } from '../../textes/bibliotheque.ts';
import { FILTRES, RETIRER_FILTRES, filtresEnPlace } from '../../textes/videos.ts';
import { aRenouveler, etiquettesDe, nombreDeFiltres, parametreEtiquettes, SANS_FILTRE, type Filtres, type Tri } from './filtres.ts';

export function MenuFiltres({ filtres, elements, rayon }: { filtres: Filtres; elements: ElementVu[]; rayon: Rayon }) {
	const nombre = nombreDeFiltres(filtres);
	const cocher = (cle: 'regler' | 'renouveler', texte: string, coche: boolean) => ({ cle, texte, coche, faire: () => noterParametres({ [cle]: coche ? null : 'oui' }) });
	const etiquette = (nom: string) => {
		const coche = filtres.etiquettes.includes(nom);
		return { cle: nom, texte: nom, coche, faire: () => noterParametres({ etiquettes: parametreEtiquettes(coche ? filtres.etiquettes.filter((autre) => autre !== nom) : [...filtres.etiquettes, nom]) }) };
	};
	const etiquettes = etiquettesDe(elements, rayon, filtres.etiquettes);
	const renouvelables = filtres.aRenouveler || elements.some((element) => element.rayon === rayon && aRenouveler(element));
	const sections: Section[] = [
		{ entrees: [cocher('regler', A_REGLER, filtres.aRegler), ...(renouvelables ? [cocher('renouveler', A_RENOUVELER, filtres.aRenouveler)] : [])] },
		...(etiquettes.length > 0 ? [{ titre: FILTRE_ETIQUETTES, entrees: etiquettes.map(etiquette) }] : []),
		...(nombre > 0 ? [{ entrees: [{ cle: 'effacer', texte: RETIRER_FILTRES, faire: () => noterParametres(SANS_FILTRE) }] }] : []),
	];
	return <Menu nom={nombre === 0 ? FILTRES : filtresEnPlace(nombre)} icone={ListFilter} actif={nombre > 0} sections={sections} />;
}

export function MenuTri({ tri, rayon }: { tri: Tri; rayon: Rayon }) {
	// Une image n'a pas de durée.
	const cles = (Object.keys(TRIS) as Tri[]).filter((cle) => rayon !== 'image' || cle !== 'duree');
	return <Menu nom={deuxPoints(TRIER_PAR, TRIS[tri].toLowerCase())} icone={ArrowUpDown} sections={[{ titre: TRIER_PAR, unSeul: true, entrees: cles.map((cle) => ({ cle, texte: TRIS[cle], coche: tri === cle, faire: () => noterParametres({ tri: cle === 'titre' ? null : cle }) })) }]} />;
}

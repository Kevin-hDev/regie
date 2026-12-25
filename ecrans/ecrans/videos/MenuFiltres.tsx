import { ArrowUpDown, ListFilter } from 'lucide-react';
import { Menu, type Section } from '../../composants/Menu.tsx';
import { noterParametres } from '../../coquille/route.ts';
import type { ListeEtapes } from '../../plateforme/contrat/ListeEtapes.ts';
import type { SourceVue } from '../../plateforme/contrat/SourceVue.ts';
import { ETAPES_FIXES, FILTRES, FILTRE_DOSSIER, FILTRE_ETAPE, FILTRE_MANQUE, MANQUES, RETIRER_FILTRES, RETOURS_OUVERTS, TOUS_LES_DOSSIERS, TRIER_PAR, TRIS, filtresEnPlace } from '../../textes/videos.ts';
import { nombreDeFiltres, trisDe, type Filtres, type Tri, type Vue } from './filtres.ts';

export const effacerFiltres = () => noterParametres({ etape: null, manque: null, retours: null, dossier: null, q: null });

function basculer(parametre: string, choisies: string[], valeur: string) {
	const suivantes = choisies.includes(valeur) ? choisies.filter((autre) => autre !== valeur) : [...choisies, valeur];
	noterParametres({ [parametre]: suivantes.join(',') });
}

export function MenuFiltres({ vue, filtres, listes, sources }: { vue: Vue; filtres: Filtres; listes: ListeEtapes[]; sources: SourceVue[] }) {
	const nombre = nombreDeFiltres(filtres);
	const etape = (cle: string, texte: string) => ({ cle, texte, coche: filtres.etapes.includes(cle), faire: () => basculer('etape', filtres.etapes, cle) });
	const dossier = (id: string | null, texte: string) => ({ cle: id ?? 'tous', texte, coche: filtres.dossier === id, faire: () => noterParametres({ dossier: id }) });
	const sections: Section[] = [
		...(vue === 'finir' || vue === 'toutes' ? listes.map((liste) => ({ titre: listes.length > 1 ? `${FILTRE_ETAPE} : ${liste.nom}` : FILTRE_ETAPE, entrees: liste.etapes.map(({ id, nom }) => etape(`${liste.id}:${id}`, nom)) })) : []),
		...(vue === 'toutes' ? [{ entrees: (['a_trier', 'publiee', 'abandonnee'] as const).map((type) => etape(type, ETAPES_FIXES[type])) }] : []),
		...(vue === 'finir' || vue === 'toutes' ? [{ titre: FILTRE_MANQUE, entrees: (['video', 'script', 'couverture', 'legende', 'controle'] as const).map((quoi) => ({ cle: quoi, texte: MANQUES[quoi], coche: filtres.manque.includes(quoi), faire: () => basculer('manque', filtres.manque, quoi) })) }] : []),
		{ entrees: [{ cle: 'retours', texte: RETOURS_OUVERTS, coche: filtres.retours, faire: () => noterParametres({ retours: filtres.retours ? null : 'oui' }) }] },
		...(sources.length > 1 ? [{ titre: FILTRE_DOSSIER, unSeul: true, entrees: [dossier(null, TOUS_LES_DOSSIERS), ...sources.map(({ id, nom }) => dossier(id, nom))] }] : []),
		...(nombre === 0 ? [] : [{ entrees: [{ cle: 'effacer', texte: RETIRER_FILTRES, faire: effacerFiltres }] }]),
	];
	return <Menu nom={nombre === 0 ? FILTRES : filtresEnPlace(nombre)} icone={ListFilter} actif={nombre > 0} sections={sections} />;
}

export function MenuTri({ vue, tri }: { vue: Vue; tri: Tri }) {
	const entrees = trisDe(vue).map((cle, rang) => ({ cle, texte: TRIS[cle], coche: tri === cle, faire: () => noterParametres({ tri: rang === 0 ? null : cle }) }));
	return <Menu nom={`${TRIER_PAR} : ${TRIS[tri].toLowerCase()}`} icone={ArrowUpDown} sections={[{ titre: TRIER_PAR, unSeul: true, entrees }]} />;
}

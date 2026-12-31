import { ArrowUpDown, ListFilter } from 'lucide-react';
import { Menu, type Section } from '../../composants/Menu.tsx';
import { noterParametres } from '../../coquille/route.ts';
import { deuxPoints } from '../../langue/ponctuation.ts';
import type { ListeEtapes } from '../../plateforme/contrat/ListeEtapes.ts';
import type { SourceVue } from '../../plateforme/contrat/SourceVue.ts';
import type { VideoVue } from '../../plateforme/contrat/VideoVue.ts';
import { ETAPES_FIXES, FILTRES, FILTRE_DOSSIER, FILTRE_ETAPE, FILTRE_MANQUE, MANQUES, RETIRER_FILTRES, RETOURS_OUVERTS, TOUS_LES_SOUS_DOSSIERS, TRIER_PAR, TRIS, avecNombre, filtresEnPlace } from '../../textes/videos.ts';
import { cheminDe, parents, sousDossiers } from './dossiers.ts';
import { nombreDeFiltres, trisDe, type Filtres, type Tri, type Vue } from './filtres.ts';

export const effacerFiltres = () => noterParametres({ etape: null, manque: null, retours: null, dossier: null, q: null });

function basculer(parametre: string, choisies: string[], valeur: string) {
	const suivantes = choisies.includes(valeur) ? choisies.filter((autre) => autre !== valeur) : [...choisies, valeur];
	noterParametres({ [parametre]: suivantes.join(',') });
}

/** Où l'on est, au-dessus, puis dedans. `videos` : celles de la vue, avant ce filtre. Vide quand tout est au même endroit, et avec plusieurs dossiers : lequel regarder se choisit dans le menu de gauche. */
export function sectionsDossiers(videos: VideoVue[], sources: SourceVue[], ici: string | null): Section[] {
	const dossiers = sources.filter(({ usage }) => usage === 'videos');
	const seule = dossiers.length === 1 ? dossiers[0].id : null;
	const entree = (lieu: string | null, texte: string) => ({ cle: lieu ?? 'tous', texte, coche: ici === lieu, faire: () => noterParametres({ dossier: lieu }) });
	const nommer = (lieu: string) => cheminDe(lieu) || (sources.find(({ id }) => id === lieu)?.nom ?? lieu);
	const audessus = ici === null ? [] : [...parents(videos, ici).filter((lieu) => lieu !== seule), ici];
	const depart = ici ?? seule;
	const dedans = depart === null ? [] : sousDossiers(videos, depart);
	if (ici === null && dedans.length === 0) return [];
	return [
		{ titre: FILTRE_DOSSIER, unSeul: true, entrees: [entree(null, TOUS_LES_SOUS_DOSSIERS), ...audessus.map((lieu) => entree(lieu, nommer(lieu)))] },
		{ unSeul: true, entrees: dedans.map(({ lieu, nombre }) => entree(lieu, avecNombre(ici === null || ici === lieu ? nommer(lieu) : lieu.slice(ici.length + 1), nombre))) },
	].filter(({ entrees }) => entrees.length > 0);
}

export function MenuFiltres({ vue, filtres, listes, dossiers }: { vue: Vue; filtres: Filtres; listes: ListeEtapes[]; dossiers: Section[] }) {
	const nombre = nombreDeFiltres(filtres);
	const etape = (cle: string, texte: string) => ({ cle, texte, coche: filtres.etapes.includes(cle), faire: () => basculer('etape', filtres.etapes, cle) });
	const sections: Section[] = [
		...(vue === 'finir' || vue === 'toutes' ? listes.map((liste) => ({ titre: listes.length > 1 ? deuxPoints(FILTRE_ETAPE, liste.nom) : FILTRE_ETAPE, entrees: (vue === 'finir' ? liste.etapes.slice(0, -1) : liste.etapes).map(({ id, nom }) => etape(`${liste.id}:${id}`, nom)) })) : []),
		...(vue === 'toutes' ? [{ entrees: (['a_trier', 'publiee', 'abandonnee'] as const).map((type) => etape(type, ETAPES_FIXES[type])) }] : []),
		...(vue === 'finir' || vue === 'toutes' ? [{ titre: FILTRE_MANQUE, entrees: (['video', 'script', 'couverture', 'legende', 'controle'] as const).map((quoi) => ({ cle: quoi, texte: MANQUES[quoi], coche: filtres.manque.includes(quoi), faire: () => basculer('manque', filtres.manque, quoi) })) }] : []),
		{ entrees: [{ cle: 'retours', texte: RETOURS_OUVERTS, coche: filtres.retours, faire: () => noterParametres({ retours: filtres.retours ? null : 'oui' }) }] },
		...dossiers,
		...(nombre === 0 ? [] : [{ entrees: [{ cle: 'effacer', texte: RETIRER_FILTRES, faire: effacerFiltres }] }]),
	];
	return <Menu nom={nombre === 0 ? FILTRES : filtresEnPlace(nombre)} icone={ListFilter} actif={nombre > 0} sections={sections} />;
}

export function MenuTri({ vue, tri }: { vue: Vue; tri: Tri }) {
	const entrees = trisDe(vue).map((cle, rang) => ({ cle, texte: TRIS[cle], coche: tri === cle, faire: () => noterParametres({ tri: rang === 0 ? null : cle }) }));
	return <Menu nom={deuxPoints(TRIER_PAR, TRIS[tri].toLowerCase())} icone={ArrowUpDown} sections={[{ titre: TRIER_PAR, unSeul: true, entrees }]} />;
}

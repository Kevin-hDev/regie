// Les sons rangés dans les dossiers reliés et pas encore dans la bibliothèque, lus page par page.
import { keepPreviousData, useInfiniteQuery } from '@tanstack/react-query';
import { useRef, useState } from 'react';
import { RECHERCHE_CARACTERES } from '../../plateforme/contrat/bornes.ts';
import type { Rayon } from '../../plateforme/contrat/Rayon.ts';
import type { SonTrouve } from '../../plateforme/contrat/SonTrouve.ts';
import type { SonsTrouves } from '../../plateforme/contrat/SonsTrouves.ts';
import { usePlateforme } from '../../plateforme/contexte.tsx';
import type { ErreurRegie } from '../../plateforme/plateforme.ts';

/** Une page redemandée au plus autant de fois : au-delà, le bouton revient. */
const SUITE_ESSAIS = 5;

export const cleSon = ({ source, chemin }: SonTrouve): string => `${source}/${chemin}`;

/** rayon null : tous. La clé commence par « bibliotheque » : ce qui fait relire la liste fait relire celle-ci. */
export function useSonsTrouves(rayon: Rayon | null, mots: string, actif = true) {
	const plateforme = usePlateforme();
	const recherche = mots.slice(0, RECHERCHE_CARACTERES);
	const { data, error, hasNextPage, fetchNextPage, refetch } = useInfiniteQuery<SonsTrouves, ErreurRegie, SonsTrouves[], unknown[], number>({
		queryKey: ['bibliotheque', 'sons_trouves', rayon, recherche],
		queryFn: ({ pageParam }) => plateforme.agir({ type: 'sons_trouves', rayon, recherche, depuis: pageParam }),
		initialPageParam: 0,
		getNextPageParam: (derniere, pages) => (derniere.sons.length === 0 ? undefined : suivante(pages, derniere.total)),
		select: ({ pages }) => pages,
		placeholderData: keepPreviousData,
		enabled: actif,
	});
	const pages = actif ? data ?? [] : [];
	const demandee = `${rayon}/${recherche}`;
	const regardee = useRef(demandee);
	regardee.current = demandee;
	const [suiteDe, setSuiteDe] = useState<string | null>(null);
	/** Une relecture prend la place de la page demandée, ou l'attendait déjà : on la redemande après elle. L'annuler ferait partir la page de l'ancienne liste, et sauterait des sons. */
	const suite = async () => {
		setSuiteDe(demandee);
		for (let essai = 0; essai < SUITE_ESSAIS; essai += 1) {
			const lue = await fetchNextPage({ cancelRefetch: false });
			if (regardee.current !== demandee || lue.error !== null || !lue.hasNextPage || (lue.data?.length ?? 0) > pages.length) break;
		}
		setSuiteDe((une) => (une === demandee ? null : une));
	};
	const sons = pages.flatMap((page) => page.sons);
	const derniere = pages.at(-1);
	const erreur = actif ? error : null;
	const enLecture = derniere?.en_lecture ?? false;
	const tronque = derniere?.tronque ?? false;
	const retires = derniere?.retires ?? [];
	return {
		sons, total: derniere?.total ?? 0, tronque, enLecture, erreur, retires,
		/** La section a quelque chose à dire. */ visible: sons.length > 0 || enLecture || tronque || retires.length > 0 || erreur !== null,
		suite: hasNextPage ? () => void suite() : null, suiteEnCours: suiteDe === demandee, reessayer: () => void refetch(),
	};
}

function suivante(pages: SonsTrouves[], total: number): number | undefined {
	const lus = pages.reduce((somme, { sons }) => somme + sons.length, 0);
	return lus < total ? lus : undefined;
}

export type Trouves = ReturnType<typeof useSonsTrouves>;

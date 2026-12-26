// La vidéo qu'on regarde, et celles qu'on a choisies. En liste et en grille, ce sont deux gestes : cliquer regarde, cocher choisit.
import { useMemo, useState } from 'react';
import type { VideoVue } from '../../plateforme/contrat/VideoVue.ts';
import type { Vue } from './filtres.ts';

type Options = { vue: Vue; /** Les filtres en place : les changer ramène à la première vidéo. */ adresse: string; enColonnes: boolean };

export function useChoix(visibles: VideoVue[], { vue, adresse, enColonnes }: Options) {
	const [regard, setRegard] = useState<{ id: string; rang: number; adresse: string } | null>(null);
	const [choix, setChoix] = useState<Set<string> | null>(null);

	// La vidéo regardée vient d'être classée et quitte la vue : la suivante prend sa place, pour trier d'un trait.
	const present = visibles.findIndex(({ id }) => id === regard?.id);
	const depart = vue === 'a-trier' && !enColonnes ? -1 : 0;
	const rang = present >= 0 ? present : regard?.adresse === adresse ? Math.min(regard.rang, visibles.length - 1) : depart;
	const regardee: VideoVue | undefined = visibles[rang];
	const regarder = (id: string) => setRegard({ id, rang: visibles.findIndex((video) => video.id === id), adresse });
	if (regard && regardee && (regard.id !== regardee.id || regard.rang !== rang || regard.adresse !== adresse)) setRegard({ id: regardee.id, rang, adresse });

	const selection = useMemo(() => {
		const presentes = new Set(visibles.map(({ id }) => id));
		// Dans les colonnes, comme dans le Finder : la première est choisie d'office.
		const voulues = choix ?? (enColonnes && regardee ? [regardee.id] : []);
		return new Set([...voulues].filter((id) => presentes.has(id)));
	}, [visibles, choix, enColonnes, regardee]);
	return { regardee, regarder, selection, choisir: setChoix };
}

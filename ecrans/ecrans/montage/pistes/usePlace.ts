// Ce qu'un onglet retrouve en revenant sur son montage : l'instant, le zoom, l'endroit des pistes et ce qui était choisi.
import { useEffect, useMemo } from 'react';
import { noterPlace, placeNotee } from '../../../coquille/onglets.ts';
import type { Lecteur } from '../../../lecteur/useLecteur.ts';
import type { EtatMontage } from '../useMontage.ts';
import type { Echelle } from './echelle.ts';
import { cibles } from './gestes.ts';

const [INSTANT, ECHELLE, GAUCHE, CHOIX, REVISION] = ['montage-instant', 'montage-echelle', 'montage-gauche', 'montage-choix', 'montage-revision'];

/** null : tout le montage se voit. */
export function noterEchelle(place: Echelle | null): void {
	noterPlace(ECHELLE, place?.pxParS ?? 0);
	noterPlace(GAUCHE, place?.gaucheS ?? 0);
}
export function echelleNotee(): Echelle | null {
	const pxParS = placeNotee(ECHELLE) ?? 0;
	return pxParS > 0 ? { pxParS, gaucheS: placeNotee(GAUCHE) ?? 0 } : null;
}

/** Un onglet ne garde que des nombres : pour le choix, son rang, et la version du montage où ce rang vaut. */
export function usePlace({ base: { montage }, choisi, choisir }: EtatMontage, lecteur: Lecteur): void {
	const { revision } = montage;
	const poses = useMemo(() => cibles(montage), [montage]);
	useEffect(() => {
		lecteur.aller(placeNotee(INSTANT) ?? 0);
		if (placeNotee(REVISION) === revision) choisir(poses[placeNotee(CHOIX) ?? -1]?.id ?? null);
	}, []);
	useEffect(() => lecteur.suivre(() => noterPlace(INSTANT, lecteur.instant())), [lecteur]);
	useEffect(() => {
		noterPlace(CHOIX, poses.findIndex(({ id }) => id === choisi));
		noterPlace(REVISION, revision);
	}, [poses, choisi, revision]);
}

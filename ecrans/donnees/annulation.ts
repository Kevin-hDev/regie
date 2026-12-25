// Ce que ⌘Z et ⇧⌘Z visent dans une vidéo : le moteur, sans nom d'action, prendrait la dernière de toutes les vidéos.
import type { ActionPassee } from '../plateforme/contrat/ActionPassee.ts';

/** passees : la plus récente d'abord. */
export const aAnnuler = (passees: ActionPassee[]): ActionPassee | undefined => passees.find(({ annulee, annulable }) => !annulee && annulable);

/** On rétablit dans l'ordre inverse : la plus ancienne de celles qu'on vient d'annuler ; sinon, la plus récente des annulées. */
export function aRetablir(passees: ActionPassee[]): ActionPassee | undefined {
	const faite = passees.findIndex(({ annulee }) => !annulee);
	const possibles = passees.slice(0, faite === -1 ? undefined : faite).filter(({ annulable }) => annulable);
	return possibles.at(-1) ?? passees.find(({ annulee, annulable }) => annulee && annulable);
}

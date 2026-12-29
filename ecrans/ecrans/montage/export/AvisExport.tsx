// La fin d'un export se dit où qu'on soit dans l'appli, une seule fois, qu'il soit parti d'ici ou d'une IA. Un arrêt demandé se tait.
import { useQueryClient } from '@tanstack/react-query';
import { useCallback, useEffect, useRef } from 'react';
import { useAvis } from '../../../composants/Avis.tsx';
import { aller, lienMontage, lienVideo } from '../../../coquille/route.ts';
import { useAction } from '../../../donnees/useAction.ts';
import { useLecture } from '../../../donnees/useLecture.ts';
import { usePlateforme } from '../../../plateforme/contexte.tsx';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import type { Travail } from '../../../plateforme/contrat/Travail.ts';
import { enErreur } from '../../../plateforme/plateforme.ts';
import { SUR_MAC } from '../../../plateforme/surMac.ts';
import * as T from '../../../textes/exportMontage.ts';
import { RECOMMENCER } from '../../../textes/outils.ts';
import { montrerDans } from '../../../textes/video.ts';
import { demandeDe, exporter, ouvrirExport } from './demande.ts';

const CLE_DITS = 'regie-exports-dits';
const VERSION = 1;

/** Ceux dont la fin est déjà dite : la page rechargée ne la redit pas. Illisible, la dernière se redit. */
function lireDits(): Set<Id> {
	try {
		const { version, ids } = JSON.parse(sessionStorage.getItem(CLE_DITS) ?? '{}') as { version?: number; ids?: unknown };
		return new Set(version === VERSION && Array.isArray(ids) ? ids : []);
	} catch (erreur) {
		console.warn('Exports déjà annoncés illisibles', erreur);
		return new Set();
	}
}

function noterDits(dits: Set<Id>): void {
	try {
		sessionStorage.setItem(CLE_DITS, JSON.stringify({ version: VERSION, ids: [...dits] }));
	} catch (erreur) {
		console.warn('Exports déjà annoncés non gardés', erreur);
	}
}

export function AvisExport() {
	const travaux = useLecture({ type: 'travaux' }).donnees;
	const plateforme = usePlateforme();
	const client = useQueryClient();
	const { agir } = useAction();
	const dire = useAvis();
	const dits = useRef<Set<Id> | null>(null);

	const annoncer = useCallback(async ({ id, video, etat }: Travail) => {
		if (video === null) return;
		const signaler = (cause: unknown) => dire(enErreur(cause).message, { erreur: true });
		if (etat.type === 'echec') {
			const recommencer = () => {
				const demande = demandeDe(id);
				if (demande !== undefined) return void exporter(agir, client, demande).catch(signaler);
				ouvrirExport(video);
				aller(lienMontage(video));
			};
			return dire(etat.message, { erreur: true, gestes: [{ nom: RECOMMENCER, faire: recommencer }] });
		}
		const voir = { nom: T.VOIR, faire: () => aller(lienVideo(video)) };
		const chemin = await agir({ type: 'video', video }).then(({ fiche }) => fiche.fabriques.finale?.chemin, (cause: unknown) => { console.warn('Vidéo exportée illisible', enErreur(cause).message); return undefined; });
		if (chemin === undefined) return dire(T.VIDEO_PRETE, { gestes: [voir], reste: true });
		dire(T.pret(chemin.split('/').at(-1)!), { gestes: [{ nom: montrerDans(SUR_MAC), faire: () => void plateforme.montrer({ type: 'video', video, chemin }).catch(signaler) }, voir], reste: true });
	}, [agir, client, dire, plateforme]);

	useEffect(() => {
		if (travaux === undefined) return;
		const dejaDits = dits.current ?? lireDits();
		const finis = travaux.filter(({ genre, etat: { type } }) => genre === 'export' && (type === 'fini' || type === 'echec'));
		const neufs = finis.filter(({ id }) => !dejaDits.has(id));
		// Un travail sorti de la liste, bornée, n'y revient pas.
		dits.current = new Set(finis.map(({ id }) => id));
		if (neufs.length === 0) return;
		noterDits(dits.current);
		void annoncer(neufs.at(-1)!);
	}, [travaux, annoncer]);
	return null;
}

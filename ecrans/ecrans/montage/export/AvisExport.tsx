// La fin d'un export se dit où qu'on soit dans l'appli, une seule fois, qu'il soit parti d'ici ou d'une IA. Un arrêt demandé se tait.
import { useQueryClient } from '@tanstack/react-query';
import { useCallback, useEffect, useRef } from 'react';
import { useAvis } from '../../../composants/Avis.tsx';
import { aller, lienMontage, lienVideo } from '../../../coquille/route.ts';
import { exportEnCours } from '../../../donnees/relecture.ts';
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
	const dernier = useRef<{ video: Id; retirer: () => void } | null>(null);

	const annoncer = useCallback(async ({ id, video, etat, copie }: Travail) => {
		if (video === null) return;
		const signaler = (cause: unknown) => dire(enErreur(cause).message, { erreur: true });
		const poser = (...avis: Parameters<typeof dire>) => { dernier.current = { video, retirer: dire(...avis) }; };
		if (etat.type === 'echec') {
			const recommencer = () => {
				const demande = demandeDe(id);
				if (demande !== undefined) return void exporter(agir, client, demande).catch(signaler);
				ouvrirExport(video);
				aller(lienMontage(video));
			};
			return poser(etat.message, { erreur: true, gestes: [{ nom: RECOMMENCER, faire: recommencer }] });
		}
		const voir = { nom: T.VOIR, faire: () => aller(lienVideo(video)) };
		const montrer = (cible: Parameters<typeof plateforme.montrer>[0]) => ({ nom: montrerDans(SUR_MAC), faire: () => void plateforme.montrer(cible).catch(signaler) });
		const nomDe = (chemin: string) => chemin.split(/[\\/]/).at(-1)!;
		// La copie dans le dossier choisi est celle que la personne attend : c'est elle qu'on nomme et qu'on montre.
		if (copie?.lieu !== undefined) {
			const nom = nomDe(copie.lieu);
			return poser(copie.panne === undefined ? T.pret(nom) : T.pretAvecSouci(nom, copie.panne), { gestes: [montrer({ type: 'lieu', lieu: copie.lieu }), voir], reste: true });
		}
		// Aucune fiche ne dit où est un son exporté : le travail rend l'adresse où il se lit.
		const son = etat.type === 'fini' ? etat.adresse : null;
		const chemin = await agir({ type: 'video', video }).then(({ fiche, fichiers }) => (son === null ? fiche.fabriques.finale : fichiers.find(({ adresse }) => adresse === son))?.chemin, (cause: unknown) => { console.warn('Fichier exporté introuvable', enErreur(cause).message); return undefined; });
		if (chemin === undefined) return poser(son === null ? T.VIDEO_PRETE : T.SON_PRET, { gestes: [voir], reste: true });
		const gestes = [montrer({ type: 'video', video, chemin }), voir];
		if (copie?.panne !== undefined) return poser(T.pretSansCopie(nomDe(chemin), copie.panne), { erreur: true, gestes });
		poser(T.pret(nomDe(chemin)), { gestes, reste: true });
	}, [agir, client, dire, plateforme]);

	useEffect(() => {
		if (travaux === undefined) return;
		// « Raté » ou « est prêt » à côté d'un export qui avance se lirait comme sa fin à lui.
		if (dernier.current !== null && exportEnCours(travaux, dernier.current.video) !== undefined) { dernier.current.retirer(); dernier.current = null; }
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

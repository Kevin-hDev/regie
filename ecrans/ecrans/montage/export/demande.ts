// La feuille « Exporter » vit hors de l'écran du montage : elle garde les choix de chaque vidéo tant que l'appli est ouverte, et
// l'avis d'un échec la rouvre d'où qu'on soit.
import type { QueryClient } from '@tanstack/react-query';
import { useSyncExternalStore } from 'react';
import { aSonTour } from '../../../donnees/envois.ts';
import { noterTravail } from '../../../donnees/relecture.ts';
import type { Agir } from '../../../donnees/useAction.ts';
import type { Action } from '../../../plateforme/contrat/Action.ts';
import type { FormatExport } from '../../../plateforme/contrat/FormatExport.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import type { QualiteExport } from '../../../plateforme/contrat/QualiteExport.ts';
import type { TailleExport } from '../../../plateforme/contrat/TailleExport.ts';
import type { Travail } from '../../../plateforme/contrat/Travail.ts';

/** Ce que la personne n'a pas touché reste à null et suit la vidéo : son titre, ses images par seconde. */
export type Choix = { nom: string | null; format: FormatExport; taille: TailleExport; imagesParS: number | null; qualite: QualiteExport; ranger: boolean; /** Les sous-titres écrits aussi à part. */ srt: boolean; /** Un autre dossier que celui de la vidéo, qui en reçoit une copie. */ dossier: string | null };
type Demande = Extract<Action, { type: 'exporter_montage' }>;

const DEPART: Choix = { nom: null, format: 'video', taille: '1080p', imagesParS: null, qualite: 'conseillee', ranger: true, srt: false, dossier: null };
const GARDES_MAX = 100;

/** Les plus anciens s'en vont. */
function garder<Valeur>(gardes: Map<Id, Valeur>, cle: Id, valeur: Valeur): void {
	gardes.delete(cle);
	gardes.set(cle, valeur);
	if (gardes.size > GARDES_MAX) gardes.delete(gardes.keys().next().value!);
}

const choix = new Map<Id, Choix>();
export const choixDe = (video: Id): Choix => choix.get(video) ?? DEPART;
export const noterChoix = (video: Id, voulu: Choix): void => garder(choix, video, voulu);

let ouverte: Id | null = null;
const oreilles = new Set<() => void>();
const ouvrir = (video: Id | null) => { ouverte = video; oreilles.forEach((oreille) => oreille()); };
export const ouvrirExport = (video: Id): void => ouvrir(video);
export const fermerExport = (video: Id): void => { if (ouverte === video) ouvrir(null); };
export const useExportOuvert = (video: Id): boolean => useSyncExternalStore((oreille) => { oreilles.add(oreille); return () => { oreilles.delete(oreille); }; }, () => ouverte === video);

/** Par travail, pour « Recommencer ». Ceux d'une IA, ou d'avant un rechargement de la page, n'y sont pas. */
const lancees = new Map<Id, Demande>();
export const demandeDe = (travail: Id): Demande | undefined => lancees.get(travail);

/** Après les gestes déjà faits : l'export porte sur le montage qu'on voit, pas sur celui d'avant le dernier réglage. */
export async function exporter(agir: Agir, client: QueryClient, demande: Demande): Promise<Travail> {
	const parti = await aSonTour(demande.video, () => agir(demande));
	garder(lancees, parti.id, demande);
	noterTravail(client, parti);
	return parti;
}

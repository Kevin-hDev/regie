// Les mots des chiffres relevés sur les réseaux, et la façon de les écrire et de les lire.
import { dit, lieu } from '../langue/dire.ts';
import type { Auteur } from '../plateforme/contrat/Auteur.ts';
import { CHIFFRE_MAX } from '../plateforme/contrat/bornes.ts';
import type { Chiffres } from '../plateforme/contrat/Chiffres.ts';
import { fr } from './francais.ts';
import { duree } from './temps.ts';

export type Mesure = keyof Chiffres;
export const MESURES: Record<Mesure, { nom: string; court: string; unite: string }> = {
	vues: { nom: dit('Vues'), court: dit('Vues'), unite: dit('nombre') },
	jaime: { nom: dit("J'aime"), court: dit("J'aime"), unite: dit('nombre') },
	commentaires: { nom: dit('Commentaires'), court: dit('Comm.'), unite: dit('nombre') },
	partages: { nom: dit('Partages'), court: dit('Partages'), unite: dit('nombre') },
	enregistrements: { nom: dit('Enregistrements'), court: dit('Enreg.'), unite: dit('nombre') },
	temps_moyen_s: { nom: dit('Temps moyen regardé'), court: dit('Temps'), unite: dit('secondes') },
	partis_avant_3_s: { nom: dit('Partis avant 3 s'), court: dit('Avant 3 s'), unite: dit('% des spectateurs') },
};
export const PAS_NOTE = dit('pas noté');

const nombre = (n: number): string => n.toLocaleString(lieu(), { maximumFractionDigits: 1 });

export function valeur(mesure: Mesure, n: number | null): string {
	if (n === null) return PAS_NOTE;
	if (mesure === 'temps_moyen_s') return duree(n, { dixieme: true });
	return mesure === 'partis_avant_3_s' ? fr(dit`${nombre(n)} %`) : nombre(n);
}

export function phrase(mesure: Mesure, n: number): string {
	switch (mesure) {
		case 'vues': return dit`${n} {0#vue|vues}`;
		case 'commentaires': return dit`${n} {0#commentaire|commentaires}`;
		case 'partages': return dit`${n} {0#partage|partages}`;
		case 'enregistrements': return dit`${n} {0#enregistrement|enregistrements}`;
		case 'jaime': return fr(dit`${nombre(n)} J'aime`);
		case 'temps_moyen_s': return dit`${valeur(mesure, n)} en moyenne`;
		case 'partis_avant_3_s': return fr(dit`${valeur(mesure, n)} partis avant 3 s`);
	}
}

const DECIMALES: Mesure[] = ['temps_moyen_s', 'partis_avant_3_s'];

export function lireChiffre(mesure: Mesure, texte: string): number | null | 'faux' {
	// \s couvre aussi les espaces insécables, celle des milliers comprise.
	const propre = texte.replace(/[\s%]/g, '');
	if (propre === '') return null;
	if (!(DECIMALES.includes(mesure) ? /^\d+([.,]\d+)?$/ : /^\d+$/).test(propre)) return 'faux';
	const n = Number(propre.replace(',', '.'));
	return n > (mesure === 'partis_avant_3_s' ? 100 : CHIFFRE_MAX) ? 'faux' : n;
}

export function ecart(mesure: Mesure, avant: number | null, apres: number | null): string {
	if (avant === null || apres === null) return '';
	// Au dixième, comme ce qui s'affiche : sinon un reste de calcul ferait « + 0 ».
	const difference = Math.round((apres - avant) * 10) / 10;
	return difference === 0 ? '=' : dit`${difference > 0 ? '+' : '−'}\u00a0${valeur(mesure, Math.abs(difference))}`;
}

// L'écran Chiffres
export const CHIFFRES = dit('Chiffres');
export const PERIODE = dit('Période');
export const PERIODES = { 30: dit('30 jours'), 90: dit('90 jours'), 365: dit('1 an'), tout: dit('Tout') };
export const RESEAU = dit('Réseau');
export const MESURE = dit('Mesure');
export const VIDEO = dit('Vidéo');
export const SORTIE = dit('Sortie');
export const RELEVE_LE = dit('Relevé');
/** Après une valeur que le dernier relevé n'avait pas. */
export const ANCIENNE = '*';
export const ANCIENNE_DIT = dit("* Cette mesure vient d'un relevé plus ancien.");
export const AUCUNE_SORTIE = dit("Aucune vidéo en ligne pour l'instant. Quand une vidéo sort, dis-le dans son onglet « Sorties », puis note ses chiffres.");
export const RIEN_SUR_LA_PERIODE = dit('Aucune sortie sur cette période.');
export const RIEN_DE_NOTE = dit("Cette mesure n'est pas encore notée pour ces sorties.");
export const ECHELLE_PAR_DIX = dit('Échelle serrée : chaque trait vaut dix fois celui du dessous.');
export const legende = (mesure: Mesure, reseau: string): string => dit`${MESURES[mesure].nom} (${MESURES[mesure].unite}), ${reseau}`;
export const mesurees = (notees: number, sorties: number, du: string, au: string): string => dit`${notees} sur ${sorties} {1#sortie|sorties} avec cette mesure, du ${du} au ${au}`;
export const aideGraphique = (mesure: Mesure, reseau: string): string => dit`${MESURES[mesure].nom} par sortie sur ${reseau}. Flèches pour passer d'un point à l'autre, Entrée pour ouvrir la vidéo.`;

// Les relevés, dans l'onglet Sorties
export const NOTER_LES_CHIFFRES = dit('Noter les chiffres');
export const NOTER = dit('Noter');
export const CORRIGER_LE_RELEVE = dit('Corriger le relevé');
export const ENREGISTRER = dit('Enregistrer');
export const RELEVE_DU = dit('Relevé le');
export const releveDu = (quand: string): string => dit`Relevé le ${quand}`;
export const TOUS_LES_RELEVES = dit('Tous les relevés');
export const CHIFFRE_FAUX = dit("Écris un nombre, ou laisse vide si tu ne l'as pas.");
export const POURCENTAGE_FAUX = dit('Écris un pourcentage entre 0 et 100, ou laisse vide.');
export const AUCUN_CHIFFRE = dit('Écris au moins un chiffre.');
export const FUTUR = dit("Cette heure n'est pas encore passée.");
export const LAISSE_VIDE = dit("Laisse vide ce que le réseau ne te montre pas.");
export const NOTES = dit('Chiffres notés.');
export const CORRIGES = dit('Relevé corrigé.');
export const RETIRE = dit('Relevé retiré.');
export const RETIRER_LE_RELEVE = dit('Retirer ce relevé');
/** D'où vient un relevé, quand ce n'est pas l'utilisateur qui l'a noté. */
export const VENU_DE: Partial<Record<Auteur, string>> = { ia: dit('noté par ton IA'), metricool: dit('lu dans Metricool') };

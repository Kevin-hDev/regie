// Les mots des chiffres relevés sur les réseaux, et la façon de les écrire et de les lire.
import type { Auteur } from '../plateforme/contrat/Auteur.ts';
import { CHIFFRE_MAX } from '../plateforme/contrat/bornes.ts';
import type { Chiffres } from '../plateforme/contrat/Chiffres.ts';
import { combien, fr } from './francais.ts';
import { duree } from './temps.ts';

export type Mesure = keyof Chiffres;
export const MESURES: Record<Mesure, { nom: string; court: string; unite: string }> = {
	vues: { nom: 'Vues', court: 'Vues', unite: 'nombre' },
	jaime: { nom: "J'aime", court: "J'aime", unite: 'nombre' },
	commentaires: { nom: 'Commentaires', court: 'Comm.', unite: 'nombre' },
	partages: { nom: 'Partages', court: 'Partages', unite: 'nombre' },
	enregistrements: { nom: 'Enregistrements', court: 'Enreg.', unite: 'nombre' },
	temps_moyen_s: { nom: 'Temps moyen regardé', court: 'Temps', unite: 'secondes' },
	partis_avant_3_s: { nom: 'Partis avant 3 s', court: 'Avant 3 s', unite: '% des spectateurs' },
};
export const PAS_NOTE = 'pas noté';

const nombre = (n: number): string => n.toLocaleString('fr-FR', { maximumFractionDigits: 1 });

export function valeur(mesure: Mesure, n: number | null): string {
	if (n === null) return PAS_NOTE;
	if (mesure === 'temps_moyen_s') return duree(n, { dixieme: true });
	return mesure === 'partis_avant_3_s' ? fr(`${nombre(n)} %`) : nombre(n);
}

export function phrase(mesure: Mesure, n: number): string {
	switch (mesure) {
		case 'vues': return combien(n, 'vue');
		case 'commentaires': return combien(n, 'commentaire');
		case 'partages': return combien(n, 'partage');
		case 'enregistrements': return combien(n, 'enregistrement');
		case 'jaime': return fr(`${nombre(n)} J'aime`);
		case 'temps_moyen_s': return `${valeur(mesure, n)} en moyenne`;
		case 'partis_avant_3_s': return fr(`${valeur(mesure, n)} partis avant 3 s`);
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
	return difference === 0 ? '=' : `${difference > 0 ? '+' : '−'}\u00a0${valeur(mesure, Math.abs(difference))}`;
}

// L'écran Chiffres
export const CHIFFRES = 'Chiffres';
export const PERIODE = 'Période';
export const PERIODES = { 30: '30 jours', 90: '90 jours', 365: '1 an', tout: 'Tout' };
export const RESEAU = 'Réseau';
export const MESURE = 'Mesure';
export const VIDEO = 'Vidéo';
export const SORTIE = 'Sortie';
export const RELEVE_LE = 'Relevé';
/** Après une valeur que le dernier relevé n'avait pas. */
export const ANCIENNE = '*';
export const ANCIENNE_DIT = "* Cette mesure vient d'un relevé plus ancien.";
export const AUCUNE_SORTIE = "Aucune vidéo en ligne pour l'instant. Quand une vidéo sort, dis-le dans son onglet « Sorties », puis note ses chiffres.";
export const RIEN_SUR_LA_PERIODE = 'Aucune sortie sur cette période.';
export const RIEN_DE_NOTE = "Cette mesure n'est pas encore notée pour ces sorties.";
export const ECHELLE_PAR_DIX = 'Échelle serrée : chaque trait vaut dix fois celui du dessous.';
export const legende = (mesure: Mesure, reseau: string): string => `${MESURES[mesure].nom} (${MESURES[mesure].unite}), ${reseau}`;
export const mesurees = (notees: number, sorties: number, du: string, au: string): string => `${notees} sur ${combien(sorties, 'sortie')} avec cette mesure, du ${du} au ${au}`;
export const aideGraphique = (mesure: Mesure, reseau: string): string => `${MESURES[mesure].nom} par sortie sur ${reseau}. Flèches pour passer d'un point à l'autre, Entrée pour ouvrir la vidéo.`;

// Les relevés, dans l'onglet Sorties
export const NOTER_LES_CHIFFRES = 'Noter les chiffres';
export const NOTER = 'Noter';
export const CORRIGER_LE_RELEVE = 'Corriger le relevé';
export const ENREGISTRER = 'Enregistrer';
export const RELEVE_DU = 'Relevé le';
export const TOUS_LES_RELEVES = 'Tous les relevés';
export const CHIFFRE_FAUX = "Écris un nombre, ou laisse vide si tu ne l'as pas.";
export const POURCENTAGE_FAUX = 'Écris un pourcentage entre 0 et 100, ou laisse vide.';
export const AUCUN_CHIFFRE = 'Écris au moins un chiffre.';
export const FUTUR = "Cette heure n'est pas encore passée.";
export const LAISSE_VIDE = "Laisse vide ce que le réseau ne te montre pas.";
export const NOTES = 'Chiffres notés.';
export const CORRIGES = 'Relevé corrigé.';
export const RETIRE = 'Relevé retiré.';
export const RETIRER_LE_RELEVE = 'Retirer ce relevé';
/** D'où vient un relevé, quand ce n'est pas l'utilisateur qui l'a noté. */
export const VENU_DE: Partial<Record<Auteur, string>> = { ia: 'noté par ton IA', metricool: 'lu dans Metricool' };

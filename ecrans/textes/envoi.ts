// L'envoi au téléphone.
import { fr } from './francais.ts';

export const ENVOI = 'Envoi au téléphone';
export const ENVOYER = 'Envoyer au téléphone';
export const PREPARATION = 'Préparation du lien…';
export const CODE = 'Code à scanner pour ouvrir la page sur ton téléphone';
export const ADRESSE = "l'adresse";
export const PART = 'Ce qui part';
export const LEGENDE = 'La légende';
export const fermeDans = (secondes: number): string => fr(secondes >= 60 ? `Se ferme dans ${Math.floor(secondes / 60)} min` : `Se ferme dans ${secondes} s`);
export const FERMER_LIEN = 'Fermer le lien';
export const LIEN_FERME = 'Le lien est fermé.';
export const RECOMMENCER = 'Recommencer';
export const OUVERT = 'Ton téléphone a ouvert la page.';
export const WIFI_PERDU = "L'ordinateur a perdu ce Wi-Fi : ton téléphone ne peut plus ouvrir la page. Reconnecte-le, et le code revient. S'il est maintenant sur un autre Wi-Fi, recommence.";
export const REMPLACE = 'Ce lien remplace le précédent.';
export const PRUDENCE = 'Ton téléphone doit être sur le même Wi-Fi. Quelqu\'un qui verrait ce code sur ce Wi-Fi pourrait prendre ces fichiers.';
export const DEPANNAGE = 'Mon téléphone ne trouve pas la page';
export const PISTES = [
	'Vérifie que l\'ordinateur et le téléphone sont tous les deux connectés au même Wi-Fi, et que le téléphone n\'est pas sur les données mobiles.',
	'L\'ordinateur peut demander d\'autoriser Régie à recevoir des connexions : il faut accepter.',
	'Un Wi-Fi public ou d\'hôtel empêche souvent les appareils de se voir.',
	'Un VPN aussi.',
];

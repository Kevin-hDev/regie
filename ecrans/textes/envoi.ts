// L'envoi au téléphone.
import { dit } from '../langue/dire.ts';
import { fr } from './francais.ts';

export const ENVOI = dit('Envoi au téléphone');
export const ENVOYER = dit('Envoyer au téléphone');
export const PREPARATION = dit('Préparation du lien…');
export const CODE = dit('Code à scanner pour ouvrir la page sur ton téléphone');
export const ADRESSE = dit("l'adresse");
export const PART = dit('Ce qui part');
export const LEGENDE = dit('La légende');
export const fermeDans = (secondes: number): string => fr(secondes >= 60 ? dit`Se ferme dans ${Math.floor(secondes / 60)} min` : dit`Se ferme dans ${secondes} s`);
export const FERMER_LIEN = dit('Fermer le lien');
export const LIEN_FERME = dit('Le lien est fermé.');
export const RECOMMENCER = dit('Recommencer');
export const OUVERT = dit('Ton téléphone a ouvert la page.');
export const WIFI_PERDU = dit("L'ordinateur a perdu ce Wi-Fi : ton téléphone ne peut plus ouvrir la page. Reconnecte-le, et le code revient. S'il est maintenant sur un autre Wi-Fi, recommence.");
export const REMPLACE = dit('Ce lien remplace le précédent.');
export const PRUDENCE = dit('Ton téléphone doit être sur le même Wi-Fi. Quelqu\'un qui verrait ce code sur ce Wi-Fi pourrait prendre ces fichiers.');
export const DEPANNAGE = dit('Mon téléphone ne trouve pas la page');
export const PISTES = [
	dit('Vérifie que l\'ordinateur et le téléphone sont tous les deux connectés au même Wi-Fi, et que le téléphone n\'est pas sur les données mobiles.'),
	dit('L\'ordinateur peut demander d\'autoriser Régie à recevoir des connexions : il faut accepter.'),
	dit('Un Wi-Fi public ou d\'hôtel empêche souvent les appareils de se voir.'),
	dit('Un VPN aussi.'),
];

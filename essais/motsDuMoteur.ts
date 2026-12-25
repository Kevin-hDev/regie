// Ce que le moteur dit, mot pour mot : les bancs joués le reprennent d'ici. `motsDuMoteur.test.mjs` cherche ces refus dans son code.
import type { CodeErreur } from '../ecrans/plateforme/contrat/CodeErreur.ts';
import type { Erreur } from '../ecrans/plateforme/contrat/Erreur.ts';

const refus = (code: CodeErreur, message: string): Erreur => ({ code, message, reessayable: ['occupe', 'disque', 'source_absente'].includes(code) });

export const REFUS = {
	disquePlein: refus('disque', 'Le disque est plein. Libère de la place, puis recommence.'),
	disqueMuet: refus('disque', "Le disque n'a pas répondu comme prévu. Vérifie qu'il est branché, puis recommence."),
	rate: refus('interne', "Régie n'a pas pu faire cette action. Relance-la, puis recommence."),
	changeAilleurs: refus('change_ailleurs', 'Quelque chose a changé ailleurs entre-temps. Regarde la version actuelle, puis recommence.'),
	videoIntrouvable: refus('introuvable', "Cette vidéo n'est plus là. Reviens à la liste."),
	horsDAcces: refus('hors_limites', 'Cet emplacement ne peut pas être lu. Choisis-en un autre.'),
	dossierParti: refus('source_absente', "Ce dossier n'est plus là. Branche le disque, ou choisis un autre dossier."),
	sonIllisible: refus('fichier_illisible', "Ce fichier ne se lit pas : il est abîmé, ou pas fini d'écrire. Vérifie-le dans un autre lecteur."),
	pasUneImage: refus('fichier_illisible', "Ce fichier n'est pas une image JPEG, PNG ou WebP lisible."),
	dejaPosee: refus('demande_invalide', 'Cette musique est déjà posée, avec ces réglages. Change quelque chose avant de la reposer.'),
};

/** La phrase d'une licence Creative Commons 4.0. `modifie` : sous une vidéo, toujours ; sur la fiche d'un élément, jamais. */
export const credit = (titre: string, auteur: string, lien: string, { code = 'by', modifie = true } = {}) =>
	`« ${titre} » de ${auteur} (${lien}), licence CC ${code.toUpperCase()} 4.0 (https://creativecommons.org/licenses/${code}/4.0/deed.fr)${modifie ? ', modifié' : ''}`;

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
	sansProgramme: refus('programme_absent', 'Il manque whisper.cpp, le programme qui écoute les paroles. Installe-le, puis relance Régie.'),
	sansModele: refus('introuvable', 'Il manque le modèle qui écoute. Télécharge-le dans Réglages, puis recommence.'),
	phraseChangee: refus('change_ailleurs', 'Cette phrase a changé entre-temps. Relis-la, puis recommence.'),
	autreFichier: refus('fichier_illisible', "Ce fichier n'est pas le modèle attendu. Choisis ggml-large-v3-turbo.bin, ou télécharge-le."),
	coupe: refus('source_absente', "Le téléchargement s'est arrêté. Vérifie ta connexion, puis reprends-le : ce qui est déjà là est gardé."),
	pasLeBon: refus('fichier_illisible', "Le fichier reçu n'est pas le bon, Régie l'a effacé. Relance le téléchargement."),
	enTravail: refus('occupe', 'Une écoute ou un téléchargement est en cours. Arrête-le, puis efface le modèle.'),
	jamaisEcoutee: refus('demande_invalide', "Cette vidéo n'a pas encore de paroles. Écoute-la d'abord."),
	sansSon: refus('demande_invalide', "Cette vidéo n'a pas de son : il n'y a rien à écouter."),
	changeePendant: refus('change_ailleurs', "Cette vidéo a changé pendant l'écoute. Recommence quand elle est finie."),
	ecouteRatee: refus('fichier_illisible', "L'écoute n'a pas abouti. Recommence. Si elle échoue encore, efface le modèle dans Réglages, puis télécharge-le à nouveau."),
	parolesIllisibles: refus('fichier_illisible', 'Les paroles de cette vidéo sont illisibles. Récupère une copie de sauvegarde du dossier de Régie, puis recommence.'),
	sansCurl: refus('programme_absent', 'Il manque curl, le programme qui télécharge. Choisis le modèle parmi tes fichiers, ou installe curl, puis relance Régie.'),
};

/** La phrase d'une licence Creative Commons 4.0. `modifie` : sous une vidéo, toujours ; sur la fiche d'un élément, jamais. */
export const credit = (titre: string, auteur: string, lien: string, { code = 'by', modifie = true } = {}) =>
	`« ${titre} » de ${auteur} (${lien}), licence CC ${code.toUpperCase()} 4.0 (https://creativecommons.org/licenses/${code}/4.0/deed.fr)${modifie ? ', modifié' : ''}`;

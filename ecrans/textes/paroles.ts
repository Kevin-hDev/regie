// Les mots du volet Paroles, et du modèle qui écoute (aussi dans les Réglages).
import type { FormatSousTitres } from '../plateforme/contrat/FormatSousTitres.ts';
import type { Langue } from '../plateforme/contrat/Langue.ts';
import type { SansEcoute } from '../plateforme/contrat/SansEcoute.ts';
import { avecCommande } from './raccourcis.ts';
import { jour } from './temps.ts';
import { fichierAbsent } from './videos.ts';

export const PAROLES_ET_SOUS_TITRES = 'Paroles et sous-titres';

// Écouter
export const ECOUTER = 'Écouter la vidéo';
export const REECOUTER = 'Réécouter';
export const REMPLACER = 'Remplacer les paroles';
export const ECOUTE = 'Écoute de la vidéo';
export const AVANT_D_ECOUTER = "Régie écoute la vidéo et écrit ce qui s'y dit, mot par mot. Tout se passe sur ton ordinateur, et tu peux faire autre chose en attendant.";
export const AVANT_DE_REECOUTER = `Réécouter remplace toutes ces paroles, tes corrections comprises. Annuler (${avecCommande('Z')}) les rend.`;
export const PEUT_SE_TROMPER = "Relis ensuite : l'écoute se trompe parfois, surtout quand il n'y a que de la musique.";
export const LANGUE = 'Langue parlée';
export const LANGUE_SEULE = 'Reconnue toute seule';
export const LANGUES: Record<Langue, string> = { fr: 'Français', en: 'Anglais', es: 'Espagnol', de: 'Allemand', it: 'Italien', pt: 'Portugais', nl: 'Néerlandais', pl: 'Polonais', ro: 'Roumain', tr: 'Turc', ru: 'Russe', uk: 'Ukrainien', ar: 'Arabe', hi: 'Hindi' };
export const SANS_PROGRAMME = 'Il manque whisper.cpp, le programme qui écoute les paroles. Il vient avec Régie : réinstalle-la.';
export const sansEcoute = (empeche: SansEcoute): string => (empeche.type === 'sans_son' ? "Cette vidéo n'a pas de son : il n'y a rien à écouter." : fichierAbsent(empeche.etat));

// Le modèle
export const ceQuEstLeModele = (taille: string): string => `Pour écouter, Régie se sert d'un « modèle » : un gros fichier (${taille}) qui a appris à reconnaître la parole. Il s'installe une seule fois, sur ton ordinateur. Tes vidéos n'en sortent pas.`;
export const TELECHARGER = 'Télécharger';
export const REPRENDRE = 'Reprendre';
export const CHOISIR_MODELE = 'Choisir le fichier déjà là';
export const EFFACER_MODELE = 'Effacer le modèle';
export const EFFACER_COMMENCE = 'Effacer le téléchargement';
export const INSTALLATION = 'Installation du modèle';
export const MODELE_ABSENT = 'Pas encore installé';
export const MODELE_PRET = 'Installé';
export const modeleCommence = (la: string, taille: string): string => `Déjà là : ${la} sur ${taille}`;
export const modeleAChoisir = (nom: string): string => `Régie ne peut pas le télécharger elle-même sur cet ordinateur. Prends le fichier « ${nom} » sur sa page, puis choisis-le ici.`;
export const effacerLibere = (taille: string): string => `L'effacer libère ${taille}. Tes paroles restent, mais il faudra le réinstaller pour écouter une autre vidéo.`;
export const MODELE_EFFACE = 'Modèle effacé';
export const COMMENCE_EFFACE = 'Téléchargement effacé';
export const PAGE_DU_MODELE = "Sa page d'origine";
export const licence = (nom: string): string => `Licence : ${nom}`;

// Les paroles
export const D_AVANT = "Ces paroles viennent de la version d'avant : elles peuvent être décalées.";
export const PERSONNE = "Aucune parole dans cette vidéo. Si quelqu'un y parle, réécoute-la en choisissant sa langue.";
export const ecoutees = (langue: Langue | null, le: string): string => (langue === null ? `Écoutées le ${jour(le)}` : `${LANGUES[langue]}, écoutées le ${jour(le)}`);
export const LISTE = 'Ce qui est dit';
export const AIDE_LISTE = "Les flèches passent d'un mot à l'autre et d'une phrase à l'autre, Entrée y amène la vidéo. Fin mène au bouton pour corriger.";
export const VOIR_DITE = 'Voir ce qui se dit';

// Corriger
export const corrigerA = (instant: string): string => `Corriger la phrase de ${instant}`;
export const CORRIGEE = 'corrigée';
export const PHRASE = 'Ce qui est dit ici';
export const AIDE_CORRIGER = 'Entrée enregistre, Échap abandonne. Vide le texte pour retirer la phrase.';
export const ENREGISTRER = 'Enregistrer';
export const ABANDONNER = 'Abandonner';
export const PHRASE_CORRIGEE = 'Phrase corrigée';
export const PHRASE_RETIREE = 'Phrase retirée';
export const CORRECTION_ABANDONNEE = 'Correction abandonnée';
export const maintenant = (texte: string): string => `Maintenant, elle dit : « ${texte} »`;
export const VOIR_CORRECTION = 'Voir la correction commencée';
export const PHRASE_PARTIE = "La phrase que tu corrigeais n'est plus là. Voici ce que tu avais écrit :";
export const CE_QUE_TU_AVAIS_ECRIT = 'ce que tu avais écrit';
export const JETER = 'Jeter ce texte';

// Exporter
export const EXPORTER = 'Exporter les sous-titres';
export const A_QUOI_SERVENT = 'À importer dans le réseau, ou dans ton logiciel de montage';
export const FORMATS: Record<FormatSousTitres, string> = { srt: 'Fichier .srt, le plus courant', vtt: 'Fichier .vtt, pour les sites web' };

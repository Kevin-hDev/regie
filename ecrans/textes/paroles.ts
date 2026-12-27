// Les mots du volet Paroles, et du modèle qui écoute (aussi dans les Réglages).
import { dit } from '../langue/dire.ts';
import type { FormatSousTitres } from '../plateforme/contrat/FormatSousTitres.ts';
import type { Langue } from '../plateforme/contrat/Langue.ts';
import type { SansEcoute } from '../plateforme/contrat/SansEcoute.ts';
import { avecCommande } from './raccourcis.ts';
import { jour } from './temps.ts';
import { fichierAbsent } from './videos.ts';

export const PAROLES_ET_SOUS_TITRES = dit('Paroles et sous-titres');

// Écouter
export const ECOUTER = dit('Écouter la vidéo');
export const REECOUTER = dit('Réécouter');
export const REMPLACER = dit('Remplacer les paroles');
export const ECOUTE = dit('Écoute de la vidéo');
export const AVANT_D_ECOUTER = dit("Régie écoute la vidéo et écrit ce qui s'y dit, mot par mot. Tout se passe sur ton ordinateur, et tu peux faire autre chose en attendant.");
export const AVANT_DE_REECOUTER = dit`Réécouter remplace toutes ces paroles, tes corrections comprises. Annuler (${avecCommande('Z')}) les rend.`;
export const PEUT_SE_TROMPER = dit("Relis ensuite : l'écoute se trompe parfois, surtout quand il n'y a que de la musique.");
export const LANGUE = dit('Langue parlée');
export const LANGUE_SEULE = dit('Reconnue toute seule');
export const LANGUES: Record<Langue, string> = { fr: dit('Français'), en: dit('Anglais'), es: dit('Espagnol'), de: dit('Allemand'), it: dit('Italien'), pt: dit('Portugais'), nl: dit('Néerlandais'), pl: dit('Polonais'), ro: dit('Roumain'), tr: dit('Turc'), ru: dit('Russe'), uk: dit('Ukrainien'), ar: dit('Arabe'), hi: dit('Hindi') };
export const SANS_PROGRAMME = dit('Il manque whisper.cpp, le programme qui écoute les paroles. Il vient avec Régie : réinstalle-la.');
export const sansEcoute = (empeche: SansEcoute): string => (empeche.type === 'sans_son' ? dit("Cette vidéo n'a pas de son : il n'y a rien à écouter.") : fichierAbsent(empeche.etat));

// Le modèle
export const ceQuEstLeModele = (taille: string): string => dit`Pour écouter, Régie se sert d'un « modèle » : un gros fichier (${taille}) qui a appris à reconnaître la parole. Il s'installe une seule fois, sur ton ordinateur. Tes vidéos n'en sortent pas.`;
export const TELECHARGER = dit('Télécharger');
export const REPRENDRE = dit('Reprendre le téléchargement');
export const CHOISIR_MODELE = dit('Choisir le fichier déjà là');
export const EFFACER_MODELE = dit('Effacer le modèle');
export const EFFACER_COMMENCE = dit('Effacer le téléchargement');
export const INSTALLATION = dit('Installation du modèle');
export const MODELE_ABSENT = dit('Pas encore installé');
export const MODELE_PRET = dit('Installé');
export const modeleCommence = (la: string, taille: string): string => dit`Déjà là : ${la} sur ${taille}`;
export const modeleAChoisir = (nom: string): string => dit`Régie ne peut pas le télécharger elle-même sur cet ordinateur. Prends le fichier « ${nom} » sur sa page, puis choisis-le ici.`;
export const effacerLibere = (taille: string): string => dit`L'effacer libère ${taille}. Tes paroles restent, mais il faudra le réinstaller pour écouter une autre vidéo.`;
export const MODELE_EFFACE = dit('Modèle effacé');
export const COMMENCE_EFFACE = dit('Téléchargement effacé');
export const PAGE_DU_MODELE = dit("Sa page d'origine");
export const licence = (nom: string): string => dit`Licence : ${nom}`;

// Les paroles
export const D_AVANT = dit("Ces paroles viennent de la version d'avant : elles peuvent être décalées.");
export const PERSONNE = dit("Aucune parole dans cette vidéo. Si quelqu'un y parle, réécoute-la en choisissant sa langue.");
export const ecoutees = (langue: Langue | null, le: string): string => (langue === null ? dit`Écoutées le ${jour(le)}` : dit`${LANGUES[langue]}, écoutées le ${jour(le)}`);
export const LISTE = dit('Ce qui est dit');
export const AIDE_LISTE = dit("Les flèches passent d'un mot à l'autre et d'une phrase à l'autre, Entrée y amène la vidéo. Fin mène au bouton pour corriger.");
export const VOIR_DITE = dit('Voir ce qui se dit');

// Corriger
export const corrigerA = (instant: string): string => dit`Corriger la phrase de ${instant}`;
export const CORRIGEE = dit('corrigée');
export const PHRASE = dit('Ce qui est dit ici');
export const AIDE_CORRIGER = dit('Entrée enregistre, Échap abandonne. Vide le texte pour retirer la phrase.');
export const ENREGISTRER = dit('Enregistrer');
export const ABANDONNER = dit('Abandonner');
export const PHRASE_CORRIGEE = dit('Phrase corrigée');
export const PHRASE_RETIREE = dit('Phrase retirée');
export const CORRECTION_ABANDONNEE = dit('Correction abandonnée');
export const maintenant = (texte: string): string => dit`Maintenant, elle dit : « ${texte} »`;
export const VOIR_CORRECTION = dit('Voir la correction commencée');
export const PHRASE_PARTIE = dit("La phrase que tu corrigeais n'est plus là. Voici ce que tu avais écrit :");
export const CE_QUE_TU_AVAIS_ECRIT = dit('ce que tu avais écrit');
export const JETER = dit('Jeter ce texte');

// Exporter
export const EXPORTER = dit('Exporter les sous-titres');
export const A_QUOI_SERVENT = dit('À importer dans le réseau, ou dans ton logiciel de montage');
export const FORMATS: Record<FormatSousTitres, string> = { srt: dit('Fichier .srt, le plus courant'), vtt: dit('Fichier .vtt, pour les sites web') };

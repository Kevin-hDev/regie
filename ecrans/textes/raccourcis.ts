// Ce que « ? » montre, et le geste « / » qui mène à la recherche.
import { dit } from '../langue/dire.ts';
import { dansFenetre } from '../plateforme/dansFenetre.ts';
import { SUR_MAC } from '../plateforme/surMac.ts';
import { COPIER } from './composants.ts';
import { NOUVEL_ONGLET } from './onglets.ts';
import { COLLER, EMPORTER } from './pistesMontage.ts';

const COMMANDE = SUR_MAC ? '⌘' : 'Ctrl';
/** La combinaison telle qu'une infobulle l'écrit sur cet ordinateur : « ⇧⌘Z » ou « Ctrl + Maj + Z ». */
export const SUPPR = dit('Suppr');
export const ENTREE = dit('Entrée');
export const avecCommande = (touche: string, maj = false): string => (SUR_MAC ? `${maj ? '⇧' : ''}⌘${touche}` : ['Ctrl', ...(maj ? [dit('Maj')] : []), touche].join(' + '));
export const avecMaj = (touche: string): string => (SUR_MAC ? `⇧${touche}` : `${dit('Maj')} + ${touche}`);

export const RACCOURCIS: { titre: string; touches: [touches: string[], effet: string][] }[] = [
	{ titre: dit('Partout'), touches: [[['/'], dit('Rechercher')], ...(dansFenetre() ? [[[COMMANDE, 'I'], dit('Noter une idée')] as [string[], string]] : []), [[dit('Échap')], dit('Fermer, ou effacer la recherche')], [['↑', '↓'], dit("Passer d'une ligne à l'autre")], [[dit('Entrée')], dit('Ouvrir la vidéo choisie')], [[COMMANDE, 'Z'], dit('Annuler la dernière action')], [[dit('Maj'), COMMANDE, 'Z'], dit('Rétablir')], [['?'], dit('Montrer cette liste')], [[COMMANDE, '+'], dit("Agrandir l'appli")], [[COMMANDE, '−'], dit("Réduire l'appli")], [[COMMANDE, '0'], dit('Revenir à la taille réelle')]] },
	{ titre: dit('Avec les onglets'), touches: [[[COMMANDE, 'T'], NOUVEL_ONGLET], [[COMMANDE, 'W'], dit("Fermer l'onglet")], [['Ctrl', 'Tab'], dit("Passer à l'onglet suivant")], [['Ctrl', dit('Maj'), 'Tab'], dit("Revenir à l'onglet précédent")], [['Alt', '←', '→'], dit("Déplacer l'onglet où est le clavier")], [[SUPPR], dit("Fermer l'onglet où est le clavier")], [[COMMANDE, dit('Clic')], dit("Ouvrir un lien dans un nouvel onglet")]] },
	{ titre: dit('Dans la barre de gauche'), touches: [[['↑', '↓'], dit('Changer de rubrique')], [[dit('Début'), dit('Fin')], dit('Aller à la première ou à la dernière rubrique')], [['→', dit('Entrée')], dit("Aller dans l'écran")], [['←'], dit('Revenir à la barre depuis une liste')]] },
	{ titre: dit('Dans une liste de vidéos'), touches: [[[dit('Espace')], dit('Cocher ou décocher la vidéo')], [[dit('Maj'), '↑', '↓'], dit('Cocher à la suite')], [[COMMANDE, 'A'], dit('Tout cocher')], [[dit('Échap')], dit('Tout décocher')]] },
	{ titre: dit('Dans les colonnes'), touches: [[['Alt', '←', '→'], dit("Changer d'étape la carte choisie")]] },
	{ titre: dit('Dans le calendrier'), touches: [[['←', '→', '↑', '↓'], dit("Passer d'un jour à l'autre")], [['Tab'], dit('Aller aux sorties de ce jour')], [[dit('Entrée')], dit('Poser une vidéo ce jour-là, ou ouvrir la sortie choisie')], [['Alt', '←', '→'], dit("Déplacer d'un jour la sortie choisie")], [['Alt', '↑', '↓'], dit("Déplacer d'une semaine la sortie choisie")]] },
	{ titre: dit('Dans la bibliothèque'), touches: [[[dit('Espace')], dit('Écouter ou mettre en pause')], [[dit('Entrée')], dit('Aller dans la fiche')], [[dit('Échap')], dit('Revenir à la liste')], [[dit('Suppr')], dit('Retirer de la bibliothèque')]] },
	{ titre: dit('Dans une vidéo'), touches: [[[dit('Espace')], dit('Lire ou mettre en pause')], [['←', '→'], dit("Reculer ou avancer d'une seconde")], [[dit('Maj'), '←', '→'], dit('Reculer ou avancer de cinq secondes')], [[',', '.'], dit("Reculer ou avancer d'une image")], [[dit('Début'), dit('Fin')], dit('Aller au début ou à la fin')], [['J'], dit('Revenir deux secondes en arrière')], [['K'], dit('Mettre en pause')], [['L'], dit('Lire, puis accélérer')], [['R'], dit('Écrire un retour à cet instant')], [['C'], dit('Couper le morceau choisi')], [[dit('Suppr')], dit('Retirer le morceau choisi')], [[COMMANDE, '+'], dit('Agrandir les pistes, quand le clavier y est')]] },
	{ titre: dit('Dans un montage'), touches: [[[dit('Espace')], dit('Lire ou mettre en pause')], [['←', '→'], dit("Reculer ou avancer d'une image")], [[dit('Maj'), '←', '→'], dit('Reculer ou avancer de cinq images')], [[COMMANDE, 'B'], dit('Couper ici')], [[dit('Maj'), COMMANDE, 'B'], dit('Couper tout ce qui est sous le trait')], [['Q'], dit('Enlever ce qui est avant')], [['W'], dit('Enlever ce qui est après')], [[SUPPR], dit('Supprimer')], [[COMMANDE, 'D'], dit('Dupliquer')], [[COMMANDE, 'A'], dit('Tout choisir')], [[dit('Maj'), dit('Clic')], dit("Ajouter un élément à ceux qu'on a choisis, ou l'en retirer")], [[dit('Maj'), ENTREE], dit('Pareil, pour celui où est le clavier')], [[COMMANDE, 'C'], COPIER], [[COMMANDE, 'X'], EMPORTER], [[COMMANDE, 'V'], COLLER], [['Alt', '←', '→'], dit('Déplacer le plan ou le son choisi')], [['Alt', '↑', '↓'], dit('Changer de piste le son choisi')], [[dit('Échap')], dit('Ne plus rien choisir')], [['P'], dit("Allumer ou éteindre l'aimant")], [[COMMANDE, '+'], dit('Agrandir les pistes')], [[COMMANDE, '−'], dit('Réduire les pistes')], [[dit('Maj'), 'Z'], dit('Voir tout')], [[COMMANDE, 'E'], dit('Exporter')], [[COMMANDE, ENTREE], dit('Poser au trait de lecture le fichier où est le clavier')], [[dit('Maj'), 'F10'], dit('Ouvrir le menu de ce qui a le clavier')]] },
	{ titre: dit('Dans les paroles'), touches: [[['←', '→'], dit("Passer d'un mot à l'autre")], [['↑', '↓'], dit("Passer d'une phrase à l'autre")], [[dit('Entrée')], dit('Amener la vidéo à ce mot')], [[dit('Début'), dit('Fin')], dit('Aller au premier mot, ou au bouton pour corriger')]] },
];

export const chercher = (): void => document.querySelector<HTMLInputElement>('[data-recherche]')?.focus();

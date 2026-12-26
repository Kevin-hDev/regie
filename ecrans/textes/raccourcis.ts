// Ce que « ? » montre, et le geste « / » qui mène à la recherche.
import { dansFenetre } from '../plateforme/dansFenetre.ts';
import { SUR_MAC } from '../plateforme/surMac.ts';

const COMMANDE = SUR_MAC ? '⌘' : 'Ctrl';
/** La combinaison telle qu'une infobulle l'écrit sur cet ordinateur : « ⇧⌘Z » ou « Ctrl + Maj + Z ». */
export const avecCommande = (touche: string, maj = false): string => (SUR_MAC ? `${maj ? '⇧' : ''}⌘${touche}` : ['Ctrl', ...(maj ? ['Maj'] : []), touche].join(' + '));

export const RACCOURCIS: { titre: string; touches: [touches: string[], effet: string][] }[] = [
	{ titre: 'Partout', touches: [[['/'], 'Rechercher'], ...(dansFenetre() ? [[[COMMANDE, 'I'], 'Noter une idée'] as [string[], string]] : []), [['Échap'], 'Fermer, ou effacer la recherche'], [['↑', '↓'], "Passer d'une ligne à l'autre"], [['Entrée'], 'Ouvrir la vidéo choisie'], [[COMMANDE, 'Z'], 'Annuler la dernière action'], [['Maj', COMMANDE, 'Z'], 'Rétablir'], [['?'], 'Montrer cette liste'], [[COMMANDE, '+'], "Agrandir l'appli"], [[COMMANDE, '−'], "Réduire l'appli"], [[COMMANDE, '0'], 'Revenir à la taille réelle']] },
	{ titre: 'Dans la barre de gauche', touches: [[['↑', '↓'], 'Changer de rubrique'], [['Début', 'Fin'], 'Aller à la première ou à la dernière rubrique'], [['→', 'Entrée'], "Aller dans l'écran"], [['←'], 'Revenir à la barre depuis une liste']] },
	{ titre: 'Dans une liste de vidéos', touches: [[['Espace'], 'Cocher ou décocher la vidéo'], [['Maj', '↑', '↓'], 'Cocher à la suite'], [[COMMANDE, 'A'], 'Tout cocher'], [['Échap'], 'Tout décocher']] },
	{ titre: 'Dans les colonnes', touches: [[['Alt', '←', '→'], "Changer d'étape la carte choisie"]] },
	{ titre: 'Dans le calendrier', touches: [[['←', '→', '↑', '↓'], "Passer d'un jour à l'autre"], [['Tab'], 'Aller aux sorties de ce jour'], [['Entrée'], 'Poser une vidéo ce jour-là, ou ouvrir la sortie choisie'], [['Alt', '←', '→'], "Déplacer d'un jour la sortie choisie"], [['Alt', '↑', '↓'], "Déplacer d'une semaine la sortie choisie"]] },
	{ titre: 'Dans la bibliothèque', touches: [[['Espace'], 'Écouter ou mettre en pause'], [['Entrée'], 'Aller dans la fiche'], [['Échap'], 'Revenir à la liste'], [['Suppr'], 'Retirer de la bibliothèque']] },
	{ titre: 'Dans une vidéo', touches: [[['Espace'], 'Lire ou mettre en pause'], [['←', '→'], "Reculer ou avancer d'une seconde"], [['Maj', '←', '→'], 'Reculer ou avancer de cinq secondes'], [[',', '.'], "Reculer ou avancer d'une image"], [['Début', 'Fin'], 'Aller au début ou à la fin'], [['J'], 'Revenir deux secondes en arrière'], [['K'], 'Mettre en pause'], [['L'], 'Lire, puis accélérer'], [['R'], 'Écrire un retour à cet instant'], [['C'], 'Couper le morceau choisi'], [['Suppr'], 'Retirer le morceau choisi'], [[COMMANDE, '+'], 'Agrandir les pistes, quand le clavier y est']] },
	{ titre: 'Dans les paroles', touches: [[['←', '→'], "Passer d'un mot à l'autre"], [['↑', '↓'], "Passer d'une phrase à l'autre"], [['Entrée'], 'Amener la vidéo à ce mot'], [['Début', 'Fin'], 'Aller au premier mot, ou au bouton pour corriger']] },
];

export const chercher = (): void => document.querySelector<HTMLInputElement>('[data-recherche]')?.focus();

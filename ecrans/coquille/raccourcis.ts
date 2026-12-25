// Les raccourcis de Régie : la liste que « ? » montre, et le menu du Mac, qui fait les mêmes actions que la page.
import type { ActionMenu } from '../plateforme/plateforme.ts';
import { aller, lien } from './route.ts';
import { TOUTES } from './rubriques.ts';
import type { Sens } from './zoom.ts';

const SUR_MAC = /Mac|iPhone|iPad/.test(globalThis.navigator?.userAgent ?? '');
export const ANNULER = SUR_MAC ? ['⌘', 'Z'] : ['Ctrl', 'Z'];
export const RETABLIR = SUR_MAC ? ['⇧', '⌘', 'Z'] : ['Ctrl', 'Maj', 'Z'];

const COMMANDE = SUR_MAC ? '⌘' : 'Ctrl';

export const RACCOURCIS: { titre: string; touches: [touches: string[], effet: string][] }[] = [
	{ titre: 'Partout', touches: [[['/'], 'Rechercher'], [['Échap'], 'Fermer, ou effacer la recherche'], [['↑', '↓'], "Passer d'une ligne à l'autre"], [['Entrée'], 'Ouvrir la vidéo choisie'], [['?'], 'Montrer cette liste'], [[COMMANDE, '+'], "Agrandir l'appli"], [[COMMANDE, '−'], "Réduire l'appli"], [[COMMANDE, '0'], 'Revenir à la taille réelle']] },
	{ titre: 'Dans la barre de gauche', touches: [[['↑', '↓'], 'Changer de rubrique'], [['Début', 'Fin'], 'Aller à la première ou à la dernière rubrique'], [['→', 'Entrée'], "Aller dans l'écran"], [['←'], 'Revenir à la barre depuis une liste']] },
	{ titre: 'Dans le calendrier', touches: [[['←', '→'], 'Passer au mois, ou à la semaine, d\'avant ou d\'après']] },
	{ titre: 'Dans une vidéo', touches: [[['Espace'], 'Lire ou mettre en pause'], [['←', '→'], "Reculer ou avancer d'une image"], [['Maj', '←', '→'], "Reculer ou avancer d'une seconde"], [['J'], 'Revenir deux secondes en arrière'], [['K'], 'Mettre en pause'], [['L'], 'Lire, puis accélérer'], [['R'], 'Écrire un retour à cet instant']] },
	{ titre: 'Sur les pistes Musique', touches: [[['←', '→'], "Déplacer le morceau choisi d'un dixième de seconde, ou le point de volume choisi"], [['Maj', '←', '→'], "Déplacer le morceau choisi d'une seconde"], [['↑', '↓'], 'Changer le morceau de piste, ou monter et baisser le point'], [['C'], 'Couper le morceau choisi au trait de lecture'], [['Suppr'], 'Supprimer le morceau, ou retirer le point'], [['Échap'], 'Revenir à la liste des musiques']] },
	{ titre: 'Revenir en arrière', touches: [[ANNULER, 'Annuler la dernière action'], [RETABLIR, "Rétablir ce que tu viens d'annuler"]] },
];

const DEMANDE = 'regie-raccourcis';
export const montrerRaccourcis = (): void => { dispatchEvent(new Event(DEMANDE)); };
export const suivreRaccourcis = (quand: () => void): (() => void) => { addEventListener(DEMANDE, quand); return () => removeEventListener(DEMANDE, quand); };

const AU_MENU: [chemin: string, touche: string][] = [['accueil', '1'], ['videos/finir', '2'], ['calendrier', '3'], ['chiffres', '4'], ['catalogue', '5'], ['musiques', '6'], ['reglages', ',']];
export const chercher = (): void => document.querySelector<HTMLInputElement>('[data-recherche]')?.focus();

// Sans raccourci déclaré : la page écoute déjà ces touches, une frappe compterait deux fois.
const presentation = (zoomer: (sens: Sens) => void): ActionMenu[] => [{ titre: 'Agrandir', faire: () => zoomer(1) }, { titre: 'Réduire', faire: () => zoomer(-1) }, { titre: 'Taille réelle', faire: () => zoomer(0) }];

export function menuDuMac(synchroniser: () => void, zoomer: (sens: Sens) => void): { titre: string; actions: ActionMenu[] }[] {
	return [
		{ titre: 'Aller', actions: AU_MENU.map(([chemin, touche]) => ({ titre: TOUTES.find((rubrique) => rubrique.chemin === chemin)!.nom, touche: `CmdOrCtrl+${touche}`, faire: () => aller(lien(chemin)) })) },
		{ titre: 'Présentation', actions: presentation(zoomer) },
		{ titre: 'Régie', actions: [{ titre: 'Synchroniser', touche: 'CmdOrCtrl+Shift+S', faire: synchroniser }, { titre: 'Rechercher', touche: 'CmdOrCtrl+F', faire: chercher }, { titre: 'Raccourcis', faire: montrerRaccourcis }] },
	];
}

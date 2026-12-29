// Les onglets de la fenêtre : seul ce fichier les change. L'adresse de la page montre celle de l'onglet choisi, et le
// retour arrière du navigateur ne sert qu'à dire « avant » ou « après » : la page rendue vient du passé de l'onglet.
import { useSyncExternalStore } from 'react';
import { lirePreference, lireSaisie, noterPreference, noterSaisie } from '../donnees/preferences.ts';
import { ACCUEIL, aRetenir, avancer, avecDossier, choisiDe, deplacer, fermer, naviguer, ouvrir, ranger, reculer, relire, voisinDe, type Etat, type Onglet } from './listeOnglets.ts';
import { annoncerAdresse, suivreAdresse } from './route.ts';

export { ONGLETS_MAX, type Onglet } from './listeOnglets.ts';

const SAISIE = 'onglets';
/** Le dossier choisi, du temps d'une seule page : il remplit le premier onglet, puis s'en va. */
const ANCIEN = 'dossier';

const ancien = lirePreference(ANCIEN);
let etat = relire(lireSaisie(SAISIE), location.hash, typeof ancien === 'string' ? ancien : null);
/** Le rang de la page dans le passé du navigateur, noté sur chacune : il dit de quel côté on revient. */
let rang = rangDe(history.state) ?? 0;
/** Par onglet, ce qui se perdrait à le quitter des yeux : hauteurs et seconde de lecture. Effacé dès qu'il change de page. */
const places = new Map<string, Map<string, number>>();

function rangDe(garde: unknown): number | undefined {
	const lu = (garde as { rang?: unknown } | null)?.rang;
	return typeof lu === 'number' ? lu : undefined;
}

function poser(suivant: Etat): void {
	const { adresse } = choisiDe(suivant);
	// L'adresse d'abord : WebKit en refuse plus de cent en trente secondes, et rien ne doit changer à moitié.
	if (location.hash !== adresse) history.replaceState(history.state, '', adresse);
	etat = suivant;
	noterSaisie(SAISIE, aRetenir(etat));
	annoncerAdresse();
}

function changerDePage(suivant: Etat): void {
	places.delete(suivant.choisi);
	poser(suivant);
}

function surNavigateur(): void {
	const venu = rangDe(history.state);
	if (venu === undefined) {
		// Un lien vers la page où l'on est déjà efface la marque sans ajouter de pas.
		const nouvelle = location.hash !== choisiDe(etat).adresse;
		if (nouvelle) rang += 1;
		history.replaceState({ rang }, '');
		if (nouvelle) changerDePage(naviguer(etat, location.hash));
		return;
	}
	if (venu === rang) return poser(etat);
	const suite = venu < rang ? reculer(etat) : avancer(etat);
	if (suite !== null) { rang = venu; return changerDePage(suite); }
	// Rien de ce côté dans cet onglet : le navigateur revient aussi, sinon ses pas manqueraient aux autres onglets.
	poser(etat);
	history.go(rang - venu);
}

history.replaceState({ rang }, '');
poser(etat);
if (ancien !== undefined) noterPreference(ANCIEN, null);
addEventListener('popstate', surNavigateur);
suivreAdresse(() => { if (location.hash !== choisiDe(etat).adresse) poser(deplacer(etat, location.hash)); });

export const useOnglets = (): { onglets: readonly Onglet[]; choisi: string } => useSyncExternalStore(suivreAdresse, () => etat);

/** Le dossier que montre l'onglet choisi ; null : tous. */
export const useDossierChoisi = (): string | null => useSyncExternalStore(suivreAdresse, () => choisiDe(etat).dossier);
export const poserDossier = (dossier: string | null): void => poser(avecDossier(etat, dossier));

/** Au bout de la liste, avec le dossier de l'onglet d'où l'on vient. false : il y en a déjà vingt. */
export function ouvrirOnglet(adresse = ACCUEIL, { choisir = true } = {}): boolean {
	const suite = ouvrir(etat, adresse, choisiDe(etat).dossier, choisir);
	if (suite !== null) poser(suite);
	return suite !== null;
}

export function choisirOnglet(id: string): void {
	if (etat.onglets.some((un) => un.id === id)) poser({ ...etat, choisi: id });
}

/** false : c'était le dernier, rien n'est retiré. */
export function fermerOnglet(id: string): boolean {
	const suite = fermer(etat, id);
	if (suite === null) return false;
	places.delete(id);
	poser(suite);
	return true;
}

export const rangerOnglet = (id: string, rang: number): void => poser(ranger(etat, id, rang));

export const voisin = (sens: 1 | -1): void => choisirOnglet(voisinDe(etat, sens));

const siPossible = (suite: Etat | null) => { if (suite !== null) changerDePage(suite); };
export const precedent = (): void => siPossible(reculer(etat));
export const suivant = (): void => siPossible(avancer(etat));

/** Pour l'onglet choisi, tant qu'il reste sur cette page. */
export function noterPlace(cle: string, valeur: number): void {
	const notees = places.get(etat.choisi) ?? new Map<string, number>();
	places.set(etat.choisi, notees.set(cle, valeur));
}
export const placeNotee = (cle: string): number | undefined => places.get(etat.choisi)?.get(cle);
export const placesNotees = (): [cle: string, valeur: number][] => [...(places.get(etat.choisi) ?? [])];

// Enregistre un texte : une seule écriture à la fois, une seconde après la dernière frappe. Vit hors de l'écran,
// pour que ce qui part en le quittant finisse de partir.
import type { TexteEcrit } from '../../../plateforme/contrat/TexteEcrit.ts';
import { enErreur } from '../../../plateforme/plateforme.ts';

export type Statut = 'enregistre' | 'attente' | 'ecriture' | 'conflit' | 'erreur';
export type Etat = {
	contenu: string; statut: Statut; erreur: string | null;
	disque: { contenu: string; empreinte: string } | null;
	/** La version de la personne, quand elle a pris celle du disque. */
	cote: string | null;
};
export type Garde = { contenu: string | null; empreinte: string; cote: string | null };
type Outils = {
	ecrire: (contenu: string, empreinte: string) => Promise<TexteEcrit>;
	lu: { contenu: string; empreinte: string };
	/** Ce qui n'est pas encore sur le disque, pour le retrouver après une fermeture. */
	garde: Garde | null; garder: (garde: Garde | null) => void;
	delaiMs?: number;
};
/** Une lecture partie avant notre écriture peut arriver après : ces empreintes-là sont dépassées. */
const DEPASSEES_MAX = 5;

export function creerEnregistreur({ ecrire, lu, garde, garder, delaiMs = 1000 }: Outils) {
	let surDisque = lu.contenu;
	let empreinte = garde?.contenu != null ? garde.empreinte : lu.empreinte;
	const depassees = new Set<string>();
	const abonnes = new Set<() => void>();
	let minuteur: ReturnType<typeof setTimeout> | undefined;
	let enVol: Promise<void> | null = null;
	let etat: Etat = { contenu: garde?.contenu ?? lu.contenu, statut: 'enregistre', erreur: null, disque: null, cote: garde?.cote ?? null };
	const aEcrire = () => etat.contenu !== surDisque;

	const poser = (suite: Partial<Etat>) => {
		etat = { ...etat, ...suite };
		const sale = etat.contenu !== surDisque;
		garder(sale || etat.cote !== null ? { contenu: sale ? etat.contenu : null, empreinte, cote: etat.cote } : null);
		for (const quand of abonnes) quand();
	};
	const noterEmpreinte = (nouvelle: string) => {
		if (nouvelle === empreinte) return;
		depassees.add(empreinte);
		if (depassees.size > DEPASSEES_MAX) depassees.delete(depassees.values().next().value!);
		depassees.delete(nouvelle);
		empreinte = nouvelle;
	};

	function vider(): Promise<void> {
		clearTimeout(minuteur);
		if (enVol !== null) return enVol.then(() => (etat.statut === 'attente' ? vider() : undefined));
		if (etat.statut === 'conflit' || !aEcrire()) return Promise.resolve();
		const envoye = etat.contenu;
		poser({ statut: 'ecriture', erreur: null });
		enVol = ecrire(envoye, empreinte).then((rendu) => {
			enVol = null;
			if (rendu.type === 'change_ailleurs') return poser({ statut: 'conflit', disque: { contenu: rendu.sur_le_disque, empreinte: rendu.empreinte } });
			noterEmpreinte(rendu.empreinte);
			surDisque = envoye;
			poser({ statut: etat.contenu === envoye ? 'enregistre' : 'attente' });
		}, (cause: unknown) => {
			enVol = null;
			poser({ statut: 'erreur', erreur: enErreur(cause).message });
		});
		return enVol;
	}
	const attendre = () => { clearTimeout(minuteur); minuteur = setTimeout(() => void vider(), delaiMs); };
	const taper = (contenu: string) => {
		if (etat.statut === 'conflit') return;
		poser({ contenu, statut: enVol !== null ? 'ecriture' : contenu === surDisque ? 'enregistre' : 'attente', erreur: null });
		attendre();
	};

	// Un texte retrouvé qui n'a jamais été écrit part comme une frappe.
	if (etat.contenu !== surDisque) { etat = { ...etat, statut: 'attente' }; attendre(); }

	return {
		lire: () => etat,
		abonner: (quand: () => void) => { abonnes.add(quand); return () => { abonnes.delete(quand); }; },
		inutile: () => abonnes.size === 0 && enVol === null && etat.statut === 'enregistre',
		taper,
		vider,
		/** Le disque relu : repris tel quel si rien n'attend ici. */
		relu(contenu: string, nouvelle: string) {
			if (nouvelle === empreinte || depassees.has(nouvelle) || enVol !== null || etat.contenu !== surDisque) return;
			noterEmpreinte(nouvelle);
			surDisque = contenu;
			poser({ contenu, statut: 'enregistre', erreur: null });
		},
		garderLaMienne() {
			if (etat.disque === null) return;
			noterEmpreinte(etat.disque.empreinte);
			surDisque = etat.disque.contenu;
			poser({ statut: 'attente', disque: null });
			void vider();
		},
		prendreCelleDuDisque() {
			if (etat.disque === null) return;
			noterEmpreinte(etat.disque.empreinte);
			surDisque = etat.disque.contenu;
			poser({ contenu: surDisque, cote: etat.contenu, statut: 'enregistre', disque: null });
		},
		reprendreLaMienne() {
			if (etat.cote === null || etat.statut === 'conflit') return;
			const mienne = etat.cote;
			poser({ cote: null });
			taper(mienne);
			void vider();
		},
		/** null : la jeter ; un texte : la remettre de côté. */
		mettreDeCote: (cote: string | null) => poser({ cote }),
	};
}
export type Enregistreur = ReturnType<typeof creerEnregistreur>;

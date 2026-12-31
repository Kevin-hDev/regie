// La seule porte des écrans vers le reste : la fenêtre (Tauri) ou le banc d'essai la réalisent.
import { dit } from '../langue/dire.ts';
import type { Action } from './contrat/Action.ts';
import type { AutomationsVues } from './contrat/AutomationsVues.ts';
import type { Cible } from './contrat/Cible.ts';
import type { CodeErreur } from './contrat/CodeErreur.ts';
import type { Erreur } from './contrat/Erreur.ts';
import type { Evenement } from './contrat/Evenement.ts';
import type { Genre } from './contrat/Genre.ts';
import type { Id } from './contrat/Id.ts';
import type { Reponse } from './contrat/Reponse.ts';

export type Donnees<T extends Action['type']> = Extract<Reponse, { type: T }>['donnees'];

export interface Plateforme {
	/** Rejette une ErreurRegie. */
	agir<T extends Action['type']>(action: Extract<Action, { type: T }>): Promise<Donnees<T>>;
	ecouter(oreille: (evenement: Evenement) => void): () => void;
	media(adresse: string): string;
	/** Où envoyer les images d'un export. */
	adresseExport(travail: Id): string;
	/** Un `lieu` déjà autorisé, ou null si la personne renonce. */
	choisirDossier(): Promise<string | null>;
	/** Des `lieux` déjà autorisés ; vide si la personne renonce. `autre` : tous les fichiers. */
	choisirFichiers(genre: Genre): Promise<string[]>;
	quandDepot(oreille: (lieux: string[]) => void): () => void;
	montrer(cible: Cible): Promise<void>;
	glisser(cibles: Cible[]): Promise<void>;
	ouvrirLien(adresse: string): Promise<void>;
	/** Ouvre une fenêtre à part sur ce Fewchat, puis le lit ; null si la personne la ferme. */
	connecterInstagram(adresse: string): Promise<AutomationsVues | null>;
	fermerConnexion(): Promise<void>;
	/** null sur Mac, où le système dessine les boutons de la fenêtre. */
	boutons: { reduire(): Promise<void>; agrandir(): Promise<void>; fermer(): Promise<void> } | null;
}

export class ErreurRegie extends Error {
	readonly code: CodeErreur;
	readonly reessayable: boolean;
	constructor({ code, message, reessayable }: Erreur) {
		super(message);
		this.name = 'ErreurRegie';
		this.code = code;
		this.reessayable = reessayable;
	}
}

const estErreur = (valeur: unknown): valeur is Erreur => {
	const erreur = valeur as Partial<Erreur> | null;
	return typeof erreur?.code === 'string' && typeof erreur.message === 'string' && typeof erreur.reessayable === 'boolean';
};

/** Tout échec devient une ErreurRegie : ce qui n'en a pas la forme est montré sans son détail, qui va dans la console. */
export function enErreur(cause: unknown, message = dit("Régie n'a pas pu faire ça. Ferme l'appli et rouvre-la."), reessayable = false): ErreurRegie {
	if (cause instanceof ErreurRegie) return cause;
	if (estErreur(cause)) return new ErreurRegie(cause);
	console.warn('Échec sans forme connue', cause);
	return new ErreurRegie({ code: 'interne', message, reessayable });
}

// La seule porte des écrans vers le reste : la fenêtre (Tauri) ou le banc d'essai la réalisent.
import type { Action } from './contrat/Action.ts';
import type { CodeErreur } from './contrat/CodeErreur.ts';
import type { Erreur } from './contrat/Erreur.ts';
import type { Evenement } from './contrat/Evenement.ts';
import type { Id } from './contrat/Id.ts';
import type { Reponse } from './contrat/Reponse.ts';

export type Donnees<T extends Action['type']> = Extract<Reponse, { type: T }>['donnees'];

export interface Plateforme {
	/** Rejette une ErreurRegie. */
	agir<T extends Action['type']>(action: Extract<Action, { type: T }>): Promise<Donnees<T>>;
	ecouter(oreille: (evenement: Evenement) => void): () => void;
	media(adresse: string): string;
	/** Un `lieu` déjà autorisé, ou null si la personne renonce. */
	choisirDossier(): Promise<string | null>;
	quandDepot(oreille: (lieux: string[]) => void): () => void;
	montrer(video: Id, chemin: string): Promise<void>;
	glisser(video: Id, chemins: string[]): Promise<void>;
	ouvrirLien(adresse: string): Promise<void>;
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
export function enErreur(cause: unknown, message = "Régie n'a pas pu faire ça. Ferme l'appli et rouvre-la.", reessayable = false): ErreurRegie {
	if (cause instanceof ErreurRegie) return cause;
	if (estErreur(cause)) return new ErreurRegie(cause);
	console.warn('Échec sans forme connue', cause);
	return new ErreurRegie({ code: 'interne', message, reessayable });
}

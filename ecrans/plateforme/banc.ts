// Le banc : les vraies commandes derrière une adresse locale, pour essayer les écrans dans un navigateur.
import type { Evenement } from './contrat/Evenement.ts';
import type { Reponse } from './contrat/Reponse.ts';
import { enErreur, type Plateforme } from './plateforme.ts';
import { SUR_MAC } from './surMac.ts';

const INJOIGNABLE = "Le banc d'essai ne répond pas. Vérifie qu'il tourne.";

async function envoyer<T>(adresse: string, corps?: unknown): Promise<T> {
	let reponse: Response;
	let lu: unknown;
	try {
		reponse = await fetch(adresse, { method: 'POST', headers: { 'content-type': 'application/json' }, body: corps === undefined ? undefined : JSON.stringify(corps) });
		const texte = await reponse.text();
		lu = texte === '' ? null : JSON.parse(texte);
	} catch (cause) {
		throw enErreur(cause, INJOIGNABLE, true);
	}
	// 400 porte une Erreur ; tout autre refus n'a pas sa forme et le reste.
	if (!reponse.ok) throw enErreur(lu);
	return lu as T;
}

export function creerBanc(): Plateforme {
	let flux: EventSource | null = null;
	let abonnes = 0;
	// Un seul flux pour toute la page, fermé quand plus personne n'écoute.
	const suivre = (nom: string, oreille: (donnees: string) => void) => {
		const source = (flux ??= new EventSource('/evenements'));
		const recu = (evenement: Event) => oreille((evenement as MessageEvent<string>).data);
		source.addEventListener(nom, recu);
		abonnes += 1;
		return () => {
			source.removeEventListener(nom, recu);
			abonnes -= 1;
			if (abonnes > 0) return;
			source.close();
			flux = null;
		};
	};
	const lire = <T>(nom: string, oreille: (valeur: T) => void) => suivre(nom, (donnees) => {
		let valeur: T;
		try {
			valeur = JSON.parse(donnees) as T;
		} catch (cause) {
			console.warn('Annonce illisible', nom, cause);
			return;
		}
		oreille(valeur);
	});
	const geste = (nom: string, details: Record<string, unknown> = {}) => envoyer<void>('/geste', { geste: nom, ...details });

	return {
		agir: async (action) => (await envoyer<Reponse>('/agir', action)).donnees as never,
		ecouter: (oreille) => lire<Evenement>('message', oreille),
		media: (adresse) => `/${adresse}`,
		adresseExport: (travail) => `/export/${travail}`,
		choisirDossier: () => envoyer('/choisir'),
		choisirFichiers: (genre) => envoyer('/choisir-fichiers', genre),
		quandDepot: (oreille) => lire<string[]>('depot', oreille),
		montrer: (cible) => geste('montrer', { cible }),
		glisser: (cibles) => geste('glisser', { cibles }),
		ouvrirLien: (adresse) => geste('ouvrir_lien', { adresse }),
		connecterInstagram: (adresse) => envoyer('/instagram', { adresse }),
		fermerConnexion: () => geste('fermer_connexion'),
		boutons: SUR_MAC ? null : { reduire: () => geste('reduire'), agrandir: () => geste('agrandir'), fermer: () => geste('fermer') },
	};
}

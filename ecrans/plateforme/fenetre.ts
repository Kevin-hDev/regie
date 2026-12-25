// La fenêtre Tauri. Les quatre gestes de la machine ont chacun leur commande.
import { convertFileSrc, invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type { Evenement } from './contrat/Evenement.ts';
import type { Reponse } from './contrat/Reponse.ts';
import { enErreur, type Plateforme } from './plateforme.ts';

const commande = <T>(nom: string, arguments_?: Record<string, unknown>): Promise<T> => invoke<T>(nom, arguments_).catch((cause: unknown) => { throw enErreur(cause); });

function abonner<T>(nom: string, oreille: (valeur: T) => void): () => void {
	const abonnement = listen<T>(nom, ({ payload }) => oreille(payload));
	abonnement.catch((cause: unknown) => console.warn('Écoute impossible', nom, cause));
	return () => { abonnement.then((arreter) => arreter(), () => {}); };
}

export function creerFenetre(): Plateforme {
	return {
		agir: async (action) => (await commande<Reponse>('agir', { action })).donnees as never,
		ecouter: (oreille) => abonner<Evenement>('regie', oreille),
		media: (adresse) => convertFileSrc(adresse, 'regie'),
		choisirDossier: () => commande('choisir_dossier'),
		// L'appli autorise elle-même ce qui est déposé, puis l'annonce : les écrans ne peuvent autoriser aucun chemin.
		quandDepot: (oreille) => abonner<string[]>('regie-depot', oreille),
		montrer: (video, chemin) => commande('montrer', { video, chemin }),
		glisser: (video, chemins) => commande('glisser', { video, chemins }),
		ouvrirLien: (adresse) => commande('ouvrir_lien', { adresse }),
	};
}
